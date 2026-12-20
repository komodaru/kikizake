//! Smoke tests for DXC version information interfaces.
//!
//! DXC is loaded dynamically so this test remains buildable on Windows systems
//! that do not have the optional compiler runtime installed.

#![cfg(windows)]

use std::{
    ffi::{c_char, c_void},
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

// CLSID_DxcCompiler and interface IIDs from Microsoft's dxcapi.h.
const CLSID_DXC_COMPILER: Guid = Guid {
    data1: 0x73e2_2d93,
    data2: 0xe6ce,
    data3: 0x47f3,
    data4: [0xb5, 0xbf, 0xf0, 0x66, 0x4f, 0x39, 0xc1, 0xb0],
};
const IID_IDXC_VERSION_INFO: Guid = Guid {
    data1: 0xb04f_5b50,
    data2: 0x2059,
    data3: 0x4f12,
    data4: [0xa8, 0xff, 0xa1, 0xe0, 0xcd, 0xe1, 0xcc, 0x7e],
};
const IID_IDXC_VERSION_INFO2: Guid = Guid {
    data1: 0xfb69_04c4,
    data2: 0x42f0,
    data3: 0x4b62,
    data4: [0x9c, 0x46, 0x98, 0x3a, 0xf7, 0xda, 0x7c, 0x83],
};

const E_NOINTERFACE: i32 = 0x8000_4002u32 as i32;
const DXC_VERSION_FLAGS_MASK: u32 = 0x3; // Debug | Internal, per dxcapi.h.
const MAX_REASONABLE_VERSION_COMPONENT: u32 = 1_000_000;
const MAX_REASONABLE_COMMIT_COUNT: u32 = 10_000_000;
const MAX_COMMIT_HASH_BYTES: usize = 256;

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // COM interfaces and returned allocations are dropped first.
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

struct CoTaskMemString(*mut c_char);

impl Drop for CoTaskMemString {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CoTaskMemFree(self.0.cast());
            }
        }
    }
}

unsafe fn method<T: Copy>(this: *mut c_void, index: usize) -> T {
    let vtable = unsafe { *(this as *mut *mut *mut c_void) };
    unsafe { transmute_copy(&*vtable.add(index)) }
}

fn wide(value: &str) -> Vec<u16> {
    std::ffi::OsStr::new(value)
        .encode_wide()
        .chain(Some(0))
        .collect()
}

fn assert_hresult(status: i32, operation: &str) {
    assert!(status >= 0, "{operation} failed: {status:#x}");
}

unsafe fn create_version_interface(
    create_instance: unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32,
    interface_id: &Guid,
    interface_name: &str,
) -> Result<ComPtr, i32> {
    let mut raw = ptr::null_mut();
    let status = unsafe { create_instance(&CLSID_DXC_COMPILER, interface_id, &mut raw) };
    let interface = ComPtr(raw);
    if status == E_NOINTERFACE {
        return Err(status);
    }
    assert_hresult(status, &format!("DxcCreateInstance({interface_name})"));
    assert!(
        !raw.is_null(),
        "DxcCreateInstance({interface_name}) returned a null interface"
    );
    Ok(interface)
}

unsafe fn assert_version_and_flags(interface: *mut c_void, interface_name: &str) {
    // IDxcVersionInfo::GetVersion and GetFlags are slots 3 and 4.
    type GetVersion = unsafe extern "system" fn(*mut c_void, *mut u32, *mut u32) -> i32;
    type GetFlags = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
    let get_version: GetVersion = unsafe { method(interface, 3) };
    let get_flags: GetFlags = unsafe { method(interface, 4) };

    let mut major = u32::MAX;
    let mut minor = u32::MAX;
    assert_hresult(
        unsafe { get_version(interface, &mut major, &mut minor) },
        &format!("{interface_name}::GetVersion"),
    );
    assert!(
        major > 0 && major < MAX_REASONABLE_VERSION_COMPONENT,
        "{interface_name} returned an implausible major version: {major}"
    );
    assert!(
        minor < MAX_REASONABLE_VERSION_COMPONENT,
        "{interface_name} returned an implausible minor version: {minor}"
    );

    let mut flags = u32::MAX;
    assert_hresult(
        unsafe { get_flags(interface, &mut flags) },
        &format!("{interface_name}::GetFlags"),
    );
    assert_eq!(
        flags & !DXC_VERSION_FLAGS_MASK,
        0,
        "{interface_name} returned undocumented version flags: {flags:#x}"
    );
    eprintln!("{interface_name}: version {major}.{minor}, flags {flags:#x}");
}

