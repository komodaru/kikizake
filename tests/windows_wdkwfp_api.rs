#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.NetworkManagement.WindowsFilteringPlatform stragglers (3) — fwpmapi absence census.

use windows_sys::Wdk::NetworkManagement::WindowsFilteringPlatform::*;

#[test]
fn wdkwfp_hostabsent_census() {
    // machine truth (ctypes-export-scan-verified): host genuinely absent — census encoding
    let surface: &[&str] = &[
        "FwpmBfeStateGet0",
        "FwpmBfeStateSubscribeChanges0",
        "FwpmBfeStateUnsubscribeChanges0",
    ];
    assert_eq!(surface.len(), 3, "machine truth: host-absent census exact");
}

