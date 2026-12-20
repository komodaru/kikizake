//! Tests additional IDxcUtils blob and file-loading APIs declared in dxcapi.h.
//!
//! DXC is loaded dynamically so the test remains buildable on Windows systems
//! that do not have the optional compiler runtime installed.

#![cfg(windows)]

use std::{
    ffi::{c_char, c_void},
    fs::{self, OpenOptions},
    io::Write,
    mem::transmute_copy,
    os::windows::ffi::OsStrExt,
    ptr,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoGetMalloc(context: u32, allocator: *mut *mut c_void) -> i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// CLSID_DxcUtils and IID_IDxcUtils from dxcapi.h.
const CLSID_DXC_UTILS: Guid = Guid {
    data1: 0x6245_d6af,
    data2: 0x66e0,
    data3: 0x48fd,
    data4: [0x80, 0xb4, 0x4d, 0x27, 0x17, 0x96, 0x74, 0x8c],
};
const IID_IDXC_UTILS: Guid = Guid {
    data1: 0x4605_c4cb,
    data2: 0x2019,
    data3: 0x492a,
    data4: [0xad, 0xa4, 0x65, 0xf2, 0x0b, 0xb7, 0xd6, 0x7f],
};

const DXC_CP_UTF8: u32 = 65001;

#[repr(C)]
struct DxcDefine {
    name: *const u16,
    value: *const u16,
}

struct DxcModule(*mut c_void);

impl Drop for DxcModule {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // The COM interfaces are declared later and therefore released
            // before this module unloads.
            unsafe {
                FreeLibrary(self.0);
            }
        }
    }
}

struct ComPtr(*mut c_void);

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let release: unsafe extern "system" fn(*mut c_void) -> u32 = method(self.0, 2);
                release(self.0);
            }
        }
    }
}

struct TempFile {
    path: std::path::PathBuf,
}

impl TempFile {
    fn new(contents: &[u8]) -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let directory = std::env::temp_dir();

        for _ in 0..128 {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = directory.join(format!(
                "kikizake-dxc-utils-{}-{timestamp}-{id}.txt",
                std::process::id()
            ));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    let temp_file = Self { path };
                    if let Err(error) = file.write_all(contents) {
                        panic!("writing DXC LoadFile fixture failed: {error}");
                    }
                    return temp_file;
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("creating DXC LoadFile fixture failed: {error}"),
            }
        }
        panic!("could not allocate a unique DXC LoadFile fixture path");
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_file(&self.path) {
            if error.kind() != std::io::ErrorKind::NotFound {
                eprintln!("could not remove DXC test fixture {:?}: {error}", self.path);
            }
        }
    }
}

unsafe fn method<T: Copy>(this: *mut c_void, index: usize) -> T {
    let vtable = unsafe { *(this as *mut *mut *mut c_void) };
    unsafe { transmute_copy(&*vtable.add(index)) }
}

fn wide(value: &std::ffi::OsStr) -> Vec<u16> {
    value.encode_wide().chain(Some(0)).collect()
}

fn assert_hresult(status: i32, operation: &str) {
    assert!(status >= 0, "{operation} failed: {status:#x}");
}

unsafe fn create_utils(module: *mut c_void) -> ComPtr {
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    assert!(!export.is_null(), "DxcCreateInstance export disappeared");
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };
    let mut raw = ptr::null_mut();
    let status = unsafe { create_instance(&CLSID_DXC_UTILS, &IID_IDXC_UTILS, &mut raw) };
    let utils = ComPtr(raw);
    assert_hresult(status, "DxcCreateInstance(IDxcUtils)");
    assert!(
        !utils.0.is_null(),
        "DxcCreateInstance returned null IDxcUtils"
    );
    utils
}

unsafe fn create_blob(utils: *mut c_void, bytes: &[u8], code_page: u32) -> ComPtr {
    // IDxcUtils::CreateBlob is slot 6 in dxcapi.h (IUnknown 0-2,
    // CreateBlobFromBlob 3, CreateBlobFromPinned 4, MoveToBlob 5).
    type CreateBlob =
        unsafe extern "system" fn(*mut c_void, *const c_void, u32, u32, *mut *mut c_void) -> i32;
    let create: CreateBlob = unsafe { method(utils, 6) };
    let mut raw = ptr::null_mut();
    let status = unsafe {
        create(
            utils,
            bytes.as_ptr().cast(),
            bytes.len() as u32,
            code_page,
            &mut raw,
        )
    };
    let blob = ComPtr(raw);
    assert_hresult(status, "IDxcUtils::CreateBlob");
    assert!(!blob.0.is_null(), "CreateBlob returned a null blob");
    blob
}

unsafe fn assert_blob_contents(blob: *mut c_void, expected: &[u8]) {
    // IDxcBlob::GetBufferPointer/GetBufferSize are slots 3 and 4.
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_pointer: GetBufferPointer = unsafe { method(blob, 3) };
    let get_size: GetBufferSize = unsafe { method(blob, 4) };
    let pointer = unsafe { get_pointer(blob) };
    let size = unsafe { get_size(blob) };
    assert_eq!(size, expected.len(), "blob buffer size differs");
    assert!(!pointer.is_null(), "blob has a null buffer pointer");
    let actual = unsafe { std::slice::from_raw_parts(pointer.cast::<u8>(), size) };
    assert_eq!(actual, expected, "blob buffer bytes differ");
}

