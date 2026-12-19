//! Native coverage for D3D12 descriptor heap creation and handle queries.
//!
//! The test dynamically loads DXGI and D3D12 and uses WARP, so it does not
//! depend on a hardware adapter or a link-time D3D12 dependency.

#![cfg(windows)]

use std::{
    ffi::c_void,
    mem::{align_of, offset_of, size_of, transmute},
    ptr,
};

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
const IID_D3D12_DESCRIPTOR_HEAP: Guid = Guid {
    data1: 0x8efb_471d,
    data2: 0x616c,
    data3: 0x4f49,
    data4: [0x90, 0xf7, 0x12, 0x7b, 0xb7, 0x63, 0xfa, 0x51],
};
const IID_D3D12_COMMAND_QUEUE: Guid = Guid {
    data1: 0x0ec8_70a6,
    data2: 0x5d7e,
    data3: 0x4c22,
    data4: [0x8c, 0xfc, 0x5b, 0xaa, 0xe0, 0x76, 0x16, 0xed],
};
const IID_D3D12_RESOURCE: Guid = Guid {
    data1: 0x6964_42be,
    data2: 0xa72e,
    data3: 0x4059,
    data4: [0xbc, 0x79, 0x5b, 0x5c, 0x98, 0x04, 0x0f, 0xad],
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

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this guard owns a live COM interface and releases it once.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

/// D3D12_DESCRIPTOR_HEAP_DESC in d3d12.h.
#[repr(C)]
struct DescriptorHeapDesc {
    type_: i32,
    num_descriptors: u32,
    flags: i32,
    node_mask: u32,
}

/// D3D12_CPU_DESCRIPTOR_HANDLE contains SIZE_T in d3d12.h.
#[repr(C)]
#[derive(Clone, Copy)]
struct CpuDescriptorHandle {
    ptr: usize,
}

/// D3D12_GPU_DESCRIPTOR_HANDLE contains UINT64 in d3d12.h.
#[repr(C)]
struct GpuDescriptorHandle {
    ptr: u64,
}

/// D3D12_COMMAND_QUEUE_DESC in d3d12.h.
#[repr(C)]
struct CommandQueueDesc {
    type_: i32,
    priority: i32,
    flags: i32,
    node_mask: u32,
}

/// D3D12_HEAP_PROPERTIES in d3d12.h.
#[repr(C)]
struct HeapProperties {
    type_: i32,
    cpu_page_property: i32,
    memory_pool_preference: i32,
    creation_node_mask: u32,
    visible_node_mask: u32,
}

/// DXGI_SAMPLE_DESC, embedded in D3D12_RESOURCE_DESC.
#[repr(C)]
struct SampleDesc {
    count: u32,
    quality: u32,
}

/// D3D12_RESOURCE_DESC in d3d12.h.
#[repr(C)]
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

/// D3D12_CONSTANT_BUFFER_VIEW_DESC in d3d12.h.
#[repr(C)]
struct ConstantBufferViewDesc {
    buffer_location: u64,
    size_in_bytes: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct BufferSrv {
    first_element: u64,
    num_elements: u32,
    structure_byte_stride: u32,
    flags: i32,
}

#[repr(C)]
union ShaderResourceViewUnion {
    buffer: BufferSrv,
    raw: [u64; 3],
}

#[repr(C)]
struct ShaderResourceViewDesc {
    format: i32,
    view_dimension: i32,
    shader4_component_mapping: u32,
    union: ShaderResourceViewUnion,
}

/// D3D12_SAMPLER_DESC in d3d12.h.
#[repr(C)]
struct SamplerDesc {
    filter: i32,
    address_u: i32,
    address_v: i32,
    address_w: i32,
    mip_lod_bias: f32,
    max_anisotropy: u32,
    comparison_func: i32,
    border_color: [f32; 4],
    min_lod: f32,
    max_lod: f32,
}

#[test]
fn d3d12_descriptor_heap_creation_desc_handles_and_increment_size() {
    // Verify the SDK C layouts rather than relying on incidental Rust layout.
    assert_eq!(size_of::<DescriptorHeapDesc>(), 16);
    assert_eq!(align_of::<DescriptorHeapDesc>(), 4);
    assert_eq!(offset_of!(DescriptorHeapDesc, type_), 0);
    assert_eq!(offset_of!(DescriptorHeapDesc, num_descriptors), 4);
    assert_eq!(offset_of!(DescriptorHeapDesc, flags), 8);
    assert_eq!(offset_of!(DescriptorHeapDesc, node_mask), 12);
    assert_eq!(size_of::<CpuDescriptorHandle>(), size_of::<usize>());
    assert_eq!(align_of::<CpuDescriptorHandle>(), align_of::<usize>());
    assert_eq!(offset_of!(CpuDescriptorHandle, ptr), 0);
    assert_eq!(size_of::<GpuDescriptorHandle>(), size_of::<u64>());
    assert_eq!(align_of::<GpuDescriptorHandle>(), align_of::<u64>());
    assert_eq!(offset_of!(GpuDescriptorHandle, ptr), 0);
    assert_eq!(size_of::<CommandQueueDesc>(), 16);
    assert_eq!(align_of::<CommandQueueDesc>(), 4);
    assert_eq!(offset_of!(CommandQueueDesc, type_), 0);
    assert_eq!(offset_of!(CommandQueueDesc, priority), 4);
    assert_eq!(offset_of!(CommandQueueDesc, flags), 8);
    assert_eq!(offset_of!(CommandQueueDesc, node_mask), 12);
    assert_eq!(size_of::<HeapProperties>(), 20);
    assert_eq!(align_of::<HeapProperties>(), 4);
    assert_eq!(offset_of!(HeapProperties, type_), 0);
    assert_eq!(offset_of!(HeapProperties, cpu_page_property), 4);
    assert_eq!(offset_of!(HeapProperties, memory_pool_preference), 8);
    assert_eq!(offset_of!(HeapProperties, creation_node_mask), 12);
    assert_eq!(offset_of!(HeapProperties, visible_node_mask), 16);
    assert_eq!(size_of::<SampleDesc>(), 8);
    assert_eq!(align_of::<SampleDesc>(), 4);
    assert_eq!(offset_of!(SampleDesc, count), 0);
    assert_eq!(offset_of!(SampleDesc, quality), 4);
    assert_eq!(size_of::<ResourceDesc>(), 56);
    assert_eq!(align_of::<ResourceDesc>(), 8);
    assert_eq!(offset_of!(ResourceDesc, dimension), 0);
    assert_eq!(offset_of!(ResourceDesc, alignment), 8);
    assert_eq!(offset_of!(ResourceDesc, width), 16);
    assert_eq!(offset_of!(ResourceDesc, height), 24);
    assert_eq!(offset_of!(ResourceDesc, depth_or_array_size), 28);
    assert_eq!(offset_of!(ResourceDesc, mip_levels), 30);
    assert_eq!(offset_of!(ResourceDesc, format), 32);
    assert_eq!(offset_of!(ResourceDesc, sample_desc), 36);
    assert_eq!(offset_of!(ResourceDesc, layout), 44);
    assert_eq!(offset_of!(ResourceDesc, flags), 48);
    assert_eq!(size_of::<ConstantBufferViewDesc>(), 16);
    assert_eq!(align_of::<ConstantBufferViewDesc>(), 8);
    assert_eq!(offset_of!(ConstantBufferViewDesc, buffer_location), 0);
    assert_eq!(offset_of!(ConstantBufferViewDesc, size_in_bytes), 8);
    assert_eq!(size_of::<SamplerDesc>(), 52);
    assert_eq!(align_of::<SamplerDesc>(), 4);
    assert_eq!(offset_of!(SamplerDesc, filter), 0);
    assert_eq!(offset_of!(SamplerDesc, address_u), 4);
    assert_eq!(offset_of!(SamplerDesc, address_v), 8);
    assert_eq!(offset_of!(SamplerDesc, address_w), 12);
    assert_eq!(offset_of!(SamplerDesc, mip_lod_bias), 16);
    assert_eq!(offset_of!(SamplerDesc, max_anisotropy), 20);
    assert_eq!(offset_of!(SamplerDesc, comparison_func), 24);
    assert_eq!(offset_of!(SamplerDesc, border_color), 28);
    assert_eq!(offset_of!(SamplerDesc, min_lod), 44);
    assert_eq!(offset_of!(SamplerDesc, max_lod), 48);

    let Some(d3d12) = Module::load(b"d3d12.dll\0") else {
        eprintln!("skipped: optional d3d12.dll is unavailable");
        return;
    };
    let Some(create_d3d12_address) = d3d12.proc(b"D3D12CreateDevice\0") else {
        eprintln!("skipped: D3D12CreateDevice entrypoint is unavailable");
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

    type CreateFactory = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> i32;
    type EnumWarpAdapter =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    type CreateD3D12 =
        unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> i32;
    type CreateCommandQueue = unsafe extern "system" fn(
        *mut c_void,
        *const CommandQueueDesc,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    type CreateCommittedResource = unsafe extern "system" fn(
        *mut c_void,
        *const HeapProperties,
        u32,
        *const ResourceDesc,
        i32,
        *const c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    type CreateDescriptorHeap = unsafe extern "system" fn(
        *mut c_void,
        *const DescriptorHeapDesc,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    type CreateConstantBufferView =
        unsafe extern "system" fn(*mut c_void, *const ConstantBufferViewDesc, CpuDescriptorHandle);
    type CreateShaderResourceView = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *const ShaderResourceViewDesc,
        CpuDescriptorHandle,
    );
    type CopyDescriptors = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const CpuDescriptorHandle,
        *const u32,
        u32,
        *const CpuDescriptorHandle,
        *const u32,
        i32,
    );
    type CopyDescriptorsSimple =
        unsafe extern "system" fn(*mut c_void, u32, CpuDescriptorHandle, CpuDescriptorHandle, i32);
    type CreateSampler =
        unsafe extern "system" fn(*mut c_void, *const SamplerDesc, CpuDescriptorHandle);
    type GetDescriptorHandleIncrementSize = unsafe extern "system" fn(*mut c_void, i32) -> u32;
    type GetGpuVirtualAddress = unsafe extern "system" fn(*mut c_void) -> u64;
    // llvm-mingw's d3d12.h uses WIDL_EXPLICIT_AGGREGATE_RETURNS: these SDK
    // aggregate-return methods receive a result pointer and return that pointer.
    type GetDesc =
        unsafe extern "system" fn(*mut c_void, *mut DescriptorHeapDesc) -> *mut DescriptorHeapDesc;
    type GetCpuHandle = unsafe extern "system" fn(
        *mut c_void,
        *mut CpuDescriptorHandle,
    ) -> *mut CpuDescriptorHandle;
    type GetGpuHandle = unsafe extern "system" fn(
        *mut c_void,
        *mut GpuDescriptorHandle,
    ) -> *mut GpuDescriptorHandle;
    // d3d12.h's aggregate return is an explicit output pointer in gnullvm.
    type GetCommandQueueDesc =
        unsafe extern "system" fn(*mut c_void, *mut CommandQueueDesc) -> *mut CommandQueueDesc;

    let create_factory: CreateFactory = unsafe { transmute(create_factory_address) };
    let create_d3d12: CreateD3D12 = unsafe { transmute(create_d3d12_address) };

    let mut factory = ComPtr::null();
    // SAFETY: the IID is the SDK IID for IDXGIFactory4 and the output is writable.
    let hr = unsafe { create_factory(&IID_DXGI_FACTORY4, factory.as_mut_ptr()) };
    assert!(hr >= 0, "CreateDXGIFactory1 failed: HRESULT {hr:#010x}");
    assert!(!factory.is_null(), "CreateDXGIFactory1 returned null");

    // IDXGIFactory4::EnumWarpAdapter is slot 27 (IUnknown + IDXGIObject,
    // IDXGIFactory1/2/3 methods); it selects software WARP, not hardware.
    let factory_vtable = unsafe { *(factory.as_ptr() as *mut *const *const c_void) };
    let enum_warp_adapter: EnumWarpAdapter = unsafe { transmute(*factory_vtable.add(27)) };
    let mut adapter = ComPtr::null();
    // SAFETY: this is the documented EnumWarpAdapter ABI and the output is writable.
    let hr =
        unsafe { enum_warp_adapter(factory.as_ptr(), &IID_DXGI_ADAPTER, adapter.as_mut_ptr()) };
    assert!(hr >= 0, "EnumWarpAdapter failed: HRESULT {hr:#010x}");
    assert!(!adapter.is_null(), "EnumWarpAdapter returned null");

    let mut device = ComPtr::null();
    // SAFETY: creates a feature-level 11.0 D3D12 device on the WARP adapter.
    let hr = unsafe {
        create_d3d12(
            adapter.as_ptr(),
            0xb000, // D3D_FEATURE_LEVEL_11_0
            &IID_D3D12_DEVICE,
            device.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "D3D12CreateDevice(WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(!device.is_null(), "D3D12CreateDevice returned null");

    // ID3D12Device::CreateCommandQueue, CreateDescriptorHeap,
    // GetDescriptorHandleIncrementSize, CreateConstantBufferView,
    // CreateShaderResourceView, CreateSampler, CopyDescriptors,
    // CopyDescriptorsSimple, and CreateCommittedResource are slots 8, 14, 15,
    // 17, 18, 22, 23, 24, and 27.
    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    let create_command_queue: CreateCommandQueue = unsafe { transmute(*device_vtable.add(8)) };
    let create_descriptor_heap: CreateDescriptorHeap = unsafe { transmute(*device_vtable.add(14)) };
    let get_increment_size: GetDescriptorHandleIncrementSize =
        unsafe { transmute(*device_vtable.add(15)) };
    let create_constant_buffer_view: CreateConstantBufferView =
        unsafe { transmute(*device_vtable.add(17)) };
    let create_shader_resource_view: CreateShaderResourceView =
        unsafe { transmute(*device_vtable.add(18)) };
    let create_sampler: CreateSampler = unsafe { transmute(*device_vtable.add(22)) };
    let copy_descriptors: CopyDescriptors = unsafe { transmute(*device_vtable.add(23)) };
    let copy_descriptors_simple: CopyDescriptorsSimple =
        unsafe { transmute(*device_vtable.add(24)) };
    let create_committed_resource: CreateCommittedResource =
        unsafe { transmute(*device_vtable.add(27)) };

    const D3D12_COMMAND_LIST_TYPE_DIRECT: i32 = 0;
    const D3D12_COMMAND_QUEUE_FLAG_NONE: i32 = 0;
    let queue_desc = CommandQueueDesc {
        type_: D3D12_COMMAND_LIST_TYPE_DIRECT,
        priority: 0, // D3D12_COMMAND_QUEUE_PRIORITY_NORMAL
        flags: D3D12_COMMAND_QUEUE_FLAG_NONE,
        node_mask: 0,
    };
    let mut queue = ComPtr::null();
    // SAFETY: the descriptor follows d3d12.h and the IID identifies ID3D12CommandQueue.
    let hr = unsafe {
        create_command_queue(
            device.as_ptr(),
            &queue_desc,
            &IID_D3D12_COMMAND_QUEUE,
            queue.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateCommandQueue(DIRECT) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !queue.is_null(),
        "CreateCommandQueue succeeded with null queue"
    );

    // ID3D12CommandQueue inherits ID3D12Pageable through ID3D12DeviceChild;
    // GetDesc is slot 18 after UpdateTileMappings through GetClockCalibration.
    let queue_vtable = unsafe { *(queue.as_ptr() as *mut *const *const c_void) };
    let get_queue_desc: GetCommandQueueDesc = unsafe { transmute(*queue_vtable.add(18)) };
    let mut returned_queue_desc = CommandQueueDesc {
        type_: -1,
        priority: -1,
        flags: -1,
        node_mask: u32::MAX,
    };
    let returned_queue_desc_ptr = &raw mut returned_queue_desc;
    // SAFETY: GetDesc writes one D3D12_COMMAND_QUEUE_DESC to the supplied output.
    let queue_desc_result = unsafe { get_queue_desc(queue.as_ptr(), returned_queue_desc_ptr) };
    assert!(
        queue_desc_result == returned_queue_desc_ptr,
        "aggregate-return ABI should return the command queue descriptor output pointer"
    );
    assert_eq!(
        returned_queue_desc.type_, queue_desc.type_,
        "queue type should remain DIRECT"
    );
    assert_eq!(
        returned_queue_desc.priority, queue_desc.priority,
        "queue priority should remain zero"
    );
    assert_eq!(
        returned_queue_desc.flags, queue_desc.flags,
        "queue flags should remain NONE"
    );
    // A zero creation mask selects the default node. Implementations may retain
    // zero or report node 0 explicitly as bit 0; do not assume a larger node set.
    assert!(
        matches!(returned_queue_desc.node_mask, 0 | 1),
        "zero queue node mask resolved to an unexpected value: {}",
        returned_queue_desc.node_mask
    );

    const D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV: i32 = 0;
    const D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE: i32 = 1;
    let heap_desc = DescriptorHeapDesc {
        type_: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
        num_descriptors: 4,
        flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
        node_mask: 0,
    };
    let mut heap = ComPtr::null();
    // SAFETY: the descriptor matches d3d12.h and IID is ID3D12DescriptorHeap.
    let hr = unsafe {
        create_descriptor_heap(
            device.as_ptr(),
            &heap_desc,
            &IID_D3D12_DESCRIPTOR_HEAP,
            heap.as_mut_ptr(),
        )
    };
    assert!(hr >= 0, "CreateDescriptorHeap failed: HRESULT {hr:#010x}");
    assert!(!heap.is_null(), "CreateDescriptorHeap returned null");

    // ID3D12DescriptorHeap inherits ID3D12DeviceChild::GetDevice at slot 7;
    // its GetDesc/CPU-handle/GPU-handle methods are slots 8, 9, and 10.
    let heap_vtable = unsafe { *(heap.as_ptr() as *mut *const *const c_void) };
    let get_desc: GetDesc = unsafe { transmute(*heap_vtable.add(8)) };
    let get_cpu_handle: GetCpuHandle = unsafe { transmute(*heap_vtable.add(9)) };
    let get_gpu_handle: GetGpuHandle = unsafe { transmute(*heap_vtable.add(10)) };

    let mut returned_desc = DescriptorHeapDesc {
        type_: -1,
        num_descriptors: 0,
        flags: -1,
        node_mask: u32::MAX,
    };
    // SAFETY: GetDesc writes exactly one SDK descriptor into this initialized out slot.
    let returned_desc_ptr = &raw mut returned_desc;
    let desc_result = unsafe { get_desc(heap.as_ptr(), returned_desc_ptr) };
    assert!(
        desc_result == returned_desc_ptr,
        "aggregate-return ABI should return the descriptor output pointer"
    );
    assert_eq!(
        returned_desc.type_, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
        "heap type should be CBV_SRV_UAV"
    );
    assert_eq!(
        returned_desc.num_descriptors, heap_desc.num_descriptors,
        "heap should retain the requested descriptor count"
    );
    assert_eq!(
        returned_desc.flags, D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
        "heap should be shader-visible"
    );
    let mut cpu_handle = CpuDescriptorHandle { ptr: 0 };
    let cpu_handle_ptr = &raw mut cpu_handle;
    // SAFETY: GetCPUDescriptorHandleForHeapStart writes a D3D12_CPU_DESCRIPTOR_HANDLE.
    let cpu_result = unsafe { get_cpu_handle(heap.as_ptr(), cpu_handle_ptr) };
    assert!(
        cpu_result == cpu_handle_ptr,
        "aggregate-return ABI should return the CPU handle output pointer"
    );
    assert_ne!(
        cpu_handle.ptr, 0,
        "CPU descriptor heap start handle must be nonzero"
    );

    const D3D12_HEAP_TYPE_UPLOAD: i32 = 2;
    const D3D12_RESOURCE_DIMENSION_BUFFER: i32 = 1;
    const D3D12_TEXTURE_LAYOUT_ROW_MAJOR: i32 = 1;
    const D3D12_RESOURCE_STATE_GENERIC_READ: i32 = 0xac3;
    const DXGI_FORMAT_UNKNOWN: i32 = 0;
    let upload_heap_properties = HeapProperties {
        type_: D3D12_HEAP_TYPE_UPLOAD,
        cpu_page_property: 0,      // D3D12_CPU_PAGE_PROPERTY_UNKNOWN
        memory_pool_preference: 0, // D3D12_MEMORY_POOL_UNKNOWN
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let constant_buffer_resource_desc = ResourceDesc {
        dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        alignment: 0,
        width: 256,
        height: 1,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: DXGI_FORMAT_UNKNOWN,
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        flags: 0,
    };
    let mut constant_buffer_resource = ComPtr::null();
    // SAFETY: this is a 256-byte UPLOAD buffer in GENERIC_READ state with
    // valid D3D12 resource properties and an owned resource output slot.
    let hr = unsafe {
        create_committed_resource(
            device.as_ptr(),
            &upload_heap_properties,
            0, // D3D12_HEAP_FLAG_NONE
            &constant_buffer_resource_desc,
            D3D12_RESOURCE_STATE_GENERIC_READ,
            ptr::null(),
            &IID_D3D12_RESOURCE,
            constant_buffer_resource.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateCommittedResource(UPLOAD constant buffer) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !constant_buffer_resource.is_null(),
        "CreateCommittedResource returned null"
    );

    // ID3D12Resource::GetGPUVirtualAddress is slot 11.
    let resource_vtable =
        unsafe { *(constant_buffer_resource.as_ptr() as *mut *const *const c_void) };
    let get_gpu_virtual_address: GetGpuVirtualAddress =
        unsafe { transmute(*resource_vtable.add(11)) };
    let gpu_virtual_address = unsafe { get_gpu_virtual_address(constant_buffer_resource.as_ptr()) };
    assert_ne!(
        gpu_virtual_address, 0,
        "constant buffer must have a nonzero GPU virtual address"
    );
    assert_eq!(
        gpu_virtual_address % 256,
        0,
        "constant buffer GPU virtual address must be 256-byte aligned"
    );
    let cbv_desc = ConstantBufferViewDesc {
        buffer_location: gpu_virtual_address,
        size_in_bytes: 256,
    };
    assert_eq!(
        cbv_desc.size_in_bytes % 256,
        0,
        "constant buffer view size must be 256-byte aligned"
    );
    // ID3D12Device::CreateConstantBufferView takes its SDK CPU handle
    // aggregate by value. No execution is required to initialize the heap slot.
    unsafe {
        create_constant_buffer_view(device.as_ptr(), &cbv_desc, cpu_handle);
    }

    // Describe a structured-buffer SRV over the same 256-byte buffer.
    assert_eq!(size_of::<BufferSrv>(), 24);
    assert_eq!(align_of::<BufferSrv>(), 8);
    assert_eq!(size_of::<ShaderResourceViewDesc>(), 40);
    assert_eq!(offset_of!(ShaderResourceViewDesc, union), 16);
    let srv_desc = ShaderResourceViewDesc {
        format: 0,                         // DXGI_FORMAT_UNKNOWN for structured buffers
        view_dimension: 1,                 // D3D12_SRV_DIMENSION_BUFFER
        shader4_component_mapping: 0x1688, // D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING
        union: ShaderResourceViewUnion {
            buffer: BufferSrv {
                first_element: 0,
                num_elements: 64,
                structure_byte_stride: 4,
                flags: 0, // D3D12_BUFFER_SRV_FLAG_NONE
            },
        },
    };
    let descriptor_increment =
        unsafe { get_increment_size(device.as_ptr(), D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) };
    assert_ne!(
        descriptor_increment, 0,
        "CBV_SRV_UAV descriptor handle increment must be nonzero"
    );
    let srv_cpu_handle = CpuDescriptorHandle {
        ptr: cpu_handle.ptr + descriptor_increment as usize,
    };
    // ID3D12Device::CreateShaderResourceView is slot 18. The descriptor heap
    // is shader-visible; the CPU handle addresses its second free descriptor.
    unsafe {
        create_shader_resource_view(
            device.as_ptr(),
            constant_buffer_resource.as_ptr(),
            &srv_desc,
            srv_cpu_handle,
        );
    }

    // Copy the valid CBV into a separate CPU-only heap of the same descriptor
    // type. Both handles come from live heaps; no queue execution is required.
    const D3D12_DESCRIPTOR_HEAP_FLAG_NONE: i32 = 0;
    let copy_target_heap_desc = DescriptorHeapDesc {
        type_: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
        num_descriptors: 2,
        flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
        node_mask: 0,
    };
    let mut copy_target_heap = ComPtr::null();
    let hr = unsafe {
        create_descriptor_heap(
            device.as_ptr(),
            &copy_target_heap_desc,
            &IID_D3D12_DESCRIPTOR_HEAP,
            copy_target_heap.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateDescriptorHeap(CBV copy destination) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !copy_target_heap.is_null(),
        "CreateDescriptorHeap(CBV copy destination) returned null"
    );
    let mut copy_target_cpu_handle = CpuDescriptorHandle { ptr: 0 };
    let copy_target_cpu_handle_ptr = &raw mut copy_target_cpu_handle;
    let copy_target_heap_vtable =
        unsafe { *(copy_target_heap.as_ptr() as *mut *const *const c_void) };
    let get_copy_target_cpu_handle: GetCpuHandle =
        unsafe { transmute(*copy_target_heap_vtable.add(9)) };
    let copy_target_handle_result = unsafe {
        get_copy_target_cpu_handle(copy_target_heap.as_ptr(), copy_target_cpu_handle_ptr)
    };
    assert!(
        copy_target_handle_result == copy_target_cpu_handle_ptr,
        "aggregate-return ABI should return the destination CPU handle output pointer"
    );
    assert_ne!(
        copy_target_cpu_handle.ptr, 0,
        "CBV copy destination CPU descriptor handle must be nonzero"
    );
    // ID3D12Device::CopyDescriptorsSimple is slot 24; copy the CBV first.
    unsafe {
        copy_descriptors_simple(
            device.as_ptr(),
            1,
            copy_target_cpu_handle,
            cpu_handle,
            D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
        );
    }
    let copy_target_srv_handle = CpuDescriptorHandle {
        ptr: copy_target_cpu_handle.ptr + descriptor_increment as usize,
    };
    let destination_range_starts = [copy_target_cpu_handle, copy_target_srv_handle];
    let destination_range_sizes = [1_u32, 1];
    let source_range_starts = [cpu_handle, srv_cpu_handle];
    let source_range_sizes = [1_u32, 1];
    // Copy the CBV and SRV from two source ranges into two destination ranges.
    // The ranges are non-overlapping and all descriptors share one heap type.
    unsafe {
        copy_descriptors(
            device.as_ptr(),
            destination_range_starts.len() as u32,
            destination_range_starts.as_ptr(),
            destination_range_sizes.as_ptr(),
            source_range_starts.len() as u32,
            source_range_starts.as_ptr(),
            source_range_sizes.as_ptr(),
            D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
        );
    }

    const D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER: i32 = 1;
    let sampler_heap_desc = DescriptorHeapDesc {
        type_: D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
        num_descriptors: 1,
        flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
        node_mask: 0,
    };
    let mut sampler_heap = ComPtr::null();
    // SAFETY: a sampler descriptor must be written to a SAMPLER heap.
    let hr = unsafe {
        create_descriptor_heap(
            device.as_ptr(),
            &sampler_heap_desc,
            &IID_D3D12_DESCRIPTOR_HEAP,
            sampler_heap.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateDescriptorHeap(SAMPLER) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !sampler_heap.is_null(),
        "CreateDescriptorHeap(SAMPLER) returned null"
    );

    // Confirm the descriptor's heap type and capacity before using its handle.
    let sampler_heap_vtable = unsafe { *(sampler_heap.as_ptr() as *mut *const *const c_void) };
    let get_sampler_heap_desc: GetDesc = unsafe { transmute(*sampler_heap_vtable.add(8)) };
    let mut returned_sampler_heap_desc = DescriptorHeapDesc {
        type_: -1,
        num_descriptors: 0,
        flags: -1,
        node_mask: u32::MAX,
    };
    let sampler_heap_desc_out = &raw mut returned_sampler_heap_desc;
    // SAFETY: GetDesc writes one D3D12_DESCRIPTOR_HEAP_DESC into this output.
    let sampler_heap_desc_result =
        unsafe { get_sampler_heap_desc(sampler_heap.as_ptr(), sampler_heap_desc_out) };
    assert!(
        sampler_heap_desc_result == sampler_heap_desc_out,
        "aggregate-return ABI should return the sampler heap descriptor output pointer"
    );
    assert_eq!(
        returned_sampler_heap_desc.type_,
        D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER
    );
    assert_eq!(returned_sampler_heap_desc.num_descriptors, 1);
    assert_eq!(
        returned_sampler_heap_desc.flags,
        D3D12_DESCRIPTOR_HEAP_FLAG_NONE
    );

    let mut sampler_cpu_handle = CpuDescriptorHandle { ptr: 0 };
    let sampler_cpu_handle_ptr = &raw mut sampler_cpu_handle;
    // SAFETY: this retrieves the CPU start handle from the SAMPLER heap itself.
    let sampler_cpu_result =
        unsafe { get_cpu_handle(sampler_heap.as_ptr(), sampler_cpu_handle_ptr) };
    assert!(
        sampler_cpu_result == sampler_cpu_handle_ptr,
        "aggregate-return ABI should return the sampler CPU handle output pointer"
    );
    assert_ne!(
        sampler_cpu_handle.ptr, 0,
        "SAMPLER heap CPU descriptor handle must be nonzero"
    );

    const D3D12_FILTER_MIN_MAG_MIP_POINT: i32 = 0;
    const D3D12_TEXTURE_ADDRESS_MODE_CLAMP: i32 = 3;
    const D3D12_COMPARISON_FUNC_ALWAYS: i32 = 8;
    let sampler_desc = SamplerDesc {
        filter: D3D12_FILTER_MIN_MAG_MIP_POINT,
        address_u: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        address_v: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        address_w: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        mip_lod_bias: 0.0,
        max_anisotropy: 1,
        comparison_func: D3D12_COMPARISON_FUNC_ALWAYS,
        border_color: [0.0; 4],
        min_lod: 0.0,
        max_lod: f32::MAX,
    };
    // ID3D12Device::CreateSampler is slot 22 and takes the CPU descriptor
    // handle by value. It is intentionally the SAMPLER heap handle, not the
    // CBV_SRV_UAV handle used above. The void method needs no queue execution.
    unsafe {
        create_sampler(device.as_ptr(), &sampler_desc, sampler_cpu_handle);
    }

    let mut gpu_handle = GpuDescriptorHandle { ptr: 0 };
    let gpu_handle_ptr = &raw mut gpu_handle;
    // SAFETY: GetGPUDescriptorHandleForHeapStart writes a D3D12_GPU_DESCRIPTOR_HANDLE.
    let gpu_result = unsafe { get_gpu_handle(heap.as_ptr(), gpu_handle_ptr) };
    assert!(
        gpu_result == gpu_handle_ptr,
        "aggregate-return ABI should return the GPU handle output pointer"
    );
    assert_ne!(
        gpu_handle.ptr, 0,
        "GPU descriptor heap start handle must be nonzero"
    );
}
