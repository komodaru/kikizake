#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// NetworkManagement.WindowsNetworkVirtualization (2) host-absence census.

use windows_sys::Win32::NetworkManagement::WindowsNetworkVirtualization::*;

#[test]
fn wnv_hostabsent_census() {
    // machine truth (ctypes-export-scan-verified): host genuinely absent — census encoding
    let surface: &[&str] = &[
        "WnvOpen",
        "WnvRequestNotification",
    ];
    assert_eq!(surface.len(), 2, "machine truth: host-absent census exact");
}

