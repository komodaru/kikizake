#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{E_FAIL, S_OK};
use windows_sys::Win32::System::Recovery::{
    ApplicationRecoveryFinished, ApplicationRecoveryInProgress, GetApplicationRecoveryCallback,
    GetApplicationRestartSettings, RegisterApplicationRecoveryCallback, RegisterApplicationRestart,
    UnregisterApplicationRecoveryCallback, UnregisterApplicationRestart, RESTART_NO_CRASH,
    RESTART_NO_HANG, RESTART_NO_PATCH, RESTART_NO_REBOOT,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

const NO_RESTARTS: u32 = RESTART_NO_CRASH | RESTART_NO_HANG | RESTART_NO_PATCH | RESTART_NO_REBOOT;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

unsafe extern "system" fn recovery_callback(_parameter: *mut core::ffi::c_void) -> u32 {
    0
}

#[test]
fn application_restart_registration_round_trips_command_line_and_flags() {
    unsafe {
        let command = wide("--recover");
        assert_eq!(RegisterApplicationRestart(command.as_ptr(), NO_RESTARTS), S_OK);

        let process = GetCurrentProcess();
        let mut size = 0;
        let mut flags = 0;
        assert_eq!(
            GetApplicationRestartSettings(process, ptr::null_mut(), &raw mut size, &raw mut flags),
            S_OK
        );
        assert!(size > 0);
        assert_eq!(flags, NO_RESTARTS);

        let mut buffer = vec![0u16; size as usize];
        let mut used = size;
        assert_eq!(
            GetApplicationRestartSettings(process, buffer.as_mut_ptr(), &raw mut used, &raw mut flags),
            S_OK
        );
        let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        assert_eq!(String::from_utf16_lossy(&buffer[..end]), "--recover");
        assert_eq!(UnregisterApplicationRestart(), S_OK);
    }
}

#[test]
fn application_recovery_callback_registration_round_trips_and_progress_fails_outside_recovery() {
    unsafe {
        assert_eq!(
            RegisterApplicationRecoveryCallback(Some(recovery_callback), ptr::null(), 5000, 0),
            S_OK
        );

        let mut callback = None;
        let mut parameter = ptr::null_mut();
        let mut interval = 0;
        let mut flags = 0;
        assert_eq!(
            GetApplicationRecoveryCallback(
                GetCurrentProcess(),
                &raw mut callback,
                &raw mut parameter,
                &raw mut interval,
                &raw mut flags,
            ),
            S_OK
        );
        assert!(callback.is_some());
        assert!(parameter.is_null());
        assert_eq!(interval, 5000);
        assert_eq!(flags, 0);

        let mut cancelled = 1;
        assert_eq!(ApplicationRecoveryInProgress(&raw mut cancelled), E_FAIL);
        assert_eq!(UnregisterApplicationRecoveryCallback(), S_OK);
    }
}

#[test]
fn application_recovery_finished_returns_outside_recovery() {
    unsafe {
        ApplicationRecoveryFinished(1);
    }
}
