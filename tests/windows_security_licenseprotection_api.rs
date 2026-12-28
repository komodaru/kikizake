#![cfg(windows)]

mod native {
    pub mod dynamic;
}

use std::mem::transmute;

use native::dynamic::Module;
use windows_sys::core::PCWSTR;
use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::Security::LicenseProtection::LicenseProtectionStatus;

type RegisterLicenseKeyWithExpirationFn =
    unsafe extern "system" fn(PCWSTR, u32, *mut LicenseProtectionStatus) -> i32;
type ValidateLicenseKeyProtectionFn = unsafe extern "system" fn(
    PCWSTR,
    *mut FILETIME,
    *mut FILETIME,
    *mut LicenseProtectionStatus,
) -> i32;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[test]
fn license_protection_invalid_key_error_paths_execute() {
    let Some(module) = Module::load(b"licenseprotection.dll\0") else {
        eprintln!("skip: licenseprotection.dll is not installed");
        return;
    };
    let (Some(register), Some(validate)) = (
        module.proc(b"RegisterLicenseKeyWithExpiration\0"),
        module.proc(b"ValidateLicenseKeyProtection\0"),
    ) else {
        eprintln!("skip: licenseprotection.dll lacks the expected exports");
        return;
    };
    let register: RegisterLicenseKeyWithExpirationFn = unsafe { transmute(register) };
    let validate: ValidateLicenseKeyProtectionFn = unsafe { transmute(validate) };

    unsafe {
        let key = wide("not-a-license-key");
        let mut status = LicenseProtectionStatus::default();
        assert_ne!(register(key.as_ptr(), 0, &raw mut status), 0);

        let mut before = FILETIME::default();
        let mut after = FILETIME::default();
        let validation = validate(
            key.as_ptr(),
            &raw mut before,
            &raw mut after,
            &raw mut status,
        );
        assert!(
            validation != 0 || status != 0,
            "validation={validation:#x} status={status}"
        );
    }
}
