#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.System.IO straggler (1).

use windows_sys::Wdk::System::IO::*;

#[test]
fn wdkio_validation_surface_exact() {
    unsafe {
        assert_eq!(NtDeviceIoControlFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtDeviceIoControlFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
    }
}