#[test]
fn dxc_version_info_interfaces_report_sane_metadata() {
    let module = unsafe { LoadLibraryW(wide("dxcompiler.dll").as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC version test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC version test: DxcCreateInstance export is unavailable");
        return;
    }
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };

    let version_info = match unsafe {
        create_version_interface(create_instance, &IID_IDXC_VERSION_INFO, "IDxcVersionInfo")
    } {
        Ok(interface) => interface,
        Err(E_NOINTERFACE) => {
            eprintln!("skipping DXC version test: IDxcVersionInfo is unavailable");
            return;
        }
        Err(status) => unreachable!("unexpected interface status: {status:#x}"),
    };
    unsafe { assert_version_and_flags(version_info.0, "IDxcVersionInfo") };

    let version_info2 = match unsafe {
        create_version_interface(create_instance, &IID_IDXC_VERSION_INFO2, "IDxcVersionInfo2")
    } {
        Ok(interface) => interface,
        Err(E_NOINTERFACE) => {
            eprintln!("IDxcVersionInfo2 is unavailable; tested IDxcVersionInfo only");
            return;
        }
        Err(status) => unreachable!("unexpected interface status: {status:#x}"),
    };
    unsafe { assert_version_and_flags(version_info2.0, "IDxcVersionInfo2") };

    // IDxcVersionInfo2::GetCommitInfo follows inherited GetVersion/GetFlags,
    // at vtable slot 5. dxcapi.h specifies CoTaskMemFree for the returned hash.
    type GetCommitInfo = unsafe extern "system" fn(*mut c_void, *mut u32, *mut *mut c_char) -> i32;
    let get_commit_info: GetCommitInfo = unsafe { method(version_info2.0, 5) };
    let mut commit_count = u32::MAX;
    let mut hash_raw = ptr::null_mut();
    let status = unsafe { get_commit_info(version_info2.0, &mut commit_count, &mut hash_raw) };
    let hash = CoTaskMemString(hash_raw);
    assert_hresult(status, "IDxcVersionInfo2::GetCommitInfo");
    assert!(
        commit_count > 0 && commit_count < MAX_REASONABLE_COMMIT_COUNT,
        "DXC returned an implausible commit count: {commit_count}"
    );
    assert!(
        !hash_raw.is_null(),
        "GetCommitInfo returned a null commit hash"
    );

    let mut hash_bytes = Vec::with_capacity(64);
    let mut terminated = false;
    for index in 0..MAX_COMMIT_HASH_BYTES {
        let byte = unsafe { hash.0.cast::<u8>().add(index).read() };
        if byte == 0 {
            terminated = true;
            break;
        }
        hash_bytes.push(byte);
    }
    assert!(
        terminated,
        "GetCommitInfo commit hash is not NUL-terminated within 256 bytes"
    );
    let hash_len = hash_bytes.len();
    assert!(
        (7..MAX_COMMIT_HASH_BYTES).contains(&hash_len),
        "DXC returned a commit hash with an implausible length: {hash_len}"
    );
    assert!(
        hash_bytes.iter().all(u8::is_ascii_hexdigit),
        "DXC commit hash contains non-hexadecimal bytes"
    );
    eprintln!(
        "IDxcVersionInfo2: {commit_count} commits, latest commit {}",
        String::from_utf8_lossy(&hash_bytes)
    );
}
