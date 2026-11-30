use crate::{logger::*,
    platforms::{
        Window,
        WindowSettings,
        platform::Platform,
    }
};

#[cfg(target_os = "windows")]
use crate::platforms::windows::Win32Platform;

pub struct WindowManager;

impl WindowManager {
    pub fn create(settings: WindowSettings) -> Window {
        log(LevelOfLog::Info, String::from("Trying to create window"));
        log(LevelOfLog::Warning, String::from("Support only Windows"));

        #[cfg(target_os = "windows")]
        let mut platform = Win32Platform::new();

        #[cfg(target_os = "windows")]
        let window = platform.create_window(settings);
        #[cfg(target_os = "windows")]
        return window;

        todo!();
    }
}