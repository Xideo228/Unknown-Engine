use std::ffi::{
    c_char, c_void, c_int,
    CStr, CString
};

const RTLD_NOW: c_int = 2;
const RTLD_LOCAL: c_int = 0;

#[link(name = "dl")]
unsafe extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
}

pub struct AndroidLibrary {
    handle: *mut c_void
}

impl AndroidLibrary {
    pub fn new(name: &str) -> Option<Self> {
        let name = CString::new(name).ok()?;
        let handle = unsafe { dlopen(name.as_ptr(), RTLD_NOW | RTLD_LOCAL) };

        if handle.is_null() {
            None
        } else {
            Some(Self { handle })
        }
    }

    pub fn get_function(&self, name: &CStr) -> Option<*const c_void> {
        let address = unsafe { dlsym(self.handle, name.as_ptr()) };

        if address.is_null() {
            None
        } else {
            Some(address.cast_const())
        }
    }
}

impl Drop for AndroidLibrary {
    fn drop(&mut self) {
        unsafe {
            dlclose(self.handle);
        }
    }
}