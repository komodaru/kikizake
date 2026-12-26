//! Exercises the legacy IDxcCompiler COM methods documented by dxcapi.h.
//!
//! DXC is loaded dynamically so this test remains buildable on Windows systems
//! that do not have the optional compiler runtime installed.

#![cfg(windows)]

use std::{
    ffi::{c_char, c_void},
    mem::transmute_copy,
    os::windows::ffi::OsStrExt,
    ptr,
    sync::atomic::{AtomicU32, Ordering},
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// CLSID_DxcCompiler, IID_IDxcCompiler, IID_IDxcBlob, and IID_IUnknown
// are the values declared in Microsoft's dxcapi.h / unknwn.h.
const CLSID_DXC_COMPILER: Guid = Guid {
    data1: 0x73e2_2d93,
    data2: 0xe6ce,
    data3: 0x47f3,
    data4: [0xb5, 0xbf, 0xf0, 0x66, 0x4f, 0x39, 0xc1, 0xb0],
};
const IID_IDXC_COMPILER: Guid = Guid {
    data1: 0x8c21_0bf3,
    data2: 0x011f,
    data3: 0x4422,
    data4: [0x8d, 0x70, 0x6f, 0x9a, 0xcb, 0x8d, 0xb6, 0x17],
};
const IID_IDXC_BLOB: Guid = Guid {
    data1: 0x8ba5_fb08,
    data2: 0x5195,
    data3: 0x40e2,
    data4: [0xac, 0x58, 0x0d, 0x98, 0x9c, 0x3a, 0x01, 0x02],
};
const IID_IUNKNOWN: Guid = Guid {
    data1: 0,
    data2: 0,
    data3: 0,
    data4: [0xc0, 0, 0, 0, 0, 0, 0, 0x46],
};

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // All COM interfaces are released before unloading their DLL.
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

type QueryInterface = unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
type AddRef = unsafe extern "system" fn(*mut c_void) -> u32;
type Release = unsafe extern "system" fn(*mut c_void) -> u32;
type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;

#[repr(C)]
struct BlobVTable {
    query_interface: QueryInterface,
    add_ref: AddRef,
    release: Release,
    get_buffer_pointer: GetBufferPointer,
    get_buffer_size: GetBufferSize,
}

#[repr(C)]
struct SourceBlob {
    vtable: *const BlobVTable,
    references: AtomicU32,
    data: *const u8,
    length: usize,
}

impl SourceBlob {
    fn new(data: &[u8]) -> Self {
        Self {
            vtable: &SOURCE_BLOB_VTABLE,
            references: AtomicU32::new(1),
            data: data.as_ptr(),
            length: data.len(),
        }
    }

    fn as_com_ptr(&mut self) -> *mut c_void {
        (self as *mut Self).cast()
    }
}

impl Drop for SourceBlob {
    fn drop(&mut self) {
        let remaining = self.references.fetch_sub(1, Ordering::Release) - 1;
        assert_eq!(remaining, 0, "DXC retained the stack-backed source blob");
    }
}

unsafe extern "system" fn source_query_interface(
    this: *mut c_void,
    iid: *const Guid,
    output: *mut *mut c_void,
) -> i32 {
    if iid.is_null() || output.is_null() {
        return 0x8000_4003_u32 as i32; // E_POINTER
    }
    unsafe {
        *output = ptr::null_mut();
        if *iid == IID_IUNKNOWN || *iid == IID_IDXC_BLOB {
            *output = this;
            source_add_ref(this);
            0
        } else {
            0x8000_4002_u32 as i32 // E_NOINTERFACE
        }
    }
}

unsafe extern "system" fn source_add_ref(this: *mut c_void) -> u32 {
    let blob = unsafe { &*(this.cast::<SourceBlob>()) };
    blob.references.fetch_add(1, Ordering::Relaxed) + 1
}

unsafe extern "system" fn source_release(this: *mut c_void) -> u32 {
    let blob = unsafe { &*(this.cast::<SourceBlob>()) };
    blob.references.fetch_sub(1, Ordering::Release) - 1
}

unsafe extern "system" fn source_get_buffer_pointer(this: *mut c_void) -> *const c_void {
    let blob = unsafe { &*(this.cast::<SourceBlob>()) };
    blob.data.cast()
}

unsafe extern "system" fn source_get_buffer_size(this: *mut c_void) -> usize {
    let blob = unsafe { &*(this.cast::<SourceBlob>()) };
    blob.length
}

static SOURCE_BLOB_VTABLE: BlobVTable = BlobVTable {
    query_interface: source_query_interface,
    add_ref: source_add_ref,
    release: source_release,
    get_buffer_pointer: source_get_buffer_pointer,
    get_buffer_size: source_get_buffer_size,
};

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

unsafe fn create_compiler(
    create_instance: unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32,
) -> ComPtr {
    let mut raw = ptr::null_mut();
    let status = unsafe { create_instance(&CLSID_DXC_COMPILER, &IID_IDXC_COMPILER, &mut raw) };
    let compiler = ComPtr(raw);
    assert_hresult(status, "DxcCreateInstance(IDxcCompiler)");
    assert!(!raw.is_null(), "DxcCreateInstance returned a null compiler");
    compiler
}

unsafe fn assert_operation_success(operation_result: *mut c_void, operation: &str) -> ComPtr {
    assert!(
        !operation_result.is_null(),
        "{operation} returned a null operation result"
    );
    let result = ComPtr(operation_result);

    // IDxcOperationResult::GetStatus and GetResult are slots 3 and 4.
    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    let get_status: GetStatus = unsafe { method(result.0, 3) };
    let mut operation_status = i32::MIN;
    let status = unsafe { get_status(result.0, &mut operation_status) };
    assert_hresult(
        status,
        &format!("IDxcOperationResult::GetStatus({operation})"),
    );
    assert_eq!(
        operation_status, 0,
        "DXC reported an unsuccessful {operation} operation"
    );

    type GetResult = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let get_result: GetResult = unsafe { method(result.0, 4) };
    let mut output_raw = ptr::null_mut();
    let status = unsafe { get_result(result.0, &mut output_raw) };
    let output = ComPtr(output_raw);
    assert_hresult(
        status,
        &format!("IDxcOperationResult::GetResult({operation})"),
    );
    assert!(!output_raw.is_null(), "{operation} returned no output blob");
    unsafe { assert_blob_nonempty(output.0, operation) };
    drop(output);
    result
}

unsafe fn assert_blob_nonempty(blob: *mut c_void, operation: &str) {
    // IDxcBlob::GetBufferPointer/GetBufferSize are slots 3 and 4.
    let get_pointer: GetBufferPointer = unsafe { method(blob, 3) };
    let get_size: GetBufferSize = unsafe { method(blob, 4) };
    let pointer = unsafe { get_pointer(blob) };
    let size = unsafe { get_size(blob) };
    assert!(
        !pointer.is_null(),
        "{operation} returned a null blob pointer"
    );
    assert!(size > 0, "{operation} returned an empty blob");
}

#[test]
fn dxc_legacy_compiler_compile_preprocess_and_disassemble() {
    let module = unsafe { LoadLibraryW(wide("dxcompiler.dll").as_ptr()) };
    if module.is_null() {
        eprintln!("skipping legacy DXC test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping legacy DXC test: DxcCreateInstance export is unavailable");
        return;
    }
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };

    let source_bytes = b"float4 main() : SV_Target { return float4(0.25, 0.5, 0.75, 1.0); }\n";
    let mut source_blob = SourceBlob::new(source_bytes);
    let source = source_blob.as_com_ptr();
    let source_name = wide("legacy_api_smoke.hlsl");
    let entry_point = wide("main");
    let target_profile = wide("ps_6_0");
    // Declare the compiler after the stack-backed source blob so its COM
    // references are released before SourceBlob drops its owning reference.
    let compiler = unsafe { create_compiler(create_instance) };

    // dxcapi.h IDxcCompiler::Compile is vtable slot 3. The legacy method
    // takes an IDxcBlob source and returns an IDxcOperationResult.
    type Compile = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *const u16,
        *const u16,
        *const u16,
        *const *const u16,
        u32,
        *const c_void,
        u32,
        *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let compile: Compile = unsafe { method(compiler.0, 3) };
    let mut compile_result_raw = ptr::null_mut();
    let compile_call = unsafe {
        compile(
            compiler.0,
            source,
            source_name.as_ptr(),
            entry_point.as_ptr(),
            target_profile.as_ptr(),
            ptr::null(),
            0,
            ptr::null(),
            0,
            ptr::null_mut(),
            &mut compile_result_raw,
        )
    };
    assert_hresult(compile_call, "IDxcCompiler::Compile");
    let compile_result = unsafe { assert_operation_success(compile_result_raw, "Compile") };
    let get_result: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
        unsafe { method(compile_result.0, 4) };
    let mut object_raw = ptr::null_mut();
    let get_object_status = unsafe { get_result(compile_result.0, &mut object_raw) };
    let object = ComPtr(object_raw);
    assert_hresult(get_object_status, "IDxcOperationResult::GetResult(Compile)");
    assert!(!object_raw.is_null(), "Compile returned no object blob");
    unsafe { assert_blob_nonempty(object.0, "Compile") };

    // IDxcCompiler::Preprocess is vtable slot 4 and returns an operation
    // result whose status and text blob are checked without comparing bytes.
    type Preprocess = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *const u16,
        *const *const u16,
        u32,
        *const c_void,
        u32,
        *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let preprocess: Preprocess = unsafe { method(compiler.0, 4) };
    let mut preprocess_result_raw = ptr::null_mut();
    let preprocess_call = unsafe {
        preprocess(
            compiler.0,
            source,
            source_name.as_ptr(),
            ptr::null(),
            0,
            ptr::null(),
            0,
            ptr::null_mut(),
            &mut preprocess_result_raw,
        )
    };
    assert_hresult(preprocess_call, "IDxcCompiler::Preprocess");
    let _preprocess_result =
        unsafe { assert_operation_success(preprocess_result_raw, "Preprocess") };

    // IDxcCompiler::Disassemble is vtable slot 5 and directly returns an
    // IDxcBlobEncoding. Only its HRESULT and nonempty blob contract are stable.
    type Disassemble = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32;
    let disassemble: Disassemble = unsafe { method(compiler.0, 5) };
    let mut disassembly_raw = ptr::null_mut();
    let disassemble_status = unsafe { disassemble(compiler.0, object.0, &mut disassembly_raw) };
    let disassembly = ComPtr(disassembly_raw);
    assert_hresult(disassemble_status, "IDxcCompiler::Disassemble");
    assert!(
        !disassembly_raw.is_null(),
        "Disassemble returned a null blob"
    );
    unsafe { assert_blob_nonempty(disassembly.0, "Disassemble") };
}
