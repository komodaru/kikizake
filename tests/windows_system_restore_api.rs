#![cfg(windows)]

use windows_sys::Win32::System::Restore::{
    SRRemoveRestorePoint, SRSetRestorePointA, SRSetRestorePointW, RESTOREPOINTINFOA,
    RESTOREPOINTINFOW, STATEMGRSTATUS,
};

#[test]
fn restore_point_invalid_requests_and_remove_error_paths_execute() {
    unsafe {
        let mut status = STATEMGRSTATUS::default();
        let mut ansi = RESTOREPOINTINFOA::default();
        ansi.dwEventType = u32::MAX;
        ansi.dwRestorePtType = u32::MAX;
        assert_eq!(SRSetRestorePointA(&raw const ansi, &raw mut status), 0);

        let mut wide = RESTOREPOINTINFOW::default();
        wide.dwEventType = u32::MAX;
        wide.dwRestorePtType = u32::MAX;
        assert_eq!(SRSetRestorePointW(&raw const wide, &raw mut status), 0);

        assert_ne!(SRRemoveRestorePoint(0), 0);
    }
}
