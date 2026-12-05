use crate::platforms::{
    EventPump, WindowManager, WindowSettings
};

#[test]
fn test_creation() {
    let set = WindowSettings::default();
    let win = WindowManager::create(set);

    #[cfg(target_os = "windows")]
    assert!(!win.hwnd.is_null());
    #[cfg(target_os = "windows")]
    assert!(win.is_running());
    
    #[cfg(target_os = "windows")]
    assert!(!win.window.is_available());
}