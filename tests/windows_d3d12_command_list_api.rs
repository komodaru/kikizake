//! Native coverage for D3D12 command allocator and graphics command-list APIs.
//!
//! The test dynamically loads DXGI and D3D12 and uses WARP, so it needs no
//! hardware adapter, window, rendering resources, or link-time D3D12 dependency.

#![cfg(windows)]

mod native {
    pub mod com;
}

use std::{
    ffi::c_void,
    mem::{offset_of, size_of, transmute},
    ptr,
};

type HResult = i32;
const S_OK: HResult = 0;
const E_NOINTERFACE: HResult = 0x8000_4002u32 as i32;

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const IID_DXGI_FACTORY4: Guid = Guid {
    data1: 0x1bc6_ea02,
    data2: 0xef36,
    data3: 0x464f,
    data4: [0xbf, 0x0c, 0x21, 0xca, 0x39, 0xe5, 0x16, 0x8a],
};
const IID_DXGI_ADAPTER: Guid = Guid {
    data1: 0x2903_8f61,
    data2: 0x3839,
    data3: 0x4626,
    data4: [0x91, 0xfd, 0x08, 0x68, 0x79, 0x01, 0x1a, 0x05],
};
const IID_D3D12_DEVICE: Guid = Guid {
    data1: 0x1898_19f1,
    data2: 0x1db6,
    data3: 0x4b57,
    data4: [0xbe, 0x54, 0x18, 0x21, 0x33, 0x9b, 0x85, 0xf7],
};
const IID_D3D12_DEVICE4: Guid = Guid {
    data1: 0xe865_df17,
    data2: 0xa9ee,
    data3: 0x46f9,
    data4: [0xa4, 0x63, 0x30, 0x98, 0x31, 0x5a, 0xa2, 0xe5],
};
const IID_D3D12_COMMAND_ALLOCATOR: Guid = Guid {
    data1: 0x6102_dee4,
    data2: 0xaf59,
    data3: 0x4b09,
    data4: [0xb9, 0x99, 0xb4, 0x4d, 0x73, 0xf0, 0x9b, 0x24],
};
const IID_D3D12_GRAPHICS_COMMAND_LIST: Guid = Guid {
    data1: 0x5b16_0d0f,
    data2: 0xac1b,
    data3: 0x4185,
    data4: [0x8b, 0xa8, 0xb3, 0xae, 0x42, 0xa5, 0xa4, 0x55],
};
const IID_D3D12_RESOURCE: Guid = Guid {
    data1: 0x6964_42be,
    data2: 0xa72e,
    data3: 0x4059,
    data4: [0xbc, 0x79, 0x5b, 0x5c, 0x98, 0x04, 0x0f, 0xad],
};
const IID_D3D12_ROOT_SIGNATURE: Guid = Guid {
    data1: 0xc54a_6b66,
    data2: 0x72df,
    data3: 0x4ee8,
    data4: [0x8b, 0xe5, 0xa9, 0x46, 0xa1, 0x42, 0x92, 0x14],
};
const IID_D3D12_COMMAND_SIGNATURE: Guid = Guid {
    data1: 0xc36a_797c,
    data2: 0xec80,
    data3: 0x4f0a,
    data4: [0x89, 0x85, 0xa7, 0xb2, 0x47, 0x50, 0x82, 0xd1],
};
const IID_D3D12_DESCRIPTOR_HEAP: Guid = Guid {
    data1: 0x8efb_471d,
    data2: 0x616c,
    data3: 0x4f49,
    data4: [0x90, 0xf7, 0x12, 0x7b, 0xb7, 0x63, 0xfa, 0x51],
};
const IID_D3D12_PIPELINE_STATE: Guid = Guid {
    data1: 0x765a_30f3,
    data2: 0xf624,
    data3: 0x4c6f,
    data4: [0xa8, 0x28, 0xac, 0xe9, 0x48, 0x62, 0x24, 0x45],
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &'static [u8]) -> Option<Self> {
        // SAFETY: `name` is a nul-terminated DLL name.
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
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
        // SAFETY: this handle came from LoadLibraryA and is released once.
        unsafe { FreeLibrary(self.0) };
    }
}

/// Owns one COM reference returned by an API call.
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

    fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

// These declarations match the corresponding d3d12.h COM method signatures.
type CreateFactory = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> HResult;
type EnumWarpAdapter =
    unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
type CreateD3d12 =
    unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> HResult;
type QueryInterface =
    unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
type CreateCommandList1 =
    unsafe extern "system" fn(*mut c_void, u32, i32, i32, *const Guid, *mut *mut c_void) -> HResult;
type CreateCommandAllocator =
    unsafe extern "system" fn(*mut c_void, i32, *const Guid, *mut *mut c_void) -> HResult;
type CreateCommandList = unsafe extern "system" fn(
    *mut c_void,
    u32,
    i32,
    *mut c_void,
    *mut c_void,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type GetType = unsafe extern "system" fn(*mut c_void) -> i32;
type Close = unsafe extern "system" fn(*mut c_void) -> HResult;
type Reset = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> HResult;
type ClearState = unsafe extern "system" fn(*mut c_void, *mut c_void);
type IaSetPrimitiveTopology = unsafe extern "system" fn(*mut c_void, i32);
type SetDescriptorHeaps = unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void);
type IaSetIndexBuffer = unsafe extern "system" fn(*mut c_void, *const c_void);
type SetRootSignature = unsafe extern "system" fn(*mut c_void, *mut c_void);
type OmSetRenderTargets =
    unsafe extern "system" fn(*mut c_void, u32, *const c_void, i32, *const c_void);
type RsSetViewports = unsafe extern "system" fn(*mut c_void, u32, *const c_void);
type RsSetScissorRects = unsafe extern "system" fn(*mut c_void, u32, *const c_void);
type OmSetStencilRef = unsafe extern "system" fn(*mut c_void, u32);
type SetMarker = unsafe extern "system" fn(*mut c_void, u32, *const c_void, u32);
type BeginEvent = unsafe extern "system" fn(*mut c_void, u32, *const c_void, u32);
type EndEvent = unsafe extern "system" fn(*mut c_void);
type OmSetBlendFactor = unsafe extern "system" fn(*mut c_void, *const f32);
type IaSetVertexBuffers = unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void);
type SetPredication = unsafe extern "system" fn(*mut c_void, *mut c_void, u64, i32);
type SoSetTargets = unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void);
type SerializeRootSignature = unsafe extern "system" fn(
    *const RootSignatureDesc,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HResult;
type CreateRootSignature = unsafe extern "system" fn(
    *mut c_void,
    u32,
    *const c_void,
    usize,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
type SetComputeRoot32BitConstant = unsafe extern "system" fn(*mut c_void, u32, u32, u32);
type SetPipelineState = unsafe extern "system" fn(*mut c_void, *mut c_void);
type SetComputeRoot32BitConstants =
    unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void, u32);
type SetGraphicsRoot32BitConstant = unsafe extern "system" fn(*mut c_void, u32, u32, u32);
type SetGraphicsRoot32BitConstants =
    unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void, u32);
type SetComputeRootConstantBufferView = unsafe extern "system" fn(*mut c_void, u32, u64);
type SetComputeRootShaderResourceView = unsafe extern "system" fn(*mut c_void, u32, u64);
type SetComputeRootUnorderedAccessView = unsafe extern "system" fn(*mut c_void, u32, u64);
type SetGraphicsRootConstantBufferView = unsafe extern "system" fn(*mut c_void, u32, u64);
type SetGraphicsRootShaderResourceView = unsafe extern "system" fn(*mut c_void, u32, u64);
type SetGraphicsRootUnorderedAccessView = unsafe extern "system" fn(*mut c_void, u32, u64);
type Dispatch = unsafe extern "system" fn(*mut c_void, u32, u32, u32);
type SetGraphicsRootDescriptorTable =
    unsafe extern "system" fn(*mut c_void, u32, GpuDescriptorHandle);
type SetComputeRootDescriptorTable =
    unsafe extern "system" fn(*mut c_void, u32, GpuDescriptorHandle);
type DrawInstanced = unsafe extern "system" fn(*mut c_void, u32, u32, u32, u32);
type DrawIndexedInstanced = unsafe extern "system" fn(*mut c_void, u32, u32, u32, i32, u32);
type CreateDescriptorHeap = unsafe extern "system" fn(
    *mut c_void,
    *const DescriptorHeapDesc,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type CreateConstantBufferView =
    unsafe extern "system" fn(*mut c_void, *const ConstantBufferViewDesc, CpuDescriptorHandle);
type CreateRenderTargetView =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *const c_void, CpuDescriptorHandle);
type GetCpuDescriptorHandle =
    unsafe extern "system" fn(*mut c_void, *mut CpuDescriptorHandle) -> *mut CpuDescriptorHandle;
