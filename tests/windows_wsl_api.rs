#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.SubsystemForLinux (7).

use windows_sys::Win32::System::SubsystemForLinux::*;

#[test]
fn wsl_validation_surface_exact() {
    unsafe {
        assert_eq!(WslConfigureDistribution(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WslConfigureDistribution null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WslGetDistributionConfiguration(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WslGetDistributionConfiguration null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WslLaunch(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WslLaunch null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WslLaunchInteractive(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WslLaunchInteractive null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WslRegisterDistribution(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WslRegisterDistribution null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WslUnregisterDistribution(std::mem::zeroed()) as u32, 0x80070057, "machine truth: WslUnregisterDistribution null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn wsl_validation_surface_positional() {
    unsafe {
        let vv_wslisdistributionregistered = WslIsDistributionRegistered(std::mem::zeroed());
        let _ = vv_wslisdistributionregistered; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

