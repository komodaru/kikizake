//! Exercises IDxcUtils::CreateReflection with reflection output from a compiled shader.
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

// CLSIDs, IIDs, and output kind from dxcapi.h / d3d12shader.h.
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
            // SAFETY: this owns a live COM interface, whose IUnknown::Release is slot 2.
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
    // SAFETY: callers use only documented method indices for the interface type.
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
fn dxc_utils_create_reflection_from_compiled_shader_output() {
    let module = unsafe { LoadLibraryW(wide("dxcompiler.dll").as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC reflection test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC reflection test: DxcCreateInstance is unavailable");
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
    let mut operation_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(result.0, &mut operation_status) },
        "IDxcResult::GetStatus",
    );
    assert_eq!(operation_status, 0, "DXC compilation did not succeed");

    type HasOutput = unsafe extern "system" fn(*mut c_void, u32) -> i32;
    let has_output: HasOutput = unsafe { method(result.0, 6) };
    assert_ne!(
        unsafe { has_output(result.0, DXC_OUT_REFLECTION) },
        0,
        "minimal shader compile did not produce DXC_OUT_REFLECTION"
    );

    type GetOutput = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const Guid,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let get_output: GetOutput = unsafe { method(result.0, 7) };
    let mut reflection_data_raw = ptr::null_mut();
    assert_hresult(
        unsafe {
            get_output(
                result.0,
                DXC_OUT_REFLECTION,
                &IID_IDXC_BLOB,
                &mut reflection_data_raw,
                ptr::null_mut(),
            )
        },
        "IDxcResult::GetOutput(DXC_OUT_REFLECTION)",
    );
    let reflection_data = ComPtr(reflection_data_raw);
    assert!(
        !reflection_data.0.is_null(),
        "DXC_OUT_REFLECTION returned a null blob"
    );

    // IDxcBlob::GetBufferPointer/GetBufferSize are slots 3 and 4.
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_pointer: GetBufferPointer = unsafe { method(reflection_data.0, 3) };
    let get_size: GetBufferSize = unsafe { method(reflection_data.0, 4) };
    let reflection_bytes = unsafe { get_pointer(reflection_data.0) };
    let reflection_size = unsafe { get_size(reflection_data.0) };
    assert!(
        !reflection_bytes.is_null() && reflection_size > 0,
        "DXC_OUT_REFLECTION returned an empty blob"
    );
    let reflection_buffer = DxcBuffer {
        ptr: reflection_bytes,
        size: reflection_size as u64,
        encoding: 0,
    };

    // IDxcUtils::CreateReflection is slot 13; dxcapi.h documents
    // ID3D12ShaderReflection as a supported IID.
    type CreateReflection = unsafe extern "system" fn(
        *mut c_void,
        *const DxcBuffer,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    let create_reflection: CreateReflection = unsafe { method(utils.0, 13) };
    let mut reflection_raw = ptr::null_mut();
    let reflection_status = unsafe {
        create_reflection(
            utils.0,
            &reflection_buffer,
            &IID_ID3D12_SHADER_REFLECTION,
            &mut reflection_raw,
        )
    };
    let reflection = ComPtr(reflection_raw);
    assert_hresult(
        reflection_status,
        "IDxcUtils::CreateReflection(ID3D12ShaderReflection)",
    );
    assert!(
        !reflection.0.is_null(),
        "CreateReflection returned a null reflection interface"
    );

    // D3D12_SHADER_DESC::Version documents the shader type and shader-model
    // major/minor in its high word and low nibbles, respectively.
    type GetDesc = unsafe extern "system" fn(*mut c_void, *mut D3d12ShaderDesc) -> i32;
    let get_desc: GetDesc = unsafe { method(reflection.0, 3) };
    let mut desc = std::mem::MaybeUninit::<D3d12ShaderDesc>::uninit();
    assert_hresult(
        unsafe { get_desc(reflection.0, desc.as_mut_ptr()) },
        "ID3D12ShaderReflection::GetDesc",
    );
    let desc = unsafe { desc.assume_init() };
    assert_eq!(
        desc.version, 0x60,
        "reflection descriptor should report pixel shader model 6.0"
    );
}
