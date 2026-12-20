//! Exercises D3D12 shader-reflection constant-buffer interfaces using DXC.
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

// CLSIDs, IIDs, and DXC_OUT_REFLECTION from Microsoft's dxcapi.h and d3d12shader.h.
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
const IID_ID3D12_SHADER_REFLECTION: Guid = Guid {
    data1: 0x5a58_797d,
    data2: 0xa72c,
    data3: 0x478d,
    data4: [0x8b, 0xa2, 0xef, 0xc6, 0xb0, 0xef, 0xe8, 0x8e],
};
const DXC_OUT_REFLECTION: u32 = 8;

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // All COM interfaces are declared after the library and drop first.
            unsafe { FreeLibrary(self.0) };
        }
    }
}

struct ComPtr(*mut c_void);

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this owns a live COM interface; IUnknown::Release is slot 2.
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

// Exact D3D12_SHADER_DESC field order from d3d12shader.h.
#[repr(C)]
struct D3d12ShaderDesc {
    version: u32,
    creator: *const c_char,
    flags: u32,
    constant_buffers: u32,
    bound_resources: u32,
    input_parameters: u32,
    output_parameters: u32,
    instruction_count: u32,
    temp_register_count: u32,
    temp_array_count: u32,
    def_count: u32,
    dcl_count: u32,
    texture_normal_instructions: u32,
    texture_load_instructions: u32,
    texture_comp_instructions: u32,
    texture_bias_instructions: u32,
    texture_gradient_instructions: u32,
    float_instruction_count: u32,
    int_instruction_count: u32,
    uint_instruction_count: u32,
    static_flow_control_count: u32,
    dynamic_flow_control_count: u32,
    macro_instruction_count: u32,
    array_instruction_count: u32,
    cut_instruction_count: u32,
    emit_instruction_count: u32,
    gs_output_topology: u32,
    gs_max_output_vertex_count: u32,
    input_primitive: u32,
    patch_constant_parameters: u32,
    gs_instance_count: u32,
    control_points: u32,
    hs_output_primitive: u32,
    hs_partitioning: u32,
    tessellator_domain: u32,
    barrier_instruction_count: u32,
    interlocked_instruction_count: u32,
    texture_store_instruction_count: u32,
}

// Exact D3D12_SHADER_BUFFER_DESC / D3D12_SHADER_VARIABLE_DESC layouts.
#[repr(C)]
struct D3d12ShaderBufferDesc {
    name: *const c_char,
    buffer_type: u32,
    variables: u32,
    size: u32,
    flags: u32,
}

#[repr(C)]
struct D3d12ShaderVariableDesc {
    name: *const c_char,
    start_offset: u32,
    size: u32,
    flags: u32,
    default_value: *mut c_void,
    start_texture: u32,
    texture_size: u32,
    start_sampler: u32,
    sampler_size: u32,
}

unsafe fn method<T: Copy>(this: *mut c_void, index: usize) -> T {
    // SAFETY: callers use documented method indices for the interface type.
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
    let instance = ComPtr(raw);
    assert_hresult(status, operation);
    assert!(
        !instance.0.is_null(),
        "{operation} returned a null interface"
    );
    instance
}

