#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.EventNotificationService (3).

use windows_sys::Win32::System::EventNotificationService::*;

#[test]
fn sens_validation_surface_positional() {
    unsafe {
        let vv_isdestinationreachablea = IsDestinationReachableA(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_isdestinationreachablea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_isdestinationreachablew = IsDestinationReachableW(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_isdestinationreachablew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_isnetworkalive = IsNetworkAlive(std::mem::zeroed());
        let _ = vv_isnetworkalive; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

