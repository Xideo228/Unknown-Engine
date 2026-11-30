use crate::platforms::android::ffi::native_activity::ANativeActivity;
use std::ffi::c_void;

pub type ActivityCallback = Option<unsafe extern "C" fn(*mut ANativeActivity)>;
pub type WindowCallback = Option<unsafe extern "C" fn(*mut ANativeActivity, *mut c_void)>;
pub type FocusCallback = Option<unsafe extern "C" fn(*mut ANativeActivity, i32)>;
pub type SaveStateCallback = Option<unsafe extern "C" fn(*mut ANativeActivity, *mut usize) -> *mut c_void>;
pub type InputQueueCallback = Option<unsafe extern "C" fn(*mut ANativeActivity, *mut c_void)>;
pub type ContentRectCallback = Option<unsafe extern "C" fn(*mut ANativeActivity, *const c_void)>;
