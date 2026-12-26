//! Smoke tests for the documented DXC compiler COM API.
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

const CLSID_DXC_COMPILER: Guid = Guid {
    data1: 0x73e22d93,
    data2: 0xe6ce,
    data3: 0x47f3,
    data4: [0xb5, 0xbf, 0xf0, 0x66, 0x4f, 0x39, 0xc1, 0xb0],
};
const IID_IDXC_COMPILER3: Guid = Guid {
    data1: 0x228b4687,
    data2: 0x5a6a,
    data3: 0x4730,
    data4: [0x90, 0x0c, 0x97, 0x02, 0xb2, 0x20, 0x3f, 0x54],
};
const IID_IDXC_RESULT: Guid = Guid {
    data1: 0x58346cda,
    data2: 0xdde7,
    data3: 0x4497,
    data4: [0x94, 0x61, 0x6f, 0x87, 0xaf, 0x5e, 0x06, 0x59],
};
const IID_IDXC_BLOB: Guid = Guid {
    data1: 0x8ba5fb08,
    data2: 0x5195,
    data3: 0x40e2,
    data4: [0xac, 0x58, 0x0d, 0x98, 0x9c, 0x3a, 0x01, 0x02],
};
const IID_IDXC_EXTRA_OUTPUTS: Guid = Guid {
    data1: 0x319b37a2,
    data2: 0xa5c2,
    data3: 0x494a,
    data4: [0xa5, 0xde, 0x48, 0x01, 0xb2, 0xfa, 0xf9, 0x89],
};

const DXC_OUT_OBJECT: u32 = 1;
const DXC_OUT_EXTRA_OUTPUTS: u32 = 10;

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // The compiler and all returned COM interfaces are dropped first.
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

