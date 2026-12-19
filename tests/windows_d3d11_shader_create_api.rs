//! Native D3D11 shader creation coverage using compiler-produced shader-model-4/5 bytecode.
//!
//! Both the compiler and D3D11 runtime are loaded dynamically so machines without
//! either optional DLL can explicitly skip this integration test.

#![cfg(windows)]

use std::{
    ffi::c_void,
    mem::{offset_of, size_of, transmute_copy},
    ptr,
};

type HResult = i32;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &str) -> Option<Self> {
        let name: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        // SAFETY: `name` is a nul-terminated UTF-16 DLL name.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        // SAFETY: the module is live and `name` is a nul-terminated export name.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: this handle came from LoadLibraryW and is released once.
        unsafe { FreeLibrary(self.0) };
    }
}

struct ComPtr(*mut c_void);

impl ComPtr {
    fn null() -> Self {
        Self(ptr::null_mut())
    }

    fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        &mut self.0
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }

    fn is_non_null(&self) -> bool {
        !self.0.is_null()
    }

    fn bytes(&self) -> &[u8] {
        assert!(self.is_non_null(), "D3DCompile returned a null blob");
        // ID3DBlob declares GetBufferPointer at slot 3 and GetBufferSize at slot 4.
        type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
        type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;

        // SAFETY: this is a live ID3DBlob and its documented vtable has those methods.
        unsafe {
            let vtable = *(self.0 as *mut *const *const c_void);
            let get_buffer_pointer: GetBufferPointer = transmute_copy(&*vtable.add(3));
            let get_buffer_size: GetBufferSize = transmute_copy(&*vtable.add(4));
            let len = get_buffer_size(self.0);
            if len == 0 {
                return &[];
            }
            let data = get_buffer_pointer(self.0).cast::<u8>();
            assert!(
                !data.is_null(),
                "D3DCompile returned a blob with a null buffer"
            );
            std::slice::from_raw_parts(data, len)
        }
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // IUnknown::Release is vtable slot 2.
            // SAFETY: the pointer is an owned COM interface reference.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute_copy(&*vtable.add(2));
                release(self.0);
            }
        }
    }
}

type D3DCompile = unsafe extern "system" fn(
    *const c_void,
    usize,
    *const i8,
    *const c_void,
    *mut c_void,
    *const i8,
    *const i8,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HResult;

type D3D11CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    i32,
    *mut c_void,
    u32,
    *const u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut u32,
    *mut *mut c_void,
) -> HResult;

type CreateShader = unsafe extern "system" fn(
    *mut c_void,
    *const c_void,
    usize,
    *mut c_void,
    *mut *mut c_void,
) -> HResult;

#[repr(C)]
struct StreamOutputDeclarationEntry {
    stream: u32,
    semantic_name: *const i8,
    semantic_index: u32,
    start_component: u8,
    component_count: u8,
    output_slot: u8,
}

#[repr(C)]
struct BufferDesc {
    byte_width: u32,
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
    structure_byte_stride: u32,
}

#[repr(C)]
struct SubresourceData {
    system_memory: *const c_void,
    system_memory_pitch: u32,
    system_memory_slice_pitch: u32,
}

#[repr(C)]
struct SampleDesc {
    count: u32,
    quality: u32,
}

#[repr(C)]
struct Texture2DDesc {
    width: u32,
    height: u32,
    mip_levels: u32,
    array_size: u32,
    format: i32,
    sample_desc: SampleDesc,
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
}

type CreateBuffer = unsafe extern "system" fn(
    *mut c_void,
    *const BufferDesc,
    *const SubresourceData,
    *mut *mut c_void,
) -> HResult;
type DispatchIndirect = unsafe extern "system" fn(*mut c_void, *mut c_void, u32);
type CreateTexture2D = unsafe extern "system" fn(
    *mut c_void,
    *const Texture2DDesc,
    *const c_void,
    *mut *mut c_void,
) -> HResult;
type CreateRenderTargetView =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *const c_void, *mut *mut c_void) -> HResult;
type CreateGeometryShaderWithStreamOutput = unsafe extern "system" fn(
    *mut c_void,
    *const c_void,
    usize,
    *const StreamOutputDeclarationEntry,
    u32,
    *const u32,
    u32,
    u32,
    *mut c_void,
    *mut *mut c_void,
) -> HResult;
type StageSetShader = unsafe extern "system" fn(*mut c_void, *mut c_void, *const *mut c_void, u32);
type SetPrimitiveTopology = unsafe extern "system" fn(*mut c_void, i32);
type SetRenderTargets =
    unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void, *mut c_void);
