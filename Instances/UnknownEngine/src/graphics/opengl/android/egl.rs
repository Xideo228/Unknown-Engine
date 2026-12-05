use std::ffi::c_void;
use super::{
    constants::*, types::*
};

#[link(name = "EGL")]
unsafe extern "C" {
    pub fn eglGetDisplay(display_id: *mut c_void) -> EGLDisplay;
    pub fn eglInitialize(display: EGLDisplay, major: *mut EGLint, minor: EGLint) -> EGLBoolean;
    pub fn eglTerminate(display: EGLDisplay) -> EGLBoolean;
    pub fn eglGetError() -> EGLint;
}