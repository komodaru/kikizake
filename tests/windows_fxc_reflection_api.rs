//! Focused native reflection checks for D3DReflect and ID3D11ShaderReflection.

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
struct ShaderInputBindDesc {
    name: *const c_char,
    input_type: u32,
    bind_point: u32,
    bind_count: u32,
    flags: u32,
    return_type: u32,
    dimension: u32,
    sample_count: u32,
}

type GetDesc = unsafe extern "system" fn(*mut ShaderReflection, *mut ShaderDesc) -> HResult;
type GetResourceBindingDesc =
    unsafe extern "system" fn(*mut ShaderReflection, u32, *mut ShaderInputBindDesc) -> HResult;

#[repr(C)]
struct ShaderReflectionVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut ShaderReflection) -> u32,
    get_desc: GetDesc,
    get_constant_buffer_by_index: *const c_void,
    get_constant_buffer_by_name: *const c_void,
    get_resource_binding_desc: GetResourceBindingDesc,
}

#[repr(C)]
struct ShaderReflection {
    vtable: *const ShaderReflectionVTable,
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
fn d3dreflect_reports_shader_descriptor_and_resource_bindings() {
    let Some(library) = CompilerLibrary::load() else {
        eprintln!("skipping FXC reflection checks: d3dcompiler_47.dll is unavailable");
        return;
    };
    let Some(compile) = library.symbol::<D3DCompile>("D3DCompile") else {
        eprintln!("skipping FXC reflection checks: D3DCompile export is unavailable");
        return;
    };
    let Some(reflect) = library.symbol::<D3DReflect>("D3DReflect") else {
        eprintln!("skipping FXC reflection checks: D3DReflect export is unavailable");
        return;
    };

    let source = b"Texture2D<float4> sourceTex : register(t3);\n\
        SamplerState sourceSampler : register(s2);\n\
        float4 main(float2 uv : TEXCOORD0) : SV_Target {\n\
            return sourceTex.Sample(sourceSampler, uv);\n\
        }\n";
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
        "D3DCompile should accept the reflection fixture"
    );

    let bytecode = compiled.bytes();
    assert!(
        !bytecode.is_empty(),
        "compiled fixture should have bytecode"
    );
    let mut raw_reflection = ptr::null_mut();
    // SAFETY: bytecode is a live compiler-produced buffer and the IID matches the requested
    // ID3D11ShaderReflection interface from the bundled d3d11shader.h.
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
        "D3DReflect should reflect the compiled pixel shader"
    );
    assert!(
        !reflection.0.is_null(),
        "D3DReflect returned a null interface"
    );

    let mut desc = std::mem::MaybeUninit::<ShaderDesc>::uninit();
    // SAFETY: slot 3 is GetDesc per ID3D11ShaderReflection in the bundled header; desc has the
    // complete C layout and is initialized by a successful call.
    let desc_hr = unsafe { ((*(*reflection.0).vtable).get_desc)(reflection.0, desc.as_mut_ptr()) };
    assert_eq!(desc_hr, 0, "GetDesc should return the shader descriptor");
    // SAFETY: GetDesc succeeded and initialized the complete descriptor.
    let desc = unsafe { desc.assume_init() };
    assert_eq!(desc.version >> 16, 0, "shader program type should be pixel");
    assert_eq!(
        (desc.version >> 4) & 0xf,
        4,
        "shader major version should be 4"
    );
    assert_eq!(desc.version & 0xf, 0, "shader minor version should be 0");
    assert_eq!(
        desc.bound_resources, 2,
        "the fixture binds one texture and one sampler"
    );
    assert_eq!(
        desc.instruction_count, 2,
        "the texture-sampling shader instruction count"
    );

    let mut texture_found = false;
    let mut sampler_found = false;
    for index in 0..desc.bound_resources {
        let mut binding = std::mem::MaybeUninit::<ShaderInputBindDesc>::uninit();
        // SAFETY: slot 6 is GetResourceBindingDesc per the bundled interface declaration, and
        // each requested index is in [0, BoundResources).
        let hr = unsafe {
            ((*(*reflection.0).vtable).get_resource_binding_desc)(
                reflection.0,
                index,
                binding.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, 0,
            "GetResourceBindingDesc should describe binding {index}"
        );
        // SAFETY: GetResourceBindingDesc succeeded and initialized the structure.
        let binding = unsafe { binding.assume_init() };
        assert!(
            !binding.name.is_null(),
            "resource binding should have a name"
        );
        // SAFETY: FXC returns a nul-terminated resource name owned by the live reflection object.
        let name = unsafe { std::ffi::CStr::from_ptr(binding.name) }.to_bytes();
        match name {
            b"sourceTex" => {
                assert_eq!(
                    binding.input_type, 2,
                    "texture binding type is D3D_SIT_TEXTURE"
                );
                assert_eq!(binding.bind_point, 3);
                assert_eq!(binding.bind_count, 1);
                assert_eq!(binding.dimension, 4, "texture dimension is TEXTURE2D");
                texture_found = true;
            }
            b"sourceSampler" => {
                assert_eq!(
                    binding.input_type, 3,
                    "sampler binding type is D3D_SIT_SAMPLER"
                );
                assert_eq!(binding.bind_point, 2);
                assert_eq!(binding.bind_count, 1);
                sampler_found = true;
            }
            other => panic!(
                "unexpected reflected resource name: {}",
                String::from_utf8_lossy(other)
            ),
        }
    }
    assert!(texture_found, "reflection should report sourceTex");
    assert!(sampler_found, "reflection should report sourceSampler");
}
