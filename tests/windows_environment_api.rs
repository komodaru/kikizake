#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{FreeLibrary, GetLastError};
use windows_sys::Win32::System::Environment::*;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn ansi(text: &str) -> Vec<u8> {
    text.bytes().chain(Some(0)).collect()
}

fn wide_len(text: &[u16]) -> usize {
    text.iter()
        .position(|unit| *unit == 0)
        .unwrap_or(text.len())
}

type LoadEnclaveImageAFn =
    unsafe extern "system" fn(*const core::ffi::c_void, windows_sys::core::PCSTR) -> i32;
type LoadEnclaveImageWFn =
    unsafe extern "system" fn(*const core::ffi::c_void, windows_sys::core::PCWSTR) -> i32;
type CallEnclaveFn = unsafe extern "system" fn(
    isize,
    *const core::ffi::c_void,
    i32,
    *mut *mut core::ffi::c_void,
) -> i32;
type TerminateEnclaveFn = unsafe extern "system" fn(*const core::ffi::c_void, i32) -> i32;
type DeleteEnclaveFn = unsafe extern "system" fn(*const core::ffi::c_void) -> i32;

type EnclaveGetAttestationReportFn =
    unsafe extern "system" fn(*const u8, *mut core::ffi::c_void, u32, *mut u32) -> i32;
type EnclaveVerifyAttestationReportFn =
    unsafe extern "system" fn(u32, *const core::ffi::c_void, u32) -> i32;
type EnclaveSealDataFn = unsafe extern "system" fn(
    *const core::ffi::c_void,
    u32,
    ENCLAVE_SEALING_IDENTITY_POLICY,
    u32,
    *mut core::ffi::c_void,
    u32,
    *mut u32,
) -> i32;
type EnclaveUnsealDataFn = unsafe extern "system" fn(
    *const core::ffi::c_void,
    u32,
    *mut core::ffi::c_void,
    u32,
    *mut u32,
    *mut ENCLAVE_IDENTITY,
    *mut u32,
) -> i32;
type EnclaveGetEnclaveInformationFn =
    unsafe extern "system" fn(u32, *mut ENCLAVE_INFORMATION) -> i32;
type EnclaveUsesAttestedKeysFn = unsafe extern "system" fn() -> u8;
type EnclaveRestrictContainingProcessAccessFn = unsafe extern "system" fn(i32, *mut i32) -> i32;
type EnclaveCopyFn =
    unsafe extern "system" fn(*mut core::ffi::c_void, *const core::ffi::c_void, usize) -> i32;
type EnclaveEncryptDataForTrustletFn = unsafe extern "system" fn(
    *const core::ffi::c_void,
    u32,
    *const core::ffi::c_void,
    *mut core::ffi::c_void,
    u32,
    *mut u32,
) -> i32;

macro_rules! resolve_proc {
    ($module:expr, $symbol:literal, $ty:ty) => {{
        let name = concat!($symbol, "\0").as_bytes();
        GetProcAddress($module, name.as_ptr()).map(|address| {
            core::mem::transmute::<unsafe extern "system" fn() -> isize, $ty>(address)
        })
    }};
}

macro_rules! require_proc {
    ($module:expr, $symbol:literal, $ty:ty, $module_name:literal) => {{
        match resolve_proc!($module, $symbol, $ty) {
            Some(proc) => proc,
            None => {
                eprintln!("skip: {} unavailable in {}", $symbol, $module_name);
                assert_ne!(FreeLibrary($module), 0);
                return;
            }
        }
    }};
}

