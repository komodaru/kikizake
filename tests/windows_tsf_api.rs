#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// UI.TextServices (3).

use windows_sys::Win32::UI::TextServices::*;

#[test]
fn tsf_validation_surface_positional() {
    unsafe {
        let vv_domsctfmonitor = DoMsCtfMonitor(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_domsctfmonitor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_initlocalmsctfmonitor = InitLocalMsCtfMonitor(std::mem::zeroed());
        let _ = vv_initlocalmsctfmonitor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_uninitlocalmsctfmonitor = UninitLocalMsCtfMonitor();
        let _ = vv_uninitlocalmsctfmonitor; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

