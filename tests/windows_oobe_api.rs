#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.SetupAndMigration (3).

use windows_sys::Win32::System::SetupAndMigration::*;

#[test]
fn oobe_validation_surface_positional() {
    unsafe {
        let vv_oobecomplete = OOBEComplete(std::mem::zeroed());
        let _ = vv_oobecomplete; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_registerwaituntiloobecompleted = RegisterWaitUntilOOBECompleted(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_registerwaituntiloobecompleted; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_unregisterwaituntiloobecompleted = UnregisterWaitUntilOOBECompleted(std::mem::zeroed());
        let _ = vv_unregisterwaituntiloobecompleted; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

