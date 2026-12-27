#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::FreeLibrary;
use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::Environment::*;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_len(buffer: &[u16]) -> usize {
    buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len())
}

fn wide_text(buffer: &[u16]) -> String {
    String::from_utf16_lossy(&buffer[..wide_len(buffer)])
}

fn ascii_len(buffer: &[u8]) -> usize {
    buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len())
}

fn ascii_text(buffer: &[u8]) -> String {
    String::from_utf8_lossy(&buffer[..ascii_len(buffer)]).into_owned()
}

fn nul_terminated(bytes: &str) -> Vec<u8> {
    bytes.bytes().chain(std::iter::once(0)).collect()
}

#[test]
fn environment_variables_strings_and_expansion_roundtrip() {
    unsafe {
        let name_w = wide_string("KZTESTENV");
        let value_w = wide_string("kikizake-value");
        assert_ne!(
            SetEnvironmentVariableW(name_w.as_ptr(), value_w.as_ptr()),
            0
        );
        let mut read_w = [0u16; 64];
        let len =
            GetEnvironmentVariableW(name_w.as_ptr(), read_w.as_mut_ptr(), read_w.len() as u32);
        assert!(len > 0);
        assert_eq!(wide_text(&read_w), "kikizake-value");

        let name_a = nul_terminated("KZTESTENV");
        let value_a = nul_terminated("kikizake-value-a");
        assert_ne!(
            SetEnvironmentVariableA(name_a.as_ptr(), value_a.as_ptr()),
            0
        );
        let mut read_a = [0u8; 64];
        let len =
            GetEnvironmentVariableA(name_a.as_ptr(), read_a.as_mut_ptr(), read_a.len() as u32);
        assert!(len > 0);
        assert_eq!(ascii_text(&read_a), "kikizake-value-a");

        let missing_w = wide_string("KZTESTENV_MISSING");
        let mut probe = [0u16; 8];
        assert_eq!(
            GetEnvironmentVariableW(missing_w.as_ptr(), probe.as_mut_ptr(), probe.len() as u32),
            0
        );

        let expand_src = wide_string("%KZTESTENV%-suffix");
        let mut expanded = [0u16; 128];
        let written = ExpandEnvironmentStringsW(
            expand_src.as_ptr(),
            expanded.as_mut_ptr(),
            expanded.len() as u32,
        );
        assert!(written > 0);
        assert_eq!(wide_text(&expanded), "kikizake-value-a-suffix");

        let expand_src_a = nul_terminated("%KZTESTENV%-suffix");
        let mut expanded_a = [0u8; 128];
        let written_a = ExpandEnvironmentStringsA(
            expand_src_a.as_ptr(),
            expanded_a.as_mut_ptr(),
            expanded_a.len() as u32,
        );
        assert!(written_a > 0);
        assert_eq!(ascii_text(&expanded_a), "kikizake-value-a-suffix");

        let mut user_expanded = [0u16; 1024];
        let user_src = wide_string("%USERPROFILE%");
        assert_ne!(
            ExpandEnvironmentStringsForUserW(
                ptr::null_mut(),
                user_src.as_ptr(),
                user_expanded.as_mut_ptr(),
                user_expanded.len() as u32
            ),
            0
        );
        assert!(wide_len(&user_expanded) > 0);
        let mut user_expanded_a = [0u8; 1024];
        let user_src_a = nul_terminated("%USERPROFILE%");
        assert_ne!(
            ExpandEnvironmentStringsForUserA(
                ptr::null_mut(),
                user_src_a.as_ptr(),
                user_expanded_a.as_mut_ptr(),
                user_expanded_a.len() as u32
            ),
            0
        );
        assert!(ascii_len(&user_expanded_a) > 0);

        let mut block: *mut core::ffi::c_void = ptr::null_mut();
        assert_ne!(CreateEnvironmentBlock(&mut block, ptr::null_mut(), 0), 0);
        assert!(!block.is_null());
        assert_ne!(DestroyEnvironmentBlock(block), 0);
        let mut block_inherit: *mut core::ffi::c_void = ptr::null_mut();
        assert_ne!(
            CreateEnvironmentBlock(&mut block_inherit, ptr::null_mut(), 1),
            0
        );
        assert_ne!(DestroyEnvironmentBlock(block_inherit), 0);

        let strings_w = GetEnvironmentStringsW();
        assert!(!strings_w.is_null());
        let mut index = 0usize;
        let mut found_path = false;
        loop {
            let c = *strings_w.add(index);
            if c == 0 && *strings_w.add(index + 1) == 0 {
                break;
            }
            if c == 'P' as u16 {
                let mut window = [0u16; 5];
                for offset in 0..5 {
                    window[offset] = *strings_w.add(index + offset);
                }
                if wide_len(&window) >= 5 && wide_text(&window) == "PATH=" {
                    found_path = true;
                }
            }
            index += 1;
            if index > 1 << 20 {
                break;
            }
        }
        assert!(found_path);
        assert_ne!(FreeEnvironmentStringsW(strings_w), 0);

        let strings_a = GetEnvironmentStrings();
        assert!(!strings_a.is_null());
        assert_ne!(*strings_a, 0);
        assert_ne!(FreeEnvironmentStringsA(strings_a), 0);

        let command_w = GetCommandLineW();
        assert!(!command_w.is_null());
        assert!(*command_w != 0);
        let command_a = GetCommandLineA();
        assert!(!command_a.is_null());
        assert!(*command_a != 0);

        let snapshot = GetEnvironmentStringsW();
        assert!(!snapshot.is_null());
        let mut total = 0usize;
        loop {
            if *snapshot.add(total) == 0 && *snapshot.add(total + 1) == 0 {
                total += 2;
                break;
            }
            total += 1;
        }
        let copy: Vec<u16> = std::slice::from_raw_parts(snapshot, total).to_vec();
        assert_ne!(SetEnvironmentStringsW(copy.as_ptr()), 0);
        let verify =
            GetEnvironmentVariableW(name_w.as_ptr(), read_w.as_mut_ptr(), read_w.len() as u32);
        assert!(verify > 0);
        let mut path_probe = [0u16; 8];
        let _ = GetEnvironmentVariableW(
            wide_string("PATH").as_ptr(),
            path_probe.as_mut_ptr(),
            path_probe.len() as u32,
        );
        assert_ne!(FreeEnvironmentStringsW(snapshot), 0);

        assert_ne!(SetEnvironmentVariableW(name_w.as_ptr(), ptr::null()), 0);
        assert_ne!(SetEnvironmentVariableA(name_a.as_ptr(), ptr::null()), 0);
    }
}

