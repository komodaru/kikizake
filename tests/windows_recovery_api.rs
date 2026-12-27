#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::System::Recovery::*;
use windows_sys::Win32::System::WindowsProgramming::APPLICATION_RECOVERY_CALLBACK;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn recovery_callback(parameter: *mut core::ffi::c_void) -> u32 {
    let _ = parameter;
    0
}

#[test]
fn application_recovery_registration_lifecycle_execute() {
    unsafe {
        let callback: APPLICATION_RECOVERY_CALLBACK = Some(recovery_callback);
        let register_result = RegisterApplicationRecoveryCallback(callback, ptr::null(), 5000, 0);
        eprintln!("RegisterApplicationRecoveryCallback result {register_result:#x}");
        assert!(
            register_result >= 0,
            "RegisterApplicationRecoveryCallback failed {register_result:#x}"
        );

        let mut callback_out: APPLICATION_RECOVERY_CALLBACK = None;
        let mut param_out: *mut core::ffi::c_void = ptr::null_mut();
        let mut ping_out = 0u32;
        let mut flags_out = 0u32;
        let get_result = GetApplicationRecoveryCallback(
            windows_sys::Win32::System::Threading::GetCurrentProcess(),
            &mut callback_out,
            &mut param_out,
            &mut ping_out,
            &mut flags_out,
        );
        eprintln!(
            "GetApplicationRecoveryCallback result {get_result:#x} registered={}",
            callback_out.is_some()
        );

        let unregister_result = UnregisterApplicationRecoveryCallback();
        eprintln!("UnregisterApplicationRecoveryCallback result {unregister_result:#x}");
    }
}

#[test]
fn application_restart_registration_and_settings_execute() {
    unsafe {
        let cmdline = wide_string("/restart-on-crash");
        let register_result = RegisterApplicationRestart(cmdline.as_ptr(), 0);
        eprintln!("RegisterApplicationRestart result {register_result:#x}");

        let mut buffer = vec![0u16; 512];
        let mut size = 512u32;
        let mut flags = 0u32;
        let get_result = GetApplicationRestartSettings(
            windows_sys::Win32::System::Threading::GetCurrentProcess(),
            buffer.as_mut_ptr(),
            &mut size,
            &mut flags,
        );
        eprintln!("GetApplicationRestartSettings result {get_result:#x} size {size}");
        if get_result >= 0 && size > 1 {
            let len = buffer.iter().position(|c| *c == 0).unwrap_or(0);
            let command = String::from_utf16_lossy(&buffer[..len]);
            assert!(
                command.contains("restart-on-crash"),
                "registered restart command not reflected: {command}"
            );
        }

        let unregister_result = UnregisterApplicationRestart();
        eprintln!("UnregisterApplicationRestart result {unregister_result:#x}");
    }
}

#[test]
fn recovery_in_progress_and_finished_outside_callback_execute() {
    unsafe {
        let mut cancel = 0;
        let in_progress = ApplicationRecoveryInProgress(&mut cancel);
        eprintln!("ApplicationRecoveryInProgress outside callback result {in_progress:#x}");

        ApplicationRecoveryFinished(1);
        eprintln!("ApplicationRecoveryFinished executed outside callback");
    }
}
