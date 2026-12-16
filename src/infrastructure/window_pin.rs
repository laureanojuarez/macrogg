use raw_window_handle::HasWindowHandle;

/// Toggles the window's "always on top" (topmost) Z-order flag using the native OS API.
///
/// GPUI 0.3.0 does not yet expose a safe runtime toggle for `always_on_top`, so this
/// platform FFI call is intentionally isolated in `infrastructure` behind a safe boundary.
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
pub fn set_always_on_top(window: &impl HasWindowHandle, always_on_top: bool) {
    use raw_window_handle::RawWindowHandle;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
    };

    let Ok(handle) = window.window_handle() else {
        return;
    };

    if let RawWindowHandle::Win32(win32) = handle.as_raw() {
        let hwnd = win32.hwnd.get() as *mut core::ffi::c_void;
        let insert_after = if always_on_top {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };

        // SAFETY: `handle` borrows the live GPUI `Window` for the duration of this call,
        // guaranteeing `hwnd` is a valid Win32 window handle. `SetWindowPos` only updates
        // the window's Z-order flag without dereferencing or retaining Rust memory.
        unsafe {
            SetWindowPos(
                hwnd,
                insert_after,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

/// Safe fallback on non-Windows platforms until GPUI exposes a cross-platform runtime toggle.
#[cfg(not(target_os = "windows"))]
pub fn set_always_on_top(_window: &impl HasWindowHandle, _always_on_top: bool) {}
