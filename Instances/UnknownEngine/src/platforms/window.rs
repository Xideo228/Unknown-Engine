use std::{
    sync::{
        Arc,
        atomic::{
            AtomicBool, Ordering
        }
    },
    ffi::c_void
};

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

    pub(crate) fn set_active(&self, new_state: bool) {
        self.active.store(new_state, Ordering::Release);

        if !new_state {
            self.active.store(false, Ordering::Release);
        }
    }

    pub(crate) fn get_active(&self) -> bool { self.active.load(Ordering::Acquire) }
    pub(crate) fn set_focus(&self, new_state: bool) { self.focused.store(new_state, Ordering::Release); }
    pub(crate) fn get_focus(&self) -> bool { self.focused.load(Ordering::Acquire) }
}

#[derive(Clone)]
pub struct Window {
    pub(crate) states: Arc<State>,
    pub(crate) hwnd: *mut c_void,
    pub(crate) hdc: *mut c_void
}

impl Window {
    pub fn new(hwnd: *mut c_void, hdc: *mut c_void, is_running: bool) -> Self {
        Self {
            hwnd: hwnd, hdc: hdc,
            states: Arc::new(State::new(is_running, false))
        }
    }
}