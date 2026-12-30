#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.System.Memory (6).

use windows_sys::Wdk::System::Memory::*;

#[test]
fn wdkmem_validation_surface_exact() {
    unsafe {
        assert_eq!(NtMapViewOfSection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000045, "machine truth: NtMapViewOfSection null-shape outcome 0xc0000045 exact (ctypes-probed)");
        assert_eq!(NtOpenSection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenSection null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtUnmapViewOfSection(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtUnmapViewOfSection null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwMapViewOfSection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000045, "machine truth: ZwMapViewOfSection null-shape outcome 0xc0000045 exact (ctypes-probed)");
        assert_eq!(ZwOpenSection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenSection null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwUnmapViewOfSection(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwUnmapViewOfSection null-shape outcome 0xc0000008 exact (ctypes-probed)");
    }
}