type DrawInstanced = unsafe extern "system" fn(*mut c_void, u32, u32, u32, u32);
type DrawInstancedIndirect = unsafe extern "system" fn(*mut c_void, *mut c_void, u32);
type DrawIndexedInstanced = unsafe extern "system" fn(*mut c_void, u32, u32, u32, i32, u32);
type SetIndexBuffer = unsafe extern "system" fn(*mut c_void, *mut c_void, i32, u32);
type DrawIndexedInstancedIndirect = unsafe extern "system" fn(*mut c_void, *mut c_void, u32);
type SetStreamOutputTargets =
    unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void, *const u32);
type SetVertexBuffers =
    unsafe extern "system" fn(*mut c_void, u32, u32, *const *mut c_void, *const u32, *const u32);
type DrawAuto = unsafe extern "system" fn(*mut c_void);
type Flush = unsafe extern "system" fn(*mut c_void);

fn resolve<T: Copy>(address: *mut c_void) -> T {
    assert_eq!(
        std::mem::size_of::<T>(),
        std::mem::size_of_val(&address),
        "resolved function pointer has an unexpected ABI size"
    );
    // SAFETY: callers resolve documented Windows exports and choose their ABI signatures.
    unsafe { transmute_copy(&address) }
}

#[test]
fn d3d11_device_creates_shaders_draws_and_uses_draw_auto_on_warp() {
    let Some(compiler) = Module::load("d3dcompiler_47.dll") else {
        eprintln!("skipped: d3dcompiler_47.dll is unavailable");
        return;
    };
    let Some(d3d11) = Module::load("d3d11.dll") else {
        eprintln!("skipped: d3d11.dll is unavailable");
        return;
    };

    let compile = compiler
        .proc(b"D3DCompile\0")
        .map(resolve::<D3DCompile>)
        .expect("d3dcompiler_47.dll is missing D3DCompile");
    let create_device = d3d11
        .proc(b"D3D11CreateDevice\0")
        .map(resolve::<D3D11CreateDevice>)
        .expect("d3d11.dll is missing D3D11CreateDevice");

    let vertex_source = b"float4 main(uint id : SV_VertexID) : SV_Position {\n\
        float x = id == 0 ? -0.5 : (id == 1 ? 0.0 : 0.5);\n\
        float y = id == 1 ? 0.5 : -0.5;\n\
        return float4(x, y, 0.0, 1.0);\n\
        }\n";
    let pixel_source = b"float4 main() : SV_Target { return float4(1, 0, 0, 1); }\n";
    let compute_source = b"[numthreads(1, 1, 1)]\n\
        void main(uint3 id : SV_DispatchThreadID) { uint x = id.x; }\n";
    let geometry_source =
        b"struct GSOut { float4 position : SV_Position; float4 color : COLOR0; };\n\
        [maxvertexcount(3)]\n\
        void main(triangle float4 input_position[3] : SV_Position,\n\
                  inout TriangleStream<GSOut> output_stream) {\n\
            for (uint i = 0; i < 3; ++i) {\n\
                GSOut vertex;\n\
                vertex.position = input_position[i];\n\
                vertex.color = float4(1.0, 0.0, 0.0, 1.0);\n\
                output_stream.Append(vertex);\n\
            }\n\
            output_stream.RestartStrip();\n\
        }\n";

    let mut vertex_bytecode = ComPtr::null();
    let mut vertex_errors = ComPtr::null();
    // SAFETY: source and output pointers are valid for this call; both outputs are guarded.
    let hr = unsafe {
        compile(
            vertex_source.as_ptr().cast(),
            vertex_source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"vs_4_0".as_ptr(),
            0,
            0,
            vertex_bytecode.as_mut_ptr(),
            vertex_errors.as_mut_ptr(),
        )
    };
    assert!(hr >= 0, "D3DCompile(VS 4.0) failed: HRESULT {hr:#010x}");
    assert!(
        vertex_bytecode.is_non_null(),
        "D3DCompile(VS 4.0) succeeded with a null bytecode blob"
    );

    let mut pixel_bytecode = ComPtr::null();
    let mut pixel_errors = ComPtr::null();
    // SAFETY: source and output pointers are valid for this call; both outputs are guarded.
    let hr = unsafe {
        compile(
            pixel_source.as_ptr().cast(),
            pixel_source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"ps_4_0".as_ptr(),
            0,
            0,
            pixel_bytecode.as_mut_ptr(),
            pixel_errors.as_mut_ptr(),
        )
    };
    assert!(hr >= 0, "D3DCompile(PS 4.0) failed: HRESULT {hr:#010x}");
    assert!(
        pixel_bytecode.is_non_null(),
        "D3DCompile(PS 4.0) succeeded with a null bytecode blob"
    );

    let mut compute_bytecode = ComPtr::null();
    let mut compute_errors = ComPtr::null();
    // SAFETY: source and output pointers are valid for this call; both outputs are guarded.
    let hr = unsafe {
        compile(
            compute_source.as_ptr().cast(),
            compute_source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"cs_5_0".as_ptr(),
            0,
            0,
            compute_bytecode.as_mut_ptr(),
            compute_errors.as_mut_ptr(),
        )
    };
    assert!(hr >= 0, "D3DCompile(CS 5.0) failed: HRESULT {hr:#010x}");
    assert!(
        compute_bytecode.is_non_null(),
        "D3DCompile(CS 5.0) succeeded with a null bytecode blob"
    );

    let mut geometry_bytecode = ComPtr::null();
    let mut geometry_errors = ComPtr::null();
    // SAFETY: source and output pointers are valid; both outputs are guarded.
    let hr = unsafe {
        compile(
            geometry_source.as_ptr().cast(),
            geometry_source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"gs_4_0".as_ptr(),
            0,
            0,
            geometry_bytecode.as_mut_ptr(),
            geometry_errors.as_mut_ptr(),
        )
    };
    assert!(hr >= 0, "D3DCompile(GS 4.0) failed: HRESULT {hr:#010x}");
    assert!(
        geometry_bytecode.is_non_null(),
        "D3DCompile(GS 4.0) succeeded with a null bytecode blob"
    );

    const D3D_DRIVER_TYPE_WARP: i32 = 5;
    const D3D11_SDK_VERSION: u32 = 7;
    let mut device = ComPtr::null();
    let mut context = ComPtr::null();
    let mut feature_level = 0;
    // SAFETY: null adapter plus WARP selects software rendering; output pointers are valid.
    let hr = unsafe {
        create_device(
            ptr::null_mut(),
            D3D_DRIVER_TYPE_WARP,
            ptr::null_mut(),
            0,
            ptr::null(),
            0,
            D3D11_SDK_VERSION,
            device.as_mut_ptr(),
            &mut feature_level,
            context.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "D3D11CreateDevice(WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(
        device.is_non_null(),
        "D3D11CreateDevice succeeded with a null device"
    );
    assert!(
        context.is_non_null(),
        "D3D11CreateDevice succeeded with a null immediate context"
    );
    assert_eq!(size_of::<BufferDesc>(), 24);
    assert_eq!(offset_of!(BufferDesc, misc_flags), 16);
    assert_eq!(size_of::<SampleDesc>(), 8);
    assert_eq!(size_of::<Texture2DDesc>(), 44);
    assert_eq!(offset_of!(Texture2DDesc, sample_desc), 20);

    // d3d11.h ID3D11Device vtable: CreateVertexShader=12, CreatePixelShader=15,
    // CreateComputeShader=18, CreateTexture2D=5, and
    // CreateRenderTargetView=9, CreateGeometryShaderWithStreamOutput=14.
    // Shader methods take optional class linkage.
    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    // ID3D11Device::CreateBuffer is vtable slot 3.
    let create_buffer: CreateBuffer = unsafe { transmute_copy(&*device_vtable.add(3)) };
    let create_texture_2d: CreateTexture2D = unsafe { transmute_copy(&*device_vtable.add(5)) };
    let create_render_target_view: CreateRenderTargetView =
        unsafe { transmute_copy(&*device_vtable.add(9)) };
    let create_vertex_shader: CreateShader = unsafe { transmute_copy(&*device_vtable.add(12)) };
    let create_pixel_shader: CreateShader = unsafe { transmute_copy(&*device_vtable.add(15)) };
    let create_compute_shader: CreateShader = unsafe { transmute_copy(&*device_vtable.add(18)) };
    let create_geometry_shader_with_stream_output: CreateGeometryShaderWithStreamOutput =
        unsafe { transmute_copy(&*device_vtable.add(14)) };

    let mut vertex_shader = ComPtr::null();
    // SAFETY: the bytecode blob remains live, null class linkage is allowed, and output is guarded.
    let hr = unsafe {
        create_vertex_shader(
            device.as_ptr(),
            vertex_bytecode.bytes().as_ptr().cast(),
            vertex_bytecode.bytes().len(),
            ptr::null_mut(),
            vertex_shader.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateVertexShader failed: HRESULT {hr:#010x}"
    );
    assert!(
        vertex_shader.is_non_null(),
        "CreateVertexShader succeeded with a null shader"
    );

    let mut pixel_shader = ComPtr::null();
    // SAFETY: the bytecode blob remains live, null class linkage is allowed, and output is guarded.
    let hr = unsafe {
        create_pixel_shader(
            device.as_ptr(),
            pixel_bytecode.bytes().as_ptr().cast(),
            pixel_bytecode.bytes().len(),
            ptr::null_mut(),
            pixel_shader.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreatePixelShader failed: HRESULT {hr:#010x}"
    );
    assert!(
        pixel_shader.is_non_null(),
        "CreatePixelShader succeeded with a null shader"
    );

    let mut compute_shader = ComPtr::null();
    // SAFETY: the bytecode blob remains live, null class linkage is allowed, and output is guarded.
    let hr = unsafe {
        create_compute_shader(
            device.as_ptr(),
            compute_bytecode.bytes().as_ptr().cast(),
            compute_bytecode.bytes().len(),
            ptr::null_mut(),
            compute_shader.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateComputeShader failed: HRESULT {hr:#010x}"
    );
    assert!(
        compute_shader.is_non_null(),
        "CreateComputeShader succeeded with a null shader"
    );

    assert_eq!(size_of::<StreamOutputDeclarationEntry>(), 24);
    let stream_output_declaration = StreamOutputDeclarationEntry {
        stream: 0,
        semantic_name: c"COLOR".as_ptr(),
        semantic_index: 0,
        start_component: 0,
        component_count: 4,
        output_slot: 0,
    };
    const STREAM_OUTPUT_STRIDES: [u32; 1] = [16];
    let mut geometry_shader = ComPtr::null();
    // SAFETY: the GS bytecode emits SV_Position and COLOR0; the SO declaration
    // captures COLOR0 as one float4 in stream 0, matching the 16-byte stride.
    let hr = unsafe {
        create_geometry_shader_with_stream_output(
            device.as_ptr(),
            geometry_bytecode.bytes().as_ptr().cast(),
            geometry_bytecode.bytes().len(),
            &stream_output_declaration,
            1,
            STREAM_OUTPUT_STRIDES.as_ptr(),
            STREAM_OUTPUT_STRIDES.len() as u32,
            0, // rasterize stream 0
            ptr::null_mut(),
            geometry_shader.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateGeometryShaderWithStreamOutput failed: HRESULT {hr:#010x}"
    );
    assert!(
        geometry_shader.is_non_null(),
        "CreateGeometryShaderWithStreamOutput returned a null shader"
    );

    // ID3D11DeviceContext::CSSetShader is slot 69, Dispatch is slot 41, and
    // DispatchIndirect is slot 42.
    // The shader has no resource bindings or side effects, so one group can be
    // dispatched without depending on output memory or a particular GPU result.
    type CsSetShader = unsafe extern "system" fn(*mut c_void, *mut c_void, *const *mut c_void, u32);
    type Dispatch = unsafe extern "system" fn(*mut c_void, u32, u32, u32);
    let context_vtable = unsafe { *(context.as_ptr() as *mut *const *const c_void) };
    let dispatch_indirect: DispatchIndirect = unsafe { transmute_copy(&*context_vtable.add(42)) };
    let cs_set_shader: CsSetShader = unsafe { transmute_copy(&*context_vtable.add(69)) };
    let dispatch: Dispatch = unsafe { transmute_copy(&*context_vtable.add(41)) };

    const INDIRECT_ARGS: [u32; 3] = [1, 1, 1];
    let buffer_desc = BufferDesc {
        byte_width: std::mem::size_of_val(&INDIRECT_ARGS) as u32,
        usage: 0, // D3D11_USAGE_DEFAULT
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0x10, // D3D11_RESOURCE_MISC_DRAWINDIRECT_ARGS
        structure_byte_stride: 0,
    };
    let initial_data = SubresourceData {
        system_memory: INDIRECT_ARGS.as_ptr().cast(),
        system_memory_pitch: 0,
        system_memory_slice_pitch: 0,
    };
    let mut indirect_args = ComPtr::null();
    // SAFETY: the descriptor and initial data match a 12-byte indirect-args
    // buffer; the returned ID3D11Buffer reference is guarded by ComPtr.
    let hr = unsafe {
        create_buffer(
            device.as_ptr(),
            &buffer_desc,
            &initial_data,
            indirect_args.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateBuffer failed: HRESULT {hr:#010x}"
    );
    assert!(
        indirect_args.is_non_null(),
        "CreateBuffer succeeded with a null ID3D11Buffer"
    );

    // SAFETY: the live shader has no resource bindings; the argument buffer
    // contains one valid (1,1,1) dispatch group.
    unsafe {
        cs_set_shader(context.as_ptr(), compute_shader.as_ptr(), ptr::null(), 0);
        dispatch_indirect(context.as_ptr(), indirect_args.as_ptr(), 0);
        dispatch(context.as_ptr(), 1, 1, 1);
    }

    let render_target_desc = Texture2DDesc {
        width: 64,
        height: 64,
        mip_levels: 1,
        array_size: 1,
        format: 28, // DXGI_FORMAT_R8G8B8A8_UNORM
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        usage: 0,         // D3D11_USAGE_DEFAULT
        bind_flags: 0x20, // D3D11_BIND_RENDER_TARGET
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let mut render_target = ComPtr::null();
    // SAFETY: the descriptor describes a single-sample 64x64 render target.
    let hr = unsafe {
        create_texture_2d(
            device.as_ptr(),
            &render_target_desc,
            ptr::null(),
            render_target.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateTexture2D(render target) failed: HRESULT {hr:#010x}"
    );
    assert!(
        render_target.is_non_null(),
        "CreateTexture2D succeeded with a null texture"
    );
    let mut render_target_view = ComPtr::null();
    // SAFETY: a null view descriptor requests the default RTV for this texture.
    let hr = unsafe {
        create_render_target_view(
            device.as_ptr(),
            render_target.as_ptr(),
            ptr::null(),
            render_target_view.as_mut_ptr(),
        )
    };
    assert!(hr >= 0, "CreateRenderTargetView failed: HRESULT {hr:#010x}");
    assert!(
        render_target_view.is_non_null(),
        "CreateRenderTargetView succeeded with a null view"
    );

    let context_vtable = unsafe { *(context.as_ptr() as *mut *const *const c_void) };
    // ID3D11DeviceContext::PSSetShader=9, VSSetShader=11,
    // IASetPrimitiveTopology=24, OMSetRenderTargets=33,
    // DrawInstanced=21, DrawInstancedIndirect=40, and Flush=111 in d3d11.h.
    let ps_set_shader: StageSetShader = unsafe { transmute_copy(&*context_vtable.add(9)) };
    let vs_set_shader: StageSetShader = unsafe { transmute_copy(&*context_vtable.add(11)) };
    let set_topology: SetPrimitiveTopology = unsafe { transmute_copy(&*context_vtable.add(24)) };
    let set_render_targets: SetRenderTargets = unsafe { transmute_copy(&*context_vtable.add(33)) };
    let draw_instanced: DrawInstanced = unsafe { transmute_copy(&*context_vtable.add(21)) };
    let draw_instanced_indirect: DrawInstancedIndirect =
        unsafe { transmute_copy(&*context_vtable.add(40)) };
    let draw_indexed_instanced: DrawIndexedInstanced =
        unsafe { transmute_copy(&*context_vtable.add(20)) };
    let set_index_buffer: SetIndexBuffer = unsafe { transmute_copy(&*context_vtable.add(19)) };
    let draw_indexed_instanced_indirect: DrawIndexedInstancedIndirect =
        unsafe { transmute_copy(&*context_vtable.add(39)) };
    let flush: Flush = unsafe { transmute_copy(&*context_vtable.add(111)) };
    let render_target_view_ptr = render_target_view.as_ptr();
    const DRAW_INDIRECT_ARGS: [u32; 4] = [3, 1, 0, 0];
    let draw_indirect_buffer_desc = BufferDesc {
        byte_width: size_of_val(&DRAW_INDIRECT_ARGS) as u32,
        usage: 0, // D3D11_USAGE_DEFAULT
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0x10, // D3D11_RESOURCE_MISC_DRAWINDIRECT_ARGS
        structure_byte_stride: 0,
    };
    let draw_indirect_initial_data = SubresourceData {
        system_memory: DRAW_INDIRECT_ARGS.as_ptr().cast(),
        system_memory_pitch: 0,
        system_memory_slice_pitch: 0,
    };
    let mut draw_indirect_args = ComPtr::null();
    // SAFETY: this buffer contains one D3D11_DRAW_INSTANCED_INDIRECT_ARGS record.
    let hr = unsafe {
        create_buffer(
            device.as_ptr(),
            &draw_indirect_buffer_desc,
            &draw_indirect_initial_data,
            draw_indirect_args.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateBuffer(draw indirect args) failed: HRESULT {hr:#010x}"
    );
    assert!(
        draw_indirect_args.is_non_null(),
        "CreateBuffer(draw indirect args) succeeded with a null buffer"
    );

    // Keep ByteWidth DWORD-aligned; the first three entries are the triangle indices.
    const INDEX_DATA: [u16; 4] = [0, 1, 2, 0];
    let index_buffer_desc = BufferDesc {
        byte_width: size_of_val(&INDEX_DATA) as u32,
        usage: 0,        // D3D11_USAGE_DEFAULT
        bind_flags: 0x2, // D3D11_BIND_INDEX_BUFFER
        cpu_access_flags: 0,
        misc_flags: 0,
        structure_byte_stride: 0,
    };
    let index_initial_data = SubresourceData {
        system_memory: INDEX_DATA.as_ptr().cast(),
        system_memory_pitch: 0,
        system_memory_slice_pitch: 0,
    };
    let mut index_buffer = ComPtr::null();
    // SAFETY: the 16-bit index buffer contains three indices for the SV_VertexID VS.
    let hr = unsafe {
        create_buffer(
            device.as_ptr(),
            &index_buffer_desc,
            &index_initial_data,
            index_buffer.as_mut_ptr(),
        )
    };
    assert!(hr >= 0, "CreateBuffer(index) failed: HRESULT {hr:#010x}");
    assert!(
        index_buffer.is_non_null(),
        "CreateBuffer(index) returned null"
    );

    const INDEXED_DRAW_ARGS: [u32; 5] = [3, 1, 0, 0, 0];
    let indexed_draw_buffer_desc = BufferDesc {
        byte_width: size_of_val(&INDEXED_DRAW_ARGS) as u32,
        usage: 0, // D3D11_USAGE_DEFAULT
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0x10, // D3D11_RESOURCE_MISC_DRAWINDIRECT_ARGS
        structure_byte_stride: 0,
    };
    let indexed_draw_initial_data = SubresourceData {
        system_memory: INDEXED_DRAW_ARGS.as_ptr().cast(),
        system_memory_pitch: 0,
        system_memory_slice_pitch: 0,
    };
    let mut indexed_draw_args = ComPtr::null();
    // SAFETY: this 20-byte buffer matches D3D11_DRAW_INDEXED_INSTANCED_INDIRECT_ARGS.
    let hr = unsafe {
        create_buffer(
            device.as_ptr(),
            &indexed_draw_buffer_desc,
            &indexed_draw_initial_data,
            indexed_draw_args.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateBuffer(indexed draw args) failed: HRESULT {hr:#010x}"
    );
    assert!(
        indexed_draw_args.is_non_null(),
        "CreateBuffer(indexed draw args) returned null"
    );

    let stream_output_buffer_desc = BufferDesc {
        byte_width: 48,   // three vertices with one captured float4 semantic
        usage: 0,         // D3D11_USAGE_DEFAULT
        bind_flags: 0x11, // VERTEX_BUFFER | STREAM_OUTPUT
        cpu_access_flags: 0,
        misc_flags: 0,
        structure_byte_stride: 0,
    };
    let mut stream_output_buffer = ComPtr::null();
    // SAFETY: this buffer supports both stream-output writes and IA reads.
    let hr = unsafe {
        create_buffer(
            device.as_ptr(),
            &stream_output_buffer_desc,
            ptr::null(),
            stream_output_buffer.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateBuffer(stream output) failed: HRESULT {hr:#010x}"
    );
    assert!(
        stream_output_buffer.is_non_null(),
        "CreateBuffer(stream output) returned null"
    );

    let stream_output_buffer_ptr = stream_output_buffer.as_ptr();
    let stream_output_offset = 0_u32;
    const STREAM_OUTPUT_VERTEX_STRIDE: [u32; 1] = [16];
    const STREAM_OUTPUT_VERTEX_OFFSET: [u32; 1] = [0];
    let gs_set_shader: StageSetShader = unsafe { transmute_copy(&*context_vtable.add(23)) };
    let so_set_targets: SetStreamOutputTargets =
        unsafe { transmute_copy(&*context_vtable.add(37)) };
    let set_vertex_buffers: SetVertexBuffers = unsafe { transmute_copy(&*context_vtable.add(18)) };
    let draw_auto: DrawAuto = unsafe { transmute_copy(&*context_vtable.add(38)) };
    // SV_VertexID removes any input-layout or vertex-buffer requirement.
    // Draw into a real target, but deliberately do not read back pixels.
    unsafe {
        vs_set_shader(context.as_ptr(), vertex_shader.as_ptr(), ptr::null(), 0);
        ps_set_shader(context.as_ptr(), pixel_shader.as_ptr(), ptr::null(), 0);
        set_topology(context.as_ptr(), 4); // D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST
        set_render_targets(
            context.as_ptr(),
            1,
            &render_target_view_ptr,
            ptr::null_mut(),
        );
        draw_instanced(context.as_ptr(), 3, 1, 0, 0);
        draw_instanced_indirect(context.as_ptr(), draw_indirect_args.as_ptr(), 0);
        set_index_buffer(context.as_ptr(), index_buffer.as_ptr(), 57, 0); // DXGI_FORMAT_R16_UINT
        draw_indexed_instanced(context.as_ptr(), 3, 1, 0, 0, 0);
        draw_indexed_instanced_indirect(context.as_ptr(), indexed_draw_args.as_ptr(), 0);

        // Capture three GS vertices, unbind the SO target, then issue DrawAuto
        // using the stream-output buffer's recorded vertex count.
        gs_set_shader(context.as_ptr(), geometry_shader.as_ptr(), ptr::null(), 0);
        set_topology(context.as_ptr(), 4); // TRIANGLELIST
        so_set_targets(
            context.as_ptr(),
            1,
            &stream_output_buffer_ptr,
            &stream_output_offset,
        );
        draw_instanced(context.as_ptr(), 3, 1, 0, 0);
        so_set_targets(context.as_ptr(), 0, ptr::null(), ptr::null());
        set_vertex_buffers(
            context.as_ptr(),
            0,
            1,
            &stream_output_buffer_ptr,
            STREAM_OUTPUT_VERTEX_STRIDE.as_ptr(),
            STREAM_OUTPUT_VERTEX_OFFSET.as_ptr(),
        );
        draw_auto(context.as_ptr());
        flush(context.as_ptr());
    }
}
