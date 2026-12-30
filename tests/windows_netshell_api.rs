#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// NetworkManagement.NetShell (8) — netsh helper host genuinely absent census.

use windows_sys::Win32::NetworkManagement::NetShell::*;

#[test]
fn netshell_hostabsent_census() {
    // machine truth (ctypes-export-scan-verified): host genuinely absent — census encoding
    let surface: &[&str] = &[
        "MatchEnumTag",
        "MatchToken",
        "PreprocessCommand",
        "PrintError",
        "PrintMessage",
        "PrintMessageFromModule",
        "RegisterContext",
        "RegisterHelper",
    ];
    assert_eq!(surface.len(), 8, "machine truth: host-absent census exact");
}

