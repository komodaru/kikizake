//! Native checks for the D3D11 shader-reflection constant-buffer interfaces.

#![cfg(windows)]

use std::ffi::{CString, c_char, c_void};
use std::ptr;

type HResult = i32;

#[repr(C)]
struct Blob {
    vtable: *const BlobVTable,
}

#[repr(C)]
struct BlobVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut Blob) -> u32,
    get_buffer_pointer: unsafe extern "system" fn(*mut Blob) -> *mut c_void,
    get_buffer_size: unsafe extern "system" fn(*mut Blob) -> usize,
}

struct BlobGuard(*mut Blob);

impl BlobGuard {
    fn bytes(&self) -> &[u8] {
        assert!(!self.0.is_null(), "FXC returned a null blob");
        // SAFETY: this guard owns a valid ID3DBlob, whose buffer remains live for its lifetime.
        unsafe {
            let vtable = &*(*self.0).vtable;
            let len = (vtable.get_buffer_size)(self.0);
            if len == 0 {
                return &[];
            }
            let data = (vtable.get_buffer_pointer)(self.0).cast::<u8>();
            assert!(!data.is_null(), "blob has a null buffer with nonzero size");
            std::slice::from_raw_parts(data, len)
        }
    }
}

impl Drop for BlobGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this guard owns the returned COM interface and releases it exactly once.
            unsafe { ((*(*self.0).vtable).release)(self.0) };
        }
    }
}

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// IID_ID3D11ShaderReflection_v46 from bundled d3d11shader.h (D3D_COMPILER_VERSION 47).
const IID_ID3D11_SHADER_REFLECTION: Guid = Guid {
    data1: 0x8d53_6ca1,
    data2: 0x0cca,
    data3: 0x4956,
    data4: [0xa8, 0x37, 0x78, 0x69, 0x63, 0x75, 0x55, 0x84],
};

// D3D11_SHADER_DESC, D3D11_SHADER_BUFFER_DESC, and D3D11_SHADER_VARIABLE_DESC are
// represented with their exact field order from the bundled d3d11shader.h.
#[repr(C)]
struct ShaderDesc {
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

#[repr(C)]
struct ShaderBufferDesc {
    name: *const c_char,
    buffer_type: u32,
    variables: u32,
    size: u32,
    flags: u32,
}

#[repr(C)]
struct ShaderVariableDesc {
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

struct ShaderReflection {
    vtable: *const ShaderReflectionVTable,
}

struct ShaderReflectionConstantBuffer {
    vtable: *const ShaderReflectionConstantBufferVTable,
}

struct ShaderReflectionVariable {
    vtable: *const ShaderReflectionVariableVTable,
}

type ShaderReflectionGetDesc =
    unsafe extern "system" fn(*mut ShaderReflection, *mut ShaderDesc) -> HResult;
type GetConstantBufferByIndex =
    unsafe extern "system" fn(*mut ShaderReflection, u32) -> *mut ShaderReflectionConstantBuffer;

// ID3D11ShaderReflection inherits IUnknown; the complete vtable order follows the bundled header.
#[repr(C)]
struct ShaderReflectionVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut ShaderReflection) -> u32,
    get_desc: ShaderReflectionGetDesc,
    get_constant_buffer_by_index: GetConstantBufferByIndex,
    get_constant_buffer_by_name: *const c_void,
    get_resource_binding_desc: *const c_void,
    get_input_parameter_desc: *const c_void,
    get_output_parameter_desc: *const c_void,
    get_patch_constant_parameter_desc: *const c_void,
    get_variable_by_name: *const c_void,
    get_resource_binding_desc_by_name: *const c_void,
    get_mov_instruction_count: *const c_void,
    get_movc_instruction_count: *const c_void,
    get_conversion_instruction_count: *const c_void,
    get_bitwise_instruction_count: *const c_void,
    get_gs_input_primitive: *const c_void,
    is_sample_frequency_shader: *const c_void,
    get_num_interface_slots: *const c_void,
    get_min_feature_level: *const c_void,
    get_thread_group_size: *const c_void,
    get_requires_flags: *const c_void,
}

