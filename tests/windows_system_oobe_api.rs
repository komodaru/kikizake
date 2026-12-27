#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{GetLastError, ERROR_INVALID_STATE};
use windows_sys::Win32::System::SetupAndMigration::{
    OOBEComplete, RegisterWaitUntilOOBECompleted, UnregisterWaitUntilOOBECompleted,
};

unsafe extern "system" fn oobe_completed(_context: *const core::ffi::c_void) {}

#[test]
fn oobe_completion_query_and_wait_registration_execute() {
    unsafe {
        let mut complete = 0;
        assert_ne!(OOBEComplete(&raw mut complete), 0);
        assert!(matches!(complete, 0 | 1));

        let mut wait = ptr::null_mut();
        if RegisterWaitUntilOOBECompleted(Some(oobe_completed), ptr::null(), &raw mut wait) != 0 {
            assert!(!wait.is_null());
            assert_ne!(UnregisterWaitUntilOOBECompleted(wait), 0);
        } else {
            assert_eq!(GetLastError(), ERROR_INVALID_STATE);
            assert_eq!(UnregisterWaitUntilOOBECompleted(ptr::null()), 0);
        }
    }
}
