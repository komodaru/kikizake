#![cfg(windows)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::{
    CloseHandle, FreeLibrary, GetLastError, ERROR_FILE_NOT_FOUND, HMODULE, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::LibraryLoader::*;
use windows_sys::Win32::System::Threading::{CreateThread, WaitForSingleObject};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn int_resource_a(value: u16) -> windows_sys::core::PCSTR {
    value as usize as windows_sys::core::PCSTR
}

fn int_resource_w(value: u16) -> windows_sys::core::PCWSTR {
    value as usize as windows_sys::core::PCWSTR
}

#[repr(C)]
struct LoadParms32 {
    environment: *mut u8,
    command_line: *mut u8,
    command_show: *mut u16,
    reserved: u32,
}

static TYPE_A_COUNT: AtomicUsize = AtomicUsize::new(0);
static TYPE_W_COUNT: AtomicUsize = AtomicUsize::new(0);
static NAME_A_COUNT: AtomicUsize = AtomicUsize::new(0);
static NAME_W_COUNT: AtomicUsize = AtomicUsize::new(0);
static LANG_A_COUNT: AtomicUsize = AtomicUsize::new(0);
static LANG_W_COUNT: AtomicUsize = AtomicUsize::new(0);

unsafe extern "system" fn enum_type_a(
    _module: HMODULE,
    _resource_type: windows_sys::core::PCSTR,
    _param: isize,
) -> windows_sys::core::BOOL {
    TYPE_A_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

unsafe extern "system" fn enum_type_w(
    _module: HMODULE,
    _resource_type: windows_sys::core::PCWSTR,
    _param: isize,
) -> windows_sys::core::BOOL {
    TYPE_W_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

unsafe extern "system" fn enum_name_a(
    _module: HMODULE,
    _resource_type: windows_sys::core::PCSTR,
    _name: windows_sys::core::PCSTR,
    _param: isize,
) -> windows_sys::core::BOOL {
    NAME_A_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

unsafe extern "system" fn enum_name_w(
    _module: HMODULE,
    _resource_type: windows_sys::core::PCWSTR,
    _name: windows_sys::core::PCWSTR,
    _param: isize,
) -> windows_sys::core::BOOL {
    NAME_W_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

unsafe extern "system" fn enum_lang_a(
    _module: HMODULE,
    _resource_type: windows_sys::core::PCSTR,
    _name: windows_sys::core::PCSTR,
    _language: u16,
    _param: isize,
) -> windows_sys::core::BOOL {
    LANG_A_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

unsafe extern "system" fn enum_lang_w(
    _module: HMODULE,
    _resource_type: windows_sys::core::PCWSTR,
    _name: windows_sys::core::PCWSTR,
    _language: u16,
    _param: isize,
) -> windows_sys::core::BOOL {
    LANG_W_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

unsafe extern "system" fn free_library_thread(module: *mut core::ffi::c_void) -> u32 {
    unsafe { FreeLibraryAndExitThread(module as HMODULE, 0) }
}

fn copied_executable(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let root = std::env::temp_dir().join(format!("kikizake-loader-{}", std::process::id()));
    if let Err(error) = std::fs::create_dir_all(&root) {
        panic!("create temp directory {root:?}: {error}");
    }
    let target = root.join(name);
    let source = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => panic!("current executable path: {error}"),
    };
    if let Err(error) = std::fs::copy(&source, &target) {
        panic!("copy {source:?} to {target:?}: {error}");
    }
    (root, target)
}

#[test]
fn module_handles_filenames_proc_addresses_and_legacy_surfaces_execute() {
    unsafe {
        let kernel32_a = b"kernel32.dll\0";
        let kernel32_w_text = wide("kernel32.dll");
        let kernel32 = GetModuleHandleW(kernel32_w_text.as_ptr());
        assert!(!kernel32.is_null());
        assert_eq!(GetModuleHandleA(kernel32_a.as_ptr()), kernel32);

        let mut module_ex_a = ptr::null_mut();
        assert_ne!(
            GetModuleHandleExA(
                GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                kernel32_a.as_ptr(),
                &mut module_ex_a,
            ),
            0
        );
        assert_eq!(module_ex_a, kernel32);
        let mut module_ex_w = ptr::null_mut();
        assert_ne!(
            GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                kernel32_w_text.as_ptr(),
                &mut module_ex_w,
            ),
            0
        );
        assert_eq!(module_ex_w, kernel32);

        let mut file_a = [0u8; 1024];
        let file_a_len = GetModuleFileNameA(kernel32, file_a.as_mut_ptr(), file_a.len() as u32);
        assert!(file_a_len > 0);
        assert!((file_a_len as usize) < file_a.len());
        let mut file_w = [0u16; 1024];
        let file_w_len = GetModuleFileNameW(kernel32, file_w.as_mut_ptr(), file_w.len() as u32);
        assert!(file_w_len > 0);
        assert!((file_w_len as usize) < file_w.len());

        let proc_name = b"GetProcAddress\0";
        assert!(GetProcAddress(kernel32, proc_name.as_ptr()).is_some());

        let loaded_a = LoadLibraryA(kernel32_a.as_ptr());
        assert!(!loaded_a.is_null());
        assert_eq!(loaded_a, kernel32);
        assert_ne!(FreeLibrary(loaded_a), 0);
        let loaded_w = LoadLibraryW(kernel32_w_text.as_ptr());
        assert!(!loaded_w.is_null());
        assert_eq!(loaded_w, kernel32);
        assert_ne!(FreeLibrary(loaded_w), 0);

        let data_a = LoadLibraryExA(
            kernel32_a.as_ptr(),
            ptr::null_mut(),
            LOAD_LIBRARY_AS_DATAFILE,
        );
        assert!(!data_a.is_null());
        assert_ne!(FreeLibrary(data_a), 0);
        let data_w = LoadLibraryExW(
            kernel32_w_text.as_ptr(),
            ptr::null_mut(),
            LOAD_LIBRARY_AS_DATAFILE,
        );
        assert!(!data_w.is_null());
        assert_ne!(FreeLibrary(data_w), 0);

        let version_w_text = wide("version.dll");
        let version = LoadLibraryW(version_w_text.as_ptr());
        assert!(!version.is_null());
        assert_ne!(DisableThreadLibraryCalls(version), 0);
        let free_thread = CreateThread(
            ptr::null(),
            0,
            Some(free_library_thread),
            version,
            0,
            ptr::null_mut(),
        );
        assert!(!free_thread.is_null());
        assert_eq!(WaitForSingleObject(free_thread, 10_000), WAIT_OBJECT_0);
        assert_ne!(CloseHandle(free_thread), 0);

        let exe_module = GetModuleHandleW(ptr::null());
        assert!(!exe_module.is_null());
        let delay_dll = b"kernel32.dll\0";
        let delay_proc = b"GetProcAddress\0";
        let delay_loaded =
            QueryOptionalDelayLoadedAPI(exe_module, delay_dll.as_ptr(), delay_proc.as_ptr(), 0);
        if delay_loaded == 0 {
            assert_ne!(GetLastError(), 0);
        }

        let packaged = LoadPackagedLibrary(kernel32_w_text.as_ptr(), 0);
        assert!(packaged.is_null());
        assert_ne!(GetLastError(), 0);

        let command_line = [0u8, 0u8];
        let command_show = [2u16, 0u16];
        let parameters = LoadParms32 {
            environment: ptr::null_mut(),
            command_line: command_line.as_ptr() as *mut u8,
            command_show: command_show.as_ptr() as *mut u16,
            reserved: 0,
        };
        let missing_module = b"kikizake-no-such-module.exe\0";
        assert_eq!(
            LoadModule(
                missing_module.as_ptr(),
                &raw const parameters as *const core::ffi::c_void
            ),
            ERROR_FILE_NOT_FOUND
        );
    }
}

#[test]
fn dll_directory_paths_can_be_set_added_and_removed() {
    unsafe {
        let root = std::env::temp_dir().join(format!("kikizake-dlldir-{}", std::process::id()));
        if let Err(error) = std::fs::create_dir_all(&root) {
            panic!("create temp directory {root:?}: {error}");
        }
        let root_text = root.to_string_lossy();
        let root_w = wide(&root_text);
        let root_a = root_text.as_bytes().to_vec();
        let mut root_a_nul = root_a.clone();
        root_a_nul.push(0);

        assert_ne!(SetDllDirectoryW(root_w.as_ptr()), 0);
        let mut buffer_w = [0u16; 1024];
        let length_w = GetDllDirectoryW(buffer_w.len() as u32, buffer_w.as_mut_ptr());
        assert!(length_w > 0);
        assert_eq!(&buffer_w[..root_w.len() - 1], &root_w[..root_w.len() - 1]);

        assert_ne!(SetDllDirectoryA(root_a_nul.as_ptr()), 0);
        let mut buffer_a = [0u8; 1024];
        let length_a = GetDllDirectoryA(buffer_a.len() as u32, buffer_a.as_mut_ptr());
        assert!(length_a > 0);
        assert_eq!(&buffer_a[..root_a.len()], root_a.as_slice());

        let cookie = AddDllDirectory(root_w.as_ptr());
        assert!(!cookie.is_null());
        assert_ne!(RemoveDllDirectory(cookie), 0);

        assert_ne!(SetDllDirectoryW(ptr::null()), 0);
        assert_ne!(
            SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_DEFAULT_DIRS),
            0
        );

        let _ = std::fs::remove_dir(&root);
    }
}

#[test]
fn system_dll_resources_enumerate_find_load_and_lock() {
    unsafe {
        let kernel32_w_text = wide("kernel32.dll");
        let module = LoadLibraryExW(
            kernel32_w_text.as_ptr(),
            ptr::null_mut(),
            LOAD_LIBRARY_AS_DATAFILE,
        );
        assert!(!module.is_null());

        let types_a = TYPE_A_COUNT.load(Ordering::SeqCst);
        assert_ne!(EnumResourceTypesA(module, Some(enum_type_a), 0), 0);
        assert!(TYPE_A_COUNT.load(Ordering::SeqCst) > types_a);
        let types_w = TYPE_W_COUNT.load(Ordering::SeqCst);
        assert_ne!(EnumResourceTypesW(module, Some(enum_type_w), 0), 0);
        assert!(TYPE_W_COUNT.load(Ordering::SeqCst) > types_w);
        let types_ex_a = TYPE_A_COUNT.load(Ordering::SeqCst);
        assert_ne!(EnumResourceTypesExA(module, Some(enum_type_a), 0, 0, 0), 0);
        assert!(TYPE_A_COUNT.load(Ordering::SeqCst) > types_ex_a);
        let types_ex_w = TYPE_W_COUNT.load(Ordering::SeqCst);
        assert_ne!(EnumResourceTypesExW(module, Some(enum_type_w), 0, 0, 0), 0);
        assert!(TYPE_W_COUNT.load(Ordering::SeqCst) > types_ex_w);

        let names_a = NAME_A_COUNT.load(Ordering::SeqCst);
        assert_ne!(
            EnumResourceNamesA(module, int_resource_a(16), Some(enum_name_a), 0),
            0
        );
        assert!(NAME_A_COUNT.load(Ordering::SeqCst) > names_a);
        let names_w = NAME_W_COUNT.load(Ordering::SeqCst);
        assert_ne!(
            EnumResourceNamesW(module, int_resource_w(16), Some(enum_name_w), 0),
            0
        );
        assert!(NAME_W_COUNT.load(Ordering::SeqCst) > names_w);
        let names_ex_a = NAME_A_COUNT.load(Ordering::SeqCst);
        assert_ne!(
            EnumResourceNamesExA(module, int_resource_a(16), Some(enum_name_a), 0, 0, 0),
            0
        );
        assert!(NAME_A_COUNT.load(Ordering::SeqCst) > names_ex_a);
        let names_ex_w = NAME_W_COUNT.load(Ordering::SeqCst);
        assert_ne!(
            EnumResourceNamesExW(module, int_resource_w(16), Some(enum_name_w), 0, 0, 0),
            0
        );
        assert!(NAME_W_COUNT.load(Ordering::SeqCst) > names_ex_w);

        let langs_a = LANG_A_COUNT.load(Ordering::SeqCst);
        assert_ne!(
            EnumResourceLanguagesA(
                module,
                int_resource_a(16),
                int_resource_a(1),
                Some(enum_lang_a),
                0,
            ),
            0
        );
        assert!(LANG_A_COUNT.load(Ordering::SeqCst) > langs_a);
        let langs_w = LANG_W_COUNT.load(Ordering::SeqCst);
        assert_ne!(
            EnumResourceLanguagesW(
                module,
                int_resource_w(16),
                int_resource_w(1),
                Some(enum_lang_w),
                0,
            ),
            0
        );
        assert!(LANG_W_COUNT.load(Ordering::SeqCst) > langs_w);
        let langs_ex_a = LANG_A_COUNT.load(Ordering::SeqCst);
        assert_ne!(
            EnumResourceLanguagesExA(
                module,
                int_resource_a(16),
                int_resource_a(1),
                Some(enum_lang_a),
                0,
                0,
                0,
            ),
            0
        );
        assert!(LANG_A_COUNT.load(Ordering::SeqCst) > langs_ex_a);
        let langs_ex_w = LANG_W_COUNT.load(Ordering::SeqCst);
        assert_ne!(
            EnumResourceLanguagesExW(
                module,
                int_resource_w(16),
                int_resource_w(1),
                Some(enum_lang_w),
                0,
                0,
                0,
            ),
            0
        );
        assert!(LANG_W_COUNT.load(Ordering::SeqCst) > langs_ex_w);

        let found_a = FindResourceA(module, int_resource_a(1), int_resource_a(16));
        assert!(!found_a.is_null());
        let found_w = FindResourceW(module, int_resource_w(1), int_resource_w(16));
        assert!(!found_w.is_null());
        let found_ex_a = FindResourceExA(module, int_resource_a(16), int_resource_a(1), 0);
        assert!(!found_ex_a.is_null());
        let found_ex_w = FindResourceExW(module, int_resource_w(16), int_resource_w(1), 0);
        assert!(!found_ex_w.is_null());

        let size = SizeofResource(module, found_w);
        assert!(size > 0);
        let resource = LoadResource(module, found_w);
        assert!(!resource.is_null());
        let bytes = LockResource(resource);
        assert!(!bytes.is_null());
        assert_eq!(FreeResource(resource), 0);

        assert_ne!(FreeLibrary(module), 0);
    }
}

#[test]
fn updating_resources_round_trips_custom_payloads() {
    unsafe {
        let payload_a = b"kikizake ansi resource";
        let (root_a, copy_a) = copied_executable("resource-update-a.exe");
        let copy_a_text = copy_a.to_string_lossy().into_owned() + "\0";
        let update_a = BeginUpdateResourceA(copy_a_text.as_ptr(), 0);
        assert!(!update_a.is_null());
        let type_a = b"KZTYPEA\0";
        let name_a = b"KZNAMEA\0";
        assert_ne!(
            UpdateResourceA(
                update_a,
                type_a.as_ptr(),
                name_a.as_ptr(),
                0,
                payload_a.as_ptr() as *const core::ffi::c_void,
                payload_a.len() as u32,
            ),
            0
        );
        assert_ne!(EndUpdateResourceA(update_a, 0), 0);

        let copy_a_w = wide(&copy_a.to_string_lossy());
        let module_a = LoadLibraryExW(copy_a_w.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE);
        assert!(!module_a.is_null());
        let resource_type_a = wide("KZTYPEA");
        let resource_name_a = wide("KZNAMEA");
        let found_a = FindResourceW(module_a, resource_name_a.as_ptr(), resource_type_a.as_ptr());
        assert!(!found_a.is_null());
        assert_eq!(SizeofResource(module_a, found_a) as usize, payload_a.len());
        let loaded_a = LoadResource(module_a, found_a);
        assert!(!loaded_a.is_null());
        let bytes_a = LockResource(loaded_a) as *const u8;
        assert!(!bytes_a.is_null());
        assert_eq!(
            std::slice::from_raw_parts(bytes_a, payload_a.len()),
            payload_a
        );
        assert_ne!(FreeLibrary(module_a), 0);
        let _ = std::fs::remove_file(&copy_a);

        let payload_w = b"kikizake wide resource";
        let (root_w, copy_w) = copied_executable("resource-update-w.exe");
        let copy_w_text = wide(&copy_w.to_string_lossy());
        let update_w = BeginUpdateResourceW(copy_w_text.as_ptr(), 0);
        assert!(!update_w.is_null());
        let type_w = wide("KZTYPEW");
        let name_w = wide("KZNAMEW");
        assert_ne!(
            UpdateResourceW(
                update_w,
                type_w.as_ptr(),
                name_w.as_ptr(),
                0,
                payload_w.as_ptr() as *const core::ffi::c_void,
                payload_w.len() as u32,
            ),
            0
        );
        assert_ne!(EndUpdateResourceW(update_w, 0), 0);

        let module_w = LoadLibraryExW(
            copy_w_text.as_ptr(),
            ptr::null_mut(),
            LOAD_LIBRARY_AS_DATAFILE,
        );
        assert!(!module_w.is_null());
        let found_w = FindResourceW(module_w, name_w.as_ptr(), type_w.as_ptr());
        assert!(!found_w.is_null());
        assert_eq!(SizeofResource(module_w, found_w) as usize, payload_w.len());
        let loaded_w = LoadResource(module_w, found_w);
        assert!(!loaded_w.is_null());
        let bytes_w = LockResource(loaded_w) as *const u8;
        assert!(!bytes_w.is_null());
        assert_eq!(
            std::slice::from_raw_parts(bytes_w, payload_w.len()),
            payload_w
        );
        assert_ne!(FreeLibrary(module_w), 0);
        let _ = std::fs::remove_file(&copy_w);

        let _ = std::fs::remove_dir(&root_a);
        let _ = std::fs::remove_dir(&root_w);
    }
}
