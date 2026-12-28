#![cfg(windows)]

mod native {
    pub mod dynamic;
}

use std::ffi::c_void;
use std::mem::transmute;
use std::ptr;

use native::dynamic::Module;
use windows_sys::core::PCWSTR;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};

type WslConfigureDistributionFn = unsafe extern "system" fn(PCWSTR, u32, i32) -> i32;
type WslGetDistributionConfigurationFn =
    unsafe extern "system" fn(PCWSTR, *mut u32, *mut u32, *mut i32, *mut *mut i8, *mut u32) -> i32;
type WslIsDistributionRegisteredFn = unsafe extern "system" fn(PCWSTR) -> i32;
type WslLaunchFn =
    unsafe extern "system" fn(PCWSTR, PCWSTR, i32, HANDLE, HANDLE, HANDLE, *mut HANDLE) -> i32;
type WslLaunchInteractiveFn = unsafe extern "system" fn(PCWSTR, PCWSTR, i32, *mut u32) -> i32;
type WslRegisterDistributionFn = unsafe extern "system" fn(PCWSTR, PCWSTR) -> i32;
type WslUnregisterDistributionFn = unsafe extern "system" fn(PCWSTR) -> i32;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[test]
fn wsl_nonexistent_distribution_error_paths_execute() {
    let Some(module) = Module::load(b"api-ms-win-wsl-api-l1-1-0.dll\0") else {
        eprintln!("skip: the WSL API set is unavailable");
        return;
    };
    macro_rules! proc {
        ($name:literal, $ty:ty) => {
            match module.proc(concat!($name, "\0").as_bytes()) {
                Some(proc) => unsafe { transmute::<*mut c_void, $ty>(proc) },
                None => {
                    eprintln!(concat!("skip: ", $name, " is unavailable"));
                    return;
                }
            }
        };
    }
    let configure: WslConfigureDistributionFn =
        proc!("WslConfigureDistribution", WslConfigureDistributionFn);
    let get_configuration: WslGetDistributionConfigurationFn = proc!(
        "WslGetDistributionConfiguration",
        WslGetDistributionConfigurationFn
    );
    let is_registered: WslIsDistributionRegisteredFn =
        proc!("WslIsDistributionRegistered", WslIsDistributionRegisteredFn);
    let launch: WslLaunchFn = proc!("WslLaunch", WslLaunchFn);
    let launch_interactive: WslLaunchInteractiveFn =
        proc!("WslLaunchInteractive", WslLaunchInteractiveFn);
    let register: WslRegisterDistributionFn =
        proc!("WslRegisterDistribution", WslRegisterDistributionFn);
    let unregister: WslUnregisterDistributionFn =
        proc!("WslUnregisterDistribution", WslUnregisterDistributionFn);

    let distro = wide(&format!("kikizake-no-such-distro-{}", std::process::id()));
    let missing_tar = wide("c:/kikizake-no-such-distro.tar.gz");
    let command = wide("");
    unsafe {
        assert_eq!(is_registered(distro.as_ptr()), 0);
        assert_ne!(configure(distro.as_ptr(), 0, 0), 0);
        assert_ne!(register(distro.as_ptr(), missing_tar.as_ptr()), 0);
        assert_ne!(unregister(distro.as_ptr()), 0);

        let mut version = 0;
        let mut uid = 0;
        let mut flags = 0;
        let mut environment = ptr::null_mut();
        let mut environment_count = 0;
        assert_ne!(
            get_configuration(
                distro.as_ptr(),
                &raw mut version,
                &raw mut uid,
                &raw mut flags,
                &raw mut environment,
                &raw mut environment_count,
            ),
            0
        );

        let mut process = ptr::null_mut();
        let launch_result = launch(
            distro.as_ptr(),
            command.as_ptr(),
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            &raw mut process,
        );
        assert_ne!(launch_result, 0);
        if !process.is_null() {
            CloseHandle(process);
        }

        let mut exit_code = 0;
        assert_ne!(
            launch_interactive(distro.as_ptr(), command.as_ptr(), 0, &raw mut exit_code),
            0
        );
    }
}
