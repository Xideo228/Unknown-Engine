use super::ffi::ANativeActivity;
use std::{ffi::c_void, sync::atomic::{
    AtomicBool, Ordering
}};

pub(crate) struct AndroidActivityState {
    pub started: AtomicBool,
    pub resumed: AtomicBool,
    pub focused: AtomicBool,

    pub window_available: AtomicBool,
    pub destroyed: AtomicBool
}

impl AndroidActivityState {
    pub fn new() -> Self {
        Self {
            started: AtomicBool::new(false),
            resumed: AtomicBool::new(false),
            focused: AtomicBool::new(false),

            window_available: AtomicBool::new(false),
            destroyed: AtomicBool::new(false)
        }
    }
}

unsafe fn get_state(activity: *mut ANativeActivity) -> Option<*mut AndroidActivityState> {
    if activity.is_null() {
        return None;
    }

    let instance = unsafe { (*activity).instance.cast::<AndroidActivityState>() };

    if instance.is_null() {
        None
    } else {
        Some(instance)
    }
}

pub(crate) unsafe extern "C" fn on_start(activity: *mut ANativeActivity) {
    if let Some(state) = unsafe {get_state(activity) } {
        unsafe { (*state).started.store(true, Ordering::Release) };
    } 
}

pub(crate) unsafe extern "C" fn on_resume(activity: *mut ANativeActivity) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe { (*state).resumed.store(true, Ordering::Release) };
    }
}

pub(crate) unsafe extern "C" fn on_pause(activity: *mut ANativeActivity) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe { (*state).resumed.store(false, Ordering::Release) };
    }
}

pub(crate) unsafe extern "C" fn on_stop(activity: *mut ANativeActivity) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe { (*state).started.store(false, Ordering::Release) };
    }
}

pub(crate) unsafe extern "C" fn on_destroy(activity: *mut ANativeActivity) {
    if activity.is_null() {
        return;
    }

    let instance = unsafe {
        (*activity).instance.cast::<AndroidActivityState>()
    };

    if instance.is_null() {
        return;
    }

    unsafe {
        (*instance).destroyed.store(true, Ordering::Release);
        (*activity).instance = std::ptr::null_mut();

        drop(Box::from_raw(instance));
    }
}

pub(crate) unsafe extern "C" fn on_focus_changed(activity: *mut ANativeActivity, has_focus: i32) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe { (*state).focused.store(has_focus != 0, Ordering::Release) };
    }
}

pub(crate) unsafe extern "C" fn on_window_created(activity: *mut ANativeActivity, _window: *mut c_void) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe { (*state).window_available.store(true, Ordering::Release) };
    }
}

pub(crate) unsafe extern "C" fn on_window_destroyed(activity: *mut ANativeActivity, _window: *mut c_void) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe { (*state).window_available.store(false, Ordering::Release) };
    }
}

pub(crate) unsafe extern "C" fn on_window_resized(activity: *mut ANativeActivity, _window: *mut c_void) {
    if let Some(state) = unsafe { get_state(activity) } {
        unsafe { (*state).window_available.store(true, Ordering::Release) };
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
pub(crate) unsafe extern "C" fn on_window_redraw_needed(_activity: *mut ANativeActivity, _window: *mut c_void) { }
pub(crate) unsafe extern "C" fn on_content_rect_changed(_activity: *mut ANativeActivity, _rect: *const c_void) { }
pub(crate) unsafe extern "C" fn on_input_queue_created(_activity: *mut ANativeActivity, _queue: *mut c_void) { }
pub(crate) unsafe extern "C" fn on_input_queue_destroyed(_activity: *mut ANativeActivity, _queue: *mut c_void) { }