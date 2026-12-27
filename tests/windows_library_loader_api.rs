#![cfg(windows)]

use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{FreeLibrary, FARPROC, HMODULE};
use windows_sys::Win32::System::LibraryLoader::*;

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

#[test]
fn dll_directories_and_module_handles_execute() {
    unsafe {
        let tempdir = std::env::temp_dir().join("kikizake-lldir");
        std::fs::create_dir_all(&tempdir).unwrap();
        let tempdir_wide = wide_string(&tempdir.to_string_lossy());

        let cookie = AddDllDirectory(tempdir_wide.as_ptr());
        assert!(!cookie.is_null());
        assert_ne!(RemoveDllDirectory(cookie), 0);

        assert_ne!(SetDllDirectoryW(tempdir_wide.as_ptr()), 0);
        let mut dir_w = [0u16; 1024];
        let len = GetDllDirectoryW(dir_w.len() as u32, dir_w.as_mut_ptr());
        assert!(len > 0);
        assert!(wide_text(&dir_w).to_ascii_lowercase().contains("kikizake-lldir"));
        assert_ne!(SetDllDirectoryW(ptr::null()), 0);

        let tempdir_a = tempdir.to_string_lossy().as_bytes().to_vec();
        let mut tempdir_a_nul = tempdir_a.clone();
        tempdir_a_nul.push(0);
        assert_ne!(SetDllDirectoryA(tempdir_a_nul.as_ptr()), 0);
        let mut dir_a = [0u8; 1024];
        let len = GetDllDirectoryA(dir_a.len() as u32, dir_a.as_mut_ptr());
        assert!(len > 0);
        assert!(ascii_text(&dir_a).to_ascii_lowercase().contains("kikizake-lldir"));
        assert_ne!(SetDllDirectoryA(ptr::null()), 0);

        assert_ne!(
            SetDefaultDllDirectories(
                LOAD_LIBRARY_SEARCH_APPLICATION_DIR
                    | LOAD_LIBRARY_SEARCH_SYSTEM32
                    | LOAD_LIBRARY_SEARCH_USER_DIRS,
            ),
            0
        );

        let kernel32 = wide_string("kernel32.dll");
        let module_w = GetModuleHandleW(kernel32.as_ptr());
        assert!(!module_w.is_null());
        let module_a = GetModuleHandleA(b"kernel32.dll\0".as_ptr());
        assert_eq!(module_a, module_w);

        let mut ex_handle: HMODULE = ptr::null_mut();
        assert_ne!(
            GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, kernel32.as_ptr(), &mut ex_handle),
            0
        );
        assert_eq!(ex_handle, module_w);
        let mut ex_handle_a: HMODULE = ptr::null_mut();
        assert_ne!(
            GetModuleHandleExA(GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, b"kernel32.dll\0".as_ptr(), &mut ex_handle_a),
            0
        );
        assert_eq!(ex_handle_a, module_w);
        let mut addr_handle: HMODULE = ptr::null_mut();
        assert_ne!(
            GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                module_w as *const u16,
                &mut addr_handle,
            ),
            0
        );

        let mut filename_w = [0u16; 1024];
        assert!(GetModuleFileNameW(module_w, filename_w.as_mut_ptr(), filename_w.len() as u32) > 0);
        assert!(wide_text(&filename_w).to_ascii_lowercase().ends_with("kernel32.dll"));
        let mut filename_a = [0u8; 1024];
        assert!(GetModuleFileNameA(module_w, filename_a.as_mut_ptr(), filename_a.len() as u32) > 0);

        let version = wide_string("version.dll");
        let loaded = LoadLibraryW(version.as_ptr());
        assert!(!loaded.is_null());
        let proc_name = std::ffi::CString::new("GetFileVersionInfoSizeW").unwrap();
        let proc: FARPROC = GetProcAddress(loaded, proc_name.as_ptr().cast());
        assert!(proc.is_some());
        assert_ne!(DisableThreadLibraryCalls(loaded), 0);
        assert_ne!(FreeLibrary(loaded), 0);

        let loaded_a = LoadLibraryA(b"version.dll\0".as_ptr());
        assert!(!loaded_a.is_null());
        assert_ne!(FreeLibrary(loaded_a), 0);

        let data_file = LoadLibraryExW(version.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE);
        assert!(!data_file.is_null());
        assert_ne!(FreeLibrary(data_file), 0);

        let mut system_dir = [0u16; 1024];
        let dir_len = windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW(
            system_dir.as_mut_ptr(),
            system_dir.len() as u32,
        );
        assert!(dir_len > 0);
        let mut full_path = wide_text(&system_dir);
        full_path.push_str("\\version.dll");
        let full_wide = wide_string(&full_path);
        let mut full_a: Vec<u8> = full_path.bytes().collect();
        full_a.push(0);
        let loaded_ex_a = LoadLibraryExA(full_a.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        if !loaded_ex_a.is_null() {
            assert_ne!(FreeLibrary(loaded_ex_a), 0);
        }
        let loaded_ex_w = LoadLibraryExW(full_wide.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        assert!(!loaded_ex_w.is_null());
        assert_ne!(FreeLibrary(loaded_ex_w), 0);

        let own = GetModuleHandleW(ptr::null());
        let delay_result = QueryOptionalDelayLoadedAPI(own, b"kernel32.dll\0".as_ptr(), b"GetSystemTime\0".as_ptr(), 0);
        let _ = delay_result;

        let packaged = LoadPackagedLibrary(version.as_ptr(), 0);
        if !packaged.is_null() {
            assert_ne!(FreeLibrary(packaged), 0);
        }

        std::fs::remove_dir_all(&tempdir).ok();
    }
}


