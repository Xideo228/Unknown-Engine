use std::ffi::{CStr, c_void};

#[cfg(target_os = "windows")]
use super::windows::WinLibrary;

#[cfg(target_os = "android")]
use super::android::AndroidLibrary;

#[cfg(target_os = "windows")]
type PlatformLibrary = WinLibrary;

#[cfg(target_os = "android")]
type PlatformLibrary = AndroidLibrary;

pub struct Library {
    handle: PlatformLibrary
}

impl Library {
    pub fn new(name: &str) -> Option<Self> {
        Some(Self {
            handle: PlatformLibrary::new(name)?
        })
    }

    pub fn get_function(&self, name: &[u8]) -> Option<*const c_void> {
        let name = CStr::from_bytes_with_nul(name).ok()?;
        self.handle.get_function(name)
    }
}