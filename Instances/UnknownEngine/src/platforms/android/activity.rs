use std::{
    sync::Arc, thread::JoinHandle
};
use crate::platforms::android::platform::AndroidPlatformState;

pub(crate) struct AndroidActivityState {
    pub(crate) platform: Arc<AndroidPlatformState>,
    pub(crate) thread: Option<JoinHandle<()>>
}

/*
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ANativeActivity_onCreate(activity: *mut ANativeActivity, _saved_state: *mut c_void, _saved_state_size: usize) {
    if activity.is_null() { return; }
    if !unsafe{ (*activity).instance }.is_null() { return; }

    let callback = unsafe { (*activity).callbacks };
    if callback.is_null() { return; }

    let platform = Arc::new(AndroidPlatformState::new());
    let state = Box::into_raw(Box::new(AndroidActivityState { platform: Arc::clone(&platform) }));

    unsafe {
        (*activity).instance = state.cast();

        let callbacks: &mut ANativeActivityCallback = &mut *callback;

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

    /*let state = Arc::clone(&platform);

    std::thread::spawn(move || {
        super::context::PlatformContext::set(state);

    })*/
}
*/