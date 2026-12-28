#![cfg(windows)]

use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::DeveloperLicensing::*;

// Acquiring or removing a developer license can change machine licensing state
// or show account UI. Keep those entry points reference-only.
#[test]
fn developer_license_state_changing_bindings_are_available() {
    let _ = (AcquireDeveloperLicense, RemoveDeveloperLicense);
}

#[test]
fn check_developer_license_executes() {
    let mut expiration = FILETIME::default();
    let result = unsafe { CheckDeveloperLicense(&raw mut expiration) };
    eprintln!(
        "CheckDeveloperLicense result {result:#x} expiration {:x}:{:x}",
        expiration.dwHighDateTime, expiration.dwLowDateTime
    );
}
