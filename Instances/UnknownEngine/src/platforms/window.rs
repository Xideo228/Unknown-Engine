use std::{
    sync::{
        Arc,
        atomic::{
            AtomicBool, Ordering
        }
    },
};

#[cfg(target_os = "windows")]
use std::ffi::c_void;

#[cfg(target_os = "android")]
use super::android::AndroidWindow;

#[cfg(target_os = "android")]
use super::android::platform::AndroidPlatformState;

pub(crate) struct State {
    active: AtomicBool,
    focused: AtomicBool
}

impl State {
    pub(crate) fn new(active: bool, focused: bool) -> Self {
        Self {
            active: AtomicBool::new(active),
            focused: AtomicBool::new(focused)
        }
    }

    pub(crate) fn set_active(&self, new_state: bool) { self.active.store(new_state, Ordering::Release); }
    pub(crate) fn get_active(&self) -> bool { self.active.load(Ordering::Acquire) }
    pub(crate) fn set_focus(&self, new_state: bool) { self.focused.store(new_state, Ordering::Release); }
    pub(crate) fn get_focus(&self) -> bool { self.focused.load(Ordering::Acquire) }
}

#[derive(Clone)]
pub struct Window {
    pub(crate) states: Arc<State>,

    #[cfg(target_os = "windows")]
    pub(crate) hwnd: *mut c_void,

    #[cfg(target_os = "windows")]
    pub(crate) hdc: *mut c_void,

    #[cfg(target_os = "android")]
    pub(crate) window: Arc<AndroidWindow>,

    #[cfg(target_os = "android")]
    pub(crate) platform_state: Arc<AndroidPlatformState>
}

#[cfg(target_os = "windows")]
impl Window {
    pub fn new(hwnd: *mut c_void, hdc: *mut c_void, is_running: bool) -> Self {
        Self {
            hwnd: hwnd, hdc: hdc,
            states: Arc::new(State::new(is_running, false))
        }
    }
}

#[cfg(target_os = "android")]
impl Window {
    pub fn new(window: Arc<AndroidWindow>, states: Arc<State>, platform_state: Arc<AndroidPlatformState>) -> Self {
        Self {
            window: window,
            states: states,
            platform_state
        }
    }
}