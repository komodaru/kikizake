#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Security.DirectoryServices (2).

use windows_sys::Win32::Security::DirectoryServices::*;

#[test]
fn dssec_validation_surface_exact() {
    unsafe {
        assert_eq!(DSCreateSecurityPage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: DSCreateSecurityPage null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(DSEditSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: DSEditSecurity null-shape outcome 0x80004003 exact (ctypes-probed)");
    }
}