#[test]
fn current_directory_queries_and_updates_execute() {
    unsafe {
        let mut original = [0u16; 1024];
        let len = GetCurrentDirectoryW(original.len() as u32, original.as_mut_ptr());
        assert!(len > 0);
        let original_text = wide_text(&original);

        let mut original_a = [0u8; 1024];
        let len_a = GetCurrentDirectoryA(original_a.len() as u32, original_a.as_mut_ptr());
        assert!(len_a > 0);

        let tempdir = std::env::temp_dir();
        let temp_wide = wide_string(&tempdir.to_string_lossy());
        assert_ne!(SetCurrentDirectoryW(temp_wide.as_ptr()), 0);
        let mut verify = [0u16; 1024];
        assert!(GetCurrentDirectoryW(verify.len() as u32, verify.as_mut_ptr()) > 0);
        let temp_normalized = tempdir
            .to_string_lossy()
            .trim_end_matches(['/', std::path::MAIN_SEPARATOR])
            .to_ascii_lowercase();
        assert!(
            wide_text(&verify)
                .trim_end_matches(['/', std::path::MAIN_SEPARATOR])
                .to_ascii_lowercase()
                == temp_normalized
                || wide_text(&verify).to_ascii_lowercase().contains("temp")
        );

        let temp_a = nul_terminated(&tempdir.to_string_lossy());
        assert_ne!(SetCurrentDirectoryA(temp_a.as_ptr()), 0);

        let original_wide = wide_string(&original_text);
        assert_ne!(SetCurrentDirectoryW(original_wide.as_ptr()), 0);
        let mut restored = [0u16; 1024];
        assert!(GetCurrentDirectoryW(restored.len() as u32, restored.as_mut_ptr()) > 0);
        assert_eq!(wide_text(&restored), original_text);

        let exe_w = wide_string("kikizake-test.exe");
        let _needed_w = NeedCurrentDirectoryForExePathW(exe_w.as_ptr());
        let exe_a = nul_terminated("kikizake-test.exe");
        let _needed_a = NeedCurrentDirectoryForExePathA(exe_a.as_ptr());
    }
}

