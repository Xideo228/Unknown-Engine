use std::{
    ffi::c_void,
    io::{
        Error, ErrorKind
    }, panic::{
        AssertUnwindSafe, catch_unwind
    }, sync::Arc,
    thread
};

use crate::logger::*;
use super::{
    activity::AndroidActivityState,
    context::PlatformContext,
    ffi::{
        ANativeActivity, ANativeActivityCallback
    }, lifecycle::*,
    platform::AndroidPlatformState  
};

pub unsafe fn initialize(activity: *mut c_void, saved_state: *mut c_void, saved_state_size: usize, app_entry: fn()) -> std::io::Result<()> {
    if activity.is_null() { return Err(Error::new(ErrorKind::InvalidInput, "NativeActivity pointer is null")); }

    let activity = activity.cast::<ANativeActivity>();
    let callbacks = unsafe { (*activity).callbacks };

    if callbacks.is_null() { return Err(Error::new(ErrorKind::InvalidInput, "NativeActivity callback table is null")); }
    if !unsafe { (*activity).instance }.is_null() { return Err(Error::new(ErrorKind::AlreadyExists, "NativeActivity is already initialize")); }

    let _ = (saved_state, saved_state_size);
    
    let platform = Arc::new(AndroidPlatformState::new());
    let activity_state = Box::new(AndroidActivityState {
        platform: Arc::clone(&platform),
        thread: None
    });
    let activity_state = Box::into_raw(activity_state);
    unsafe {
        (*activity).instance = activity_state.cast::<c_void>();
        let callbacks: &mut ANativeActivityCallback = &mut *callbacks;

        callbacks.on_start = Some(on_start);
        callbacks.on_resume = Some(on_resume);
        callbacks.on_pause = Some(on_pause);
        callbacks.on_stop = Some(on_stop);
        callbacks.on_destroy = Some(on_destroy);

        callbacks.on_window_focus_changed = Some(on_focus_changed);

        callbacks.on_native_window_created = Some(on_window_created);
        callbacks.on_native_window_resized = Some(on_window_resized);
        callbacks.on_native_window_destroyed = Some(on_window_destroyed);
        callbacks.on_native_window_redraw_needed = Some(on_window_redraw_needed);

        callbacks.on_save_instance_state = Some(on_save_instance_state);
        callbacks.on_content_rect_changed = Some(on_content_rect_changed);
        callbacks.on_configuration_changed = Some(on_configuration_changed);
        callbacks.on_low_memory = Some(on_low_memory);

        callbacks.on_input_queue_created = Some(on_input_queue_created);
        callbacks.on_input_queue_destroyed = Some(on_input_queue_destroyed);
    }

    init_android_panic_hook();
    let thread_state = Arc::clone(&platform);

    let engine_thread = thread::Builder::new()
        .name("UnknownEngine".to_string())
        .spawn(move || {
            PlatformContext::set(thread_state);

            let result = catch_unwind(AssertUnwindSafe(|| { app_entry(); }));
            if result.is_err() {
                log(LevelOfLog::Error, "Application entry pointer panicked".to_string());
            }
        }
    );
    
    let engine_thread = match engine_thread {
        Ok(thread) => thread,
        Err(error) => {
            unsafe {
                (*activity).instance = std::ptr::null_mut();
                drop(Box::from_raw(activity_state));
            }

            return Err(error);
        }
    };

    unsafe { (*activity_state).thread = Some(engine_thread); }
    Ok(())
}