type ConstantBufferGetDesc = unsafe extern "system" fn(
    *mut ShaderReflectionConstantBuffer,
    *mut ShaderBufferDesc,
) -> HResult;
type GetVariableByIndex = unsafe extern "system" fn(
    *mut ShaderReflectionConstantBuffer,
    u32,
) -> *mut ShaderReflectionVariable;

// ID3D11ShaderReflectionConstantBuffer has these three methods and does not inherit IUnknown.
#[repr(C)]
struct ShaderReflectionConstantBufferVTable {
    get_desc: ConstantBufferGetDesc,
    get_variable_by_index: GetVariableByIndex,
    get_variable_by_name: *const c_void,
}

type VariableGetDesc =
    unsafe extern "system" fn(*mut ShaderReflectionVariable, *mut ShaderVariableDesc) -> HResult;

// ID3D11ShaderReflectionVariable has these four methods and does not inherit IUnknown.
#[repr(C)]
struct ShaderReflectionVariableVTable {
    get_desc: VariableGetDesc,
    get_type: *const c_void,
    get_buffer: *const c_void,
    get_interface_slot: *const c_void,
}

struct ReflectionGuard(*mut ShaderReflection);

impl Drop for ReflectionGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this guard owns the returned COM interface and releases it exactly once.
            unsafe { ((*(*self.0).vtable).release)(self.0) };
        }
    }
}

type D3DCompile = unsafe extern "system" fn(
    *const c_void,
    usize,
    *const c_char,
    *const c_void,
    *mut c_void,
    *const c_char,
    *const c_char,
    u32,
    u32,
    *mut *mut Blob,
    *mut *mut Blob,
) -> HResult;

type D3DReflect =
    unsafe extern "system" fn(*const c_void, usize, *const Guid, *mut *mut c_void) -> HResult;

struct CompilerLibrary(*mut c_void);

