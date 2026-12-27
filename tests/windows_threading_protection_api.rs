#![cfg(windows)]

use std::process::Command;
use std::ptr;

use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::SystemServices::PROCESS_MITIGATION_STRICT_HANDLE_CHECK_POLICY;
use windows_sys::Win32::System::Threading::*;

fn protected_policy_guid() -> GUID {
    GUID::from_u128(0x1fc98bca_1ba9_4397_93f9_349e_ad41_e057)
}

#[test]
#[ignore]
fn process_policy_child_exercises_irreversible_apis() {
    unsafe {
        let policy_guid = protected_policy_guid();
        let mut value = 0usize;
        let _ = QueryProtectedPolicy(&raw const policy_guid, &mut value);
        let mut old_value = 0usize;
        let _ = SetProtectedPolicy(&raw const policy_guid, 0, &mut old_value);

        let _ = SetProcessDEPPolicy(PROCESS_DEP_ENABLE);
        let mut strict_handle_policy = PROCESS_MITIGATION_STRICT_HANDLE_CHECK_POLICY::default();
        strict_handle_policy.Anonymous.Flags = 1;
        let _ = SetProcessMitigationPolicy(
            ProcessStrictHandleCheckPolicy,
            &raw const strict_handle_policy as *const core::ffi::c_void,
            size_of::<PROCESS_MITIGATION_STRICT_HANDLE_CHECK_POLICY>(),
        );
        let _ = SetProcessDynamicEHContinuationTargets(GetCurrentProcess(), 0, ptr::null_mut());
        let _ =
            SetProcessDynamicEnforcedCetCompatibleRanges(GetCurrentProcess(), 0, ptr::null_mut());
        let _ = SetProcessRestrictionExemption(1);
        let _ = SetProcessRestrictionExemption(0);
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        let _ = Wow64SetThreadDefaultGuestMachine(0x14c);
        ExitProcess(57);
    }
}

#[test]
fn exit_process_is_observed_in_a_disposable_child_process() {
    let exe = std::env::current_exe().unwrap();
    let output = Command::new(exe)
        .arg("process_policy_child_exercises_irreversible_apis")
        .arg("--exact")
        .arg("--ignored")
        .arg("--nocapture")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(57));
}

unsafe extern "system" fn exit_thread_worker(_parameter: *mut core::ffi::c_void) -> u32 {
    unsafe {
        ExitThread(44);
    }
}

unsafe extern "system" fn suspended_thread_worker(_parameter: *mut core::ffi::c_void) -> u32 {
    unsafe {
        loop {
            Sleep(10);
        }
    }
}

fn wait_and_close_thread(thread: HANDLE, expected_exit_code: u32) {
    unsafe {
        assert_eq!(WaitForSingleObject(thread, 5000), WAIT_OBJECT_0);
        let mut exit_code = 0u32;
        assert_ne!(GetExitCodeThread(thread, &mut exit_code), 0);
        assert_eq!(exit_code, expected_exit_code);
        assert_ne!(CloseHandle(thread), 0);
    }
}

#[test]
fn exit_thread_and_terminate_thread_control_their_worker_thread_lifetimes() {
    unsafe {
        let exiting = CreateThread(
            ptr::null(),
            0,
            Some(exit_thread_worker),
            ptr::null(),
            0,
            ptr::null_mut(),
        );
        assert!(!exiting.is_null());
        wait_and_close_thread(exiting, 44);

        let suspended = CreateThread(
            ptr::null(),
            0,
            Some(suspended_thread_worker),
            ptr::null(),
            CREATE_SUSPENDED,
            ptr::null_mut(),
        );
        assert!(!suspended.is_null());
        assert_ne!(TerminateThread(suspended, 45), 0);
        wait_and_close_thread(suspended, 45);
    }
}
