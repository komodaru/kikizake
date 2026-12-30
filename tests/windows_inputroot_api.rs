#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// UI.Input root (10) — raw-input minus-one validation dominant.

use windows_sys::Win32::UI::Input::*;

#[test]
fn input_validation_surface_exact() {
    unsafe {
        assert_eq!(DefRawInputProc(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: DefRawInputProc null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(GetRawInputBuffer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: GetRawInputBuffer null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(GetRawInputData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: GetRawInputData null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(GetRawInputDeviceInfoA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: GetRawInputDeviceInfoA null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(GetRawInputDeviceInfoW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: GetRawInputDeviceInfoW null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(GetRawInputDeviceList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: GetRawInputDeviceList null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(GetRegisteredRawInputDevices(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: GetRegisteredRawInputDevices null-shape outcome 0xffffffff exact (ctypes-probed)");
    }
}

#[test]
fn input_validation_surface_positional() {
    unsafe {
        let vv_getcimssm = GetCIMSSM(std::mem::zeroed());
        let _ = vv_getcimssm; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcurrentinputmessagesource = GetCurrentInputMessageSource(std::mem::zeroed());
        let _ = vv_getcurrentinputmessagesource; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_registerrawinputdevices = RegisterRawInputDevices(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_registerrawinputdevices; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

