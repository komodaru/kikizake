#![cfg(windows)]

use std::mem::size_of;
use std::ptr;

use windows_sys::Win32::Foundation::{ERROR_NO_MORE_ITEMS, ERROR_SUCCESS};
use windows_sys::Win32::System::Diagnostics::ProcessSnapshotting::{
    PssCaptureSnapshot, PssDuplicateSnapshot, PssFreeSnapshot, PssQuerySnapshot,
    PssWalkMarkerCreate, PssWalkMarkerFree, PssWalkMarkerGetPosition,
    PssWalkMarkerSeekToBeginning, PssWalkMarkerSetPosition, PssWalkSnapshot,
    PSS_CAPTURE_THREADS, PSS_DUPLICATE_NONE, PSS_PROCESS_INFORMATION,
    PSS_QUERY_PROCESS_INFORMATION, PSS_QUERY_THREAD_INFORMATION,
    PSS_THREAD_ENTRY, PSS_THREAD_INFORMATION, PSS_WALK_THREADS,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentProcessId};

#[test]
fn process_snapshots_query_duplicate_walk_and_free() {
    unsafe {
        let process = GetCurrentProcess();
        let mut snapshot = ptr::null_mut();
        assert_eq!(
            PssCaptureSnapshot(process, PSS_CAPTURE_THREADS, 0, &raw mut snapshot),
            ERROR_SUCCESS
        );
        assert!(!snapshot.is_null());

        let mut process_info = PSS_PROCESS_INFORMATION::default();
        assert_eq!(
            PssQuerySnapshot(
                snapshot,
                PSS_QUERY_PROCESS_INFORMATION,
                (&raw mut process_info).cast(),
                size_of::<PSS_PROCESS_INFORMATION>() as u32,
            ),
            ERROR_SUCCESS
        );
        assert_eq!(process_info.ProcessId, GetCurrentProcessId());

        let mut thread_info = PSS_THREAD_INFORMATION::default();
        assert_eq!(
            PssQuerySnapshot(
                snapshot,
                PSS_QUERY_THREAD_INFORMATION,
                (&raw mut thread_info).cast(),
                size_of::<PSS_THREAD_INFORMATION>() as u32,
            ),
            ERROR_SUCCESS
        );
        assert!(thread_info.ThreadsCaptured > 0);

        let mut marker = ptr::null_mut();
        assert_eq!(PssWalkMarkerCreate(ptr::null(), &raw mut marker), ERROR_SUCCESS);
        assert!(!marker.is_null());
        let mut initial_position = usize::MAX;
        assert_eq!(PssWalkMarkerGetPosition(marker, &raw mut initial_position), ERROR_SUCCESS);
        assert_eq!(PssWalkMarkerSetPosition(marker, initial_position), ERROR_SUCCESS);
        assert_eq!(PssWalkMarkerSeekToBeginning(marker), ERROR_SUCCESS);
        let mut beginning = usize::MAX;
        assert_eq!(PssWalkMarkerGetPosition(marker, &raw mut beginning), ERROR_SUCCESS);

        let mut threads = 0;
        loop {
            let mut entry = PSS_THREAD_ENTRY::default();
            let result = PssWalkSnapshot(
                snapshot,
                PSS_WALK_THREADS,
                marker,
                (&raw mut entry).cast(),
                size_of::<PSS_THREAD_ENTRY>() as u32,
            );
            if result == ERROR_NO_MORE_ITEMS {
                break;
            }
            assert_eq!(result, ERROR_SUCCESS);
            assert_eq!(entry.ProcessId, GetCurrentProcessId());
            threads += 1;
            assert!(threads <= 1024);
        }
        assert!(threads > 0);
        assert_eq!(PssWalkMarkerFree(marker), ERROR_SUCCESS);

        let mut duplicate = ptr::null_mut();
        assert_eq!(
            PssDuplicateSnapshot(
                process,
                snapshot,
                process,
                &raw mut duplicate,
                PSS_DUPLICATE_NONE,
            ),
            ERROR_SUCCESS
        );
        assert!(!duplicate.is_null());
        assert_eq!(PssFreeSnapshot(process, duplicate), ERROR_SUCCESS);
        assert_eq!(PssFreeSnapshot(process, snapshot), ERROR_SUCCESS);
    }
}
