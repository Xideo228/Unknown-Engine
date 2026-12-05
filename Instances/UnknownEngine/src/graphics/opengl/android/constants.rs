use std::{
    ptr::null_mut, ffi::c_void
};
use super::types::*;

pub const EGL_NO_DISPLAY: EGLDisplay = null_mut();
pub const EGL_NO_CONTEXT: EGLContext = null_mut();
pub const EGL_NO_SURFACE: EGLSurface = null_mut();

pub const EGL_FALSE: EGLBoolean = 0;
pub const EGL_TRUE: EGLBoolean = 1;

pub const EGL_DEFAULT_DISPLAY: *mut c_void = null_mut();

pub const EGL_OPENGL_ES_API: EGLenum = 0x30A0;

pub const EGL_NONE: EGLint = 0x3038;

pub const EGL_SURFACE_TYPE: EGLint = 0x3033;
pub const EGL_WINDOW_BIT: EGLint = 0x0004;

pub const EGL_RENDERABLE_TYPE: EGLint = 0x3040;
pub const EGL_OPENGL_ES3_BIT_KHR: EGLint = 0x0040;

pub const EGL_RED_SIZE: EGLint = 0x3024;
pub const EGL_GREEN_SIZE: EGLint = 0x3023;
pub const EGL_BLUE_SIZE: EGLint = 0x3022;
pub const EGL_ALPHA_SIZE: EGLint = 0x3021;

pub const EGL_DEPTH_SIZE: EGLint = 0x3025;
pub const EGL_STENCIL_SIZE: EGLint = 0x3026;

pub const EGL_NATIVE_VISUAL_ID: EGLint = 0x302E;

pub const EGL_CONTEXT_CLIENT_VERSION: EGLint = 0x3098;

pub const EGL_WIDTH: EGLint = 0x3057;
pub const EGL_HEIGHT: EGLint = 0x3056;

pub const EGL_SUCCESS: EGLint = 0x3000;