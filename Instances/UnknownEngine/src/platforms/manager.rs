use std::collections::HashMap;

use crate::{
    EngineSettings,
    platforms::{
        Window, WindowId,
        platform::Platform,
        windows::Win32Platform
    }
};

pub struct WindowManager {
    windows: HashMap<WindowId, Window>,
    primary: Option<WindowId>,
    next_id: u64
}

impl WindowManager {
    pub fn new() -> Self {
        Self {
            windows: HashMap::new(),
            primary: None,
            next_id: 1
        }
    }

    pub fn create(&mut self, settings: EngineSettings) -> WindowId {
        let mut platform = Win32Platform::new();
        let id = WindowId::new(self.next_id);
        self.next_id += 1;
        self.windows.insert(id, platform.create_surface(settings));
        return id;
    }

    pub fn set_primary(&mut self, win: WindowId) {
        assert!(self.windows.contains_key(&win), "Window id is invalid");
        self.primary = Some(win);
    }

    pub fn get_primary(&self) -> Option<&Window> {
        self.primary.and_then(|id| self.windows.get(&id))
    }

    pub fn get_mut_primary(&mut self) -> Option<&mut Window> {
        self.primary.and_then(|id| self.windows.get_mut(&id))
    }
}