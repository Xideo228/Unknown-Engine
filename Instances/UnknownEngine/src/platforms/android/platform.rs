use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering
    }
};

use crate::{logger::*, platforms::{
    EventPump, Window, WindowSettings, android::{
        AndroidCommands, AndroidEventLoop, ffi::ALOOPER_POLL_ERROR
    }, platform::Platform, window::State
}};

use super::{
    ffi::ANativeActivity,
    lifecycle::AndroidActivityState,
    native_window::AndroidWindow
};

pub(crate) struct AndroidPlatformState {
    pub(crate) started: AtomicBool,
    pub(crate) resumed: AtomicBool,
    pub(crate) focused: AtomicBool,
    pub(crate) destroyed: AtomicBool,

    pub(crate) states: Arc<State>,
    pub(crate) window: Arc<AndroidWindow>,

    pub(crate) event_loop: Arc<AndroidEventLoop>
}

impl AndroidPlatformState {
    pub(crate) fn new() -> Self {
        Self {
            started: AtomicBool::new(false),
            resumed: AtomicBool::new(false),
            focused: AtomicBool::new(false),
            destroyed: AtomicBool::new(false),

            states: Arc::new(State::new(false, false)),
            window: Arc::new(AndroidWindow::new()),

            event_loop: Arc::new(AndroidEventLoop::new())
        }
    }

    pub(crate) fn process_command(&self, command: AndroidCommands) {
        match command {
            AndroidCommands::Start => self.started.store(true, Ordering::Release),
            AndroidCommands::Resume => self.resumed.store(true, Ordering::Release),
            AndroidCommands::Pause => self.resumed.store(false, Ordering::Release),
            AndroidCommands::Stop => self.started.store(false, Ordering::Release),
            AndroidCommands::WindowCreated => self.states.set_active(true),
            AndroidCommands::WindowDestroyed => self.states.set_active(false),
            AndroidCommands::FocusChanged(focused) => {
                self.states.set_focus(focused);
                self.focused.store(focused, Ordering::Release);
            },
            AndroidCommands::Destroy => {
                self.destroyed.store(true, Ordering::Release);
                self.focused.store(false, Ordering::Release);
                self.resumed.store(false, Ordering::Release);
                self.started.store(false, Ordering::Release);

                self.states.set_active(false);
                self.states.set_focus(false);
            }
        }
    }

    pub(crate) fn is_running(&self) -> bool { !self.destroyed.load(Ordering::Acquire) }
    pub(crate) fn is_focused(&self) -> bool { self.focused.load(Ordering::Acquire) }
}

pub struct AndroidPlatform {
    pub(crate) state: Arc<AndroidPlatformState>
}

impl AndroidPlatform {
    pub fn new() -> Self {
        let state = super::context::PlatformContext::get();
        Self { state }
    }
}

impl Platform for AndroidPlatform {
    fn create_surface(&mut self, _settings: WindowSettings) -> Window {
        Window {
            states: Arc::clone(&self.state.states), 
            window: Arc::clone(&self.state.window),
            platform_state: Arc::clone(&self.state)
        }
    }
}

impl EventPump for Window {
    fn poll_event(&mut self) {
        let state = &self.platform_state;

        loop {
            if state.destroyed.load(Ordering::Acquire) { return; }

            let timeout = if state.resumed.load(Ordering::Acquire) { 0 }
            else { -1 };

            let result = state.event_loop.poll_once(timeout);
            for command in state.event_loop.drain() { state.process_command(command); }

            if state.destroyed.load(Ordering::Acquire) { return; }

            if result == ALOOPER_POLL_ERROR { return; }

            if state.destroyed.load(Ordering::Acquire) { return; }
            if state.resumed.load(Ordering::Acquire) { return; }
        }
    }

    fn is_running(&self) -> bool { self.platform_state.is_running() }
    fn is_focused(&self) -> bool { self.platform_state.is_focused() }
}