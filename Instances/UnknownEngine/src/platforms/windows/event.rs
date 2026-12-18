use super::user32::{
    DefWindowProcW, PostQuitMessage
};

use crate::platforms::{
    Window, types::*, windows::{constants::*, user32::{GetWindowLongPtrW, SetWindowLongPtrW}}
};

pub(crate) unsafe extern "system" fn window_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Window;

    if !ptr.is_null() {
        let window = &*ptr;

        match msg {
            WM_SETFOCUS => {
                window.states.set_focus(true);
                return 0;
            }

            WM_KILLFOCUS => {
                window.states.set_focus(false);
                return 0;
            }

            WM_CLOSE => {
                unsafe { PostQuitMessage(0); }
                return 0;
            }

            WM_DESTROY => {
                window.states.set_active(false);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr));
                PostQuitMessage(0);
                return 0;
            }

            _ => {}
        }
    }

    DefWindowProcW(hwnd, msg, w_param, l_param)
}