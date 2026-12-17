#[cfg(target_os = "android")]
use crate::platforms::android::{context, platform::{self, AndroidPlatform}};

#[cfg(target_os = "android")]
use super::android::context::PlatformContext;

#[cfg(target_os = "windows")]
use crate::platforms::windows::Win32Platform;

use crate::{
    logger::*,
    EngineSettings,
    platforms::{
        Window,
        platform::Platform,
    }
};

pub struct WindowManager;

impl WindowManager {
    pub fn create(settings: EngineSettings) -> Window {
        #[cfg(target_os = "windows")]
        {
            let mut platform = Win32Platform::new();
            return platform.create_surface(settings);
        }

        #[cfg(target_os = "android")]
        {
            let mut platform = AndroidPlatform::new();
            return platform.create_surface(settings)
        }
        
        #[cfg(not(any(target_os = "windows", target_os = "android")))]
        log(LevelOfLog::Critical, "Your os is not supported, yet.".to_string());
    }
}