#[test]
fn enclave_apis_fail_closed_without_hardware_or_valid_enclave() {
    unsafe {
        assert_eq!(IsEnclaveTypeSupported(1), 0);
        assert_eq!(IsEnclaveTypeSupported(2), 0);

        let mut enclave_error = 0u32;
        let created = CreateEnclave(
            windows_sys::Win32::System::Threading::GetCurrentProcess(),
            ptr::null(),
            0x1000,
            0x1000,
            1,
            ptr::null(),
            0,
            &mut enclave_error,
        );
        assert!(created.is_null());

        let mut error = 0u32;
        assert_eq!(
            InitializeEnclave(
                windows_sys::Win32::System::Threading::GetCurrentProcess(),
                ptr::null(),
                ptr::null(),
                0,
                &mut error,
            ),
            0
        );

        let mut written = 0usize;
        assert_eq!(
            LoadEnclaveData(
                windows_sys::Win32::System::Threading::GetCurrentProcess(),
                ptr::null(),
                ptr::null(),
                0,
                0,
                ptr::null(),
                0,
                &mut written,
                &mut error,
            ),
            0
        );

        let image_a = b"noimage.dll\0";
        assert_eq!(LoadEnclaveImageA(ptr::null(), image_a.as_ptr()), 0);
        let image_w = wide_string("noimage.dll");
        assert_eq!(LoadEnclaveImageW(ptr::null(), image_w.as_ptr()), 0);
        assert_eq!(DeleteEnclave(ptr::null()), 0);

        let vertdll_name = wide_string("vertdll.dll");
        let vertdll: HMODULE = LoadLibraryW(vertdll_name.as_ptr());
        if vertdll.is_null() {
            eprintln!(
                "vertdll.dll is not present for this architecture; skipping enclave virtualization invocations"
            );
            return;
        }

        for name in [
            "CallEnclave",
            "TerminateEnclave",
            "EnclaveGetAttestationReport",
            "EnclaveGetEnclaveInformation",
            "EnclaveSealData",
            "EnclaveUnsealData",
            "EnclaveVerifyAttestationReport",
            "EnclaveCopyIntoEnclave",
            "EnclaveCopyOutOfEnclave",
            "EnclaveEncryptDataForTrustlet",
            "EnclaveRestrictContainingProcessAccess",
            "EnclaveUsesAttestedKeys",
        ] {
            let cname = std::ffi::CString::new(name).unwrap();
            let resolved = GetProcAddress(vertdll, cname.as_ptr().cast());
            assert!(resolved.is_some(), "{name} missing from vertdll");
        }

        let terminate: unsafe extern "system" fn(*const core::ffi::c_void, i32) -> i32 =
            std::mem::transmute(
                GetProcAddress(
                    vertdll,
                    std::ffi::CString::new("TerminateEnclave")
                        .unwrap()
                        .as_ptr()
                        .cast(),
                )
                .unwrap(),
            );
        assert_eq!(terminate(ptr::null(), 1), 0);

        let call_enclave: unsafe extern "system" fn(
            isize,
            *const core::ffi::c_void,
            i32,
            *mut *mut core::ffi::c_void,
        ) -> i32 = std::mem::transmute(
            GetProcAddress(
                vertdll,
                std::ffi::CString::new("CallEnclave")
                    .unwrap()
                    .as_ptr()
                    .cast(),
            )
            .unwrap(),
        );
        let mut return_value: *mut core::ffi::c_void = ptr::null_mut();
        assert_eq!(call_enclave(0, ptr::null(), 1, &mut return_value), 0);

        let get_information: unsafe extern "system" fn(u32, *mut core::ffi::c_void) -> i32 =
            std::mem::transmute(
                GetProcAddress(
                    vertdll,
                    std::ffi::CString::new("EnclaveGetEnclaveInformation")
                        .unwrap()
                        .as_ptr()
                        .cast(),
                )
                .unwrap(),
            );
        let mut information = ENCLAVE_INFORMATION::default();
        let _ = get_information(
            std::mem::size_of::<ENCLAVE_INFORMATION>() as u32,
            (&raw mut information).cast(),
        );

        let blob = [0u8; 16];
        let get_report: unsafe extern "system" fn(
            *const u8,
            *mut core::ffi::c_void,
            u32,
            *mut u32,
        ) -> i32 = std::mem::transmute(
            GetProcAddress(
                vertdll,
                std::ffi::CString::new("EnclaveGetAttestationReport")
                    .unwrap()
                    .as_ptr()
                    .cast(),
            )
            .unwrap(),
        );
        let mut report_size = 0u32;
        let _ = get_report(blob.as_ptr(), ptr::null_mut(), 0, &mut report_size);

        let verify_report: unsafe extern "system" fn(u32, *const core::ffi::c_void, u32) -> i32 =
            std::mem::transmute(
                GetProcAddress(
                    vertdll,
                    std::ffi::CString::new("EnclaveVerifyAttestationReport")
                        .unwrap()
                        .as_ptr()
                        .cast(),
                )
                .unwrap(),
            );
        let _ = verify_report(1, blob.as_ptr().cast(), blob.len() as u32);

        let seal: unsafe extern "system" fn(
            *const core::ffi::c_void,
            u32,
            i32,
            u32,
            *mut core::ffi::c_void,
            u32,
            *mut u32,
        ) -> i32 = std::mem::transmute(
            GetProcAddress(
                vertdll,
                std::ffi::CString::new("EnclaveSealData")
                    .unwrap()
                    .as_ptr()
                    .cast(),
            )
            .unwrap(),
        );
        let data = [1u8; 32];
        let mut sealed_size = 0u32;
        let _ = seal(
            data.as_ptr().cast(),
            data.len() as u32,
            ENCLAVE_IDENTITY_POLICY_SEAL_INVALID,
            0,
            ptr::null_mut(),
            0,
            &mut sealed_size,
        );

        let unseal: unsafe extern "system" fn(
            *const core::ffi::c_void,
            u32,
            *mut core::ffi::c_void,
            u32,
            *mut u32,
            *mut core::ffi::c_void,
            *mut u32,
        ) -> i32 = std::mem::transmute(
            GetProcAddress(
                vertdll,
                std::ffi::CString::new("EnclaveUnsealData")
                    .unwrap()
                    .as_ptr()
                    .cast(),
            )
            .unwrap(),
        );
        let mut decrypted_size = 0u32;
        let mut unseal_flags = 0u32;
        let mut identity = ENCLAVE_IDENTITY::default();
        let _ = unseal(
            blob.as_ptr().cast(),
            blob.len() as u32,
            ptr::null_mut(),
            0,
            &mut decrypted_size,
            (&raw mut identity).cast(),
            &mut unseal_flags,
        );

        let copy_into: unsafe extern "system" fn(
            *const core::ffi::c_void,
            *const core::ffi::c_void,
            usize,
        ) -> i32 = std::mem::transmute(
            GetProcAddress(
                vertdll,
                std::ffi::CString::new("EnclaveCopyIntoEnclave")
                    .unwrap()
                    .as_ptr()
                    .cast(),
            )
            .unwrap(),
        );
        let source = [0u8; 16];
        assert!(copy_into(ptr::null(), source.as_ptr().cast(), 0) < 0);

        let copy_out: unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *const core::ffi::c_void,
            usize,
        ) -> i32 = std::mem::transmute(
            GetProcAddress(
                vertdll,
                std::ffi::CString::new("EnclaveCopyOutOfEnclave")
                    .unwrap()
                    .as_ptr()
                    .cast(),
            )
            .unwrap(),
        );
        let mut dest = [0u8; 16];
        assert!(copy_out(dest.as_mut_ptr().cast(), ptr::null(), 0) < 0);

        let encrypt: unsafe extern "system" fn(
            u32,
            *const core::ffi::c_void,
            u32,
            *const core::ffi::c_void,
            u32,
            *mut core::ffi::c_void,
            u32,
            *mut u32,
        ) -> i32 = std::mem::transmute(
            GetProcAddress(
                vertdll,
                std::ffi::CString::new("EnclaveEncryptDataForTrustlet")
                    .unwrap()
                    .as_ptr()
                    .cast(),
            )
            .unwrap(),
        );
        let mut out_size = 0u32;
        let _ = encrypt(
            0,
            ptr::null(),
            0,
            ptr::null(),
            0,
            ptr::null_mut(),
            0,
            &mut out_size,
        );

        let restrict: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(
            GetProcAddress(
                vertdll,
                std::ffi::CString::new("EnclaveRestrictContainingProcessAccess")
                    .unwrap()
                    .as_ptr()
                    .cast(),
            )
            .unwrap(),
        );
        let uses_keys: unsafe extern "system" fn() -> i32 = std::mem::transmute(
            GetProcAddress(
                vertdll,
                std::ffi::CString::new("EnclaveUsesAttestedKeys")
                    .unwrap()
                    .as_ptr()
                    .cast(),
            )
            .unwrap(),
        );
        let _ = restrict;
        let uses_keys_result = uses_keys();
        let _ = uses_keys_result;

        assert_ne!(FreeLibrary(vertdll), 0);
    }
}
