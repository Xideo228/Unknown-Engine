#![cfg(target_os = "android")]

use unknown_engine::logger::init_android_panic_hook;

include!("main.rs");

use core::ffi::c_void;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ANativeActivity_onCreate(activity: *mut c_void, saved_state: *mut c_void, saved_state_size: usize) {
    init_android_panic_hook();
    
    unsafe {
        unknown_engine::platforms::android::initialize(activity, saved_state, saved_state_size, main);
    }
}