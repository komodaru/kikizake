#![cfg(windows)]

use std::ptr;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::AppLocker::*;
use windows::Win32::Security::SAFER_LEVEL_HANDLE;
use windows_core::PCWSTR;

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn applocker_policy_queries_and_invalid_mutation_paths() {
    unsafe {
        let mut policy_value = 0u32;
        let mut policy_size = 0u32;
        let queried = SaferGetPolicyInformation(
            SAFER_SCOPEID_USER,
            SaferPolicyDefaultLevel,
            size_of::<u32>() as u32,
            ptr::addr_of_mut!(policy_value) as *mut _,
            &mut policy_size,
            None,
        );
        if queried.is_ok() {
            assert!(policy_size <= size_of::<u32>() as u32);
        }

        let invalid_set = SaferSetPolicyInformation(
            SAFER_SCOPEID_USER,
            SAFER_POLICY_INFO_CLASS(-1),
            0,
            ptr::null(),
            None,
        );
        assert!(
            invalid_set.is_err(),
            "invalid policy class must be rejected"
        );
    }
}

#[test]
fn applocker_level_lifecycle_and_identification_error_paths() {
    unsafe {
        let mut level = SAFER_LEVEL_HANDLE(ptr::null_mut());
        if SaferCreateLevel(
            SAFER_SCOPEID_USER,
            SAFER_LEVELID_FULLYTRUSTED,
            SAFER_LEVEL_OPEN,
            &mut level,
            None,
        )
        .is_ok()
            && !level.0.is_null()
        {
            let mut level_id = 0u32;
            let mut out_size = 0u32;
            if SaferGetLevelInformation(
                level,
                SaferObjectLevelId,
                Some(ptr::addr_of_mut!(level_id) as *mut _),
                size_of::<u32>() as u32,
                &mut out_size,
            )
            .is_ok()
            {
                assert_eq!(level_id, SAFER_LEVELID_FULLYTRUSTED);
            }

            let mut token = HANDLE(ptr::null_mut());
            if SaferComputeTokenFromLevel(
                level,
                None,
                &mut token,
                SAFER_COMPUTE_TOKEN_FROM_LEVEL_FLAGS(0),
                None,
            )
            .is_ok()
                && !token.0.is_null()
            {
                let _ = CloseHandle(token);
            }

            let invalid_set =
                SaferSetLevelInformation(level, SAFER_OBJECT_INFO_CLASS(-1), ptr::null(), 0);
            assert!(
                invalid_set.is_err(),
                "invalid level object class must be rejected"
            );
            SaferCloseLevel(level).expect("created AppLocker level closes");
        }

        let mut identified = SAFER_LEVEL_HANDLE(ptr::null_mut());
        let invalid_identification: [SAFER_CODE_PROPERTIES_V2; 1] = [unsafe { std::mem::zeroed() }];
        if SaferIdentifyLevel(Some(&invalid_identification), &mut identified, None).is_ok()
            && !identified.0.is_null()
        {
            let _ = SaferCloseLevel(identified);
        }

        let missing = wide("z:/definitely/not/a/real/executable.exe");
        let record = SaferRecordEventLogEntry(
            SAFER_LEVEL_HANDLE(ptr::null_mut()),
            PCWSTR(missing.as_ptr()),
            None,
        );
        assert!(
            record.is_err(),
            "invalid level handle must not record an event"
        );

        let current = std::env::current_exe().expect("test executable path");
        let path = wide(&current.to_string_lossy());
        assert_ne!(
            SaferiIsExecutableFileType(PCWSTR(path.as_ptr()), false),
            windows_core::BOOL(0),
            "the running .exe is an executable file type"
        );
    }
}
