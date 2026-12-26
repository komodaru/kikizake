//! Tests IDxcOperationResult::GetErrorBuffer with a failed DXC compilation.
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

// CLSID and IIDs from Microsoft's dxcapi.h.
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
const IID_IDXC_OPERATION_RESULT: Guid = Guid {
    data1: 0xcedb_484a,
    data2: 0xd4e9,
    data3: 0x445a,
    data4: [0xb9, 0x91, 0xca, 0x21, 0xca, 0x15, 0x7d, 0xc2],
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

#[test]
fn dxc_operation_result_returns_diagnostics_for_invalid_hlsl() {
    let module = unsafe { LoadLibraryW(wide("dxcompiler.dll").as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC diagnostics test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC diagnostics test: DxcCreateInstance export is unavailable");
        return;
    }
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };

    let mut compiler_raw = ptr::null_mut();
    let status =
        unsafe { create_instance(&CLSID_DXC_COMPILER, &IID_IDXC_COMPILER3, &mut compiler_raw) };
    let compiler = ComPtr(compiler_raw);
    assert_hresult(status, "DxcCreateInstance(IDxcCompiler3)");
    assert!(
        !compiler_raw.is_null(),
        "DxcCreateInstance(IDxcCompiler3) returned null"
    );

    let source = b"float4 main() : SV_Target { return float4(0.0, ; }\n";
    let source_buffer = DxcBuffer {
        ptr: source.as_ptr().cast(),
        size: source.len() as u64,
        encoding: 65001, // DXC_CP_UTF8
    };
    let args = [wide("-E"), wide("main"), wide("-T"), wide("ps_6_0")];
    let arg_ptrs: Vec<*const u16> = args.iter().map(|arg| arg.as_ptr()).collect();

    // IDxcCompiler3::Compile is slot 3 after IUnknown. The signature and
    // result IID are from dxcapi.h; Compile returns an IDxcResult interface.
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
    let mut result_raw = ptr::null_mut();
    let status = unsafe {
        compile(
            compiler.0,
            &source_buffer,
            arg_ptrs.as_ptr(),
            arg_ptrs.len() as u32,
            ptr::null_mut(),
            &IID_IDXC_RESULT,
            &mut result_raw,
        )
    };
    let result = ComPtr(result_raw);
    assert_hresult(status, "IDxcCompiler3::Compile");
    assert!(!result_raw.is_null(), "Compile returned a null result");

    // IDxcResult inherits IDxcOperationResult. QueryInterface obtains the
    // exact base IID before calling its methods.
    // IUnknown::QueryInterface is slot 0.
    type QueryInterface =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    let query_interface: QueryInterface = unsafe { method(result.0, 0) };
    let mut operation_raw = ptr::null_mut();
    let status =
        unsafe { query_interface(result.0, &IID_IDXC_OPERATION_RESULT, &mut operation_raw) };
    let operation = ComPtr(operation_raw);
    assert_hresult(status, "IDxcResult::QueryInterface(IDxcOperationResult)");
    assert!(
        !operation_raw.is_null(),
        "QueryInterface(IDxcOperationResult) returned null"
    );

    // IDxcOperationResult::GetStatus/GetResult/GetErrorBuffer are slots 3, 4,
    // and 5 after IUnknown, respectively.
    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    let get_status: GetStatus = unsafe { method(operation.0, 3) };
    let mut compile_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(operation.0, &mut compile_status) },
        "IDxcOperationResult::GetStatus",
    );
    assert!(
        compile_status < 0,
        "invalid HLSL compilation unexpectedly succeeded: {compile_status:#x}"
    );

    type GetErrorBuffer = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let get_error_buffer: GetErrorBuffer = unsafe { method(operation.0, 5) };
    let mut errors_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_error_buffer(operation.0, &mut errors_raw) },
        "IDxcOperationResult::GetErrorBuffer",
    );
    let errors = ComPtr(errors_raw);
    assert!(
        !errors_raw.is_null(),
        "GetErrorBuffer returned no diagnostic blob"
    );

    // IDxcBlob::GetBufferSize is slot 4 and GetBufferPointer is slot 3.
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
    let get_buffer_size: GetBufferSize = unsafe { method(errors.0, 4) };
    let get_buffer_pointer: GetBufferPointer = unsafe { method(errors.0, 3) };
    let size = unsafe { get_buffer_size(errors.0) };
    assert!(size > 0, "GetErrorBuffer returned an empty diagnostic blob");
    assert!(
        !unsafe { get_buffer_pointer(errors.0) }.is_null(),
        "GetErrorBuffer returned a diagnostic blob with a null data pointer"
    );
}
