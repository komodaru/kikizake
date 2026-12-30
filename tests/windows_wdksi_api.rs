#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.System.SystemInformation (6).

use windows_sys::Wdk::System::SystemInformation::*;

#[test]
fn wdksi_validation_surface_exact() {
    unsafe {
        assert_eq!(NtQuerySystemInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: NtQuerySystemInformation null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(NtQuerySystemTime(std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtQuerySystemTime null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQueryTimerResolution(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtQueryTimerResolution null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQuerySystemInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: ZwQuerySystemInformation null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(ZwQuerySystemTime(std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwQuerySystemTime null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQueryTimerResolution(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwQueryTimerResolution null-shape outcome 0xc0000005 exact (ctypes-probed)");
    }
}

