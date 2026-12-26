#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{ERROR_NO_MORE_ITEMS, ERROR_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::System::Diagnostics::ProcessSnapshotting::*;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentProcessId};

unsafe fn query<T>(snapshot: HPSS, class: PSS_QUERY_INFORMATION_CLASS, value: &mut T) -> u32 {
    unsafe {
        PssQuerySnapshot(
            snapshot,
            class,
            (value as *mut T).cast(),
            std::mem::size_of::<T>() as u32,
        )
    }
}

unsafe fn create_marker() -> HPSSWALK {
    unsafe {
        let mut marker = ptr::null_mut();
        assert_eq!(PssWalkMarkerCreate(ptr::null(), &mut marker), ERROR_SUCCESS);
        assert!(!marker.is_null());
        marker
    }
}

unsafe fn walk_threads(snapshot: HPSS, expected: u32) {
    unsafe {
        let marker = create_marker();
        let mut initial_position = usize::MAX;
        assert_eq!(
            PssWalkMarkerGetPosition(marker, &mut initial_position),
            ERROR_SUCCESS
        );

        let process_id = GetCurrentProcessId();
        let mut count = 0usize;
        let mut first_thread_id = 0u32;
        let mut saved_position = 0usize;
        loop {
            let mut entry = PSS_THREAD_ENTRY::default();
            let status = PssWalkSnapshot(
                snapshot,
                PSS_WALK_THREADS,
                marker,
                (&raw mut entry).cast(),
                std::mem::size_of::<PSS_THREAD_ENTRY>() as u32,
            );
            if status == ERROR_NO_MORE_ITEMS {
                break;
            }
            assert_eq!(status, ERROR_SUCCESS);
            assert_eq!(entry.ProcessId, process_id);
            assert_ne!(entry.ThreadId, 0);
            if count == 0 {
                first_thread_id = entry.ThreadId;
                assert_eq!(
                    PssWalkMarkerGetPosition(marker, &mut saved_position),
                    ERROR_SUCCESS
                );
            }
            count += 1;
            assert!(count < 4096);
        }
        assert_eq!(count, expected as usize);
        assert_ne!(first_thread_id, 0);

        assert_eq!(PssWalkMarkerSeekToBeginning(marker), ERROR_SUCCESS);
        let mut first_again = PSS_THREAD_ENTRY::default();
        assert_eq!(
            PssWalkSnapshot(
                snapshot,
                PSS_WALK_THREADS,
                marker,
                (&raw mut first_again).cast(),
                std::mem::size_of::<PSS_THREAD_ENTRY>() as u32,
            ),
            ERROR_SUCCESS
        );
        assert_eq!(first_again.ThreadId, first_thread_id);

        assert_eq!(
            PssWalkMarkerSetPosition(marker, saved_position),
            ERROR_SUCCESS
        );
        let mut restored_position = usize::MAX;
        assert_eq!(
            PssWalkMarkerGetPosition(marker, &mut restored_position),
            ERROR_SUCCESS
        );
        assert_eq!(restored_position, saved_position);
        let mut next = PSS_THREAD_ENTRY::default();
        let status = PssWalkSnapshot(
            snapshot,
            PSS_WALK_THREADS,
            marker,
            (&raw mut next).cast(),
            std::mem::size_of::<PSS_THREAD_ENTRY>() as u32,
        );
        assert!(status == ERROR_SUCCESS || status == ERROR_NO_MORE_ITEMS);
        assert_eq!(PssWalkMarkerFree(marker), ERROR_SUCCESS);
    }
}

unsafe fn walk_handles(snapshot: HPSS, expected: u32) {
    unsafe {
        let marker = create_marker();
        let mut count = 0usize;
        let mut typed_names = 0usize;
        loop {
            let mut entry = PSS_HANDLE_ENTRY::default();
            let status = PssWalkSnapshot(
                snapshot,
                PSS_WALK_HANDLES,
                marker,
                (&raw mut entry).cast(),
                std::mem::size_of::<PSS_HANDLE_ENTRY>() as u32,
            );
            if status == ERROR_NO_MORE_ITEMS {
                break;
            }
            assert_eq!(status, ERROR_SUCCESS);
            assert!(!entry.Handle.is_null());
            if entry.TypeNameLength != 0 && !entry.TypeName.is_null() {
                typed_names += 1;
            }
            count += 1;
            assert!(count < 4096);
        }
        assert_eq!(count, expected as usize);
        assert!(typed_names > 0);
        assert_eq!(PssWalkMarkerFree(marker), ERROR_SUCCESS);
    }
}

