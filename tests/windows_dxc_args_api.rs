//! Tests the IDxcCompilerArgs argument-building COM API.
//!
//! DXC is loaded dynamically so the test remains buildable on Windows systems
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

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// Values from dxcapi.h: CLSID_DxcCompilerArgs and IDxcCompilerArgs UUID.
const CLSID_DXC_COMPILER_ARGS: Guid = Guid {
    data1: 0x3e56_ae82,
    data2: 0x224d,
    data3: 0x470f,
    data4: [0xa1, 0xa1, 0xfe, 0x30, 0x16, 0xee, 0x9f, 0x9d],
};
const IID_IDXC_COMPILER_ARGS: Guid = Guid {
    data1: 0x73ef_fe2a,
    data2: 0x70dc,
    data3: 0x45f8,
    data4: [0x96, 0x90, 0xef, 0xf6, 0x4c, 0x02, 0x42, 0x9d],
};

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // All COM interfaces are dropped before the module is unloaded.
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

#[repr(C)]
struct DxcDefine {
    name: *const u16,
    value: *const u16,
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

unsafe fn assert_arguments(args: *mut c_void, expected: &[&str]) {
    // IDxcCompilerArgs::GetArguments and GetCount are slots 3 and 4.
    type GetArguments = unsafe extern "system" fn(*mut c_void) -> *const *const u16;
    type GetCount = unsafe extern "system" fn(*mut c_void) -> u32;
    let get_arguments: GetArguments = unsafe { method(args, 3) };
    let get_count: GetCount = unsafe { method(args, 4) };

    let count = unsafe { get_count(args) } as usize;
    assert_eq!(count, expected.len(), "IDxcCompilerArgs::GetCount differs");
    if count == 0 {
        return;
    }

    let arguments = unsafe { get_arguments(args) };
    assert!(
        !arguments.is_null(),
        "IDxcCompilerArgs::GetArguments returned null for nonempty arguments"
    );
    let arguments = unsafe { std::slice::from_raw_parts(arguments, count) };
    let actual: Vec<String> = arguments
        .iter()
        .map(|&argument| {
            assert!(!argument.is_null(), "DXC returned a null argument");
            let mut length = 0;
            while length < 4096 && unsafe { *argument.add(length) } != 0 {
                length += 1;
            }
            assert!(length < 4096, "DXC argument was not NUL-terminated");
            String::from_utf16(unsafe { std::slice::from_raw_parts(argument, length) })
                .unwrap_or_else(|_| panic!("DXC returned an invalid UTF-16 argument"))
        })
        .collect();
    assert_eq!(
        actual, expected,
        "IDxcCompilerArgs argument order/values differ"
    );
}

#[test]
fn dxc_compiler_args_append_wide_utf8_and_define_arguments() {
    let dll_name = wide("dxcompiler.dll");
    let module = unsafe { LoadLibraryW(dll_name.as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC args test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC args test: DxcCreateInstance export is unavailable");
        return;
    }

    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };
    let mut raw = ptr::null_mut();
    let create_status =
        unsafe { create_instance(&CLSID_DXC_COMPILER_ARGS, &IID_IDXC_COMPILER_ARGS, &mut raw) };
    let args = ComPtr(raw);
    assert_hresult(create_status, "DxcCreateInstance(IDxcCompilerArgs)");
    assert!(
        !raw.is_null(),
        "DxcCreateInstance returned null IDxcCompilerArgs"
    );

    type AddArguments = unsafe extern "system" fn(*mut c_void, *const *const u16, u32) -> i32;
    // IDxcCompilerArgs::AddArguments is slot 5.
    let add_arguments: AddArguments = unsafe { method(args.0, 5) };
    let wide_args = [wide("-T"), wide("ps_6_0")];
    let wide_arg_ptrs: Vec<*const u16> = wide_args.iter().map(|arg| arg.as_ptr()).collect();
    let status =
        unsafe { add_arguments(args.0, wide_arg_ptrs.as_ptr(), wide_arg_ptrs.len() as u32) };
    assert_hresult(status, "IDxcCompilerArgs::AddArguments");
    unsafe { assert_arguments(args.0, &["-T", "ps_6_0"]) };

    type AddArgumentsUtf8 =
        unsafe extern "system" fn(*mut c_void, *const *const c_char, u32) -> i32;
    // IDxcCompilerArgs::AddArgumentsUTF8 is slot 6.
    let add_arguments_utf8: AddArgumentsUtf8 = unsafe { method(args.0, 6) };
    let utf8_args = ["-E", "main"];
    let utf8_storage: Vec<Vec<u8>> = utf8_args
        .iter()
        .map(|arg| arg.as_bytes().iter().copied().chain(Some(0)).collect())
        .collect();
    let utf8_arg_ptrs: Vec<*const c_char> =
        utf8_storage.iter().map(|arg| arg.as_ptr().cast()).collect();
    let status =
        unsafe { add_arguments_utf8(args.0, utf8_arg_ptrs.as_ptr(), utf8_arg_ptrs.len() as u32) };
    assert_hresult(status, "IDxcCompilerArgs::AddArgumentsUTF8");
    unsafe { assert_arguments(args.0, &["-T", "ps_6_0", "-E", "main"]) };

    type AddDefines = unsafe extern "system" fn(*mut c_void, *const DxcDefine, u32) -> i32;
    // IDxcCompilerArgs::AddDefines is slot 7.
    let add_defines: AddDefines = unsafe { method(args.0, 7) };
    let define_name = wide("KZ_TEST");
    let define_value = wide("value");
    let defines = [DxcDefine {
        name: define_name.as_ptr(),
        value: define_value.as_ptr(),
    }];
    let status = unsafe { add_defines(args.0, defines.as_ptr(), defines.len() as u32) };
    assert_hresult(status, "IDxcCompilerArgs::AddDefines");
    unsafe {
        assert_arguments(
            args.0,
            &["-T", "ps_6_0", "-E", "main", "-D", "KZ_TEST=value"],
        )
    };
}