#[test]
fn environment_variables_strings_and_blocks_roundtrip() {
    unsafe {
        let command_a = GetCommandLineA();
        assert!(!command_a.is_null());
        assert_ne!(*command_a, 0);
        let command_w = GetCommandLineW();
        assert!(!command_w.is_null());
        assert_ne!(*command_w, 0);

        let strings_a = GetEnvironmentStrings();
        assert!(!strings_a.is_null());
        assert_ne!(FreeEnvironmentStringsA(strings_a), 0);
        let strings_w = GetEnvironmentStringsW();
        assert!(!strings_w.is_null());
        assert_ne!(SetEnvironmentStringsW(strings_w), 0);
        assert_ne!(FreeEnvironmentStringsW(strings_w), 0);

        let variable = format!("KIKIZAKE_ENV_TEST_{}", std::process::id());
        let variable_a = ansi(&variable);
        let variable_w = wide(&variable);
        let value_a = b"expanded-ok\0";
        let value_w = wide("expanded-ok");
        assert_ne!(
            SetEnvironmentVariableA(variable_a.as_ptr(), value_a.as_ptr()),
            0
        );

        let mut queried_w = [0u16; 128];
        let queried_w_len =
            GetEnvironmentVariableW(variable_w.as_ptr(), queried_w.as_mut_ptr(), 128);
        assert_eq!(queried_w_len as usize, value_w.len() - 1);
        assert_eq!(
            &queried_w[..value_w.len() - 1],
            &value_w[..value_w.len() - 1]
        );
        assert_ne!(
            SetEnvironmentVariableW(variable_w.as_ptr(), value_w.as_ptr()),
            0
        );
        let mut queried_a = [0u8; 128];
        let queried_a_len =
            GetEnvironmentVariableA(variable_a.as_ptr(), queried_a.as_mut_ptr(), 128);
        assert_eq!(queried_a_len as usize, value_a.len() - 1);
        assert_eq!(
            &queried_a[..value_a.len() - 1],
            &value_a[..value_a.len() - 1]
        );

        let expansion_source = format!("%{variable}%");
        let expansion_source_a = ansi(&expansion_source);
        let expansion_source_w = wide(&expansion_source);
        let mut expanded_a = [0u8; 128];
        let expanded_a_len = ExpandEnvironmentStringsA(
            expansion_source_a.as_ptr(),
            expanded_a.as_mut_ptr(),
            expanded_a.len() as u32,
        );
        assert_eq!(expanded_a_len as usize, value_a.len());
        assert_eq!(
            &expanded_a[..value_a.len() - 1],
            &value_a[..value_a.len() - 1]
        );
        let mut expanded_w = [0u16; 128];
        let expanded_w_len = ExpandEnvironmentStringsW(
            expansion_source_w.as_ptr(),
            expanded_w.as_mut_ptr(),
            expanded_w.len() as u32,
        );
        assert_eq!(expanded_w_len as usize, value_w.len());
        assert_eq!(
            &expanded_w[..value_w.len() - 1],
            &value_w[..value_w.len() - 1]
        );

        assert_ne!(SetEnvironmentVariableA(variable_a.as_ptr(), ptr::null()), 0);
        assert_ne!(SetEnvironmentVariableW(variable_w.as_ptr(), ptr::null()), 0);

        let mut block = ptr::null_mut();
        assert_ne!(CreateEnvironmentBlock(&mut block, ptr::null_mut(), 0), 0);
        assert!(!block.is_null());
        assert_ne!(DestroyEnvironmentBlock(block), 0);

        let os_a = b"%OS%\0";
        let mut user_expanded_a = [0u8; 128];
        assert_ne!(
            ExpandEnvironmentStringsForUserA(
                ptr::null_mut(),
                os_a.as_ptr(),
                user_expanded_a.as_mut_ptr(),
                user_expanded_a.len() as u32,
            ),
            0
        );
        assert_eq!(&user_expanded_a[..10], b"Windows_NT");
        let os_w = wide("%OS%");
        let mut user_expanded_w = [0u16; 128];
        assert_ne!(
            ExpandEnvironmentStringsForUserW(
                ptr::null_mut(),
                os_w.as_ptr(),
                user_expanded_w.as_mut_ptr(),
                user_expanded_w.len() as u32,
            ),
            0
        );
        assert_eq!(wide_len(&user_expanded_w), 10);
        assert_eq!(user_expanded_w[0], 'W' as u16);
    }
}