type GetGpuDescriptorHandle =
    unsafe extern "system" fn(*mut c_void, *mut GpuDescriptorHandle) -> *mut GpuDescriptorHandle;
type CreateCommittedResource = unsafe extern "system" fn(
    *mut c_void,
    *const HeapProperties,
    u32,
    *const ResourceDesc,
    u32,
    *const c_void,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type GetGpuVirtualAddress = unsafe extern "system" fn(*mut c_void) -> u64;
type Map =
    unsafe extern "system" fn(*mut c_void, u32, *const ResourceRange, *mut *mut c_void) -> HResult;
type Unmap = unsafe extern "system" fn(*mut c_void, u32, *const ResourceRange);
type CreateCommandSignature = unsafe extern "system" fn(
    *mut c_void,
    *const CommandSignatureDesc,
    *mut c_void,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type ExecuteIndirect =
    unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut c_void, u64, *mut c_void, u64);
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
type CreateComputePipelineState = unsafe extern "system" fn(
    *mut c_void,
    *const ComputePipelineStateDesc,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type CreateGraphicsPipelineState = unsafe extern "system" fn(
    *mut c_void,
    *const GraphicsPipelineStateDesc,
    *const Guid,
    *mut *mut c_void,
) -> HResult;

#[repr(C)]
struct ShaderBytecode {
    bytecode: *const c_void,
    bytecode_length: usize,
}

#[repr(C)]
struct CachedPipelineState {
    cached_blob: *const c_void,
    cached_blob_size: usize,
}

#[repr(C)]
struct ComputePipelineStateDesc {
    root_signature: *mut c_void,
    compute_shader: ShaderBytecode,
    node_mask: u32,
    cached_pipeline_state: CachedPipelineState,
    flags: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RenderTargetBlendDesc {
    blend_enable: i32,
    logic_op_enable: i32,
    src_blend: i32,
    dest_blend: i32,
    blend_op: i32,
    src_blend_alpha: i32,
    dest_blend_alpha: i32,
    blend_op_alpha: i32,
    logic_op: i32,
    render_target_write_mask: u8,
}

#[repr(C)]
struct BlendDesc {
    alpha_to_coverage_enable: i32,
    independent_blend_enable: i32,
    render_target: [RenderTargetBlendDesc; 8],
}

#[repr(C)]
struct RasterizerDesc {
    fill_mode: i32,
    cull_mode: i32,
    front_counter_clockwise: i32,
    depth_bias: i32,
    depth_bias_clamp: f32,
    slope_scaled_depth_bias: f32,
    depth_clip_enable: i32,
    multisample_enable: i32,
    antialiased_line_enable: i32,
    forced_sample_count: u32,
    conservative_raster: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct DepthStencilOpDesc {
    stencil_fail_op: i32,
    stencil_depth_fail_op: i32,
    stencil_pass_op: i32,
    stencil_func: i32,
}

#[repr(C)]
struct DepthStencilDesc {
    depth_enable: i32,
    depth_write_mask: i32,
    depth_func: i32,
    stencil_enable: i32,
    stencil_read_mask: u8,
    stencil_write_mask: u8,
    front_face: DepthStencilOpDesc,
    back_face: DepthStencilOpDesc,
}

#[repr(C)]
struct StreamOutputDesc {
    declaration: *const c_void,
    entry_count: u32,
    buffer_strides: *const u32,
    buffer_stride_count: u32,
    rasterized_stream: u32,
}

#[repr(C)]
struct InputLayoutDesc {
    elements: *const c_void,
    element_count: u32,
}

#[repr(C)]
struct GraphicsPipelineStateDesc {
    root_signature: *mut c_void,
    vertex_shader: ShaderBytecode,
    pixel_shader: ShaderBytecode,
    domain_shader: ShaderBytecode,
    hull_shader: ShaderBytecode,
    geometry_shader: ShaderBytecode,
    stream_output: StreamOutputDesc,
    blend_state: BlendDesc,
    sample_mask: u32,
    rasterizer_state: RasterizerDesc,
    depth_stencil_state: DepthStencilDesc,
    input_layout: InputLayoutDesc,
    index_buffer_strip_cut_value: i32,
    primitive_topology_type: i32,
    render_target_count: u32,
    render_target_formats: [i32; 8],
    depth_stencil_format: i32,
    sample_desc: SampleDesc,
    node_mask: u32,
    cached_pipeline_state: CachedPipelineState,
    flags: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RootConstants {
    shader_register: u32,
    register_space: u32,
    num_32bit_values: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RootDescriptor {
    shader_register: u32,
    register_space: u32,
}

#[repr(C)]
struct DescriptorRange {
    range_type: i32,
    num_descriptors: u32,
    base_shader_register: u32,
    register_space: u32,
    offset_in_descriptors_from_table_start: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RootDescriptorTable {
    range_count: u32,
    ranges: *const DescriptorRange,
}

#[repr(C)]
union RootParameterData {
    constants: RootConstants,
    descriptor: RootDescriptor,
    descriptor_table: RootDescriptorTable,
    raw: [u64; 2],
}

#[repr(C)]
struct RootParameter {
    parameter_type: i32,
    data: RootParameterData,
    shader_visibility: i32,
}

#[repr(C)]
struct RootSignatureDesc {
    parameter_count: u32,
    parameters: *const RootParameter,
    static_sampler_count: u32,
    static_samplers: *const c_void,
    flags: i32,
}

#[repr(C)]
struct HeapProperties {
    type_: i32,
    cpu_page_property: i32,
    memory_pool_preference: i32,
    creation_node_mask: u32,
    visible_node_mask: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SampleDesc {
    count: u32,
    quality: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ResourceDesc {
    dimension: i32,
    alignment: u64,
    width: u64,
    height: u32,
    depth_or_array_size: u16,
    mip_levels: u16,
    format: i32,
    sample_desc: SampleDesc,
    layout: i32,
    flags: i32,
}

#[repr(C)]
struct DescriptorHeapDesc {
    type_: i32,
    num_descriptors: u32,
    flags: i32,
    node_mask: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CpuDescriptorHandle {
    ptr: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct GpuDescriptorHandle {
    ptr: u64,
}

#[repr(C)]
struct ConstantBufferViewDesc {
    buffer_location: u64,
    size_in_bytes: u32,
}

#[repr(C)]
struct IndexBufferView {
    buffer_location: u64,
    size_in_bytes: u32,
    format: i32,
}

#[repr(C)]
struct Viewport {
    top_left_x: f32,
    top_left_y: f32,
    width: f32,
    height: f32,
    min_depth: f32,
    max_depth: f32,
}

#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ResourceRange {
    begin: usize,
    end: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct IndirectArgumentDesc {
    type_: i32,
    payload: [u32; 3],
}

#[repr(C)]
struct CommandSignatureDesc {
    byte_stride: u32,
    argument_desc_count: u32,
    argument_descs: *const IndirectArgumentDesc,
    node_mask: u32,
}
const D3D12_COMMAND_LIST_TYPE_DIRECT: i32 = 0;

#[test]
fn d3d12_warp_command_list_close_reset_and_topology() {
    let Some(d3d12) = Module::load(b"d3d12.dll\0") else {
        eprintln!("skipped: optional d3d12.dll is unavailable");
        return;
    };
    let Some(d3dcompiler) = Module::load(b"d3dcompiler_47.dll\0") else {
        eprintln!("skipped: optional d3dcompiler_47.dll is unavailable");
        return;
    };
    let Some(compile_address) = d3dcompiler.proc(b"D3DCompile\0") else {
        eprintln!("skipped: D3DCompile export is unavailable");
        return;
    };
    let Some(create_d3d12_address) = d3d12.proc(b"D3D12CreateDevice\0") else {
        eprintln!("skipped: D3D12CreateDevice entrypoint is unavailable");
        return;
    };
    let Some(serialize_root_signature_address) = d3d12.proc(b"D3D12SerializeRootSignature\0")
    else {
        eprintln!("skipped: D3D12SerializeRootSignature export is unavailable");
        return;
    };
    let Some(dxgi) = Module::load(b"dxgi.dll\0") else {
        eprintln!("skipped: optional dxgi.dll is unavailable");
        return;
    };
    let Some(create_factory_address) = dxgi.proc(b"CreateDXGIFactory1\0") else {
        eprintln!("skipped: CreateDXGIFactory1 entrypoint is unavailable");
        return;
    };

    // SAFETY: both addresses are exports with the documented Windows system ABI.
    let create_d3d12: CreateD3d12 = unsafe { transmute(create_d3d12_address) };
    // SAFETY: this export has D3D12SerializeRootSignature's d3d12.h signature.
    let serialize_root_signature: SerializeRootSignature =
        unsafe { transmute(serialize_root_signature_address) };
    // SAFETY: D3DCompile is the d3dcompiler_47.dll compiler export.
    let compile: D3DCompile = unsafe { transmute(compile_address) };
    // SAFETY: the export has the documented CreateDXGIFactory1 signature.
    let create_factory: CreateFactory = unsafe { transmute(create_factory_address) };

    let mut factory = ComPtr::null();
    // SAFETY: IID requests IDXGIFactory4 and `factory` is a writable interface output.
    let hr = unsafe { create_factory(&IID_DXGI_FACTORY4, factory.as_mut_ptr()) };
    assert_eq!(hr, S_OK, "CreateDXGIFactory1 failed: HRESULT {hr:#010x}");
    assert!(!factory.is_null(), "CreateDXGIFactory1 returned null");

    // IDXGIFactory4::EnumWarpAdapter is slot 27 in dxgi.h.
    let factory_vtable = unsafe { *(factory.as_ptr() as *mut *const *const c_void) };
    // SAFETY: slot 27 has the EnumWarpAdapter signature from dxgi.h.
    let enum_warp_adapter: EnumWarpAdapter = unsafe { transmute(*factory_vtable.add(27)) };
    let mut adapter = ComPtr::null();
    // SAFETY: IID requests IDXGIAdapter and `adapter` is a writable output.
    let hr =
        unsafe { enum_warp_adapter(factory.as_ptr(), &IID_DXGI_ADAPTER, adapter.as_mut_ptr()) };
    assert_eq!(hr, S_OK, "EnumWarpAdapter failed: HRESULT {hr:#010x}");
    assert!(!adapter.is_null(), "EnumWarpAdapter returned null");

    let mut device = ComPtr::null();
    // SAFETY: this requests a feature-level 11.0 device on the WARP adapter.
    let hr = unsafe {
        create_d3d12(
            adapter.as_ptr(),
            0xb000, // D3D_FEATURE_LEVEL_11_0
            &IID_D3D12_DEVICE,
            device.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "D3D12CreateDevice(WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(!device.is_null(), "D3D12CreateDevice returned null");

    // ID3D12Device4 is optional on older D3D12 runtimes. Query it from the
    // existing WARP device and exercise CreateCommandList1 when available.
    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    let query_interface: QueryInterface = unsafe { transmute(*device_vtable) };
    let mut device4 = ComPtr::null();
    let hr = unsafe { query_interface(device.as_ptr(), &IID_D3D12_DEVICE4, device4.as_mut_ptr()) };
    if hr == S_OK {
        assert!(
            !device4.is_null(),
            "QueryInterface(ID3D12Device4) returned null"
        );
        // ID3D12Device4::CreateCommandList1 is slot 51 in d3d12.h.
        let device4_vtable = unsafe { *(device4.as_ptr() as *mut *const *const c_void) };
        let create_command_list1: CreateCommandList1 =
            unsafe { transmute(*device4_vtable.add(51)) };
        let mut command_list1 = ComPtr::null();
        let hr = unsafe {
            create_command_list1(
                device4.as_ptr(),
                0,
                D3D12_COMMAND_LIST_TYPE_DIRECT,
                0, // D3D12_COMMAND_LIST_FLAG_NONE
                &IID_D3D12_GRAPHICS_COMMAND_LIST,
                command_list1.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, S_OK,
            "ID3D12Device4::CreateCommandList1 failed: HRESULT {hr:#010x}"
        );
        assert!(!command_list1.is_null(), "CreateCommandList1 returned null");
        // CreateCommandList1 returns a closed list; GetType is inherited at slot 8.
        let command_list1_vtable =
            unsafe { *(command_list1.as_ptr() as *mut *const *const c_void) };
        let get_type: GetType = unsafe { transmute(*command_list1_vtable.add(8)) };
        assert_eq!(
            unsafe { get_type(command_list1.as_ptr()) },
            D3D12_COMMAND_LIST_TYPE_DIRECT,
            "CreateCommandList1 returned a list with the wrong type"
        );
    } else {
        assert_eq!(
            hr, E_NOINTERFACE,
            "QueryInterface(ID3D12Device4) failed unexpectedly: HRESULT {hr:#010x}"
        );
        assert!(
            device4.is_null(),
            "QueryInterface(ID3D12Device4) failed but returned a nonnull interface"
        );
        eprintln!("skipped: ID3D12Device4 is unavailable on this D3D12 runtime");
    }

    // ID3D12Device::CreateCommandAllocator is slot 9. Its d3d12.h signature is
    // (D3D12_COMMAND_LIST_TYPE, REFIID, void **); DIRECT is enum value 0.
    assert_eq!(size_of::<RootConstants>(), 12);
    assert_eq!(size_of::<RootDescriptor>(), 8);
    assert_eq!(size_of::<RootParameterData>(), 16);
    assert_eq!(size_of::<RootParameter>(), 32);
    assert_eq!(offset_of!(RootParameter, data), 8);
    assert_eq!(size_of::<RootSignatureDesc>(), 40);
    let cbv_descriptor_range = DescriptorRange {
        range_type: 2, // D3D12_DESCRIPTOR_RANGE_TYPE_CBV
        num_descriptors: 1,
        base_shader_register: 2,
        register_space: 0,
        offset_in_descriptors_from_table_start: 0,
    };
    let root_parameters = [
        RootParameter {
            parameter_type: 1, // D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS
            data: RootParameterData {
                constants: RootConstants {
                    shader_register: 0,
                    register_space: 0,
                    num_32bit_values: 1,
                },
            },
            shader_visibility: 0, // D3D12_SHADER_VISIBILITY_ALL
        },
        RootParameter {
            parameter_type: 2, // D3D12_ROOT_PARAMETER_TYPE_CBV
            data: RootParameterData {
                descriptor: RootDescriptor {
                    shader_register: 1,
                    register_space: 0,
                },
            },
            shader_visibility: 0, // D3D12_SHADER_VISIBILITY_ALL
        },
        RootParameter {
            parameter_type: 3, // D3D12_ROOT_PARAMETER_TYPE_SRV
            data: RootParameterData {
                descriptor: RootDescriptor {
                    shader_register: 0,
                    register_space: 0,
                },
            },
            shader_visibility: 0, // D3D12_SHADER_VISIBILITY_ALL
        },
        RootParameter {
            parameter_type: 0, // D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE
            data: RootParameterData {
                descriptor_table: RootDescriptorTable {
                    range_count: 1,
                    ranges: &cbv_descriptor_range,
                },
            },
            shader_visibility: 0, // D3D12_SHADER_VISIBILITY_ALL
        },
        RootParameter {
            parameter_type: 4, // D3D12_ROOT_PARAMETER_TYPE_UAV
            data: RootParameterData {
                descriptor: RootDescriptor {
                    shader_register: 0,
                    register_space: 0,
                },
            },
            shader_visibility: 0, // D3D12_SHADER_VISIBILITY_ALL
        },
    ];
    let root_signature_desc = RootSignatureDesc {
        parameter_count: root_parameters.len() as u32,
        parameters: root_parameters.as_ptr(),
        static_sampler_count: 0,
        static_samplers: ptr::null(),
        flags: 0, // D3D12_ROOT_SIGNATURE_FLAGS_NONE
    };
    let mut serialized_root_signature = ComPtr::null();
    let mut serialization_errors = ComPtr::null();
    let hr = unsafe {
        serialize_root_signature(
            &root_signature_desc,
            1, // D3D_ROOT_SIGNATURE_VERSION_1
            serialized_root_signature.as_mut_ptr(),
            serialization_errors.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "D3D12SerializeRootSignature failed: HRESULT {hr:#010x}"
    );
    assert!(
        !serialized_root_signature.is_null(),
        "D3D12SerializeRootSignature returned no blob"
    );
    let serialized_blob_vtable =
        unsafe { *(serialized_root_signature.as_ptr() as *mut *const *const c_void) };
    let get_buffer_pointer: GetBufferPointer = unsafe { transmute(*serialized_blob_vtable.add(3)) };
    let get_buffer_size: GetBufferSize = unsafe { transmute(*serialized_blob_vtable.add(4)) };
    let root_signature_bytes = unsafe { get_buffer_pointer(serialized_root_signature.as_ptr()) };
    let root_signature_size = unsafe { get_buffer_size(serialized_root_signature.as_ptr()) };
    assert!(
        !root_signature_bytes.is_null() && root_signature_size > 0,
        "D3D12SerializeRootSignature returned an empty blob"
    );
    let create_root_signature: CreateRootSignature = unsafe { transmute(*device_vtable.add(16)) };
    let mut root_signature = ComPtr::null();
    let hr = unsafe {
        create_root_signature(
            device.as_ptr(),
            0,
            root_signature_bytes,
            root_signature_size,
            &IID_D3D12_ROOT_SIGNATURE,
            root_signature.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "ID3D12Device::CreateRootSignature failed: HRESULT {hr:#010x}"
    );
    assert!(
        !root_signature.is_null(),
        "CreateRootSignature returned null"
    );

    let compute_source = b"RWByteAddressBuffer output : register(u0);\n\
        [numthreads(1, 1, 1)]\n\
        void main(uint3 id : SV_DispatchThreadID) { output.Store(0, id.x); }\n";
    let mut compute_bytecode = ComPtr::null();
    let mut compile_errors = ComPtr::null();
    let hr = unsafe {
        compile(
            compute_source.as_ptr().cast(),
            compute_source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"cs_5_1".as_ptr(),
            0,
            0,
            compute_bytecode.as_mut_ptr(),
            compile_errors.as_mut_ptr(),
        )
    };
    assert_eq!(hr, S_OK, "D3DCompile(CS 5.1) failed: HRESULT {hr:#010x}");
    assert!(
        !compute_bytecode.is_null(),
        "D3DCompile(CS 5.1) returned no bytecode"
    );
    let bytecode_vtable = unsafe { *(compute_bytecode.as_ptr() as *mut *const *const c_void) };
    let get_compute_bytecode_pointer: GetBufferPointer =
        unsafe { transmute(*bytecode_vtable.add(3)) };
    let get_compute_bytecode_size: GetBufferSize = unsafe { transmute(*bytecode_vtable.add(4)) };
    let compute_bytecode_pointer =
        unsafe { get_compute_bytecode_pointer(compute_bytecode.as_ptr()) };
    let compute_bytecode_size = unsafe { get_compute_bytecode_size(compute_bytecode.as_ptr()) };
    assert!(
        !compute_bytecode_pointer.is_null() && compute_bytecode_size > 0,
        "D3DCompile(CS 5.1) returned an empty blob"
    );
    assert_eq!(size_of::<ShaderBytecode>(), 16);
    assert_eq!(size_of::<CachedPipelineState>(), 16);
    assert_eq!(size_of::<ComputePipelineStateDesc>(), 56);
    let compute_pso_desc = ComputePipelineStateDesc {
        root_signature: root_signature.as_ptr(),
        compute_shader: ShaderBytecode {
            bytecode: compute_bytecode_pointer,
            bytecode_length: compute_bytecode_size,
        },
        node_mask: 0,
        cached_pipeline_state: CachedPipelineState {
            cached_blob: ptr::null(),
            cached_blob_size: 0,
        },
        flags: 0, // D3D12_PIPELINE_STATE_FLAG_NONE
    };
    // ID3D12Device::CreateComputePipelineState is slot 11.
    let create_compute_pipeline_state: CreateComputePipelineState =
        unsafe { transmute(*device_vtable.add(11)) };
    let mut compute_pipeline_state = ComPtr::null();
    let hr = unsafe {
        create_compute_pipeline_state(
            device.as_ptr(),
            &compute_pso_desc,
            &IID_D3D12_PIPELINE_STATE,
            compute_pipeline_state.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "ID3D12Device::CreateComputePipelineState failed: HRESULT {hr:#010x}"
    );
    assert!(
        !compute_pipeline_state.is_null(),
        "CreateComputePipelineState returned null"
    );

    let vertex_source = b"float4 main(uint id : SV_VertexID) : SV_Position {\n\
        float x = id == 0 ? -0.5 : (id == 1 ? 0.0 : 0.5);\n\
        float y = id == 1 ? 0.5 : -0.5;\n\
        return float4(x, y, 0.0, 1.0);\n\
        }\n";
    let pixel_source = b"float4 main() : SV_Target { return float4(1.0, 0.0, 0.0, 1.0); }\n";
    let mut vertex_bytecode = ComPtr::null();
    let mut vertex_errors = ComPtr::null();
    let hr = unsafe {
        compile(
            vertex_source.as_ptr().cast(),
            vertex_source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"vs_5_1".as_ptr(),
            0,
            0,
            vertex_bytecode.as_mut_ptr(),
            vertex_errors.as_mut_ptr(),
        )
    };
    assert_eq!(hr, S_OK, "D3DCompile(VS 5.1) failed: HRESULT {hr:#010x}");
    assert!(
        !vertex_bytecode.is_null(),
        "D3DCompile(VS 5.1) returned no blob"
    );
    let vertex_blob_vtable = unsafe { *(vertex_bytecode.as_ptr() as *mut *const *const c_void) };
    let get_vertex_bytecode_pointer: GetBufferPointer =
        unsafe { transmute(*vertex_blob_vtable.add(3)) };
    let get_vertex_bytecode_size: GetBufferSize = unsafe { transmute(*vertex_blob_vtable.add(4)) };
    let vertex_bytecode_pointer = unsafe { get_vertex_bytecode_pointer(vertex_bytecode.as_ptr()) };
    let vertex_bytecode_size = unsafe { get_vertex_bytecode_size(vertex_bytecode.as_ptr()) };
    assert!(
        !vertex_bytecode_pointer.is_null() && vertex_bytecode_size > 0,
        "D3DCompile(VS 5.1) returned empty bytecode"
    );

    let mut pixel_bytecode = ComPtr::null();
    let mut pixel_errors = ComPtr::null();
    let hr = unsafe {
        compile(
            pixel_source.as_ptr().cast(),
            pixel_source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"ps_5_1".as_ptr(),
            0,
            0,
            pixel_bytecode.as_mut_ptr(),
            pixel_errors.as_mut_ptr(),
        )
    };
    assert_eq!(hr, S_OK, "D3DCompile(PS 5.1) failed: HRESULT {hr:#010x}");
    assert!(
        !pixel_bytecode.is_null(),
        "D3DCompile(PS 5.1) returned no blob"
    );
    let pixel_blob_vtable = unsafe { *(pixel_bytecode.as_ptr() as *mut *const *const c_void) };
    let get_pixel_bytecode_pointer: GetBufferPointer =
        unsafe { transmute(*pixel_blob_vtable.add(3)) };
    let get_pixel_bytecode_size: GetBufferSize = unsafe { transmute(*pixel_blob_vtable.add(4)) };
    let pixel_bytecode_pointer = unsafe { get_pixel_bytecode_pointer(pixel_bytecode.as_ptr()) };
    let pixel_bytecode_size = unsafe { get_pixel_bytecode_size(pixel_bytecode.as_ptr()) };
    assert!(
        !pixel_bytecode_pointer.is_null() && pixel_bytecode_size > 0,
        "D3DCompile(PS 5.1) returned empty bytecode"
    );

    let default_rt_blend = RenderTargetBlendDesc {
        blend_enable: 0,
        logic_op_enable: 0,
        src_blend: 2,  // D3D12_BLEND_ONE
        dest_blend: 1, // D3D12_BLEND_ZERO
        blend_op: 1,   // D3D12_BLEND_OP_ADD
        src_blend_alpha: 2,
        dest_blend_alpha: 1,
        blend_op_alpha: 1,
        logic_op: 4,                    // D3D12_LOGIC_OP_NOOP
        render_target_write_mask: 0x0f, // D3D12_COLOR_WRITE_ENABLE_ALL
    };
    let default_stencil_op = DepthStencilOpDesc {
        stencil_fail_op: 1, // D3D12_STENCIL_OP_KEEP
        stencil_depth_fail_op: 1,
        stencil_pass_op: 1,
        stencil_func: 8, // D3D12_COMPARISON_FUNC_ALWAYS
    };
    assert_eq!(size_of::<GraphicsPipelineStateDesc>(), 656);
    let graphics_pso_desc = GraphicsPipelineStateDesc {
        root_signature: root_signature.as_ptr(),
        vertex_shader: ShaderBytecode {
            bytecode: vertex_bytecode_pointer,
            bytecode_length: vertex_bytecode_size,
        },
        pixel_shader: ShaderBytecode {
            bytecode: pixel_bytecode_pointer,
            bytecode_length: pixel_bytecode_size,
        },
        domain_shader: ShaderBytecode {
            bytecode: ptr::null(),
            bytecode_length: 0,
        },
        hull_shader: ShaderBytecode {
            bytecode: ptr::null(),
            bytecode_length: 0,
        },
        geometry_shader: ShaderBytecode {
            bytecode: ptr::null(),
            bytecode_length: 0,
        },
        stream_output: StreamOutputDesc {
            declaration: ptr::null(),
            entry_count: 0,
            buffer_strides: ptr::null(),
            buffer_stride_count: 0,
            rasterized_stream: u32::MAX, // D3D12_SO_NO_RASTERIZED_STREAM
        },
        blend_state: BlendDesc {
            alpha_to_coverage_enable: 0,
            independent_blend_enable: 0,
            render_target: [default_rt_blend; 8],
        },
        sample_mask: u32::MAX,
        rasterizer_state: RasterizerDesc {
            fill_mode: 3, // D3D12_FILL_MODE_SOLID
            cull_mode: 3, // D3D12_CULL_MODE_BACK
            front_counter_clockwise: 0,
            depth_bias: 0,
            depth_bias_clamp: 0.0,
            slope_scaled_depth_bias: 0.0,
            depth_clip_enable: 1,
            multisample_enable: 0,
            antialiased_line_enable: 0,
            forced_sample_count: 0,
            conservative_raster: 0, // D3D12_CONSERVATIVE_RASTERIZATION_MODE_OFF
        },
        depth_stencil_state: DepthStencilDesc {
            depth_enable: 0,
            depth_write_mask: 0, // D3D12_DEPTH_WRITE_MASK_ZERO
            depth_func: 8,       // D3D12_COMPARISON_FUNC_ALWAYS
            stencil_enable: 0,
            stencil_read_mask: 0xff,
            stencil_write_mask: 0xff,
            front_face: default_stencil_op,
            back_face: default_stencil_op,
        },
        input_layout: InputLayoutDesc {
            elements: ptr::null(),
            element_count: 0, // vertex shader consumes SV_VertexID only
        },
        index_buffer_strip_cut_value: 0, // D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_DISABLED
        primitive_topology_type: 3,      // D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE
        render_target_count: 1,
        render_target_formats: [28, 0, 0, 0, 0, 0, 0, 0], // RGBA8_UNORM
        depth_stencil_format: 0,                          // DXGI_FORMAT_UNKNOWN
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        node_mask: 0,
        cached_pipeline_state: CachedPipelineState {
            cached_blob: ptr::null(),
            cached_blob_size: 0,
        },
        flags: 0, // D3D12_PIPELINE_STATE_FLAG_NONE
    };
    // ID3D12Device::CreateGraphicsPipelineState is slot 10.
    let create_graphics_pipeline_state: CreateGraphicsPipelineState =
        unsafe { transmute(*device_vtable.add(10)) };
    let mut graphics_pipeline_state = ComPtr::null();
    let hr = unsafe {
        create_graphics_pipeline_state(
            device.as_ptr(),
            &graphics_pso_desc,
            &IID_D3D12_PIPELINE_STATE,
            graphics_pipeline_state.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "ID3D12Device::CreateGraphicsPipelineState failed: HRESULT {hr:#010x}"
    );
    assert!(
        !graphics_pipeline_state.is_null(),
        "CreateGraphicsPipelineState returned null"
    );

    let create_committed_resource: CreateCommittedResource =
        unsafe { transmute(*device_vtable.add(27)) };
    let upload_heap_properties = HeapProperties {
        type_: 2, // D3D12_HEAP_TYPE_UPLOAD
        cpu_page_property: 0,
        memory_pool_preference: 0,
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let constant_buffer_desc = ResourceDesc {
        dimension: 1, // D3D12_RESOURCE_DIMENSION_BUFFER
        alignment: 0,
        width: 256,
        height: 1,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: 0, // DXGI_FORMAT_UNKNOWN
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        layout: 1, // D3D12_TEXTURE_LAYOUT_ROW_MAJOR
        flags: 0,
    };
    let mut constant_buffer = ComPtr::null();
    let hr = unsafe {
        create_committed_resource(
            device.as_ptr(),
            &upload_heap_properties,
            0,
            &constant_buffer_desc,
            0xac3, // D3D12_RESOURCE_STATE_GENERIC_READ
            ptr::null(),
            &IID_D3D12_RESOURCE,
            constant_buffer.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateCommittedResource(UPLOAD CBV) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !constant_buffer.is_null(),
        "CreateCommittedResource returned null"
    );
    let resource_vtable = unsafe { *(constant_buffer.as_ptr() as *mut *const *const c_void) };
    let get_gpu_virtual_address: GetGpuVirtualAddress =
        unsafe { transmute(*resource_vtable.add(11)) };
    let constant_buffer_address = unsafe { get_gpu_virtual_address(constant_buffer.as_ptr()) };
    assert_ne!(constant_buffer_address, 0);
    assert_eq!(constant_buffer_address % 256, 0);

    let map: Map = unsafe { transmute(*resource_vtable.add(8)) };
    let unmap: Unmap = unsafe { transmute(*resource_vtable.add(9)) };
    let no_cpu_reads = ResourceRange { begin: 0, end: 0 };
    let mut mapped_args = ptr::null_mut();
    let hr = unsafe { map(constant_buffer.as_ptr(), 0, &no_cpu_reads, &mut mapped_args) };
    assert_eq!(
        hr, S_OK,
        "Map(indirect arguments) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !mapped_args.is_null(),
        "Map(indirect arguments) returned null"
    );
    const DISPATCH_ARGUMENTS: [u32; 3] = [1, 1, 1];
    unsafe {
        ptr::copy_nonoverlapping(
            DISPATCH_ARGUMENTS.as_ptr(),
            mapped_args.cast::<u32>(),
            DISPATCH_ARGUMENTS.len(),
        );
        let written_args = ResourceRange {
            begin: 0,
            end: size_of_val(&DISPATCH_ARGUMENTS),
        };
        unmap(constant_buffer.as_ptr(), 0, &written_args);
    }
    let dispatch_argument = IndirectArgumentDesc {
        type_: 2, // D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH
        payload: [0; 3],
    };
    let dispatch_signature_desc = CommandSignatureDesc {
        byte_stride: 12, // D3D12_DISPATCH_ARGUMENTS
        argument_desc_count: 1,
        argument_descs: &dispatch_argument,
        node_mask: 0,
    };
    let create_command_signature: CreateCommandSignature =
        unsafe { transmute(*device_vtable.add(41)) };
    let mut command_signature = ComPtr::null();
    let hr = unsafe {
        create_command_signature(
            device.as_ptr(),
            &dispatch_signature_desc,
            ptr::null_mut(),
            &IID_D3D12_COMMAND_SIGNATURE,
            command_signature.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateCommandSignature(DISPATCH) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !command_signature.is_null(),
        "CreateCommandSignature(DISPATCH) returned null"
    );

    let default_heap_properties = HeapProperties {
        type_: 1, // D3D12_HEAP_TYPE_DEFAULT
        cpu_page_property: 0,
        memory_pool_preference: 0,
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let unordered_access_buffer_desc = ResourceDesc {
        flags: 0x4, // D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS
        ..constant_buffer_desc
    };
    let mut unordered_access_buffer = ComPtr::null();
    let hr = unsafe {
        create_committed_resource(
            device.as_ptr(),
            &default_heap_properties,
            0,
            &unordered_access_buffer_desc,
            0x8, // D3D12_RESOURCE_STATE_UNORDERED_ACCESS
            ptr::null(),
            &IID_D3D12_RESOURCE,
            unordered_access_buffer.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateCommittedResource(UAV buffer) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !unordered_access_buffer.is_null(),
        "CreateCommittedResource(UAV) returned null"
    );
    let unordered_access_address: u64 =
        unsafe { get_gpu_virtual_address(unordered_access_buffer.as_ptr()) };
    assert_ne!(unordered_access_address, 0);

    let create_descriptor_heap: CreateDescriptorHeap = unsafe { transmute(*device_vtable.add(14)) };
    let descriptor_heap_desc = DescriptorHeapDesc {
        type_: 0, // D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV
        num_descriptors: 1,
        flags: 1, // D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE
        node_mask: 0,
    };
    let mut descriptor_heap = ComPtr::null();
    let hr = unsafe {
        create_descriptor_heap(
            device.as_ptr(),
            &descriptor_heap_desc,
            &IID_D3D12_DESCRIPTOR_HEAP,
            descriptor_heap.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateDescriptorHeap(shader-visible) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !descriptor_heap.is_null(),
        "CreateDescriptorHeap returned null"
    );
    let heap_vtable = unsafe { *(descriptor_heap.as_ptr() as *mut *const *const c_void) };
    let get_cpu_descriptor_handle: GetCpuDescriptorHandle =
        unsafe { transmute(*heap_vtable.add(9)) };
    let get_gpu_descriptor_handle: GetGpuDescriptorHandle =
        unsafe { transmute(*heap_vtable.add(10)) };
    let mut cpu_descriptor_handle = CpuDescriptorHandle { ptr: 0 };
    let cpu_descriptor_handle_ptr = &raw mut cpu_descriptor_handle;
    let returned_cpu_handle =
        unsafe { get_cpu_descriptor_handle(descriptor_heap.as_ptr(), cpu_descriptor_handle_ptr) };
    assert_eq!(
        returned_cpu_handle, cpu_descriptor_handle_ptr,
        "GetCPUDescriptorHandleForHeapStart returned an unexpected output pointer"
    );
    assert_ne!(cpu_descriptor_handle.ptr, 0);
    let constant_buffer_view_desc = ConstantBufferViewDesc {
        buffer_location: constant_buffer_address,
        size_in_bytes: 256,
    };
    let create_constant_buffer_view: CreateConstantBufferView =
        unsafe { transmute(*device_vtable.add(17)) };
    unsafe {
        create_constant_buffer_view(
            device.as_ptr(),
            &constant_buffer_view_desc,
            cpu_descriptor_handle,
        )
    };
    let mut gpu_descriptor_handle = GpuDescriptorHandle { ptr: 0 };
    let gpu_descriptor_handle_ptr = &raw mut gpu_descriptor_handle;
    let returned_gpu_handle =
        unsafe { get_gpu_descriptor_handle(descriptor_heap.as_ptr(), gpu_descriptor_handle_ptr) };
    assert_eq!(
        returned_gpu_handle, gpu_descriptor_handle_ptr,
        "GetGPUDescriptorHandleForHeapStart returned an unexpected output pointer"
    );
    assert_ne!(gpu_descriptor_handle.ptr, 0);

    let render_target_heap_properties = HeapProperties {
        type_: 1, // D3D12_HEAP_TYPE_DEFAULT
        cpu_page_property: 0,
        memory_pool_preference: 0,
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let render_target_desc = ResourceDesc {
        dimension: 3, // D3D12_RESOURCE_DIMENSION_TEXTURE2D
        alignment: 0,
        width: 64,
        height: 64,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: 28, // DXGI_FORMAT_R8G8B8A8_UNORM
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        layout: 0, // D3D12_TEXTURE_LAYOUT_UNKNOWN
        flags: 1,  // D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET
    };
    let mut render_target = ComPtr::null();
    let hr = unsafe {
        create_committed_resource(
            device.as_ptr(),
            &render_target_heap_properties,
            0, // D3D12_HEAP_FLAG_NONE
            &render_target_desc,
            0x4, // D3D12_RESOURCE_STATE_RENDER_TARGET
            ptr::null(),
            &IID_D3D12_RESOURCE,
            render_target.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateCommittedResource(render target) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !render_target.is_null(),
        "CreateCommittedResource(RT) returned null"
    );

    let rtv_heap_desc = DescriptorHeapDesc {
        type_: 2, // D3D12_DESCRIPTOR_HEAP_TYPE_RTV
        num_descriptors: 1,
        flags: 0, // D3D12_DESCRIPTOR_HEAP_FLAG_NONE
        node_mask: 0,
    };
    let mut rtv_heap = ComPtr::null();
    let hr = unsafe {
        create_descriptor_heap(
            device.as_ptr(),
            &rtv_heap_desc,
            &IID_D3D12_DESCRIPTOR_HEAP,
            rtv_heap.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateDescriptorHeap(RTV) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !rtv_heap.is_null(),
        "CreateDescriptorHeap(RTV) returned null"
    );
    let rtv_heap_vtable = unsafe { *(rtv_heap.as_ptr() as *mut *const *const c_void) };
    let get_rtv_cpu_handle: GetCpuDescriptorHandle = unsafe { transmute(*rtv_heap_vtable.add(9)) };
    let mut rtv_handle = CpuDescriptorHandle { ptr: 0 };
    let rtv_handle_ptr = &raw mut rtv_handle;
    let rtv_handle_result = unsafe { get_rtv_cpu_handle(rtv_heap.as_ptr(), rtv_handle_ptr) };
    assert_eq!(rtv_handle_result, rtv_handle_ptr);
    assert_ne!(rtv_handle.ptr, 0);
    let create_render_target_view: CreateRenderTargetView =
        unsafe { transmute(*device_vtable.add(20)) };
    unsafe {
        create_render_target_view(
            device.as_ptr(),
            render_target.as_ptr(),
            ptr::null(),
            rtv_handle,
        )
    };

    const INDEX_DATA: [u16; 4] = [0, 1, 2, 0];
    let index_buffer_resource_desc = ResourceDesc {
        width: size_of_val(&INDEX_DATA) as u64,
        ..constant_buffer_desc
    };
    let mut index_buffer_resource = ComPtr::null();
    let hr = unsafe {
        create_committed_resource(
            device.as_ptr(),
            &upload_heap_properties,
            0,
            &index_buffer_resource_desc,
            0xac3, // D3D12_RESOURCE_STATE_GENERIC_READ
            ptr::null(),
            &IID_D3D12_RESOURCE,
            index_buffer_resource.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateCommittedResource(index buffer) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !index_buffer_resource.is_null(),
        "CreateCommittedResource(index buffer) returned null"
    );
    let index_resource_vtable =
        unsafe { *(index_buffer_resource.as_ptr() as *mut *const *const c_void) };
    let get_index_buffer_address: GetGpuVirtualAddress =
        unsafe { transmute(*index_resource_vtable.add(11)) };
    let index_buffer_address = unsafe { get_index_buffer_address(index_buffer_resource.as_ptr()) };
    assert_ne!(index_buffer_address, 0);
    let map_index_buffer: Map = unsafe { transmute(*index_resource_vtable.add(8)) };
    let unmap_index_buffer: Unmap = unsafe { transmute(*index_resource_vtable.add(9)) };
    let no_index_reads = ResourceRange { begin: 0, end: 0 };
    let mut mapped_indices = ptr::null_mut();
    let hr = unsafe {
        map_index_buffer(
            index_buffer_resource.as_ptr(),
            0,
            &no_index_reads,
            &mut mapped_indices,
        )
    };
    assert_eq!(hr, S_OK, "Map(index buffer) failed: HRESULT {hr:#010x}");
    assert!(!mapped_indices.is_null(), "Map(index buffer) returned null");
    unsafe {
        ptr::copy_nonoverlapping(
            INDEX_DATA.as_ptr(),
            mapped_indices.cast::<u16>(),
            INDEX_DATA.len(),
        );
        let written_indices = ResourceRange {
            begin: 0,
            end: size_of_val(&INDEX_DATA),
        };
        unmap_index_buffer(index_buffer_resource.as_ptr(), 0, &written_indices);
    }
    let index_buffer_view = IndexBufferView {
        buffer_location: index_buffer_address,
        size_in_bytes: size_of_val(&INDEX_DATA) as u32,
        format: 57, // DXGI_FORMAT_R16_UINT
    };

    // SAFETY: slot 9 is CreateCommandAllocator in ID3D12Device's d3d12.h vtable.
    let create_command_allocator: CreateCommandAllocator =
        unsafe { transmute(*device_vtable.add(9)) };
    let mut allocator = ComPtr::null();
    // SAFETY: request a direct allocator with the exact interface IID and writable output.
    let hr = unsafe {
        create_command_allocator(
            device.as_ptr(),
            0, // D3D12_COMMAND_LIST_TYPE_DIRECT
            &IID_D3D12_COMMAND_ALLOCATOR,
            allocator.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "ID3D12Device::CreateCommandAllocator failed: HRESULT {hr:#010x}"
    );
    assert!(!allocator.is_null(), "CreateCommandAllocator returned null");

    // ID3D12Device::CreateCommandList is slot 12. d3d12.h declares node mask,
    // type, allocator, initial PSO, REFIID, and output interface in that order.
    // Passing a null initial PSO is valid; a newly created list starts open.
    // SAFETY: slot 12 has the CreateCommandList signature in d3d12.h.
    let create_command_list: CreateCommandList = unsafe { transmute(*device_vtable.add(12)) };
    let mut command_list = ComPtr::null();
    // SAFETY: this creates a direct graphics list backed by the live allocator.
    let hr = unsafe {
        create_command_list(
            device.as_ptr(),
            0,
            0, // D3D12_COMMAND_LIST_TYPE_DIRECT
            allocator.as_ptr(),
            ptr::null_mut(), // initial ID3D12PipelineState*
            &IID_D3D12_GRAPHICS_COMMAND_LIST,
            command_list.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "ID3D12Device::CreateCommandList failed: HRESULT {hr:#010x}"
    );
    assert!(!command_list.is_null(), "CreateCommandList returned null");

    // Build a closed BUNDLE list with a harmless topology state change.
    let mut bundle_allocator = ComPtr::null();
    let hr = unsafe {
        create_command_allocator(
            device.as_ptr(),
            1, // D3D12_COMMAND_LIST_TYPE_BUNDLE
            &IID_D3D12_COMMAND_ALLOCATOR,
            bundle_allocator.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateCommandAllocator(BUNDLE) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !bundle_allocator.is_null(),
        "CreateCommandAllocator(BUNDLE) returned null"
    );
    let mut bundle_list = ComPtr::null();
    let hr = unsafe {
        create_command_list(
            device.as_ptr(),
            0,
            1, // D3D12_COMMAND_LIST_TYPE_BUNDLE
            bundle_allocator.as_ptr(),
            ptr::null_mut(),
            &IID_D3D12_GRAPHICS_COMMAND_LIST,
            bundle_list.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateCommandList(BUNDLE) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !bundle_list.is_null(),
        "CreateCommandList(BUNDLE) returned null"
    );
    let bundle_vtable = unsafe { *(bundle_list.as_ptr() as *mut *const *const c_void) };
    let bundle_set_topology: IaSetPrimitiveTopology = unsafe { transmute(*bundle_vtable.add(20)) };
    let bundle_close: Close = unsafe { transmute(*bundle_vtable.add(9)) };
    unsafe { bundle_set_topology(bundle_list.as_ptr(), 4) }; // TRIANGLELIST
    let hr = unsafe { bundle_close(bundle_list.as_ptr()) };
    assert_eq!(
        hr, S_OK,
        "Closing BUNDLE command list failed: HRESULT {hr:#010x}"
    );

    let command_list_vtable = unsafe { *(command_list.as_ptr() as *mut *const *const c_void) };
    // ID3D12CommandList::GetType is slot 8; Close and Reset are slots 9 and 10
    // after IUnknown, ID3D12Object, and ID3D12DeviceChild.
    // SAFETY: these slots and signatures match d3d12.h.
    let get_type: GetType = unsafe { transmute(*command_list_vtable.add(8)) };
    let close: Close = unsafe { transmute(*command_list_vtable.add(9)) };
    // SAFETY: Reset takes allocator and optional initial pipeline-state pointers.
    let reset: Reset = unsafe { transmute(*command_list_vtable.add(10)) };
    // ID3D12GraphicsCommandList::ClearState is slot 11; d3d12.h declares void
    // ClearState(ID3D12PipelineState*), and the SDK docs mark the PSO optional.
    // SAFETY: slot 11 and its void signature match d3d12.h.
    let clear_state: ClearState = unsafe { transmute(*command_list_vtable.add(11)) };
    // IASetPrimitiveTopology is the first graphics-only method after the base
    // command-list methods and has signature void(D3D12_PRIMITIVE_TOPOLOGY).
    // SAFETY: slot 20 and its void signature match ID3D12GraphicsCommandList in d3d12.h.
    let ia_set_primitive_topology: IaSetPrimitiveTopology =
        unsafe { transmute(*command_list_vtable.add(20)) };
    // SetDescriptorHeaps follows ExecuteBundle at slot 28; its signature is
    // void(UINT, ID3D12DescriptorHeap *const *).
    // SAFETY: slot 28 and parameter order match ID3D12GraphicsCommandList in d3d12.h.
    let set_descriptor_heaps: SetDescriptorHeaps =
        unsafe { transmute(*command_list_vtable.add(28)) };
    // These slots and pointer signatures match ID3D12GraphicsCommandList in
    // d3d12.h: SetComputeRootSignature 29, SetGraphicsRootSignature 30,
    // IASetIndexBuffer 43, and OMSetRenderTargets 46.
    let set_compute_root_signature: SetRootSignature =
        unsafe { transmute(*command_list_vtable.add(29)) };
    let set_pipeline_state: SetPipelineState = unsafe { transmute(*command_list_vtable.add(25)) };
    let draw_indexed_instanced: DrawIndexedInstanced =
        unsafe { transmute(*command_list_vtable.add(13)) };
    let set_compute_root_32bit_constant: SetComputeRoot32BitConstant =
        unsafe { transmute(*command_list_vtable.add(33)) };
    let set_compute_root_32bit_constants: SetComputeRoot32BitConstants =
        unsafe { transmute(*command_list_vtable.add(35)) };
    let set_compute_root_constant_buffer_view: SetComputeRootConstantBufferView =
        unsafe { transmute(*command_list_vtable.add(37)) };
    let set_compute_root_shader_resource_view: SetComputeRootShaderResourceView =
        unsafe { transmute(*command_list_vtable.add(39)) };
    let set_compute_root_unordered_access_view: SetComputeRootUnorderedAccessView =
        unsafe { transmute(*command_list_vtable.add(41)) };
    let set_graphics_root_constant_buffer_view: SetGraphicsRootConstantBufferView =
        unsafe { transmute(*command_list_vtable.add(38)) };
    let set_graphics_root_shader_resource_view: SetGraphicsRootShaderResourceView =
        unsafe { transmute(*command_list_vtable.add(40)) };
    let set_graphics_root_unordered_access_view: SetGraphicsRootUnorderedAccessView =
        unsafe { transmute(*command_list_vtable.add(42)) };
    let dispatch: Dispatch = unsafe { transmute(*command_list_vtable.add(14)) };
    let execute_indirect: ExecuteIndirect = unsafe { transmute(*command_list_vtable.add(59)) };
    let set_graphics_root_32bit_constant: SetGraphicsRoot32BitConstant =
        unsafe { transmute(*command_list_vtable.add(34)) };
    let set_graphics_root_32bit_constants: SetGraphicsRoot32BitConstants =
        unsafe { transmute(*command_list_vtable.add(36)) };
    let set_graphics_root_signature: SetRootSignature =
        unsafe { transmute(*command_list_vtable.add(30)) };
    let set_graphics_root_descriptor_table: SetGraphicsRootDescriptorTable =
        unsafe { transmute(*command_list_vtable.add(32)) };
    let set_compute_root_descriptor_table: SetComputeRootDescriptorTable =
        unsafe { transmute(*command_list_vtable.add(31)) };
    let ia_set_index_buffer: IaSetIndexBuffer = unsafe { transmute(*command_list_vtable.add(43)) };
    let om_set_render_targets: OmSetRenderTargets =
        unsafe { transmute(*command_list_vtable.add(46)) };
    // d3d12.h places RSSetViewports, RSSetScissorRects, and OMSetStencilRef at
    // slots 21, 22, and 24 with signatures void(UINT, const VIEWPORT*),
    // void(UINT, const RECT*), and void(UINT), respectively.
    let rs_set_viewports: RsSetViewports = unsafe { transmute(*command_list_vtable.add(21)) };
    let rs_set_scissor_rects: RsSetScissorRects =
        unsafe { transmute(*command_list_vtable.add(22)) };
    let om_set_stencil_ref: OmSetStencilRef = unsafe { transmute(*command_list_vtable.add(24)) };
    // d3d12.h places SetMarker at slot 56 with signature
    // void(UINT metadata, const void *data, UINT size).
    let set_marker: SetMarker = unsafe { transmute(*command_list_vtable.add(56)) };
    // BeginEvent and EndEvent follow at slots 57 and 58, with signatures
    // void(UINT metadata, const void *data, UINT size) and void(), respectively.
    let begin_event: BeginEvent = unsafe { transmute(*command_list_vtable.add(57)) };
    let end_event: EndEvent = unsafe { transmute(*command_list_vtable.add(58)) };
    // d3d12.h slots 23 and 44: void(const FLOAT[4]) and
    // void(UINT start_slot, UINT view_count, const D3D12_VERTEX_BUFFER_VIEW*).
    let om_set_blend_factor: OmSetBlendFactor = unsafe { transmute(*command_list_vtable.add(23)) };
    let ia_set_vertex_buffers: IaSetVertexBuffers =
        unsafe { transmute(*command_list_vtable.add(44)) };
    // ExecuteBundle is slot 27 in ID3D12GraphicsCommandList's d3d12.h vtable.
    let execute_bundle: unsafe extern "system" fn(*mut c_void, *mut c_void) =
        unsafe { transmute(*command_list_vtable.add(27)) };
    // SOSetTargets is slot 45 and accepts a zero-view/null-array clear.
    let so_set_targets: SoSetTargets = unsafe { transmute(*command_list_vtable.add(45)) };
    // ID3D12GraphicsCommandList::SetPredication is slot 55 in d3d12.h.
    let set_predication: SetPredication = unsafe { transmute(*command_list_vtable.add(55)) };
    let draw_instanced: DrawInstanced = unsafe { transmute(*command_list_vtable.add(12)) };

    // d3d12.h declares GetType as D3D12_COMMAND_LIST_TYPE STDMETHODCALLTYPE GetType().
    // SAFETY: command_list is a live ID3D12CommandList and slot 8 takes only `this`.
    let command_list_type = unsafe { get_type(command_list.as_ptr()) };
    assert_eq!(
        command_list_type, D3D12_COMMAND_LIST_TYPE_DIRECT,
        "ID3D12CommandList::GetType should report DIRECT"
    );

    // TRIANGLELIST (4) is a harmless topology-state call and needs no resources.
    // SAFETY: the command list is open and the enum value is valid.
    unsafe { ia_set_primitive_topology(command_list.as_ptr(), 4) };

    // D3D12 Close returns S_OK when the open list is closed successfully.
    // SAFETY: this is the newly created, currently open graphics command list.
    let hr = unsafe { close(command_list.as_ptr()) };
    assert_eq!(
        hr, S_OK,
        "ID3D12GraphicsCommandList::Close failed: HRESULT {hr:#010x}"
    );

    // Reset reopens the closed list with its still-live direct allocator; a null
    // initial PSO is explicitly permitted. Successful Reset returns S_OK.
    // SAFETY: the list is closed, allocator is live and compatible, PSO is optional.
    let hr = unsafe { reset(command_list.as_ptr(), allocator.as_ptr(), ptr::null_mut()) };
    assert_eq!(
        hr, S_OK,
        "ID3D12GraphicsCommandList::Reset failed: HRESULT {hr:#010x}"
    );

    // ClearState's optional PSO may be null; the direct list is open after Reset.
    // SAFETY: this is an open direct list and null is an allowed optional PSO.
    unsafe { clear_state(command_list.as_ptr(), ptr::null_mut()) };
    // An empty descriptor-heap array clears the (currently empty) binding set;
    // with a zero count, the documented call needs no array storage.
    // SAFETY: the list is open, count is zero, and null represents the empty array.
    unsafe { set_descriptor_heaps(command_list.as_ptr(), 0, ptr::null()) };
    // The SDK docs mark the index-buffer view and both root-signature pointers
    // optional; null unbinds/ leaves those states unset.
    // SAFETY: these methods take optional pointer arguments on the open list.
    unsafe { ia_set_index_buffer(command_list.as_ptr(), ptr::null()) };
    unsafe { set_graphics_root_signature(command_list.as_ptr(), ptr::null_mut()) };
    unsafe { set_compute_root_signature(command_list.as_ptr(), ptr::null_mut()) };
    // Bind the valid one-constant compute root signature, then update its
    // single 32-bit value. Recording root state does not require a PSO or dispatch.
    unsafe {
        let descriptor_heap_ptr = descriptor_heap.as_ptr();
        set_descriptor_heaps(command_list.as_ptr(), 1, &descriptor_heap_ptr);
        set_compute_root_signature(command_list.as_ptr(), root_signature.as_ptr());
        set_pipeline_state(command_list.as_ptr(), compute_pipeline_state.as_ptr());
        set_compute_root_32bit_constant(command_list.as_ptr(), 0, 0x1234_5678, 0);
        let root_constant_values = [0x8765_4321_u32];
        set_compute_root_32bit_constants(
            command_list.as_ptr(),
            0,
            root_constant_values.len() as u32,
            root_constant_values.as_ptr().cast(),
            0,
        );
        set_compute_root_constant_buffer_view(command_list.as_ptr(), 1, constant_buffer_address);
        set_compute_root_shader_resource_view(command_list.as_ptr(), 2, constant_buffer_address);
        set_compute_root_unordered_access_view(command_list.as_ptr(), 4, unordered_access_address);
        set_compute_root_descriptor_table(command_list.as_ptr(), 3, gpu_descriptor_handle);
        dispatch(command_list.as_ptr(), 1, 1, 1);
        execute_indirect(
            command_list.as_ptr(),
            command_signature.as_ptr(),
            1,
            constant_buffer.as_ptr(),
            0,
            ptr::null_mut(),
            0,
        );
        set_graphics_root_signature(command_list.as_ptr(), root_signature.as_ptr());
        set_graphics_root_32bit_constant(command_list.as_ptr(), 0, 0x2468_ace0, 0);
        set_graphics_root_constant_buffer_view(command_list.as_ptr(), 1, constant_buffer_address);
        set_graphics_root_shader_resource_view(command_list.as_ptr(), 2, constant_buffer_address);
        set_graphics_root_unordered_access_view(command_list.as_ptr(), 4, unordered_access_address);
        set_graphics_root_descriptor_table(command_list.as_ptr(), 3, gpu_descriptor_handle);
        let graphics_root_constant_values = [0x1357_9bdf_u32];
        set_graphics_root_32bit_constants(
            command_list.as_ptr(),
            0,
            graphics_root_constant_values.len() as u32,
            graphics_root_constant_values.as_ptr().cast(),
            0,
        );
    }
    // With zero render targets, a null RTV array means no render targets; a null
    // DSV means no depth-stencil target. FALSE selects the non-contiguous form.
    // SAFETY: both optional arrays are null exactly where the docs permit it.
    unsafe {
        om_set_render_targets(
            command_list.as_ptr(),
            0,
            ptr::null(),
            0, // FALSE
            ptr::null(),
        )
    };
    // The SDK docs permit a zero viewport count and disabling undefined array
    // entries; with no entries, the pointer arrays have no storage to reference.
    // SAFETY: the list is open, both counts are zero, and no array elements are read.
    unsafe { rs_set_viewports(command_list.as_ptr(), 0, ptr::null()) };
    unsafe { rs_set_scissor_rects(command_list.as_ptr(), 0, ptr::null()) };
    // Set a harmless stencil reference value; it is ignored without a draw.
    // SAFETY: OMSetStencilRef takes a UINT and the command list is open.
    unsafe { om_set_stencil_ref(command_list.as_ptr(), 0) };
    // The SDK docs mark the payload pointer optional; size zero supplies no data.
    // SAFETY: the list is open and the optional payload is null with a zero size.
    unsafe { set_marker(command_list.as_ptr(), 0, ptr::null(), 0) };
    // BeginEvent uses the same optional zero-byte payload; pair it with EndEvent.
    // SAFETY: the list is open and the docs permit a null optional payload.
    unsafe { begin_event(command_list.as_ptr(), 0, ptr::null(), 0) };
    // SAFETY: EndEvent has no arguments beyond the live command-list interface.
    unsafe { end_event(command_list.as_ptr()) };
    // BlendFactor is a four-element RGBA array; zeros are valid and require no PSO.
    let blend_factor = [0.0f32; 4];
    // SAFETY: the array contains the four floats required by d3d12.h.
    unsafe { om_set_blend_factor(command_list.as_ptr(), blend_factor.as_ptr()) };
    // The SDK docs mark pViews optional, so a zero-view call needs no array.
    // SAFETY: the list is open, the view count is zero, and null is permitted.
    unsafe { ia_set_vertex_buffers(command_list.as_ptr(), 0, 0, ptr::null()) };
    // A null predicate resource disables predication; offset zero is aligned,
    // and the operation value is ignored while the buffer is null.
    // SAFETY: this is the documented null-resource form on an open command list.
    unsafe { set_predication(command_list.as_ptr(), ptr::null_mut(), 0, 0) };
    // Clear all stream-output target bindings; count zero permits a null view array.
    // SAFETY: the list is open and no array elements are referenced at count zero.
    unsafe { so_set_targets(command_list.as_ptr(), 0, 0, ptr::null()) };
    // The direct list is open and the BUNDLE list has been closed successfully.
    unsafe { execute_bundle(command_list.as_ptr(), bundle_list.as_ptr()) };

    // Bind the matching graphics PSO and a compatible RGBA8 render target,
    // then record a small SV_VertexID triangle. No queue submission or readback.
    let rtv_handle_ptr = &raw const rtv_handle;
    let viewport = Viewport {
        top_left_x: 0.0,
        top_left_y: 0.0,
        width: 64.0,
        height: 64.0,
        min_depth: 0.0,
        max_depth: 1.0,
    };
    let scissor = Rect {
        left: 0,
        top: 0,
        right: 64,
        bottom: 64,
    };
    unsafe {
        set_pipeline_state(command_list.as_ptr(), graphics_pipeline_state.as_ptr());
        om_set_render_targets(
            command_list.as_ptr(),
            1,
            rtv_handle_ptr.cast(),
            0, // FALSE
            ptr::null(),
        );
        rs_set_viewports(command_list.as_ptr(), 1, (&raw const viewport).cast());
        rs_set_scissor_rects(command_list.as_ptr(), 1, (&raw const scissor).cast());
        ia_set_primitive_topology(command_list.as_ptr(), 4); // TRIANGLELIST
        draw_instanced(command_list.as_ptr(), 3, 1, 0, 0);
        ia_set_index_buffer(command_list.as_ptr(), (&raw const index_buffer_view).cast());
        draw_indexed_instanced(command_list.as_ptr(), 3, 1, 0, 0, 0);
    }

    // Exercise topology after ClearState and then close the reopened list cleanly.
    // SAFETY: Reset succeeded, so the list is open; TRIANGLELIST is valid.
    unsafe { ia_set_primitive_topology(command_list.as_ptr(), 4) };
    // SAFETY: the reset list is open and can be closed.
    let hr = unsafe { close(command_list.as_ptr()) };
    assert_eq!(
        hr, S_OK,
        "ID3D12GraphicsCommandList::Close after Reset failed: HRESULT {hr:#010x}"
    );
}
