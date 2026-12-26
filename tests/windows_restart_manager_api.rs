#![cfg(windows)]

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS};
use windows_sys::Win32::System::RestartManager::*;

static STATUS_CALLS: AtomicU32 = AtomicU32::new(0);
static LAST_STATUS_PERCENT: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn status_callback(percent: u32) {
    STATUS_CALLS.fetch_add(1, Ordering::Relaxed);
    LAST_STATUS_PERCENT.store(percent, Ordering::Relaxed);
}

struct TempFile(PathBuf);

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn wide_os(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain(Some(0)).collect()
}

unsafe fn wide_string(text: *const u16) -> Vec<u16> {
    unsafe {
        let mut result = Vec::new();
        for index in 0..1024 {
            let c = *text.add(index);
            if c == 0 {
                break;
            }
            result.push(c);
        }
        result
    }
}

fn lowercase_wide(text: &[u16]) -> Vec<u16> {
    String::from_utf16_lossy(text)
        .to_lowercase()
        .encode_utf16()
        .collect()
}

unsafe fn start_session() -> (u32, [u16; 33]) {
    unsafe {
        let mut session = u32::MAX;
        let mut key = [0u16; 33];
        assert_eq!(
            RmStartSession(&mut session, 0, key.as_mut_ptr()),
            ERROR_SUCCESS
        );
        assert_ne!(session, u32::MAX);
        assert!(key.iter().take(32).all(|&c| c != 0));
        assert_eq!(key[32], 0);
        (session, key)
    }
}

unsafe fn end_session(session: u32) {
    unsafe {
        assert_eq!(RmEndSession(session), ERROR_SUCCESS);
    }
}

unsafe fn exercise_joined_session(key: &[u16; 33]) {
    unsafe {
        let mut joined = u32::MAX;
        assert_eq!(RmJoinSession(&mut joined, key.as_ptr()), ERROR_SUCCESS);
        assert_ne!(joined, u32::MAX);
        end_session(joined);
    }
}

#[test]
fn empty_session_shutdown_restart_cancel_and_join_execute() {
    unsafe {
        STATUS_CALLS.store(0, Ordering::Relaxed);
        let (session, key) = start_session();
        exercise_joined_session(&key);

        assert_eq!(RmCancelCurrentTask(session), ERROR_SUCCESS);
        assert_eq!(
            RmShutdown(
                session,
                RmShutdownOnlyRegistered as u32,
                Some(status_callback)
            ),
            ERROR_SUCCESS
        );
        assert_eq!(RmRestart(session, 0, Some(status_callback)), ERROR_SUCCESS);
        assert!(STATUS_CALLS.load(Ordering::Relaxed) > 0);
        assert_eq!(LAST_STATUS_PERCENT.load(Ordering::Relaxed), 100);
        end_session(session);
    }
}

#[test]
fn file_resources_getlist_and_file_filters_roundtrip() {
    unsafe {
        let (session, _) = start_session();
        let path = std::env::temp_dir().join(format!("kikizake-rm-{}.tmp", std::process::id()));
        std::fs::write(&path, b"restart manager test resource")
            .expect("create restart-manager test file");
        let _guard = TempFile(path.clone());
        let path_wide = wide_os(path.as_os_str());
        let files = [path_wide.as_ptr()];
        assert_eq!(
            RmRegisterResources(
                session,
                files.len() as u32,
                files.as_ptr(),
                0,
                ptr::null(),
                0,
                ptr::null(),
            ),
            ERROR_SUCCESS
        );

        let mut needed = 0u32;
        let mut capacity = 0u32;
        let mut reboot_reasons = u32::MAX;
        let first = RmGetList(
            session,
            &mut needed,
            &mut capacity,
            ptr::null_mut(),
            &mut reboot_reasons,
        );
        if first == ERROR_MORE_DATA {
            assert!(needed > 0);
            let mut applications = vec![RM_PROCESS_INFO::default(); needed as usize];
            capacity = needed;
            assert_eq!(
                RmGetList(
                    session,
                    &mut needed,
                    &mut capacity,
                    applications.as_mut_ptr(),
                    &mut reboot_reasons,
                ),
                ERROR_SUCCESS
            );
            assert!(capacity <= needed);
            for application in &applications[..capacity as usize] {
                assert_ne!(application.Process.dwProcessId, 0);
            }
        } else {
            assert_eq!(first, ERROR_SUCCESS);
            assert_eq!(needed, 0);
            assert_eq!(capacity, 0);
        }

        assert_eq!(
            RmAddFilter(
                session,
                path_wide.as_ptr(),
                ptr::null(),
                ptr::null(),
                RmNoShutdown,
            ),
            ERROR_SUCCESS
        );

        let mut filter_bytes_needed = 0u32;
        assert_eq!(
            RmGetFilterList(session, ptr::null_mut(), 0, &mut filter_bytes_needed),
            ERROR_MORE_DATA
        );
        assert!(filter_bytes_needed as usize >= std::mem::size_of::<RM_FILTER_INFO>());
        let mut storage = vec![0u64; (filter_bytes_needed as usize + 7) / 8];
        let mut filter_bytes_returned = 0u32;
        assert_eq!(
            RmGetFilterList(
                session,
                storage.as_mut_ptr() as *mut u8,
                filter_bytes_needed,
                &mut filter_bytes_returned,
            ),
            ERROR_SUCCESS
        );
        assert!(filter_bytes_returned <= filter_bytes_needed);
        let filter = &*(storage.as_ptr() as *const RM_FILTER_INFO);
        assert_eq!(filter.FilterAction, RmNoShutdown);
        assert_eq!(filter.FilterTrigger, RmFilterTriggerFile);
        assert_eq!(filter.cbNextOffset, 0);
        let filtered_path = wide_string(filter.Anonymous.strFilename as *const u16);
        assert_eq!(
            lowercase_wide(&filtered_path),
            lowercase_wide(&path_wide[..path_wide.len() - 1])
        );

        assert_eq!(
            RmRemoveFilter(session, path_wide.as_ptr(), ptr::null(), ptr::null()),
            ERROR_SUCCESS
        );
        let mut after_remove = u32::MAX;
        assert_eq!(
            RmGetFilterList(session, ptr::null_mut(), 0, &mut after_remove),
            ERROR_SUCCESS
        );
        assert_eq!(after_remove, 0);
        end_session(session);
    }
}