#[test]
fn current_directory_queries_and_noop_setters_execute() {
    unsafe {
        let mut directory_w = [0u16; 1024];
        let directory_w_len =
            GetCurrentDirectoryW(directory_w.len() as u32, directory_w.as_mut_ptr());
        assert!(directory_w_len > 0);
        assert!((directory_w_len as usize) < directory_w.len());
        assert_ne!(SetCurrentDirectoryW(directory_w.as_ptr()), 0);

        let mut directory_a = [0u8; 1024];
        let directory_a_len =
            GetCurrentDirectoryA(directory_a.len() as u32, directory_a.as_mut_ptr());
        assert!(directory_a_len > 0);
        assert!((directory_a_len as usize) < directory_a.len());
        assert_ne!(SetCurrentDirectoryA(directory_a.as_ptr()), 0);

        let relative_a = b"directory\\kikizake-test.exe\0";
        assert_ne!(NeedCurrentDirectoryForExePathA(relative_a.as_ptr()), 0);
        let relative_w = wide("directory\\kikizake-test.exe");
        assert_ne!(NeedCurrentDirectoryForExePathW(relative_w.as_ptr()), 0);
        let bare_a = b"kikizake-test.exe\0";
        let _bare_answer_a = NeedCurrentDirectoryForExePathA(bare_a.as_ptr());
        let bare_w = wide("kikizake-test.exe");
        let _bare_answer_w = NeedCurrentDirectoryForExePathW(bare_w.as_ptr());
    }
}

#[test]
fn enclave_creation_surfaces_validate_invalid_handles() {
    unsafe {
        assert_eq!(IsEnclaveTypeSupported(0), 0);
        let _vbs_supported = IsEnclaveTypeSupported(0x10);

        let mut enclave_error = 0u32;
        let created = CreateEnclave(
            GetCurrentProcess(),
            ptr::null(),
            0,
            0,
            0,
            ptr::null(),
            0,
            &mut enclave_error,
        );
        assert!(created.is_null());
        assert_ne!(GetLastError(), 0);

        let mut written = 0usize;
        assert_eq!(
            LoadEnclaveData(
                GetCurrentProcess(),
                ptr::null(),
                ptr::null(),
                0,
                0,
                ptr::null(),
                0,
                &mut written,
                &mut enclave_error,
            ),
            0
        );
        assert_ne!(GetLastError(), 0);
        assert_eq!(
            InitializeEnclave(
                GetCurrentProcess(),
                ptr::null(),
                ptr::null(),
                0,
                &mut enclave_error,
            ),
            0
        );
        assert_ne!(GetLastError(), 0);

        let kernelbase_name = wide("kernelbase.dll");
        let kernelbase = LoadLibraryW(kernelbase_name.as_ptr());
        if kernelbase.is_null() {
            eprintln!("skip: kernelbase.dll unavailable");
            return;
        }
        let load_image_a = require_proc!(
            kernelbase,
            "LoadEnclaveImageA",
            LoadEnclaveImageAFn,
            "kernelbase.dll"
        );
        let load_image_w = require_proc!(
            kernelbase,
            "LoadEnclaveImageW",
            LoadEnclaveImageWFn,
            "kernelbase.dll"
        );
        let call_enclave =
            require_proc!(kernelbase, "CallEnclave", CallEnclaveFn, "kernelbase.dll");
        let terminate_enclave = require_proc!(
            kernelbase,
            "TerminateEnclave",
            TerminateEnclaveFn,
            "kernelbase.dll"
        );
        let delete_enclave = require_proc!(
            kernelbase,
            "DeleteEnclave",
            DeleteEnclaveFn,
            "kernelbase.dll"
        );

        let image_a = b"kikizake-no-such-enclave.dll\0";
        assert_eq!(load_image_a(ptr::null(), image_a.as_ptr()), 0);
        assert_ne!(GetLastError(), 0);
        let image_w = wide("kikizake-no-such-enclave.dll");
        assert_eq!(load_image_w(ptr::null(), image_w.as_ptr()), 0);
        assert_ne!(GetLastError(), 0);

        let mut routine_result = ptr::null_mut();
        assert_eq!(call_enclave(0, ptr::null(), 1, &mut routine_result), 0);
        assert_ne!(GetLastError(), 0);
        assert_eq!(terminate_enclave(ptr::null(), 1), 0);
        assert_ne!(GetLastError(), 0);
        assert_eq!(delete_enclave(ptr::null()), 0);
        assert_ne!(GetLastError(), 0);
        assert_ne!(FreeLibrary(kernelbase), 0);
    }
}

