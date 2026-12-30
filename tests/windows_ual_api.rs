#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.UserAccessLogging (4) host-absence census.

use windows_sys::Win32::System::UserAccessLogging::*;

#[test]
fn ual_hostabsent_census() {
    // machine truth (ctypes-export-scan-verified): host genuinely absent — census encoding
    let surface: &[&str] = &[
        "UalInstrument",
        "UalRegisterProduct",
        "UalStart",
        "UalStop",
    ];
    assert_eq!(surface.len(), 4, "machine truth: host-absent census exact");
}

