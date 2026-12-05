use super::ffi::native_window::*;
use std::{
    ffi::c_void,
    ptr::NonNull,
    sync::{
        Arc,
        Mutex, MutexGuard
    }
};

pub(crate) struct NativeWindow {
    handle: NonNull<ANativeWindow>
}

impl NativeWindow {
    pub(crate) unsafe fn acquire(handle: *mut c_void) -> Option<Arc<Self>> {
        let handle = NonNull::new(handle.cast::<ANativeWindow>())?;
        unsafe { ANativeWindow_acquire(handle.as_ptr()); }
        
        Some(Arc::new(Self { handle }))
    }

    pub(crate) fn set_buffers_geometry(&self, format: i32) -> bool { unsafe { ANativeWindow_setBuffersGeometry(
        self.handle.as_ptr(), 0, 0, format) == 0 }}
    pub(crate) fn as_ptr(&self) -> *mut ANativeWindow { self.handle.as_ptr() }
}

impl Drop for NativeWindow {
    fn drop(&mut self) {
        unsafe { ANativeWindow_release(self.handle.as_ptr()); }
    }
}

unsafe impl Send for NativeWindow {}
unsafe impl Sync for NativeWindow {}

pub struct AndroidWindow {
    native_window: Mutex<Option<Arc<NativeWindow>>>
}

impl AndroidWindow {
    pub(crate) fn new() -> Self {
        Self {
            native_window: Mutex::new(None)
        }
    }

    pub(crate) fn set_window(&self, handle: *mut c_void) {
        let Some(window) = (unsafe {
            NativeWindow::acquire(handle)
        }) else {
            return;
        };

        *self.lock() = Some(window);
    }

    pub(crate) fn clear_window(&self, handle: *mut c_void) {
        let mut current = self.lock();

        if current.as_ref()
            .is_some_and(|window| window.as_ptr().cast::<c_void>() == handle) { *current = None; }
    }

    pub(crate) fn clear(&self) { *self.lock() = None; }
    pub(crate) fn get_window(&self) -> Option<Arc<NativeWindow>> { self.lock().clone() }
    pub(crate) fn is_available(&self) -> bool { self.lock().is_some() }
    
    fn lock(&self) -> MutexGuard<'_, Option<Arc<NativeWindow>>> {
        self.native_window.lock()
            .unwrap_or_else(|error| error.into_inner())
    }
}