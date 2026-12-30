#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Storage.IndexServer (4).

use windows_sys::Win32::Storage::IndexServer::*;

#[test]
fn idxsrv_validation_surface_exact() {
    unsafe {
        assert_eq!(BindIFilterFromStorage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: BindIFilterFromStorage null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(BindIFilterFromStream(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: BindIFilterFromStream null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(LoadIFilter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: LoadIFilter null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(LoadIFilterEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: LoadIFilterEx null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