unsafe fn assert_encoding(blob: *mut c_void, expected_code_page: u32) {
    // IDxcBlobEncoding::GetEncoding follows IDxcBlob's two methods (slot 5).
    type GetEncoding = unsafe extern "system" fn(*mut c_void, *mut i32, *mut u32) -> i32;
    let get_encoding: GetEncoding = unsafe { method(blob, 5) };
    let mut known = 0;
    let mut code_page = 0;
    let status = unsafe { get_encoding(blob, &mut known, &mut code_page) };
    assert_hresult(status, "IDxcBlobEncoding::GetEncoding");
    assert_ne!(known, 0, "blob encoding was not reported as known");
    assert_eq!(code_page, expected_code_page);
}

#[test]
fn dxc_utils_create_blob_from_blob_and_load_file() {
    let dll_name = wide(std::ffi::OsStr::new("dxcompiler.dll"));
    let module = unsafe { LoadLibraryW(dll_name.as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC utils extended API test: dxcompiler.dll is unavailable");
        return;
    }
    let _module = DxcModule(module);
    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC utils extended API test: DxcCreateInstance is unavailable");
        return;
    }

    // GetBlobAsUtf8 is already fully exercised in windows_dxc_utils_api.rs:
    // that test checks the converted encoding, UTF-8 bytes, and string length.
    let utils = unsafe { create_utils(module) };

    // IDxcUtils::BuildArguments is slot 14. It should produce arguments for
    // the entry point/profile and supplied define without version-specific
    // assumptions about the full argument list.
    type BuildArguments = unsafe extern "system" fn(
        *mut c_void,
        *const u16,
        *const u16,
        *const u16,
        *const *const u16,
        u32,
        *const DxcDefine,
        u32,
        *mut *mut c_void,
    ) -> i32;
    let build_arguments: BuildArguments = unsafe { method(utils.0, 14) };
    let source_name = wide(std::ffi::OsStr::new("build_arguments.hlsl"));
    let entry_point: Vec<u16> = "main".encode_utf16().chain(Some(0)).collect();
    let target: Vec<u16> = "ps_6_0".encode_utf16().chain(Some(0)).collect();
    let extra_arg: Vec<u16> = "-Od".encode_utf16().chain(Some(0)).collect();
    let extra_args = [extra_arg.as_ptr()];
    let define_name: Vec<u16> = "TEST_DEFINE".encode_utf16().chain(Some(0)).collect();
    let define_value: Vec<u16> = "7".encode_utf16().chain(Some(0)).collect();
    let defines = [DxcDefine {
        name: define_name.as_ptr(),
        value: define_value.as_ptr(),
    }];
    let mut args_raw = ptr::null_mut();
    let status = unsafe {
        build_arguments(
            utils.0,
            source_name.as_ptr(),
            entry_point.as_ptr(),
            target.as_ptr(),
            extra_args.as_ptr(),
            extra_args.len() as u32,
            defines.as_ptr(),
            defines.len() as u32,
            &mut args_raw,
        )
    };
    let compiler_args = ComPtr(args_raw);
    assert_hresult(status, "IDxcUtils::BuildArguments");
    assert!(
        !args_raw.is_null(),
        "BuildArguments returned null arguments"
    );
    type GetArgs = unsafe extern "system" fn(*mut c_void) -> *const *const u16;
    type GetArgCount = unsafe extern "system" fn(*mut c_void) -> u32;
    let get_args: GetArgs = unsafe { method(compiler_args.0, 3) };
    let get_arg_count: GetArgCount = unsafe { method(compiler_args.0, 4) };
    let arg_ptr = unsafe { get_args(compiler_args.0) };
    let arg_count = unsafe { get_arg_count(compiler_args.0) };
    assert!(!arg_ptr.is_null(), "BuildArguments returned a null argv");
    let built_args: Vec<String> = (0..arg_count)
        .map(|index| {
            let arg = unsafe { *arg_ptr.add(index as usize) };
            assert!(!arg.is_null(), "BuildArguments returned a null argument");
            let mut length = 0;
            unsafe {
                while *arg.add(length) != 0 {
                    length += 1;
                }
                String::from_utf16_lossy(std::slice::from_raw_parts(arg, length))
            }
        })
        .collect();
    for required in ["-E", "main", "-T", "ps_6_0", "-Od", "-D", "TEST_DEFINE=7"] {
        assert!(
            built_args.iter().any(|arg| arg == required),
            "BuildArguments omitted {required:?}: {built_args:?}"
        );
    }

    // IDxcUtils::MoveToBlob is slot 5. Allocate through IMalloc and transfer
    // ownership to the returned blob.
    let moved_bytes = b"DXC MoveToBlob allocator transfer";
    let mut allocator_raw = ptr::null_mut();
    assert_hresult(
        unsafe { CoGetMalloc(1, &mut allocator_raw) }, // MEMCTX_TASK
        "CoGetMalloc(MEMCTX_TASK)",
    );
    let allocator = ComPtr(allocator_raw);
    assert!(!allocator_raw.is_null(), "CoGetMalloc returned null");
    type Alloc = unsafe extern "system" fn(*mut c_void, usize) -> *mut c_void;
    type Free = unsafe extern "system" fn(*mut c_void, *mut c_void) -> *mut c_void;
    let alloc: Alloc = unsafe { method(allocator.0, 3) };
    let free: Free = unsafe { method(allocator.0, 5) };
    let moved_memory = unsafe { alloc(allocator.0, moved_bytes.len()) };
    assert!(!moved_memory.is_null(), "IMalloc::Alloc returned null");
    unsafe {
        ptr::copy_nonoverlapping(
            moved_bytes.as_ptr(),
            moved_memory.cast::<u8>(),
            moved_bytes.len(),
        );
    }
    type MoveToBlob = unsafe extern "system" fn(
        *mut c_void,
        *const c_void,
        *mut c_void,
        u32,
        u32,
        *mut *mut c_void,
    ) -> i32;
    let move_to_blob: MoveToBlob = unsafe { method(utils.0, 5) };
    let mut moved_blob_raw = ptr::null_mut();
    let move_status = unsafe {
        move_to_blob(
            utils.0,
            moved_memory,
            allocator.0,
            moved_bytes.len() as u32,
            DXC_CP_UTF8,
            &mut moved_blob_raw,
        )
    };
    if move_status < 0 {
        unsafe {
            free(allocator.0, moved_memory);
        }
    }
    let moved_blob = ComPtr(moved_blob_raw);
    assert_hresult(move_status, "IDxcUtils::MoveToBlob");
    assert!(!moved_blob_raw.is_null(), "MoveToBlob returned null");
    unsafe {
        assert_encoding(moved_blob.0, DXC_CP_UTF8);
        assert_blob_contents(moved_blob.0, moved_bytes);
    }

    let source = b"prefix:sub-blob:tail";
    let source_blob = unsafe { create_blob(utils.0, source, DXC_CP_UTF8) };
    let mut source_with_terminator = source.to_vec();
    source_with_terminator.push(0);
    unsafe {
        assert_encoding(source_blob.0, DXC_CP_UTF8);
        assert_blob_contents(source_blob.0, &source_with_terminator);
    }

    // IDxcUtils::CreateBlobFromBlob is slot 3 in dxcapi.h:
    // HRESULT(IDxcBlob*, UINT32 offset, UINT32 length, IDxcBlob**).
    type CreateBlobFromBlob =
        unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32, *mut *mut c_void) -> i32;
    let create_from_blob: CreateBlobFromBlob = unsafe { method(utils.0, 3) };
    let sub_blob_bytes = b"sub-blob";
    let offset = source
        .windows(sub_blob_bytes.len())
        .position(|window| window == sub_blob_bytes)
        .unwrap_or_else(|| panic!("fixture must contain the requested sub-blob"));
    let mut sub_blob_raw = ptr::null_mut();
    let status = unsafe {
        create_from_blob(
            utils.0,
            source_blob.0,
            offset as u32,
            sub_blob_bytes.len() as u32,
            &mut sub_blob_raw,
        )
    };
    let sub_blob = ComPtr(sub_blob_raw);
    assert_hresult(status, "IDxcUtils::CreateBlobFromBlob");
    assert!(!sub_blob.0.is_null(), "CreateBlobFromBlob returned null");
    unsafe { assert_blob_contents(sub_blob.0, sub_blob_bytes) };

    let file_contents = "DXC LoadFile ✓\r\n".as_bytes();
    let temp_file = TempFile::new(file_contents);

    // IDxcUtils::LoadFile is slot 7 in dxcapi.h:
    // HRESULT(LPCWSTR, UINT32* codePage, IDxcBlobEncoding**).
    type LoadFile =
        unsafe extern "system" fn(*mut c_void, *const u16, *mut u32, *mut *mut c_void) -> i32;
    let load_file: LoadFile = unsafe { method(utils.0, 7) };
    let file_name = wide(temp_file.path.as_os_str());
    let mut code_page = DXC_CP_UTF8;
    let mut loaded_raw = ptr::null_mut();
    let status = unsafe { load_file(utils.0, file_name.as_ptr(), &mut code_page, &mut loaded_raw) };
    let loaded_blob = ComPtr(loaded_raw);
    assert_hresult(status, "IDxcUtils::LoadFile");
    assert!(!loaded_blob.0.is_null(), "LoadFile returned a null blob");
    assert_eq!(
        code_page, DXC_CP_UTF8,
        "LoadFile changed the requested code page"
    );

    unsafe {
        assert_encoding(loaded_blob.0, DXC_CP_UTF8);
        assert_blob_contents(loaded_blob.0, file_contents);
    }
}
