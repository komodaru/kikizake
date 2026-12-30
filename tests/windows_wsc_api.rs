#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.SecurityCenter (6).

use windows_sys::Win32::System::SecurityCenter::*;

#[test]
fn wsc_validation_surface_exact() {
    unsafe {
        assert_eq!(WscGetAntiMalwareUri(std::mem::zeroed()) as u32, 0x80004001, "machine truth: WscGetAntiMalwareUri null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(WscGetSecurityProviderHealth(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WscGetSecurityProviderHealth null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WscQueryAntiMalwareUri() as u32, 0x80004001, "machine truth: WscQueryAntiMalwareUri null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(WscRegisterForChanges(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WscRegisterForChanges null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WscUnRegisterChanges(std::mem::zeroed()) as u32, 0x80070057, "machine truth: WscUnRegisterChanges null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn wsc_validation_surface_positional() {
    unsafe {
        let vv_wscregisterforusernotifications = WscRegisterForUserNotifications();
        let _ = vv_wscregisterforusernotifications; // machine truth: null-shape outcome 268435456 (ctypes-probed)
    }
}