unsafe fn walk_va_space(snapshot: HPSS, expected: u32) {
    unsafe {
        let marker = create_marker();
        let mut count = 0usize;
        let mut nonzero_regions = 0usize;
        loop {
            let mut entry = PSS_VA_SPACE_ENTRY::default();
            let status = PssWalkSnapshot(
                snapshot,
                PSS_WALK_VA_SPACE,
                marker,
                (&raw mut entry).cast(),
                std::mem::size_of::<PSS_VA_SPACE_ENTRY>() as u32,
            );
            if status == ERROR_NO_MORE_ITEMS {
                break;
            }
            assert_eq!(status, ERROR_SUCCESS);
            if !entry.BaseAddress.is_null() && entry.RegionSize != 0 {
                nonzero_regions += 1;
            }
            count += 1;
            assert!(count < 8192);
        }
        assert_eq!(count, expected as usize);
        assert!(nonzero_regions > 0);
        assert_eq!(PssWalkMarkerFree(marker), ERROR_SUCCESS);
    }
}

#[test]
fn snapshot_capture_query_walk_duplicate_and_free_execute() {
    unsafe {
        let process = GetCurrentProcess();
        let flags = PSS_CAPTURE_HANDLES
            | PSS_CAPTURE_HANDLE_NAME_INFORMATION
            | PSS_CAPTURE_HANDLE_BASIC_INFORMATION
            | PSS_CAPTURE_HANDLE_TYPE_SPECIFIC_INFORMATION
            | PSS_CAPTURE_THREADS
            | PSS_CAPTURE_VA_SPACE
            | PSS_CREATE_MEASURE_PERFORMANCE;
        let mut snapshot = ptr::null_mut();
        assert_eq!(
            PssCaptureSnapshot(process, flags, 0, &mut snapshot),
            ERROR_SUCCESS
        );
        assert!(!snapshot.is_null());

        let mut process_information = PSS_PROCESS_INFORMATION::default();
        assert_eq!(
            query(
                snapshot,
                PSS_QUERY_PROCESS_INFORMATION,
                &mut process_information
            ),
            ERROR_SUCCESS
        );
        assert_eq!(process_information.ProcessId, GetCurrentProcessId());
        assert!(!process_information.PebBaseAddress.is_null());
        assert_ne!(process_information.ParentProcessId, 0);

        let mut va_space = PSS_VA_SPACE_INFORMATION::default();
        assert_eq!(
            query(snapshot, PSS_QUERY_VA_SPACE_INFORMATION, &mut va_space),
            ERROR_SUCCESS
        );
        assert!(va_space.RegionCount > 0);

        let mut handles = PSS_HANDLE_INFORMATION::default();
        assert_eq!(
            query(snapshot, PSS_QUERY_HANDLE_INFORMATION, &mut handles),
            ERROR_SUCCESS
        );
        assert!(handles.HandlesCaptured > 0);

        let mut threads = PSS_THREAD_INFORMATION::default();
        assert_eq!(
            query(snapshot, PSS_QUERY_THREAD_INFORMATION, &mut threads),
            ERROR_SUCCESS
        );
        assert!(threads.ThreadsCaptured > 0);

        let mut performance = PSS_PERFORMANCE_COUNTERS::default();
        assert_eq!(
            query(snapshot, PSS_QUERY_PERFORMANCE_COUNTERS, &mut performance),
            ERROR_SUCCESS
        );
        assert!(performance.TotalCycleCount != 0 || performance.TotalWallClockPeriod != 0);

        let mut clone = PSS_VA_CLONE_INFORMATION::default();
        assert_eq!(
            query(snapshot, PSS_QUERY_VA_CLONE_INFORMATION, &mut clone),
            ERROR_NOT_FOUND
        );
        let mut auxiliary = PSS_AUXILIARY_PAGES_INFORMATION::default();
        assert_eq!(
            query(
                snapshot,
                PSS_QUERY_AUXILIARY_PAGES_INFORMATION,
                &mut auxiliary
            ),
            ERROR_NOT_FOUND
        );

        walk_threads(snapshot, threads.ThreadsCaptured);
        walk_handles(snapshot, handles.HandlesCaptured);
        walk_va_space(snapshot, va_space.RegionCount);

        let mut duplicate = ptr::null_mut();
        assert_eq!(
            PssDuplicateSnapshot(
                process,
                snapshot,
                process,
                &mut duplicate,
                PSS_DUPLICATE_NONE
            ),
            ERROR_SUCCESS
        );
        assert!(!duplicate.is_null());
        let mut duplicate_process = PSS_PROCESS_INFORMATION::default();
        assert_eq!(
            query(
                duplicate,
                PSS_QUERY_PROCESS_INFORMATION,
                &mut duplicate_process
            ),
            ERROR_SUCCESS
        );
        assert_eq!(duplicate_process.ProcessId, GetCurrentProcessId());
        assert_eq!(PssFreeSnapshot(process, duplicate), ERROR_SUCCESS);
        assert_eq!(PssFreeSnapshot(process, snapshot), ERROR_SUCCESS);
    }
}