#[test]
fn dxc_reflection_reads_constant_buffer_and_variable_descriptors() {
    let module = unsafe { LoadLibraryW(wide("dxcompiler.dll").as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC cbuffer reflection test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC cbuffer reflection test: DxcCreateInstance is unavailable");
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
    let utils = unsafe {
        create_com_instance(
            create_instance,
            &CLSID_DXC_UTILS,
            &IID_IDXC_UTILS,
            "DxcCreateInstance(IDxcUtils)",
        )
    };

    let source = b"cbuffer PerFrame { float exposure; };\n\
        float4 main() : SV_Target { return float4(exposure, 0.0, 0.0, 1.0); }\n";
    let source_buffer = DxcBuffer {
        ptr: source.as_ptr().cast(),
        size: source.len() as u64,
        encoding: 0, // DXC_CP_UTF8
    };
    let args = [wide("-E"), wide("main"), wide("-T"), wide("ps_6_0")];
    let arg_ptrs: Vec<*const u16> = args.iter().map(|arg| arg.as_ptr()).collect();

    // IDxcCompiler3::Compile is slot 3; its signature is declared in dxcapi.h.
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
    assert_hresult(
        unsafe {
            compile(
                compiler.0,
                &source_buffer,
                arg_ptrs.as_ptr(),
                arg_ptrs.len() as u32,
                ptr::null_mut(),
                &IID_IDXC_RESULT,
                &mut result_raw,
            )
        },
        "IDxcCompiler3::Compile",
    );
    let result = ComPtr(result_raw);
    assert!(!result.0.is_null(), "Compile returned a null IDxcResult");

    // IDxcOperationResult::GetStatus is slot 3; IDxcResult::HasOutput/GetOutput
    // are slots 6/7 in dxcapi.h.
    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    let get_status: GetStatus = unsafe { method(result.0, 3) };
    let mut compile_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(result.0, &mut compile_status) },
        "IDxcResult::GetStatus",
    );
    assert_eq!(compile_status, 0, "DXC compilation did not succeed");

    type HasOutput = unsafe extern "system" fn(*mut c_void, u32) -> i32;
    let has_output: HasOutput = unsafe { method(result.0, 6) };
    assert_ne!(
        unsafe { has_output(result.0, DXC_OUT_REFLECTION) },
        0,
        "compile did not produce DXC_OUT_REFLECTION"
    );
    type GetOutput = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const Guid,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let get_output: GetOutput = unsafe { method(result.0, 7) };
    let mut reflection_blob_raw = ptr::null_mut();
    assert_hresult(
        unsafe {
            get_output(
                result.0,
                DXC_OUT_REFLECTION,
                &IID_IDXC_BLOB,
                &mut reflection_blob_raw,
                ptr::null_mut(),
            )
        },
        "IDxcResult::GetOutput(DXC_OUT_REFLECTION)",
    );
    let reflection_blob = ComPtr(reflection_blob_raw);
    assert!(
        !reflection_blob.0.is_null(),
        "DXC_OUT_REFLECTION returned a null blob"
    );

    // IDxcBlob::GetBufferPointer/GetBufferSize are slots 3/4.
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_buffer_pointer: GetBufferPointer = unsafe { method(reflection_blob.0, 3) };
    let get_buffer_size: GetBufferSize = unsafe { method(reflection_blob.0, 4) };
    let reflection_bytes = unsafe { get_buffer_pointer(reflection_blob.0) };
    let reflection_size = unsafe { get_buffer_size(reflection_blob.0) };
    assert!(
        !reflection_bytes.is_null() && reflection_size > 0,
        "DXC_OUT_REFLECTION returned an empty blob"
    );
    let reflection_buffer = DxcBuffer {
        ptr: reflection_bytes,
        size: reflection_size as u64,
        encoding: 0,
    };

    // IDxcUtils::CreateReflection is slot 13 with the dxcapi.h signature.
    type CreateReflection = unsafe extern "system" fn(
        *mut c_void,
        *const DxcBuffer,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    let create_reflection: CreateReflection = unsafe { method(utils.0, 13) };
    let mut reflection_raw = ptr::null_mut();
    assert_hresult(
        unsafe {
            create_reflection(
                utils.0,
                &reflection_buffer,
                &IID_ID3D12_SHADER_REFLECTION,
                &mut reflection_raw,
            )
        },
        "IDxcUtils::CreateReflection(ID3D12ShaderReflection)",
    );
    let reflection = ComPtr(reflection_raw);
    assert!(
        !reflection.0.is_null(),
        "CreateReflection returned a null interface"
    );

    // ID3D12ShaderReflection::GetDesc and GetConstantBufferByIndex are slots 3/4.
    type ShaderGetDesc = unsafe extern "system" fn(*mut c_void, *mut D3d12ShaderDesc) -> i32;
    let shader_get_desc: ShaderGetDesc = unsafe { method(reflection.0, 3) };
    let mut shader_desc = std::mem::MaybeUninit::<D3d12ShaderDesc>::uninit();
    assert_hresult(
        unsafe { shader_get_desc(reflection.0, shader_desc.as_mut_ptr()) },
        "ID3D12ShaderReflection::GetDesc",
    );
    let shader_desc = unsafe { shader_desc.assume_init() };
    assert_eq!(shader_desc.constant_buffers, 1);

    type GetConstantBufferByIndex = unsafe extern "system" fn(*mut c_void, u32) -> *mut c_void;
    let get_constant_buffer: GetConstantBufferByIndex = unsafe { method(reflection.0, 4) };
    let constant_buffer = unsafe { get_constant_buffer(reflection.0, 0) };
    assert!(
        !constant_buffer.is_null(),
        "GetConstantBufferByIndex returned null"
    );

    // d3d12shader.h declares this child interface without IUnknown: these
    // reflection subinterfaces are borrowed and must not be Released separately.
    // Its methods occupy slots 0..2: GetDesc, GetVariableByIndex, GetVariableByName.
    type ConstantBufferGetDesc =
        unsafe extern "system" fn(*mut c_void, *mut D3d12ShaderBufferDesc) -> i32;
    let buffer_get_desc: ConstantBufferGetDesc = unsafe { method(constant_buffer, 0) };
    let mut buffer_desc = std::mem::MaybeUninit::<D3d12ShaderBufferDesc>::uninit();
    assert_hresult(
        unsafe { buffer_get_desc(constant_buffer, buffer_desc.as_mut_ptr()) },
        "ID3D12ShaderReflectionConstantBuffer::GetDesc",
    );
    let buffer_desc = unsafe { buffer_desc.assume_init() };
    assert_eq!(buffer_desc.variables, 1);
    assert_eq!(buffer_desc.size, 16);
    assert!(!buffer_desc.name.is_null(), "cbuffer name is null");
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(buffer_desc.name) }.to_bytes(),
        b"PerFrame"
    );

    type GetVariableByIndex = unsafe extern "system" fn(*mut c_void, u32) -> *mut c_void;
    let get_variable: GetVariableByIndex = unsafe { method(constant_buffer, 1) };
    let variable = unsafe { get_variable(constant_buffer, 0) };
    assert!(
        !variable.is_null(),
        "ID3D12ShaderReflectionConstantBuffer::GetVariableByIndex returned null"
    );

    // ID3D12ShaderReflectionVariable likewise has no IUnknown; GetDesc is slot 0
    // (followed by GetType, GetBuffer, and GetInterfaceSlot).
    type VariableGetDesc =
        unsafe extern "system" fn(*mut c_void, *mut D3d12ShaderVariableDesc) -> i32;
    let variable_get_desc: VariableGetDesc = unsafe { method(variable, 0) };
    let mut variable_desc = std::mem::MaybeUninit::<D3d12ShaderVariableDesc>::uninit();
    assert_hresult(
        unsafe { variable_get_desc(variable, variable_desc.as_mut_ptr()) },
        "ID3D12ShaderReflectionVariable::GetDesc",
    );
    let variable_desc = unsafe { variable_desc.assume_init() };
    assert_eq!(variable_desc.size, 4);
    assert!(!variable_desc.name.is_null(), "variable name is null");
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(variable_desc.name) }.to_bytes(),
        b"exposure"
    );
}
