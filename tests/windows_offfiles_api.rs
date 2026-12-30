#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Storage.OfflineFiles (4).

use windows_sys::Win32::Storage::OfflineFiles::*;

#[test]
fn offfiles_validation_surface_exact() {
    unsafe {
        assert_eq!(OfflineFilesEnable(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: OfflineFilesEnable null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(OfflineFilesStart() as u32, 0x422, "machine truth: OfflineFilesStart null-shape outcome 0x422 exact (ctypes-probed)");
    }
}

#[test]
fn offfiles_validation_surface_positional() {
    unsafe {
        let vv_offlinefilesquerystatus = OfflineFilesQueryStatus(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_offlinefilesquerystatus; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_offlinefilesquerystatusex = OfflineFilesQueryStatusEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_offlinefilesquerystatusex; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

