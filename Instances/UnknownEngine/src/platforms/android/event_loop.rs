use std::{
    ptr::null_mut,
    collections::VecDeque,
    sync::Mutex,
    thread::{
        self, ThreadId
    }
};

use super::ffi::{
    ALooper,
    ALooper_acquire, ALooper_prepare,
    ALooper_pollOnce, ALooper_release,
    ALooper_wake,
    ALOOPER_PREPARE_ALLOW_NON_CALLBACKS,
    ALOOPER_POLL_ERROR
};

pub enum AndroidCommands {
    Start, Resume, Pause, Stop,
    WindowCreated, WindowDestroyed,
    FocusChanged(bool), Destroy
}

struct LooperBinding {
    thread: ThreadId,
    pointer: usize
}

pub struct AndroidEventLoop {
    commands: Mutex<VecDeque<AndroidCommands>>,
    looper: Mutex<Option<LooperBinding>>
}

impl AndroidEventLoop {
    pub fn new() -> Self {
        Self {
            commands: Mutex::new(VecDeque::new()),
            looper: Mutex::new(None)
        }
    }

    pub fn push(&self, command: AndroidCommands) {
        {
            let mut commands = self.commands.lock()
                .unwrap_or_else(|error| error.into_inner());

            commands.push_back(command);
        }

        self.wake();
    }

    pub fn drain(&self) -> Vec<AndroidCommands> {
        let mut commands = self.commands.lock()
            .unwrap_or_else(|error| error.into_inner());

        commands.drain(..).collect()
    }

    pub fn poll_once(&self, timeout: i32) -> i32 {
        if !self.prepare() { return ALOOPER_POLL_ERROR; }
        unsafe { ALooper_pollOnce(timeout, null_mut(), null_mut(), null_mut()) }
    }

    fn wake(&self) {
        let looper = self.looper.lock()
            .unwrap_or_else(|error| error.into_inner());

        if let Some(binding) = looper.as_ref() {
            unsafe { ALooper_wake(binding.pointer as *mut ALooper); }
        }
    }

    fn prepare(&self) -> bool {
        let current_thread = thread::current().id();
        let mut binding = self.looper.lock()
            .unwrap_or_else(|error| error.into_inner());

        if let Some(binding) = binding.as_ref() { return binding.thread == current_thread; }
        
        let looper = unsafe { ALooper_prepare(ALOOPER_PREPARE_ALLOW_NON_CALLBACKS) };
        if looper.is_null() { return false; }

        unsafe { ALooper_acquire(looper); }

        *binding = Some(LooperBinding {
            thread: current_thread,
            pointer: looper as usize
        });

        let has_command = !self.commands.lock()
            .unwrap_or_else(|error| error.into_inner())
            .is_empty();
        if has_command {
            unsafe { ALooper_wake(looper); }
        }

        true
    }
}

impl Drop for AndroidEventLoop {
    fn drop(&mut self) {
        let bindings = self.looper.get_mut()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(binding) = bindings.take() { 
            unsafe { ALooper_release(binding.pointer as *mut ALooper); }
        }
    }
}