#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.DistributedTransactionCoordinator (4).

use windows_sys::Win32::System::DistributedTransactionCoordinator::*;

#[test]
fn dtc_validation_surface_exact() {
    unsafe {
        assert_eq!(DtcGetTransactionManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DtcGetTransactionManager null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DtcGetTransactionManagerC(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DtcGetTransactionManagerC null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DtcGetTransactionManagerExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DtcGetTransactionManagerExA null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DtcGetTransactionManagerExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DtcGetTransactionManagerExW null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

