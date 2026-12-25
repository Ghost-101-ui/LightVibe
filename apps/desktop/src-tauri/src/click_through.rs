pub fn make_click_through(window: &tauri::WebviewWindow) {
    let _ = window.set_ignore_cursor_events(true);
    let _ = window.set_focusable(false);

    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongW, SetWindowLongW, GWL_EXSTYLE, WS_EX_LAYERED, WS_EX_NOACTIVATE,
            WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
        };

        if let Ok(hwnd) = window.hwnd() {
            unsafe {
                let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
                let next = style
                    | WS_EX_LAYERED.0 as i32
                    | WS_EX_TRANSPARENT.0 as i32
                    | WS_EX_TOOLWINDOW.0 as i32
                    | WS_EX_NOACTIVATE.0 as i32;
                let _ = SetWindowLongW(hwnd, GWL_EXSTYLE, next);
            }
        }
    }

    #[cfg(not(windows))]
    {
        let _ = window;
    }
}
