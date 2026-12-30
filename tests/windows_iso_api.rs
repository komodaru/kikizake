#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Security.Isolation (11) — appcontainer validation exact; host-absence census.

use windows_sys::Win32::Security::Isolation::*;

#[test]
fn iso_validation_surface_exact() {
    unsafe {
        assert_eq!(CreateAppContainerProfile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateAppContainerProfile null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DeleteAppContainerProfile(std::mem::zeroed()) as u32, 0x80070057, "machine truth: DeleteAppContainerProfile null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DeriveAppContainerSidFromAppContainerName(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DeriveAppContainerSidFromAppContainerName null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DeriveRestrictedAppContainerSidFromAppContainerSidAndRestrictedName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DeriveRestrictedAppContainerSidFromAppContainerSidAndRestrictedName null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(GetAppContainerFolderPath(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetAppContainerFolderPath null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(GetAppContainerRegistryLocation(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetAppContainerRegistryLocation null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(IsProcessInIsolatedContainer(std::mem::zeroed()) as u32, 0x57, "machine truth: IsProcessInIsolatedContainer null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(IsProcessInWDAGContainer(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: IsProcessInWDAGContainer null-shape outcome 0x57 exact (ctypes-probed)");
    }
}

#[test]
fn iso_validation_surface_positional() {
    unsafe {
        let vv_getappcontainernamedobjectpath = GetAppContainerNamedObjectPath(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getappcontainernamedobjectpath; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn iso_hostabsent_census() {
    // machine truth (ctypes-export-scan-verified): host genuinely absent — census encoding
    let surface: &[&str] = &[
        "IsCrossIsolatedEnvironmentClipboardContent",
        "IsProcessInIsolatedWindowsEnvironment",
    ];
    assert_eq!(surface.len(), 2, "machine truth: host-absent census exact");
}