#[test]
fn dxc_compiler3_compile_returns_a_successful_object_blob() {
    let dll_name: Vec<u16> = std::ffi::OsStr::new("dxcompiler.dll")
        .encode_wide()
        .chain(Some(0))
        .collect();
    let module = unsafe { LoadLibraryW(dll_name.as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC test: DxcCreateInstance export is unavailable");
        return;
    }

    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };
    let mut compiler_raw = ptr::null_mut();
    let create_status =
        unsafe { create_instance(&CLSID_DXC_COMPILER, &IID_IDXC_COMPILER3, &mut compiler_raw) };
    let compiler = ComPtr(compiler_raw);
    assert!(
        create_status >= 0,
        "DxcCreateInstance failed: {create_status:#x}"
    );
    assert!(
        !compiler_raw.is_null(),
        "DxcCreateInstance returned a null compiler"
    );

    let source = b"float4 main() : SV_Target { return float4(0.25, 0.5, 0.75, 1.0); }\n";
    let buffer = DxcBuffer {
        ptr: source.as_ptr().cast(),
        size: source.len() as u64,
        encoding: 0, // DXC_CP_UTF8
    };
    let args: [Vec<u16>; 4] = ["-E", "main", "-T", "ps_6_0"].map(|arg| {
        std::ffi::OsStr::new(arg)
            .encode_wide()
            .chain(Some(0))
            .collect()
    });
    let arg_ptrs: Vec<*const u16> = args.iter().map(|arg| arg.as_ptr()).collect();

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
    let compile_status = unsafe {
        compile(
            compiler.0,
            &buffer,
            arg_ptrs.as_ptr(),
            arg_ptrs.len() as u32,
            ptr::null_mut(),
            &IID_IDXC_RESULT,
            &mut result_raw,
        )
    };
    let result = ComPtr(result_raw);
    assert!(
        compile_status >= 0,
        "IDxcCompiler3::Compile failed: {compile_status:#x}"
    );
    assert!(!result_raw.is_null(), "Compile returned a null result");

    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    let get_status: GetStatus = unsafe { method(result.0, 3) };
    let mut operation_status = i32::MIN;
    let status_call = unsafe { get_status(result.0, &mut operation_status) };
    assert!(
        status_call >= 0,
        "IDxcResult::GetStatus failed: {status_call:#x}"
    );
    assert_eq!(
        operation_status, 0,
        "DXC did not report successful compilation"
    );

    type HasOutput = unsafe extern "system" fn(*mut c_void, u32) -> i32;
    let has_output: HasOutput = unsafe { method(result.0, 6) };
    assert_ne!(
        unsafe { has_output(result.0, DXC_OUT_OBJECT) },
        0,
        "successful compilation has no object output"
    );

    type GetNumOutputs = unsafe extern "system" fn(*mut c_void) -> u32;
    let get_num_outputs: GetNumOutputs = unsafe { method(result.0, 8) };
    let output_count = unsafe { get_num_outputs(result.0) };
    assert!(
        output_count > 0,
        "successful compilation returned no outputs"
    );

    type GetOutputByIndex = unsafe extern "system" fn(*mut c_void, u32) -> u32;
    let get_output_by_index: GetOutputByIndex = unsafe { method(result.0, 9) };
    let output_kinds: Vec<u32> = (0..output_count)
        .map(|index| unsafe { get_output_by_index(result.0, index) })
        .collect();
    assert!(
        output_kinds.contains(&DXC_OUT_OBJECT),
        "enumerated outputs do not include the compiled object: {output_kinds:?}"
    );

    type PrimaryOutput = unsafe extern "system" fn(*mut c_void) -> u32;
    let primary_output: PrimaryOutput = unsafe { method(result.0, 10) };
    assert_eq!(
        unsafe { primary_output(result.0) },
        DXC_OUT_OBJECT,
        "the compiled object should be the primary output"
    );

    type GetOutput = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const Guid,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let get_output: GetOutput = unsafe { method(result.0, 7) };
    let mut object_raw = ptr::null_mut();
    let output_status = unsafe {
        get_output(
            result.0,
            DXC_OUT_OBJECT,
            &IID_IDXC_BLOB,
            &mut object_raw,
            ptr::null_mut(),
        )
    };
    let object = ComPtr(object_raw);
    assert!(
        output_status >= 0,
        "IDxcResult::GetOutput failed: {output_status:#x}"
    );
    assert!(!object_raw.is_null(), "DXC returned no object blob");

    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    let get_buffer_pointer: GetBufferPointer = unsafe { method(object.0, 3) };
    let get_buffer_size: GetBufferSize = unsafe { method(object.0, 4) };
    let object_size = unsafe { get_buffer_size(object.0) };
    let object_pointer = unsafe { get_buffer_pointer(object.0) };
    assert!(
        object_size >= 4,
        "compiled object blob is too small for a DXBC container"
    );
    assert!(
        !object_pointer.is_null(),
        "compiled object blob has a null data pointer"
    );
    let magic = unsafe { std::slice::from_raw_parts(object_pointer.cast::<u8>(), 4) };
    assert_eq!(magic, b"DXBC", "compiled object is not a DXBC container");

    // Try the same fixture with external debug information. Some DXC builds
    // expose additional named outputs through DXC_OUT_EXTRA_OUTPUTS; older
    // builds may not, so this portion is conditional.
    let debug_args: [Vec<u16>; 3] = ["-Zi", "-Fd", "kikizake-test.pdb"].map(|arg| {
        std::ffi::OsStr::new(arg)
            .encode_wide()
            .chain(Some(0))
            .collect()
    });
    let debug_arg_ptrs: Vec<*const u16> = args
        .iter()
        .chain(debug_args.iter())
        .map(|arg| arg.as_ptr())
        .collect();
    let mut debug_result_raw = ptr::null_mut();
    let debug_compile_status = unsafe {
        compile(
            compiler.0,
            &buffer,
            debug_arg_ptrs.as_ptr(),
            debug_arg_ptrs.len() as u32,
            ptr::null_mut(),
            &IID_IDXC_RESULT,
            &mut debug_result_raw,
        )
    };
    let debug_result = ComPtr(debug_result_raw);
    let debug_compile_succeeded = if debug_compile_status >= 0 && !debug_result_raw.is_null() {
        let mut debug_operation_status = i32::MIN;
        let status_call = unsafe { get_status(debug_result.0, &mut debug_operation_status) };
        status_call >= 0 && debug_operation_status == 0
    } else {
        false
    };
    if debug_compile_succeeded && unsafe { has_output(debug_result.0, DXC_OUT_EXTRA_OUTPUTS) } != 0
    {
        let mut extra_outputs_raw = ptr::null_mut();
        let extra_outputs_status = unsafe {
            get_output(
                debug_result.0,
                DXC_OUT_EXTRA_OUTPUTS,
                &IID_IDXC_EXTRA_OUTPUTS,
                &mut extra_outputs_raw,
                ptr::null_mut(),
            )
        };
        let extra_outputs = ComPtr(extra_outputs_raw);
        assert!(
            extra_outputs_status >= 0,
            "IDxcResult::GetOutput(DXC_OUT_EXTRA_OUTPUTS) failed: {extra_outputs_status:#x}"
        );
        assert!(
            !extra_outputs_raw.is_null(),
            "DXC reported extra outputs but returned a null interface"
        );

        type GetOutputCount = unsafe extern "system" fn(*mut c_void) -> u32;
        let get_output_count: GetOutputCount = unsafe { method(extra_outputs.0, 3) };
        let extra_output_count = unsafe { get_output_count(extra_outputs.0) };
        assert!(
            extra_output_count > 0,
            "DXC_OUT_EXTRA_OUTPUTS contained no outputs"
        );

        type GetExtraOutput = unsafe extern "system" fn(
            *mut c_void,
            u32,
            *const Guid,
            *mut *mut c_void,
            *mut *mut c_void,
            *mut *mut c_void,
        ) -> i32;
        let get_extra_output: GetExtraOutput = unsafe { method(extra_outputs.0, 4) };
        let mut extra_output_raw = ptr::null_mut();
        let extra_output_status = unsafe {
            get_extra_output(
                extra_outputs.0,
                0,
                &IID_IDXC_BLOB,
                &mut extra_output_raw,
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        let _extra_output = ComPtr(extra_output_raw);
        assert!(
            extra_output_status >= 0,
            "IDxcExtraOutputs::GetOutput failed: {extra_output_status:#x}"
        );
        assert!(
            !extra_output_raw.is_null(),
            "IDxcExtraOutputs::GetOutput returned a null blob"
        );
    } else {
        eprintln!(
            "deferring IDxcExtraOutputs coverage: debug/PDB compile did not provide DXC_OUT_EXTRA_OUTPUTS"
        );
    }
}
