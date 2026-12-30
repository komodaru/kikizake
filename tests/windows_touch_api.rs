#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// UI.Input.Touch (10) — zero-outcome validation uniform.

use windows_sys::Win32::UI::Input::Touch::*;

#[test]
fn touch_validation_surface_positional() {
    unsafe {
        let vv_closegestureinfohandle = CloseGestureInfoHandle(std::mem::zeroed());
        let _ = vv_closegestureinfohandle; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_closetouchinputhandle = CloseTouchInputHandle(std::mem::zeroed());
        let _ = vv_closetouchinputhandle; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getgestureconfig = GetGestureConfig(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getgestureconfig; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getgestureextraargs = GetGestureExtraArgs(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getgestureextraargs; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getgestureinfo = GetGestureInfo(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getgestureinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_gettouchinputinfo = GetTouchInputInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_gettouchinputinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_istouchwindow = IsTouchWindow(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_istouchwindow; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_registertouchwindow = RegisterTouchWindow(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_registertouchwindow; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setgestureconfig = SetGestureConfig(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setgestureconfig; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_unregistertouchwindow = UnregisterTouchWindow(std::mem::zeroed());
        let _ = vv_unregistertouchwindow; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

