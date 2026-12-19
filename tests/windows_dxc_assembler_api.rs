//! Exercises IDxcAssembler::AssembleToContainer with compiler disassembly text.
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
const IID_IDXC_BLOB: Guid = Guid {
    data1: 0x8ba5_fb08,
    data2: 0x5195,
    data3: 0x40e2,
    data4: [0xac, 0x58, 0x0d, 0x98, 0x9c, 0x3a, 0x01, 0x02],
};
const IID_IDXC_BLOB_ENCODING: Guid = Guid {
    data1: 0x7241_d424,
    data2: 0x2646,
    data3: 0x4191,
    data4: [0x97, 0xc0, 0x98, 0xe9, 0x6e, 0x42, 0xfc, 0x68],
};
const CLSID_DXC_ASSEMBLER: Guid = Guid {
    data1: 0xd728_db68,
    data2: 0xf903,
    data3: 0x4f80,
    data4: [0x94, 0xcd, 0xdc, 0xcf, 0x76, 0xec, 0x71, 0x51],
};
const IID_IDXC_ASSEMBLER: Guid = Guid {
    data1: 0x091f_7a26,
    data2: 0x1c1f,
    data3: 0x4948,
    data4: [0x90, 0x4b, 0xe6, 0xe3, 0xa8, 0xa7, 0x71, 0xd5],
};

const DXC_OUT_OBJECT: u32 = 1;
const DXC_OUT_DISASSEMBLY: u32 = 5;

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // COM interfaces are dropped before unloading the module.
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

