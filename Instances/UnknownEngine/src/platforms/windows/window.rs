use std::ptr::{null, null_mut};
use crate::{
    logger::*, 
    platforms::{
        platform::*,
        window::Window,
        windows::{
            constants::*,
            event::window_proc,
            kernel32::get_module_handle,
            structs::*, user32::*
        },
        *
    }};

pub struct Win32Platform;

impl Win32Platform {
    pub fn new() -> Self { Self }
}

impl Platform for Win32Platform {
    type Window = Window;

    fn create_window(&mut self, settings: WindowSettings) -> Self::Window {
        let class_name: Vec<u16> = format!("UnknownEngine_{}\0", settings.name).encode_utf16().collect();
        let title: Vec<u16> = format!("{}\0", settings.title).encode_utf16().collect();
        let hinstance = get_module_handle();
        let class = WndClassW {
            style: 0,
            lpfn_wnd_proc: Some(window_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinstance,
            h_icon: null_mut(),
            h_cursor: null_mut(),
            hbr_background: null_mut(),
            lpsz_menu_name: null(),
            lpsz_class_name: class_name.as_ptr()
        };

        unsafe {
            let result = RegisterClassW(&class);
            if result == 0 {
                log(LevelOfLog::Critical, "Failed to register window class".to_string());
            }

            let hwnd = CreateWindowExW(0, class_name.as_ptr(), title.as_ptr(),
                WS_OVERLAPPEDWINDOW, CW_USERDEFAULT, CW_USERDEFAULT, settings.width as i32, settings.height as i32,
                null_mut(), null_mut(), hinstance, null_mut());
            
            if hwnd.is_null() {
                log(LevelOfLog::Critical, "Failed to create window".to_string());
            }

            let hdc = GetDC(hwnd);
            if hdc.is_null() {
                log(LevelOfLog::Critical, "Failed to get DC for graphics".to_string());
            }

            ShowWindow(hwnd, SW_SHOW);

            let window = Window::new(hwnd, hdc, true);
            window.states.set_focus(GetFocus() == hwnd);

            window
        }
    }
}

impl EventPump for Window {
    fn poll_event(&mut self) {
        unsafe {
            let mut msg = std::mem::zeroed::<MSG>();

            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.hwnd == self.hwnd {
                    match msg.message {
                        WM_QUIT => {
                            self.states.set_active(false);
                            break;
                        }

                        WM_DESTROY => {
                            self.states.set_active(false);
                        }

                        WM_SETFOCUS => {
                            self.states.set_focus(true);
                        }

                        WM_KILLFOCUS => {
                            self.states.set_focus(false);
                        }

                        _ => {}
                    }
                }

                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    fn is_running(&self) -> bool {
        self.states.get_active()
    }

    fn is_focused(&self) -> bool {
        self.states.get_focus()
    }
}