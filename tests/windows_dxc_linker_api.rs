//! Exercises the IDxcLinker RegisterLibrary and Link methods from dxcapi.h.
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

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// CLSIDs and IIDs are from Microsoft's dxcapi.h.
const CLSID_DXC_COMPILER: Guid = Guid {
    data1: 0x73e2_2d93,
    data2: 0xe6ce,
    data3: 0x47f3,
    data4: [0xb5, 0xbf, 0xf0, 0x66, 0x4f, 0x39, 0xc1, 0xb0],
};
const IID_IDXC_COMPILER3: Guid = Guid {
    data1: 0x228b_4687,
    data2: 0x5a6a,
    data3: 0x4730,
    data4: [0x90, 0x0c, 0x97, 0x02, 0xb2, 0x20, 0x3f, 0x54],
};
const IID_IDXC_RESULT: Guid = Guid {
    data1: 0x5834_6cda,
    data2: 0xdde7,
    data3: 0x4497,
    data4: [0x94, 0x61, 0x6f, 0x87, 0xaf, 0x5e, 0x06, 0x59],
};
const CLSID_DXC_LINKER: Guid = Guid {
    data1: 0xef6a_8087,
    data2: 0xb0ea,
    data3: 0x4d56,
    data4: [0x9e, 0x45, 0xd0, 0x7e, 0x1a, 0x8b, 0x78, 0x06],
};
const IID_IDXC_LINKER: Guid = Guid {
    data1: 0xf1b5_be2a,
    data2: 0x62dd,
    data3: 0x4327,
    data4: [0xa1, 0xc2, 0x42, 0xac, 0x1e, 0x1e, 0x78, 0xe6],
};

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // All COM interfaces are released before unloading the DLL.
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
struct DxcBuffer {
    ptr: *const c_void,
    size: u64,
    encoding: u32,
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

unsafe fn create_com_instance(
    create: unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32,
    class_id: &Guid,
    interface_id: &Guid,
    operation: &str,
) -> ComPtr {
    let mut raw = ptr::null_mut();
    let status = unsafe { create(class_id, interface_id, &mut raw) };
    let interface = ComPtr(raw);
    assert_hresult(status, operation);
    assert!(!raw.is_null(), "{operation} returned a null interface");
    interface
}

unsafe fn get_result_blob(operation_result: *mut c_void, context: &str) -> ComPtr {
    // IDxcOperationResult::GetResult is vtable slot 4 after IUnknown.
    type GetResult = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let get_result: GetResult = unsafe { method(operation_result, 4) };
    let mut blob_raw = ptr::null_mut();
    let status = unsafe { get_result(operation_result, &mut blob_raw) };
    let blob = ComPtr(blob_raw);
    assert_hresult(
        status,
        &format!("IDxcOperationResult::GetResult({context})"),
    );
    assert!(!blob_raw.is_null(), "{context} returned no output blob");
    blob
}

unsafe fn assert_container_blob(blob: *mut c_void, context: &str) {
    // IDxcBlob::GetBufferPointer/GetBufferSize are vtable slots 3 and 4.
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_buffer_pointer: GetBufferPointer = unsafe { method(blob, 3) };
    let get_buffer_size: GetBufferSize = unsafe { method(blob, 4) };
    let pointer = unsafe { get_buffer_pointer(blob) };
    let size = unsafe { get_buffer_size(blob) };
    assert!(size >= 4, "{context} is too small for a DXIL container");
    assert!(!pointer.is_null(), "{context} has a null data pointer");
    let magic = unsafe { std::slice::from_raw_parts(pointer.cast::<u8>(), 4) };
    assert_eq!(magic, b"DXBC", "{context} is not a DXIL container");
}

#[test]
fn dxc_linker_register_library_and_link() {
    let dll_name = wide("dxcompiler.dll");
    let module = unsafe { LoadLibraryW(dll_name.as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC linker test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC linker test: DxcCreateInstance export is unavailable");
        return;
    }
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };

    let compiler = unsafe {
        create_com_instance(
            create_instance,
            &CLSID_DXC_COMPILER,
            &IID_IDXC_COMPILER3,
            "DxcCreateInstance(IDxcCompiler3)",
        )
    };

    // A tiny pixel entry point compiled as a library is sufficient input to
    // exercise registration and linking without relying on exact DXIL bytes.
    let source =
        b"[shader(\"pixel\")] float4 main() : SV_Target { return float4(0.25, 0.5, 0.75, 1.0); }\n";
    let buffer = DxcBuffer {
        ptr: source.as_ptr().cast(),
        size: source.len() as u64,
        encoding: 65001, // DXC_CP_UTF8
    };
    let compile_args = [wide("-T"), wide("lib_6_3")];
    let compile_arg_ptrs: Vec<*const u16> = compile_args.iter().map(|arg| arg.as_ptr()).collect();

    // IDxcCompiler3::Compile is vtable slot 3; its signature is from dxcapi.h.
    type Compile = unsafe extern "system" fn(
        *mut c_void,
        *const DxcBuffer,
        *const *const u16,
        u32,
        *mut c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    let compile: Compile = unsafe { method(compiler.0, 3) };
    let mut compile_result_raw = ptr::null_mut();
    let compile_status = unsafe {
        compile(
            compiler.0,
            &buffer,
            compile_arg_ptrs.as_ptr(),
            compile_arg_ptrs.len() as u32,
            ptr::null_mut(),
            &IID_IDXC_RESULT,
            &mut compile_result_raw,
        )
    };
    let compile_result = ComPtr(compile_result_raw);
    assert_hresult(compile_status, "IDxcCompiler3::Compile(library)");
    assert!(
        !compile_result_raw.is_null(),
        "library compilation returned a null result"
    );

    // IDxcOperationResult::GetStatus is vtable slot 3.
    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    let get_status: GetStatus = unsafe { method(compile_result.0, 3) };
    let mut compile_operation_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(compile_result.0, &mut compile_operation_status) },
        "IDxcOperationResult::GetStatus(Compile)",
    );
    assert_eq!(
        compile_operation_status, 0,
        "DXC reported an unsuccessful library compilation"
    );
    let library_blob = unsafe { get_result_blob(compile_result.0, "Compile") };
    unsafe { assert_container_blob(library_blob.0, "compiled library") };

