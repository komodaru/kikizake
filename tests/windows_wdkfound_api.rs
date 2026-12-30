#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.Foundation (2) — ntclose validation exact.

use windows_sys::Wdk::Foundation::*;

#[test]
fn wdkfound_validation_surface_exact() {
    unsafe {
        assert_eq!(NtClose(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtClose null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtQueryObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtQueryObject null-shape outcome 0xc0000008 exact (ctypes-probed)");
    }
}