static TYPE_VISITS: AtomicU32 = AtomicU32::new(0);
static NAME_VISITS: AtomicU32 = AtomicU32::new(0);
static LANG_VISITS: AtomicU32 = AtomicU32::new(0);
static SAW_KZTEST: AtomicU32 = AtomicU32::new(0);
static SAW_RCDATA: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn enum_types_w(
    _module: HMODULE,
    type_: windows_sys::core::PCWSTR,
    _param: isize,
) -> i32 {
    TYPE_VISITS.fetch_add(1, Ordering::Relaxed);
    if type_ as usize == 10 {
        SAW_RCDATA.fetch_add(1, Ordering::Relaxed);
    }
    1
}

unsafe extern "system" fn enum_types_a(
    _module: HMODULE,
    type_: windows_sys::core::PCSTR,
    _param: isize,
) -> i32 {
    TYPE_VISITS.fetch_add(1, Ordering::Relaxed);
    if type_ as usize == 10 {
        SAW_RCDATA.fetch_add(1, Ordering::Relaxed);
    }
    1
}

unsafe fn name_is_kztest(name: *const u16) -> bool {
    if name as usize <= 0xffff {
        return false;
    }
    unsafe {
        let mut index = 0usize;
        let expected = *b"KZTEST";
        loop {
            let c = *name.add(index);
            if c == 0 {
                return index == expected.len();
            }
            if index >= expected.len() || c != expected[index] as u16 {
                return false;
            }
            index += 1;
        }
    }
}

unsafe extern "system" fn enum_names_w(
    _module: HMODULE,
    _type: windows_sys::core::PCWSTR,
    name: windows_sys::core::PCWSTR,
    _param: isize,
) -> i32 {
    NAME_VISITS.fetch_add(1, Ordering::Relaxed);
    if name_is_kztest(name) {
        SAW_KZTEST.fetch_add(1, Ordering::Relaxed);
    }
    1
}