    let linker = unsafe {
        create_com_instance(
            create_instance,
            &CLSID_DXC_LINKER,
            &IID_IDXC_LINKER,
            "DxcCreateInstance(IDxcLinker)",
        )
    };

    let library_name = wide("linker_smoke_library");
    // IDxcLinker::RegisterLibrary is vtable slot 3 after IUnknown.
    type RegisterLibrary = unsafe extern "system" fn(*mut c_void, *const u16, *mut c_void) -> i32;
    let register_library: RegisterLibrary = unsafe { method(linker.0, 3) };
    assert_hresult(
        unsafe { register_library(linker.0, library_name.as_ptr(), library_blob.0) },
        "IDxcLinker::RegisterLibrary",
    );

    let entry_point = wide("main");
    let target_profile = wide("ps_6_0");
    let library_names = [library_name.as_ptr()];
    // IDxcLinker::Link is vtable slot 4; the parameter types follow dxcapi.h.
    type Link = unsafe extern "system" fn(
        *mut c_void,
        *const u16,
        *const u16,
        *const *const u16,
        u32,
        *const *const u16,
        u32,
        *mut *mut c_void,
    ) -> i32;
    let link: Link = unsafe { method(linker.0, 4) };
    let mut link_result_raw = ptr::null_mut();
    assert_hresult(
        unsafe {
            link(
                linker.0,
                entry_point.as_ptr(),
                target_profile.as_ptr(),
                library_names.as_ptr(),
                library_names.len() as u32,
                ptr::null(),
                0,
                &mut link_result_raw,
            )
        },
        "IDxcLinker::Link",
    );
    let link_result = ComPtr(link_result_raw);
    assert!(!link_result_raw.is_null(), "Link returned a null result");

    let mut link_operation_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(link_result.0, &mut link_operation_status) },
        "IDxcOperationResult::GetStatus(Link)",
    );
    assert_eq!(
        link_operation_status, 0,
        "DXC reported an unsuccessful link operation"
    );
    let linked_blob = unsafe { get_result_blob(link_result.0, "Link") };
    unsafe { assert_container_blob(linked_blob.0, "linked shader") };
}
