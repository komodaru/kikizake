//! Smoke test for the legacy IDxcCompiler2::CompileWithDebug interface.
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

// CLSIDs and IIDs from Microsoft's dxcapi.h.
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
const CLSID_DXC_COMPILER: Guid = Guid {
    data1: 0x73e2_2d93,
    data2: 0xe6ce,
    data3: 0x47f3,
    data4: [0xb5, 0xbf, 0xf0, 0x66, 0x4f, 0x39, 0xc1, 0xb0],
};
const IID_IDXC_COMPILER2: Guid = Guid {
    data1: 0xa005_a9d9,
    data2: 0xb8bb,
    data3: 0x4594,
    data4: [0xb5, 0xc9, 0x0e, 0x63, 0x3b, 0xec, 0x4d, 0x37],
};

#[repr(C)]
struct DxcDefine {
    name: *const u16,
    value: *const u16,
}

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
    create_instance: unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32,
    class_id: &Guid,
    interface_id: &Guid,
    operation: &str,
) -> ComPtr {
    let mut raw = ptr::null_mut();
    let status = unsafe { create_instance(class_id, interface_id, &mut raw) };
    let instance = ComPtr(raw);
    assert_hresult(status, operation);
    assert!(
        !instance.0.is_null(),
        "{operation} returned a null interface"
    );
    instance
}

unsafe fn create_source_blob(utils: *mut c_void, source: &[u8]) -> ComPtr {
    // IDxcUtils::CreateBlob is vtable slot 6 after IUnknown.
    type CreateBlob =
        unsafe extern "system" fn(*mut c_void, *const c_void, u32, u32, *mut *mut c_void) -> i32;
    let create_blob: CreateBlob = unsafe { method(utils, 6) };
    let mut raw = ptr::null_mut();
    let status = unsafe {
        create_blob(
            utils,
            source.as_ptr().cast(),
            source.len() as u32,
            65001, // DXC_CP_UTF8
            &mut raw,
        )
    };
    let blob = ComPtr(raw);
    assert_hresult(status, "IDxcUtils::CreateBlob");
    assert!(!blob.0.is_null(), "CreateBlob returned a null source blob");
    blob
}

unsafe fn assert_successful_compile_result(result: &ComPtr, operation: &str) {
    // IDxcOperationResult::GetStatus/GetResult are slots 3 and 4.
    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    type GetResult = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;

    let get_status: GetStatus = unsafe { method(result.0, 3) };
    let mut operation_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(result.0, &mut operation_status) },
        &format!("{operation}::GetStatus"),
    );
    assert_eq!(operation_status, 0, "DXC compilation did not succeed");

    let get_result: GetResult = unsafe { method(result.0, 4) };
    let mut object_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_result(result.0, &mut object_raw) },
        &format!("{operation}::GetResult"),
    );
    let object = ComPtr(object_raw);
    assert!(
        !object.0.is_null(),
        "CompileWithDebug returned no object blob"
    );

    // IDxcBlob::GetBufferPointer/GetBufferSize are slots 3 and 4.
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_pointer: GetBufferPointer = unsafe { method(object.0, 3) };
    let get_size: GetBufferSize = unsafe { method(object.0, 4) };
    assert!(
        !unsafe { get_pointer(object.0) }.is_null(),
        "CompileWithDebug returned an object blob with a null buffer"
    );
    assert!(
        unsafe { get_size(object.0) } > 0,
        "CompileWithDebug returned an empty object blob"
    );
}

