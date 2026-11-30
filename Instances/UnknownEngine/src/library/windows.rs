use std::{
    ffi::{
        CStr, OsStr, c_void
    }, os::windows::ffi::OsStrExt
};
use crate::{
    platforms::{
        windows::kernel32::*,
        types::HMODULE
    }
};

pub struct WinLibrary {
    handle: HMODULE
}

impl WinLibrary {
    pub fn new(name: &str) -> Option<Self> {
        let wide: Vec<u16> = OsStr::new(name)
            .encode_wide()
            .chain(Some(0))
            .collect();
        let handle = unsafe { LoadLibraryW(wide.as_ptr()) };

        if handle.is_null() {
            None
        } else {
            Some(Self { handle })
        }
    }

    pub fn get_function(&self, name: &CStr) -> Option<*const c_void> {
        let address = unsafe { GetProcAddress(self.handle, name.as_ptr().cast()) };

        if address.is_null() {
            None
        } else {
            Some(address.cast_const())
        }
    }
}

impl Drop for WinLibrary {
    fn drop(&mut self) {
        unsafe { FreeLibrary(self.handle); }
    }
}