#[test]
fn dxc_assembler_assembles_compiler_disassembly_text() {
    let module = unsafe { LoadLibraryW(wide("dxcompiler.dll").as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC AssembleToContainer test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC AssembleToContainer test: DxcCreateInstance export is unavailable");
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

    let source = b"float4 main() : SV_Target { return float4(0.25, 0.5, 0.75, 1.0); }\n";
    let source_buffer = DxcBuffer {
        ptr: source.as_ptr().cast(),
        size: source.len() as u64,
        encoding: 0, // DXC_CP_UTF8
    };
    let args = [wide("-E"), wide("main"), wide("-T"), wide("ps_6_0")];
    let arg_ptrs: Vec<*const u16> = args.iter().map(|arg| arg.as_ptr()).collect();

    // IDxcCompiler3::Compile is slot 3 after IUnknown; signature from dxcapi.h.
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
    let compile_result = ComPtr(result_raw);
    assert_hresult(status, "IDxcCompiler3::Compile");
    assert!(!result_raw.is_null(), "Compile returned a null result");

    // IDxcOperationResult::GetStatus is slot 3.
    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    let get_status: GetStatus = unsafe { method(compile_result.0, 3) };
    let mut compile_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(compile_result.0, &mut compile_status) },
        "IDxcOperationResult::GetStatus(Compile)",
    );
    assert_eq!(compile_status, 0, "DXC compilation did not succeed");

    // IDxcResult::GetOutput is slot 7. The object is the input to disassembly.
    type GetOutput = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const Guid,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let get_output: GetOutput = unsafe { method(compile_result.0, 7) };
    let mut object_raw = ptr::null_mut();
    assert_hresult(
        unsafe {
            get_output(
                compile_result.0,
                DXC_OUT_OBJECT,
                &IID_IDXC_BLOB,
                &mut object_raw,
                ptr::null_mut(),
            )
        },
        "IDxcResult::GetOutput(DXC_OUT_OBJECT)",
    );
    let object = ComPtr(object_raw);
    assert!(!object_raw.is_null(), "Compile returned no object blob");

    // IDxcBlob::GetBufferPointer/GetBufferSize are slots 3 and 4.
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_buffer_pointer: GetBufferPointer = unsafe { method(object.0, 3) };
    let get_buffer_size: GetBufferSize = unsafe { method(object.0, 4) };
    let object_pointer = unsafe { get_buffer_pointer(object.0) };
    let object_size = unsafe { get_buffer_size(object.0) };
    assert!(object_size > 0, "compiler-produced DXIL container is empty");
    assert!(
        !object_pointer.is_null(),
        "DXIL container has a null data pointer"
    );
    let object_buffer = DxcBuffer {
        ptr: object_pointer,
        size: object_size as u64,
        encoding: 0,
    };

    // IDxcCompiler3::Disassemble is slot 4 and returns an IDxcResult.
    type Disassemble = unsafe extern "system" fn(
        *mut c_void,
        *const DxcBuffer,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    let disassemble: Disassemble = unsafe { method(compiler.0, 4) };
    let mut disassembly_result_raw = ptr::null_mut();
    assert_hresult(
        unsafe {
            disassemble(
                compiler.0,
                &object_buffer,
                &IID_IDXC_RESULT,
                &mut disassembly_result_raw,
            )
        },
        "IDxcCompiler3::Disassemble",
    );
    let disassembly_result = ComPtr(disassembly_result_raw);
    assert!(
        !disassembly_result_raw.is_null(),
        "Disassemble returned a null result"
    );

    let get_status: GetStatus = unsafe { method(disassembly_result.0, 3) };
    let mut disassembly_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(disassembly_result.0, &mut disassembly_status) },
        "IDxcOperationResult::GetStatus(Disassemble)",
    );
    assert_eq!(disassembly_status, 0, "DXC disassembly did not succeed");

    let get_output: GetOutput = unsafe { method(disassembly_result.0, 7) };
    let mut text_blob_raw = ptr::null_mut();
    assert_hresult(
        unsafe {
            get_output(
                disassembly_result.0,
                DXC_OUT_DISASSEMBLY,
                &IID_IDXC_BLOB_ENCODING,
                &mut text_blob_raw,
                ptr::null_mut(),
            )
        },
        "IDxcResult::GetOutput(DXC_OUT_DISASSEMBLY)",
    );
    let text_blob = ComPtr(text_blob_raw);
    assert!(
        !text_blob_raw.is_null(),
        "Disassemble returned no text blob"
    );
    let get_buffer_pointer: GetBufferPointer = unsafe { method(text_blob.0, 3) };
    let get_buffer_size: GetBufferSize = unsafe { method(text_blob.0, 4) };
    let text_pointer = unsafe { get_buffer_pointer(text_blob.0) };
    let text_size = unsafe { get_buffer_size(text_blob.0) };
    assert!(text_size > 0, "DXC disassembly text is empty");
    assert!(
        !text_pointer.is_null(),
        "DXC disassembly has a null data pointer"
    );

    let assembler = unsafe {
        create_com_instance(
            create_instance,
            &CLSID_DXC_ASSEMBLER,
            &IID_IDXC_ASSEMBLER,
            "DxcCreateInstance(IDxcAssembler)",
        )
    };

    // IDxcAssembler::AssembleToContainer is slot 3 after IUnknown. Its
    // dxcapi.h signature takes IDxcBlob* disassembly input and returns an
    // IDxcOperationResult.
    type AssembleToContainer =
        unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32;
    let assemble: AssembleToContainer = unsafe { method(assembler.0, 3) };
    let mut assembly_result_raw = ptr::null_mut();
    assert_hresult(
        unsafe { assemble(assembler.0, text_blob.0, &mut assembly_result_raw) },
        "IDxcAssembler::AssembleToContainer",
    );
    let assembly_result = ComPtr(assembly_result_raw);
    assert!(
        !assembly_result_raw.is_null(),
        "AssembleToContainer returned a null operation result"
    );

    let get_status: GetStatus = unsafe { method(assembly_result.0, 3) };
    let mut assembly_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(assembly_result.0, &mut assembly_status) },
        "IDxcOperationResult::GetStatus(AssembleToContainer)",
    );
    assert_eq!(
        assembly_status, 0,
        "DXC assembler did not report successful assembly"
    );

    // IDxcOperationResult::GetResult is slot 4 and returns the container blob.
    type GetResult = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let get_result: GetResult = unsafe { method(assembly_result.0, 4) };
    let mut container_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_result(assembly_result.0, &mut container_raw) },
        "IDxcOperationResult::GetResult(AssembleToContainer)",
    );
    let container = ComPtr(container_raw);
    assert!(
        !container_raw.is_null(),
        "AssembleToContainer returned no container blob"
    );
    let get_buffer_size: GetBufferSize = unsafe { method(container.0, 4) };
    assert!(
        unsafe { get_buffer_size(container.0) } > 0,
        "AssembleToContainer returned an empty container"
    );
}
