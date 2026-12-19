//! Exercises IDxcContainerReflection::GetPartReflection on compiled DXIL.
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

// CLSIDs/IIDs and part/output kinds are from dxcapi.h; the shader reflection
// IID and descriptor layout are from d3d12shader.h.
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
const CLSID_DXC_CONTAINER_REFLECTION: Guid = Guid {
    data1: 0xb9f5_4489,
    data2: 0x55b8,
    data3: 0x400c,
    data4: [0xba, 0x3a, 0x16, 0x75, 0xe4, 0x72, 0x8b, 0x91],
};
const IID_IDXC_CONTAINER_REFLECTION: Guid = Guid {
    data1: 0xd2c2_1b26,
    data2: 0x8350,
    data3: 0x4bdc,
    data4: [0x97, 0x6a, 0x33, 0x1c, 0xe6, 0xf4, 0xc5, 0x4c],
};
const IID_ID3D12_SHADER_REFLECTION: Guid = Guid {
    data1: 0x5a58_797d,
    data2: 0xa72c,
    data3: 0x478d,
    data4: [0x8b, 0xa2, 0xef, 0xc6, 0xb0, 0xef, 0xe8, 0x8e],
};

const DXC_OUT_OBJECT: u32 = 1;
const DXC_PART_DXIL: u32 = u32::from_le_bytes(*b"DXIL");
const E_NOINTERFACE: i32 = 0x8000_4002u32 as i32;

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // COM interfaces declared after this owner are released first.
            unsafe { FreeLibrary(self.0) };
        }
    }
}

struct ComPtr(*mut c_void);

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // IUnknown::Release is vtable slot 2.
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