impl CompilerLibrary {
    fn load() -> Option<Self> {
        let dll: Vec<u16> = "d3dcompiler_47.dll".encode_utf16().chain(Some(0)).collect();
        // SAFETY: the UTF-16 name is nul-terminated and LoadLibraryW accepts it.
        let module = unsafe { LoadLibraryW(dll.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn symbol<T: Copy>(&self, name: &str) -> Option<T> {
        let name = CString::new(name).ok()?;
        // SAFETY: the module is live and the requested symbol name is nul-terminated.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        if address.is_null() {
            None
        } else {
            assert_eq!(std::mem::size_of::<T>(), std::mem::size_of_val(&address));
            // SAFETY: the caller uses the function type declared for this named export.
            Some(unsafe { std::mem::transmute_copy(&address) })
        }
    }
}

impl Drop for CompilerLibrary {
    fn drop(&mut self) {
        // SAFETY: this handle came from LoadLibraryW and is released once.
        unsafe { FreeLibrary(self.0) };
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[test]
fn fxc_reflection_reads_constant_buffer_and_variable_descriptors() {
    let Some(library) = CompilerLibrary::load() else {
        eprintln!("skipping FXC cbuffer reflection check: d3dcompiler_47.dll is unavailable");
        return;
    };
    let Some(compile) = library.symbol::<D3DCompile>("D3DCompile") else {
        eprintln!("skipping FXC cbuffer reflection check: D3DCompile export is unavailable");
        return;
    };
    let Some(reflect) = library.symbol::<D3DReflect>("D3DReflect") else {
        eprintln!("skipping FXC cbuffer reflection check: D3DReflect export is unavailable");
        return;
    };

    let source = b"cbuffer PerFrame { float exposure; };\n\
        float4 main() : SV_Target { return float4(exposure, 0.0, 0.0, 1.0); }\n";
    let mut compiled = ptr::null_mut();
    let mut errors = ptr::null_mut();
    // SAFETY: source has an explicit valid length; initialized output pointers receive COM blobs,
    // both of which are guarded (the error blob may be null).
    let compile_hr = unsafe {
        compile(
            source.as_ptr().cast(),
            source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"ps_4_0".as_ptr(),
            0,
            0,
            &mut compiled,
            &mut errors,
        )
    };
    let compiled = BlobGuard(compiled);
    let _errors = BlobGuard(errors);
    assert_eq!(
        compile_hr, 0,
        "D3DCompile should accept the cbuffer fixture"
    );

    let bytecode = compiled.bytes();
    assert!(
        !bytecode.is_empty(),
        "compiled fixture should have bytecode"
    );
    let mut raw_reflection = ptr::null_mut();
    // SAFETY: bytecode is a live compiler-produced buffer and the IID matches
    // ID3D11ShaderReflection from the bundled d3d11shader.h.
    let reflect_hr = unsafe {
        reflect(
            bytecode.as_ptr().cast(),
            bytecode.len(),
            &IID_ID3D11_SHADER_REFLECTION,
            &mut raw_reflection,
        )
    };
    let reflection = ReflectionGuard(raw_reflection.cast());
    assert_eq!(
        reflect_hr, 0,
        "D3DReflect should reflect the compiled shader"
    );
    assert!(
        !reflection.0.is_null(),
        "D3DReflect returned a null interface"
    );

    let mut shader_desc = std::mem::MaybeUninit::<ShaderDesc>::uninit();
    // SAFETY: GetDesc is vtable slot 3 and shader_desc has the bundled header's complete layout.
    let desc_hr =
        unsafe { ((*(*reflection.0).vtable).get_desc)(reflection.0, shader_desc.as_mut_ptr()) };
    assert_eq!(desc_hr, 0, "GetDesc should return the shader descriptor");
    // SAFETY: GetDesc succeeded and initialized the complete descriptor.
    let shader_desc = unsafe { shader_desc.assume_init() };
    assert_eq!(shader_desc.constant_buffers, 1);

    // SAFETY: reflection is live; GetConstantBufferByIndex is slot 4, and its result is borrowed
    // from this reflection object (so it must not be released independently).
    let constant_buffer =
        unsafe { ((*(*reflection.0).vtable).get_constant_buffer_by_index)(reflection.0, 0) };
    assert!(
        !constant_buffer.is_null(),
        "GetConstantBufferByIndex should return the fixture cbuffer"
    );

    let mut buffer_desc = std::mem::MaybeUninit::<ShaderBufferDesc>::uninit();
    // SAFETY: the cbuffer is a borrowed interface from reflection and GetDesc is its slot 0.
    let buffer_hr = unsafe {
        ((*(*constant_buffer).vtable).get_desc)(constant_buffer, buffer_desc.as_mut_ptr())
    };
    assert_eq!(buffer_hr, 0, "cbuffer GetDesc should succeed");
    // SAFETY: GetDesc succeeded and initialized the complete descriptor.
    let buffer_desc = unsafe { buffer_desc.assume_init() };
    assert_eq!(buffer_desc.variables, 1);
    assert_eq!(buffer_desc.size, 16);
    assert!(
        !buffer_desc.name.is_null(),
        "cbuffer descriptor should have a name"
    );
    // SAFETY: the name is a nul-terminated string owned by the live reflection object.
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(buffer_desc.name) }.to_bytes(),
        b"PerFrame"
    );

    // SAFETY: the cbuffer is borrowed from the live reflection object; its indexed variable is
    // likewise borrowed and must not be released independently.
    let variable =
        unsafe { ((*(*constant_buffer).vtable).get_variable_by_index)(constant_buffer, 0) };
    assert!(
        !variable.is_null(),
        "GetVariableByIndex should return the fixture variable"
    );

    let mut variable_desc = std::mem::MaybeUninit::<ShaderVariableDesc>::uninit();
    // SAFETY: the variable is borrowed from reflection and GetDesc is its slot 0.
    let variable_hr =
        unsafe { ((*(*variable).vtable).get_desc)(variable, variable_desc.as_mut_ptr()) };
    assert_eq!(variable_hr, 0, "variable GetDesc should succeed");
    // SAFETY: GetDesc succeeded and initialized the complete descriptor.
    let variable_desc = unsafe { variable_desc.assume_init() };
    assert_eq!(variable_desc.size, 4);
    assert!(
        !variable_desc.name.is_null(),
        "variable descriptor should have a name"
    );
    // SAFETY: the name is a nul-terminated string owned by the live reflection object.
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(variable_desc.name) }.to_bytes(),
        b"exposure"
    );
}
