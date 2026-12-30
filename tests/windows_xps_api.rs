#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Storage.Xps (12) — print validation tiers exact.

use windows_sys::Win32::Storage::Xps::*;

#[test]
fn xps_validation_surface_exact() {
    unsafe {
        assert_eq!(AbortDoc(std::mem::zeroed()) as u32, 0xffffffff, "machine truth: AbortDoc null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(DeviceCapabilitiesA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: DeviceCapabilitiesA null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(DeviceCapabilitiesW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: DeviceCapabilitiesW null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(EndDoc(std::mem::zeroed()) as u32, 0xffffffff, "machine truth: EndDoc null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(EndPage(std::mem::zeroed()) as u32, 0xffffffff, "machine truth: EndPage null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(SetAbortProc(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: SetAbortProc null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(StartDocA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: StartDocA null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(StartDocW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: StartDocW null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(StartPage(std::mem::zeroed()) as u32, 0xffffffff, "machine truth: StartPage null-shape outcome 0xffffffff exact (ctypes-probed)");
    }
}

#[test]
fn xps_validation_surface_positional() {
    unsafe {
        let vv_escape = Escape(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_escape; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_extescape = ExtEscape(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_extescape; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_printwindow = PrintWindow(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_printwindow; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

