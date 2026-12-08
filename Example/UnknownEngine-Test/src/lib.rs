#![cfg(target_os = "android")]

include!("main.rs");

use core::ffi::c_void;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ANativeActivity_onCreate(activity: *mut c_void, saved_state: *mut c_void, saved_state_size: usize) {
    unsafe {
        unknown_engine::platforms::android::initialize(activity, saved_state, saved_state_size, main)
            .expect("Failed initialize android platform");
    }
}