#[test]
fn dxc_compiler2_compile_with_debug_returns_successful_object_and_name() {
    let module = unsafe { LoadLibraryW(wide("dxcompiler.dll").as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC CompileWithDebug test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC CompileWithDebug test: DxcCreateInstance is unavailable");
        return;
    }
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };

    // Create each interface through the same documented DXC factory.
    let utils = unsafe {
        create_com_instance(
            create_instance,
            &CLSID_DXC_UTILS,
            &IID_IDXC_UTILS,
            "DxcCreateInstance(IDxcUtils)",
        )
    };

    let source = b"float4 main() : SV_Target { return float4(0.25, 0.5, 0.75, 1.0); }\n";
    let source_blob = unsafe { create_source_blob(utils.0, source) };
    let compiler = unsafe {
        create_com_instance(
            create_instance,
            &CLSID_DXC_COMPILER,
            &IID_IDXC_COMPILER2,
            "DxcCreateInstance(IDxcCompiler2)",
        )
    };

    let source_name = wide("minimal.hlsl");
    let entry_point = wide("main");
    let target_profile = wide("ps_6_0");
    let mut result_raw = ptr::null_mut();
    let mut debug_name_raw = ptr::null_mut();
    let mut debug_blob_raw = ptr::null_mut();

    // IDxcCompiler2::CompileWithDebug is slot 6: IUnknown (3 slots),
    // IDxcCompiler (3 methods), then CompileWithDebug.  Its parameters match
    // dxcapi.h; the entry point/target profile are the legacy -E/-T inputs.
    type CompileWithDebug = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *const u16,
        *const u16,
        *const u16,
        *const *const u16,
        u32,
        *const DxcDefine,
        u32,
        *mut c_void,
        *mut *mut c_void,
        *mut *mut u16,
        *mut *mut c_void,
    ) -> i32;
    let compile_with_debug: CompileWithDebug = unsafe { method(compiler.0, 6) };
    let status = unsafe {
        compile_with_debug(
            compiler.0,
            source_blob.0,
            source_name.as_ptr(),
            entry_point.as_ptr(),
            target_profile.as_ptr(),
            ptr::null(),
            0,
            ptr::null(),
            0,
            ptr::null_mut(),
            &mut result_raw,
            &mut debug_name_raw,
            &mut debug_blob_raw,
        )
    };
    let result = ComPtr(result_raw);
    let _debug_name = TaskMem(debug_name_raw.cast());
    let _debug_blob = ComPtr(debug_blob_raw);
    assert_hresult(status, "IDxcCompiler2::CompileWithDebug");
    assert!(
        !result.0.is_null(),
        "CompileWithDebug returned a null result"
    );
    unsafe { assert_successful_compile_result(&result, "IDxcOperationResult") };

    // dxcapi.h specifies that this suggested name is optional and, when
    // returned, is a CoTaskMemFree-owned NUL-terminated string. Validate its
    // shape without depending on a compiler-generated filename.
    if !debug_name_raw.is_null() {
        let mut length = 0;
        while length < 32_768 && unsafe { *debug_name_raw.add(length) } != 0 {
            length += 1;
        }
        assert!(length > 0, "CompileWithDebug returned an empty debug name");
        assert!(
            length < 32_768,
            "CompileWithDebug returned an unterminated debug name"
        );
        let debug_name = unsafe { std::slice::from_raw_parts(debug_name_raw, length) };
        assert!(
            String::from_utf16(debug_name).is_ok(),
            "CompileWithDebug returned an invalid UTF-16 debug name"
        );
    }

    // The debug-name output is optional; NULL is a valid way to decline it.
    let mut optional_result_raw = ptr::null_mut();
    let optional_status = unsafe {
        compile_with_debug(
            compiler.0,
            source_blob.0,
            source_name.as_ptr(),
            entry_point.as_ptr(),
            target_profile.as_ptr(),
            ptr::null(),
            0,
            ptr::null(),
            0,
            ptr::null_mut(),
            &mut optional_result_raw,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    let optional_result = ComPtr(optional_result_raw);
    assert_hresult(
        optional_status,
        "CompileWithDebug without optional debug outputs",
    );
    assert!(
        !optional_result.0.is_null(),
        "CompileWithDebug returned a null result when optional outputs were omitted"
    );
    unsafe { assert_successful_compile_result(&optional_result, "IDxcOperationResult") };
}
