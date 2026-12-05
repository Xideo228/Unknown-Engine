use std::ffi::c_void;

pub type EGLBoolean = u32;
pub type EGLint = i32;
pub type EGLenum = u32;

pub type EGLDisplay = *mut c_void;
pub type EGLConfig = *mut c_void;
pub type EGLSurface = *mut c_void;
pub type EGLContext = *mut c_void;