#[test]
fn enclave_data_and_attestation_surfaces_validate_invalid_inputs() {
    unsafe {
        let vertdll_name = wide("vertdll.dll");
        let vertdll = LoadLibraryW(vertdll_name.as_ptr());
        if vertdll.is_null() {
            eprintln!("skip: vertdll.dll unavailable on this architecture");
            return;
        }

        let get_attestation_report = require_proc!(
            vertdll,
            "EnclaveGetAttestationReport",
            EnclaveGetAttestationReportFn,
            "vertdll.dll"
        );
        let verify_attestation_report = require_proc!(
            vertdll,
            "EnclaveVerifyAttestationReport",
            EnclaveVerifyAttestationReportFn,
            "vertdll.dll"
        );
        let seal_data = require_proc!(vertdll, "EnclaveSealData", EnclaveSealDataFn, "vertdll.dll");
        let unseal_data = require_proc!(
            vertdll,
            "EnclaveUnsealData",
            EnclaveUnsealDataFn,
            "vertdll.dll"
        );
        let get_enclave_information = require_proc!(
            vertdll,
            "EnclaveGetEnclaveInformation",
            EnclaveGetEnclaveInformationFn,
            "vertdll.dll"
        );
        let uses_attested_keys = require_proc!(
            vertdll,
            "EnclaveUsesAttestedKeys",
            EnclaveUsesAttestedKeysFn,
            "vertdll.dll"
        );
        let restrict_access = require_proc!(
            vertdll,
            "EnclaveRestrictContainingProcessAccess",
            EnclaveRestrictContainingProcessAccessFn,
            "vertdll.dll"
        );
        let copy_into = require_proc!(
            vertdll,
            "EnclaveCopyIntoEnclave",
            EnclaveCopyFn,
            "vertdll.dll"
        );
        let copy_out = require_proc!(
            vertdll,
            "EnclaveCopyOutOfEnclave",
            EnclaveCopyFn,
            "vertdll.dll"
        );
        let encrypt_for_trustlet = require_proc!(
            vertdll,
            "EnclaveEncryptDataForTrustlet",
            EnclaveEncryptDataForTrustletFn,
            "vertdll.dll"
        );

        let mut output_size = 0u32;
        assert!(get_attestation_report(ptr::null(), ptr::null_mut(), 0, &mut output_size) < 0);
        assert!(verify_attestation_report(0, ptr::null(), 0) < 0);
        assert!(
            seal_data(
                ptr::null(),
                0,
                ENCLAVE_IDENTITY_POLICY_SEAL_INVALID,
                0,
                ptr::null_mut(),
                0,
                &mut output_size,
            ) < 0
        );
        assert!(
            unseal_data(
                ptr::null(),
                0,
                ptr::null_mut(),
                0,
                &mut output_size,
                ptr::null_mut(),
                ptr::null_mut(),
            ) < 0
        );
        assert!(get_enclave_information(0, ptr::null_mut()) < 0);

        let _uses_attested_keys = uses_attested_keys();
        let mut previously_restricted = 0i32;
        assert!(restrict_access(0, &mut previously_restricted) < 0);
        assert!(copy_into(ptr::null_mut(), ptr::null(), 0) < 0);
        assert!(copy_out(ptr::null_mut(), ptr::null(), 0) < 0);
        assert!(
            encrypt_for_trustlet(
                ptr::null(),
                0,
                ptr::null(),
                ptr::null_mut(),
                0,
                &mut output_size,
            ) < 0
        );

        assert_ne!(FreeLibrary(vertdll), 0);
    }
}
