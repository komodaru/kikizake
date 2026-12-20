//! Exercises IDxcVersionInfo3::GetCustomVersionString.
//!
//! DXC is loaded dynamically so this test remains buildable on Windows systems
//! that do not have the optional compiler runtime installed.

#![cfg(windows)]

use std::{
    ffi::{CStr, c_char, c_void},
    mem::transmute_copy,
    os::windows::ffi::OsStrExt,
    ptr,
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoTaskMemFree(memory: *mut c_void);
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const CLSID_DXC_COMPILER: Guid = Guid {
    data1: 0x73e2_2d93,
    data2: 0xe6ce,
    data3: 0x47f3,
    data4: [0xb5, 0xbf, 0xf0, 0x66, 0x4f, 0x39, 0xc1, 0xb0],
};

// IDxcVersionInfo3 UUID from Microsoft's dxcapi.h.
const IID_IDXC_VERSION_INFO3: Guid = Guid {
    data1: 0x5e13_e843,
    data2: 0x9d25,
    data3: 0x473c,
    data4: [0x9a, 0xd2, 0x03, 0xb2, 0xd0, 0xb4, 0x4b, 0x1e],
};

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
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
                let vtable = *(self.0 as *mut *mut *mut c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute_copy(&*vtable.add(2));
                release(self.0);
            }
        }
    }
}

struct TaskMem(*mut c_void);

impl Drop for TaskMem {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CoTaskMemFree(self.0);
            }
        }
    }
}

fn wide(value: &str) -> Vec<u16> {
    std::ffi::OsStr::new(value)
        .encode_wide()
        .chain(Some(0))
        .collect()
}

#[test]
fn dxc_version_info3_returns_a_custom_version_string() {
    let module = unsafe { LoadLibraryW(wide("dxcompiler.dll").as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC version-info test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC version-info test: DxcCreateInstance export is unavailable");
        return;
    }

    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };
    let mut raw = ptr::null_mut();
    let status = unsafe { create_instance(&CLSID_DXC_COMPILER, &IID_IDXC_VERSION_INFO3, &mut raw) };
    let version_info = ComPtr(raw);
    assert!(
        status >= 0,
        "DxcCreateInstance(IDxcVersionInfo3) failed: {status:#x}"
    );
    assert!(
        !raw.is_null(),
        "DxcCreateInstance returned a null interface"
    );

    // IDxcVersionInfo3 derives directly from IUnknown; its first method is
    // GetCustomVersionString at slot 3.
    type GetCustomVersionString = unsafe extern "system" fn(*mut c_void, *mut *mut c_char) -> i32;
    let vtable = unsafe { *(version_info.0 as *mut *mut *mut c_void) };
    let get_custom_version_string: GetCustomVersionString =
        unsafe { transmute_copy(&*vtable.add(3)) };
    let mut version_raw = ptr::null_mut();
    let status = unsafe { get_custom_version_string(version_info.0, &mut version_raw) };
    let _version = TaskMem(version_raw.cast());
    assert!(
        status >= 0,
        "IDxcVersionInfo3::GetCustomVersionString failed: {status:#x}"
    );
    assert!(
        !version_raw.is_null(),
        "GetCustomVersionString returned a null string"
    );
    let version_text = unsafe { CStr::from_ptr(version_raw) }
        .to_str()
        .expect("custom DXC version string is not UTF-8");
    assert!(
        !version_text.is_empty(),
        "GetCustomVersionString returned an empty string"
    );
}