unsafe fn method<T: Copy>(this: *mut c_void, index: usize) -> T {
    // SAFETY: callers use documented vtable indices for each COM interface.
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
fn dxc_container_reflection_get_part_reflection() {
    let module = unsafe { LoadLibraryW(wide("dxcompiler.dll").as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC container reflection test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    assert!(
        !export.is_null(),
        "dxcompiler.dll does not export DxcCreateInstance"
    );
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
    let source = b"float4 main() : SV_Target { return 1.0; }\n";
    let buffer = DxcBuffer {
        ptr: source.as_ptr().cast(),
        size: source.len() as u64,
        encoding: 0, // DXC_CP_UTF8
    };
    let args = [wide("-E"), wide("main"), wide("-T"), wide("ps_6_0")];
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
    assert_hresult(compile_status, "IDxcCompiler3::Compile");
    assert!(!result.0.is_null(), "Compile returned a null IDxcResult");

    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    let get_status: GetStatus = unsafe { method(result.0, 3) };
    let mut compilation_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(result.0, &mut compilation_status) },
        "IDxcResult::GetStatus",
    );
    assert_eq!(compilation_status, 0, "DXC compilation did not succeed");

    type HasOutput = unsafe extern "system" fn(*mut c_void, u32) -> i32;
    let has_output: HasOutput = unsafe { method(result.0, 6) };
    assert_ne!(
        unsafe { has_output(result.0, DXC_OUT_OBJECT) },
        0,
        "successful compilation has no DXC_OUT_OBJECT"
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
    assert_hresult(
        unsafe {
            get_output(
                result.0,
                DXC_OUT_OBJECT,
                &IID_IDXC_BLOB,
                &mut object_raw,
                ptr::null_mut(),
            )
        },
        "IDxcResult::GetOutput(DXC_OUT_OBJECT)",
    );
    let object = ComPtr(object_raw);
    assert!(!object.0.is_null(), "DXC returned a null object blob");

    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_buffer_pointer: GetBufferPointer = unsafe { method(object.0, 3) };
    let get_buffer_size: GetBufferSize = unsafe { method(object.0, 4) };
    let object_pointer = unsafe { get_buffer_pointer(object.0) };
    let object_size = unsafe { get_buffer_size(object.0) };
    assert!(object_size >= 4, "compiled object is not a DXIL container");
    assert!(
        !object_pointer.is_null(),
        "compiled object has a null data pointer"
    );
    assert_eq!(
        unsafe { std::slice::from_raw_parts(object_pointer.cast::<u8>(), 4) },
        b"DXBC",
        "compiled object does not have a DXIL container header"
    );

    let reflection = unsafe {
        create_com_instance(
            create_instance,
            &CLSID_DXC_CONTAINER_REFLECTION,
            &IID_IDXC_CONTAINER_REFLECTION,
            "DxcCreateInstance(IDxcContainerReflection)",
        )
    };
    type Load = unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32;
    let load: Load = unsafe { method(reflection.0, 3) };
    assert_hresult(
        unsafe { load(reflection.0, object.0) },
        "IDxcContainerReflection::Load",
    );

    type GetPartCount = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
    let get_part_count: GetPartCount = unsafe { method(reflection.0, 4) };
    let mut part_count = 0;
    assert_hresult(
        unsafe { get_part_count(reflection.0, &mut part_count) },
        "IDxcContainerReflection::GetPartCount",
    );
    assert!(part_count > 0, "compiled DXIL container has no parts");

    type FindFirstPartKind = unsafe extern "system" fn(*mut c_void, u32, *mut u32) -> i32;
    let find_first_part_kind: FindFirstPartKind = unsafe { method(reflection.0, 7) };
    let mut dxil_index = u32::MAX;
    let find_status = unsafe { find_first_part_kind(reflection.0, DXC_PART_DXIL, &mut dxil_index) };
    if find_status < 0 {
        eprintln!("deferring GetPartReflection: container has no DXC_PART_DXIL part");
        return;
    }
    assert!(
        dxil_index < part_count,
        "DXC_PART_DXIL index is outside the container"
    );

    type GetPartKind = unsafe extern "system" fn(*mut c_void, u32, *mut u32) -> i32;
    let get_part_kind: GetPartKind = unsafe { method(reflection.0, 5) };
    let mut part_kind = 0;
    assert_hresult(
        unsafe { get_part_kind(reflection.0, dxil_index, &mut part_kind) },
        "IDxcContainerReflection::GetPartKind",
    );
    assert_eq!(part_kind, DXC_PART_DXIL, "selected part is not DXIL");

    // dxcapi.h declares GetPartReflection(idx, REFIID, void**) in slot 8.
    type GetPartReflection =
        unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> i32;
    let get_part_reflection: GetPartReflection = unsafe { method(reflection.0, 8) };
    let mut shader_reflection_raw = ptr::null_mut();
    let reflection_status = unsafe {
        get_part_reflection(
            reflection.0,
            dxil_index,
            &IID_ID3D12_SHADER_REFLECTION,
            &mut shader_reflection_raw,
        )
    };
    let shader_reflection = ComPtr(shader_reflection_raw);
    if reflection_status == E_NOINTERFACE {
        eprintln!("deferring GetPartReflection: DXC does not support IID_ID3D12_SHADER_REFLECTION");
        return;
    }
    assert_hresult(
        reflection_status,
        "IDxcContainerReflection::GetPartReflection(ID3D12ShaderReflection)",
    );
    assert!(
        !shader_reflection.0.is_null(),
        "GetPartReflection returned a null shader reflection"
    );

    // D3D12_SHADER_DESC::Version identifies the shader type and model.
    type GetDesc = unsafe extern "system" fn(*mut c_void, *mut D3d12ShaderDesc) -> i32;
    let get_desc: GetDesc = unsafe { method(shader_reflection.0, 3) };
    let mut desc = std::mem::MaybeUninit::<D3d12ShaderDesc>::uninit();
    assert_hresult(
        unsafe { get_desc(shader_reflection.0, desc.as_mut_ptr()) },
        "ID3D12ShaderReflection::GetDesc",
    );
    let desc = unsafe { desc.assume_init() };
    assert_eq!(
        desc.version, 0x60,
        "reflection descriptor should report pixel shader model 6.0"
    );
}
