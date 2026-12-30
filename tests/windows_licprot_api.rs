#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Security.LicenseProtection (2).

use windows_sys::Win32::Security::LicenseProtection::*;

#[test]
fn licprot_validation_surface_exact() {
    unsafe {
        assert_eq!(RegisterLicenseKeyWithExpiration(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RegisterLicenseKeyWithExpiration null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ValidateLicenseKeyProtection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ValidateLicenseKeyProtection null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

