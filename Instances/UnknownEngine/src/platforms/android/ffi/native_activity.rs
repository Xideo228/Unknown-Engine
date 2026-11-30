use super::native_activity_callback::ANativeActivityCallback;
use std::ffi::{
    c_char, c_void
};

#[repr(C)]
pub struct ANativeActivity {
    pub callbacks: *mut ANativeActivityCallback,

    pub vm: *mut c_void,
    pub env: *mut c_void,
    pub clazz: *mut c_void,

    pub internal_data_path: *const c_char,
    pub external_data_path: *const c_char,

    pub sdk_version: i32,
    pub instance: *mut c_void,

    pub asset_manager: *mut c_void,
    pub obb_path: *const c_char
}