unsafe extern "system" fn enum_names_a(
    _module: HMODULE,
    _type: windows_sys::core::PCSTR,
    name: windows_sys::core::PCSTR,
    _param: isize,
) -> i32 {
    NAME_VISITS.fetch_add(1, Ordering::Relaxed);
    if name as usize > 0xffff {
        unsafe {
            let mut index = 0usize;
            let expected = *b"KZTEST";
            let mut matches = true;
            loop {
                let c = *name.add(index);
                if c == 0 {
                    matches = index == expected.len();
                    break;
                }
                if index >= expected.len() || c != expected[index] {
                    matches = false;
                    break;
                }
                index += 1;
            }
            if matches {
                SAW_KZTEST.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    1
}

unsafe extern "system" fn enum_langs_w(
    _module: HMODULE,
    _type: windows_sys::core::PCWSTR,
    _name: windows_sys::core::PCWSTR,
    _language: u16,
    _param: isize,
) -> i32 {
    LANG_VISITS.fetch_add(1, Ordering::Relaxed);
    1
}

unsafe extern "system" fn enum_langs_a(
    _module: HMODULE,
    _type: windows_sys::core::PCSTR,
    _name: windows_sys::core::PCSTR,
    _language: u16,
    _param: isize,
) -> i32 {
    LANG_VISITS.fetch_add(1, Ordering::Relaxed);
    1
}

#[test]
fn resource_update_enumeration_and_loading_roundtrip() {
    unsafe {
        let tempdir = std::env::temp_dir().join(format!("kikizake-res-{}", std::process::id()));
        std::fs::create_dir_all(&tempdir).unwrap();
        let target = tempdir.join("version-copy.dll");
        let mut system_dir = [0u16; 1024];
        let dir_len = windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW(
            system_dir.as_mut_ptr(),
            system_dir.len() as u32,
        );
        assert!(dir_len > 0);
        let mut source = wide_text(&system_dir);
        source.push_str("\\version.dll");
        std::fs::copy(&source, &target).unwrap();

        let target_wide = wide_string(&target.to_string_lossy());
        let payload = b"kikizake-resource-payload-v1";
        let rcdata_type: windows_sys::core::PCWSTR = 10usize as _;
        let rcdata_type_a: windows_sys::core::PCSTR = 10usize as _;
        let name_wide = wide_string("KZTEST");

        let update = BeginUpdateResourceW(target_wide.as_ptr(), 0);
        assert!(!update.is_null());
        assert_ne!(
            UpdateResourceW(
                update,
                rcdata_type,
                name_wide.as_ptr(),
                0,
                payload.as_ptr().cast(),
                payload.len() as u32,
            ),
            0
        );
        assert_ne!(EndUpdateResourceW(update, 0), 0);

        let target_a: Vec<u8> = target.to_string_lossy().bytes().chain(std::iter::once(0)).collect();
        let discard = BeginUpdateResourceA(target_a.as_ptr(), 0);
        assert!(!discard.is_null());
        assert_ne!(
            UpdateResourceA(
                discard,
                rcdata_type_a,
                b"KZDISCARD\0".as_ptr(),
                0,
                payload.as_ptr().cast(),
                payload.len() as u32,
            ),
            0
        );
        assert_ne!(EndUpdateResourceA(discard, 1), 0);

        let data = LoadLibraryExW(target_wide.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE);
        assert!(!data.is_null());

        let found_w = FindResourceW(data, name_wide.as_ptr(), rcdata_type);
        assert!(!found_w.is_null());
        let found_a = FindResourceA(data, b"KZTEST\0".as_ptr(), rcdata_type_a);
        assert!(!found_a.is_null());
        let found_ex_w = FindResourceExW(data, rcdata_type, name_wide.as_ptr(), 0);
        assert!(!found_ex_w.is_null());
        let found_ex_a = FindResourceExA(data, rcdata_type_a, b"KZTEST\0".as_ptr(), 0);
        assert!(!found_ex_a.is_null());

        let size = SizeofResource(data, found_w);
        assert_eq!(size as usize, payload.len());
        let loaded = LoadResource(data, found_w);
        assert!(!loaded.is_null());
        let locked = LockResource(loaded);
        assert!(!locked.is_null());
        let bytes = std::slice::from_raw_parts(locked.cast::<u8>(), payload.len());
        assert_eq!(bytes, payload);
        let _ = FreeResource(loaded);

        TYPE_VISITS.store(0, Ordering::Relaxed);
        NAME_VISITS.store(0, Ordering::Relaxed);
        LANG_VISITS.store(0, Ordering::Relaxed);
        SAW_KZTEST.store(0, Ordering::Relaxed);
        SAW_RCDATA.store(0, Ordering::Relaxed);

        assert_ne!(EnumResourceTypesW(data, Some(enum_types_w), 0), 0);
        assert_ne!(EnumResourceTypesA(data, Some(enum_types_a), 0), 0);
        assert_ne!(EnumResourceTypesExW(data, Some(enum_types_w), 0, 0, 0), 0);
        assert_ne!(EnumResourceTypesExA(data, Some(enum_types_a), 0, 0, 0), 0);
        assert!(TYPE_VISITS.load(Ordering::Relaxed) >= 4);
        assert!(SAW_RCDATA.load(Ordering::Relaxed) >= 4);

        assert_ne!(EnumResourceNamesW(data, rcdata_type, Some(enum_names_w), 0), 0);
        assert_ne!(EnumResourceNamesA(data, rcdata_type_a, Some(enum_names_a), 0), 0);
        assert_ne!(EnumResourceNamesExW(data, rcdata_type, Some(enum_names_w), 0, 0, 0), 0);
        assert_ne!(EnumResourceNamesExA(data, rcdata_type_a, Some(enum_names_a), 0, 0, 0), 0);
        assert!(NAME_VISITS.load(Ordering::Relaxed) >= 4);
        assert!(SAW_KZTEST.load(Ordering::Relaxed) >= 4);

        assert_ne!(
            EnumResourceLanguagesW(data, rcdata_type, name_wide.as_ptr(), Some(enum_langs_w), 0),
            0
        );
        assert_ne!(
            EnumResourceLanguagesA(data, rcdata_type_a, b"KZTEST\0".as_ptr(), Some(enum_langs_a), 0),
            0
        );
        assert_ne!(
            EnumResourceLanguagesExW(data, rcdata_type, name_wide.as_ptr(), Some(enum_langs_w), 0, 0, 0),
            0
        );
        assert_ne!(
            EnumResourceLanguagesExA(data, rcdata_type_a, b"KZTEST\0".as_ptr(), Some(enum_langs_a), 0, 0, 0),
            0
        );
        assert!(LANG_VISITS.load(Ordering::Relaxed) >= 4);

        assert_ne!(FreeLibrary(data), 0);
        std::fs::remove_dir_all(&tempdir).ok();
    }
}

unsafe extern "system" fn exit_through_free_library(_param: *mut core::ffi::c_void) -> u32 {
    let version = wide_string("version.dll");
    let loaded = LoadLibraryW(version.as_ptr());
    assert!(!loaded.is_null());
    FreeLibraryAndExitThread(loaded, 42)
}

#[test]
fn free_library_and_exit_thread_exits_thread_and_legacy_loadmodule_executes() {
    unsafe {
        use windows_sys::Win32::System::Threading::{
            CreateThread, GetExitCodeThread, WaitForSingleObject,
        };
        let thread = CreateThread(
            ptr::null(),
            0,
            Some(exit_through_free_library),
            ptr::null(),
            0,
            ptr::null_mut(),
        );
        assert!(!thread.is_null());
        assert_eq!(WaitForSingleObject(thread, 10000), 0);
        let mut exit_code = 0u32;
        assert_ne!(GetExitCodeThread(thread, &mut exit_code), 0);
        assert_eq!(exit_code, 42);
        assert_ne!(windows_sys::Win32::Foundation::CloseHandle(thread), 0);

        let env = b"\0\0";
        let cmdline = b" \0";
        let cmd_show = [0x2cu64, 1, 0, 0];
        let mut param_block: [*const core::ffi::c_void; 4] = [
            env.as_ptr().cast(),
            cmdline.as_ptr().cast(),
            cmd_show.as_ptr().cast(),
            ptr::null(),
        ];
        let result = LoadModule(b"nonexistent-legacy-module.dll\0".as_ptr(), param_block.as_mut_ptr().cast());
        assert!(result < 32);
    }
}
