//! Exercises DXC's default file-based include handler.
//!
//! DXC is loaded dynamically so this test remains buildable on Windows systems
//! that do not have the optional compiler runtime installed.

#![cfg(windows)]

use std::{
    ffi::{OsStr, c_char, c_void},
    fs::{self, OpenOptions},
    io::Write,
    mem::transmute_copy,
    os::windows::ffi::OsStrExt,
    path::PathBuf,
    ptr,
    sync::atomic::{AtomicUsize, Ordering},
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// Values from dxcapi.h.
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

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // COM interfaces are dropped before the module is unloaded.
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

struct TemporaryInclude(PathBuf);

impl TemporaryInclude {
    fn create(contents: &[u8]) -> Self {
        static NEXT_FILE: AtomicUsize = AtomicUsize::new(0);

        let directory = std::env::temp_dir();
        for _ in 0..100 {
            let serial = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
            let path = directory.join(format!(
                "kikizake-dxc-include-{}-{serial}.hlsl",
                std::process::id()
            ));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    let temporary = Self(path);
                    if let Err(error) = file.write_all(contents) {
                        drop(file);
                        drop(temporary);
                        panic!("write temporary DXC include file: {error}");
                    }
                    drop(file);
                    return temporary;
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create temporary DXC include file: {error}"),
            }
        }
        panic!("could not allocate a unique temporary DXC include filename");
    }

    fn absolute_path(&self) -> PathBuf {
        match fs::canonicalize(&self.0) {
            Ok(path) => path,
            Err(error) => panic!("canonicalize temporary DXC include file: {error}"),
        }
    }
}

impl Drop for TemporaryInclude {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

unsafe fn method<T: Copy>(this: *mut c_void, index: usize) -> T {
    let vtable = unsafe { *(this as *mut *mut *mut c_void) };
    unsafe { transmute_copy(&*vtable.add(index)) }
}

fn wide(value: &OsStr) -> Vec<u16> {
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
        "DxcCreateInstance returned a null IDxcUtils"
    );
    utils
}

unsafe fn assert_blob_contents(blob: *mut c_void, expected: &[u8]) {
    // IDxcBlob::GetBufferPointer/GetBufferSize are slots 3 and 4.
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_pointer: GetBufferPointer = unsafe { method(blob, 3) };
    let get_size: GetBufferSize = unsafe { method(blob, 4) };
    let pointer = unsafe { get_pointer(blob) };
    let size = unsafe { get_size(blob) };
    assert_eq!(size, expected.len(), "include blob buffer size differs");
    assert!(!pointer.is_null(), "include blob has a null buffer pointer");
    let actual = unsafe { std::slice::from_raw_parts(pointer.cast::<u8>(), size) };
    assert_eq!(actual, expected, "include blob bytes differ");
}

#[test]
fn dxc_default_include_handler_loads_absolute_utf8_file() {
    const CONTENTS: &str = "DXC include ✓ — café\n";

    let dll_name = wide(OsStr::new("dxcompiler.dll"));
    let module = unsafe { LoadLibraryW(dll_name.as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC include test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    // Declare the file guard before COM objects so the handler/blob and utils
    // are released before the include file is removed.
    let include_file = TemporaryInclude::create(CONTENTS.as_bytes());
    let absolute_path = include_file.absolute_path();
    let utils = unsafe { create_utils(module) };

    // IDxcUtils::CreateDefaultIncludeHandler is slot 9 in dxcapi.h.
    type CreateDefaultIncludeHandler =
        unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let create_handler: CreateDefaultIncludeHandler = unsafe { method(utils.0, 9) };
    let mut handler_raw = ptr::null_mut();
    let status = unsafe { create_handler(utils.0, &mut handler_raw) };
    let handler = ComPtr(handler_raw);
    assert_hresult(status, "IDxcUtils::CreateDefaultIncludeHandler");
    assert!(
        !handler.0.is_null(),
        "CreateDefaultIncludeHandler returned a null handler"
    );

    // IDxcIncludeHandler::LoadSource is slot 3 in dxcapi.h.
    type LoadSource = unsafe extern "system" fn(*mut c_void, *const u16, *mut *mut c_void) -> i32;
    let load_source: LoadSource = unsafe { method(handler.0, 3) };
    let wide_path = wide(absolute_path.as_os_str());
    let mut include_raw = ptr::null_mut();
    let status = unsafe { load_source(handler.0, wide_path.as_ptr(), &mut include_raw) };
    let include_blob = ComPtr(include_raw);
    assert_hresult(status, "IDxcIncludeHandler::LoadSource");
    assert!(
        !include_blob.0.is_null(),
        "LoadSource returned a null include blob"
    );
    unsafe { assert_blob_contents(include_blob.0, CONTENTS.as_bytes()) };
}
