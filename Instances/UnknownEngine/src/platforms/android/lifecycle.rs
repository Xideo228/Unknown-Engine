use std::{
    ffi::c_void,
    sync::Arc
};

use super::{
    AndroidCommands,
    ffi::ANativeActivity,
    platform::AndroidPlatformState
};

pub(crate) struct AndroidActivityState {
    pub(crate) platform: Arc<AndroidPlatformState>
}

impl AndroidActivityState {
    pub fn new() -> Self {
        Self {
            platform: Arc::new(AndroidPlatformState::new())
        }
    }
}

unsafe fn get_state(activity: *mut ANativeActivity) -> Option<*mut AndroidActivityState> {
    if activity.is_null() { return None; }
    let instance = unsafe { (*activity).instance.cast::<AndroidActivityState>() };
    (!instance.is_null()).then_some(instance)
}

pub(crate) unsafe extern "C" fn on_start(activity: *mut ANativeActivity) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe { (&*state).platform.event_loop.push(AndroidCommands::Start); };
    } 
}

pub(crate) unsafe extern "C" fn on_resume(activity: *mut ANativeActivity) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe { (&*state).platform.event_loop.push(AndroidCommands::Resume) };
    }
}

pub(crate) unsafe extern "C" fn on_pause(activity: *mut ANativeActivity) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe { (&*state).platform.event_loop.push(AndroidCommands::Pause) };
    }
}

pub(crate) unsafe extern "C" fn on_stop(activity: *mut ANativeActivity) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe { (&*state).platform.event_loop.push(AndroidCommands::Stop); };
    }
}

pub(crate) unsafe extern "C" fn on_destroy(activity: *mut ANativeActivity) {
    if activity.is_null() { return; }

    let instance = unsafe { (*activity).instance.cast::<AndroidActivityState>() };
    if instance.is_null() { return; }

    unsafe {
        (&*instance).platform.event_loop.push(AndroidCommands::Destroy);
        (&*instance).platform.window.clear();
        (*activity).instance = std::ptr::null_mut();

        drop(Box::from_raw(instance));
    }
}

pub(crate) unsafe extern "C" fn on_focus_changed(activity: *mut ANativeActivity, has_focus: i32) {
    if let Some(state) = unsafe { get_state(activity) } {
        let focused = has_focus != 0;
        unsafe { (&*state).platform.event_loop.push(AndroidCommands::FocusChanged(focused)); }
    }
}

pub(crate) unsafe extern "C" fn on_window_created(activity: *mut ANativeActivity, window: *mut c_void) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe {
            (&*state).platform.window.set_window(window);
            (&*state).platform.event_loop.push(AndroidCommands::WindowCreated);
        }
    }
}

pub(crate) unsafe extern "C" fn on_window_destroyed(activity: *mut ANativeActivity, window: *mut c_void) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe {
            (&*state).platform.window.clear_window(window);
            (&*state).platform.event_loop.push(AndroidCommands::WindowDestroyed);
        }
    }
}

pub(crate) unsafe extern "C" fn on_save_instance_state(_activity: *mut ANativeActivity, out_size: *mut usize) -> *mut c_void {
    if !out_size.is_null() {
        unsafe { *out_size = 0; }
    }
    std::ptr::null_mut()
}

pub(crate) unsafe extern "C" fn on_low_memory(_activity: *mut ANativeActivity) { }
pub(crate) unsafe extern "C" fn on_configuration_changed(_activity: *mut ANativeActivity) { }
pub(crate) unsafe extern "C" fn on_window_resized(_activity: *mut ANativeActivity, _window: *mut c_void) { }
pub(crate) unsafe extern "C" fn on_window_redraw_needed(_activity: *mut ANativeActivity, _window: *mut c_void) { }
pub(crate) unsafe extern "C" fn on_content_rect_changed(_activity: *mut ANativeActivity, _rect: *const c_void) { }
pub(crate) unsafe extern "C" fn on_input_queue_created(_activity: *mut ANativeActivity, _queue: *mut c_void) { }
pub(crate) unsafe extern "C" fn on_input_queue_destroyed(_activity: *mut ANativeActivity, _queue: *mut c_void) { }