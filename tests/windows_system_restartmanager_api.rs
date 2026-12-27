#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{
    ERROR_INVALID_HANDLE, ERROR_MORE_DATA, ERROR_SUCCESS,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows_sys::Win32::System::RestartManager::{
    RmAddFilter, RmCancelCurrentTask, RmEndSession, RmGetFilterList, RmGetList, RmJoinSession,
    RmRegisterResources, RmRemoveFilter, RmRestart, RmShutdown, RmStartSession,
    CCH_RM_SESSION_KEY, RM_PROCESS_INFO, RmNoRestart,
};

fn assert_success_or_more_data(result: u32) {
    assert!(
        matches!(result, ERROR_SUCCESS | ERROR_MORE_DATA),
        "unexpected Restart Manager result {result}"
    );
}

#[test]
fn restart_manager_session_registers_queries_filters_and_ends() {
    unsafe {
        let mut session = u32::MAX;
        let mut key = [0u16; CCH_RM_SESSION_KEY as usize + 1];
        assert_eq!(RmStartSession(&raw mut session, 0, key.as_mut_ptr()), ERROR_SUCCESS);
        assert_ne!(session, u32::MAX);
        assert_ne!(key[0], 0);

        let mut joined = u32::MAX;
        assert_eq!(RmJoinSession(&raw mut joined, key.as_ptr()), ERROR_SUCCESS);
        assert_ne!(joined, u32::MAX);

        let mut path = [0u16; 1024];
        let path_len = GetModuleFileNameW(ptr::null_mut(), path.as_mut_ptr(), path.len() as u32);
        assert!(path_len > 0);
        let files = [path.as_ptr()];
        assert_eq!(
            RmRegisterResources(
                session,
                1,
                files.as_ptr(),
                0,
                ptr::null(),
                0,
                ptr::null(),
            ),
            ERROR_SUCCESS
        );

        let mut needed = 0;
        let mut count = 0;
        let mut reboot_reasons = 0;
        let first_list = RmGetList(
            session,
            &raw mut needed,
            &raw mut count,
            ptr::null_mut(),
            &raw mut reboot_reasons,
        );
        assert_success_or_more_data(first_list);
        if needed > 0 {
            let mut apps = vec![RM_PROCESS_INFO::default(); needed as usize + 1];
            count = apps.len() as u32;
            assert_eq!(
                RmGetList(
                    session,
                    &raw mut needed,
                    &raw mut count,
                    apps.as_mut_ptr(),
                    &raw mut reboot_reasons,
                ),
                ERROR_SUCCESS
            );
        }

        assert_eq!(
            RmAddFilter(session, path.as_ptr(), ptr::null(), ptr::null(), RmNoRestart),
            ERROR_SUCCESS
        );
        let mut filter_bytes_needed = 0;
        let first_filter_list = RmGetFilterList(
            session,
            ptr::null_mut(),
            0,
            &raw mut filter_bytes_needed,
        );
        assert_success_or_more_data(first_filter_list);
        assert!(filter_bytes_needed > 0);
        let mut filter_bytes = vec![0u8; filter_bytes_needed as usize];
        assert_eq!(
            RmGetFilterList(
                session,
                filter_bytes.as_mut_ptr(),
                filter_bytes.len() as u32,
                &raw mut filter_bytes_needed,
            ),
            ERROR_SUCCESS
        );
        assert_eq!(
            RmRemoveFilter(session, path.as_ptr(), ptr::null(), ptr::null()),
            ERROR_SUCCESS
        );

        assert_eq!(RmEndSession(joined), ERROR_SUCCESS);
        assert_eq!(RmEndSession(session), ERROR_SUCCESS);
    }
}

#[test]
fn restart_manager_task_shutdown_and_restart_reject_invalid_sessions() {
    unsafe {
        assert_eq!(RmCancelCurrentTask(u32::MAX), ERROR_INVALID_HANDLE);
        assert_eq!(RmRestart(u32::MAX, 0, None), ERROR_INVALID_HANDLE);
        assert_eq!(RmShutdown(u32::MAX, 0, None), ERROR_INVALID_HANDLE);
    }
}
