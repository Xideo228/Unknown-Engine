use std::ffi::c_int;

#[repr(C)]
pub struct ANativeWindow {
    _private: [u8; 0]
}

#[link(name = "android")]
unsafe extern "C" {
    pub fn ANativeWindow_acquire(window: *mut ANativeWindow);
    pub fn ANativeWindow_release(window: *mut ANativeWindow);
    pub fn ANativeWindow_getWidth(window: *mut ANativeWindow) -> c_int;
    pub fn ANativeWindow_getHeight(window: *mut ANativeWindow) -> c_int;
    pub fn ANativeWindow_setBuffersGeometry(window: *mut ANativeWindow,
        width: c_int, height: c_int, format: c_int) -> c_int;
}