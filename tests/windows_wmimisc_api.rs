#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.Wmi straggler (1).

use windows_sys::Win32::System::Wmi::*;

#[test]
fn wmi_validation_surface_exact() {
    unsafe {
        assert_eq!(MI_Application_InitializeV1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x4, "machine truth: MI_Application_InitializeV1 null-shape outcome 0x4 exact (ctypes-probed)");
    }
}

