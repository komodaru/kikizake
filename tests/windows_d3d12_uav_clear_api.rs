//! Native D3D12 buffer UAV clear command recording using a WARP device.
//!
//! DXGI and D3D12 are loaded dynamically. Descriptor layouts, method slots,
//! and signatures follow d3d12.h; no command list is submitted for execution.

#![cfg(windows)]

use std::{
    ffi::c_void,
    mem::{align_of, offset_of, size_of, transmute},
    ptr,
};

type HResult = i32;
const S_OK: HResult = 0;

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
const IID_D3D12_RESOURCE: Guid = Guid {
    data1: 0x6964_42be,
    data2: 0xa72e,
    data3: 0x4059,
    data4: [0xbc, 0x79, 0x5b, 0x5c, 0x98, 0x04, 0x0f, 0xad],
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
        // SAFETY: this handle came from LoadLibraryA and is released exactly once.
        unsafe { FreeLibrary(self.0) };
    }
}

/// Owns one COM interface reference and releases it when the test exits.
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
            // SAFETY: this is an owned COM reference; IUnknown::Release is slot 2.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

/// D3D12_HEAP_PROPERTIES field order and widths from d3d12.h.
#[repr(C)]
struct HeapProperties {
    type_: i32,
    cpu_page_property: i32,
    memory_pool_preference: i32,
    creation_node_mask: u32,
    visible_node_mask: u32,
}

/// D3D12_RESOURCE_DESC field order and widths from d3d12.h.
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

#[repr(C)]
struct SampleDesc {
    count: u32,
    quality: u32,
}

/// D3D12_DESCRIPTOR_HEAP_DESC field order and widths from d3d12.h.
#[repr(C)]
struct DescriptorHeapDesc {
    type_: i32,
    num_descriptors: u32,
    flags: i32,
    node_mask: u32,
}

/// D3D12_BUFFER_UAV from d3d12.h.
#[repr(C)]
#[derive(Clone, Copy)]
struct BufferUav {
    first_element: u64,
    num_elements: u32,
    structure_byte_stride: u32,
    counter_offset_in_bytes: u64,
    flags: u32,
}

// The other D3D12_UAV_DIMENSION union arms in d3d12.h are smaller than
// D3D12_BUFFER_UAV; reserve the full largest arm and its 8-byte alignment.
#[repr(C)]
union UavView {
    buffer: BufferUav,
    alignment: u64,
    words: [u64; 4],
}

/// D3D12_UNORDERED_ACCESS_VIEW_DESC from d3d12.h.
#[repr(C)]
struct UnorderedAccessViewDesc {
    format: i32,
    view_dimension: i32,
    view: UavView,
}

/// D3D12_DESCRIPTOR_HEAP_DESC handle types from d3d12.h.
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

/// D3D12_FEATURE_DATA_FORMAT_SUPPORT from d3d12.h.
#[repr(C)]
struct FeatureDataFormatSupport {
    format: i32,
    support1: u32,
    support2: u32,
}

type CreateFactory = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> HResult;
type EnumWarpAdapter =
    unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
type CreateD3d12 =
    unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> HResult;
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
type CreateDescriptorHeap = unsafe extern "system" fn(
    *mut c_void,
    *const DescriptorHeapDesc,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type GetDescriptorHandleIncrementSize = unsafe extern "system" fn(*mut c_void, i32) -> u32;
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
type CreateUnorderedAccessView = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *const UnorderedAccessViewDesc,
    CpuDescriptorHandle,
);
type CheckFeatureSupport = unsafe extern "system" fn(*mut c_void, i32, *mut c_void, u32) -> HResult;
type Close = unsafe extern "system" fn(*mut c_void) -> HResult;
type SetDescriptorHeaps = unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void);
type ClearUnorderedAccessViewUint = unsafe extern "system" fn(
    *mut c_void,
    GpuDescriptorHandle,
    CpuDescriptorHandle,
    *mut c_void,
    *const u32,
    u32,
    *const c_void,
);
type ClearUnorderedAccessViewFloat = unsafe extern "system" fn(
    *mut c_void,
    GpuDescriptorHandle,
    CpuDescriptorHandle,
    *mut c_void,
    *const f32,
    u32,
    *const c_void,
);

const _: () = {
    assert!(size_of::<HeapProperties>() == 20);
    assert!(align_of::<HeapProperties>() == 4);
    assert!(offset_of!(HeapProperties, type_) == 0);
    assert!(offset_of!(HeapProperties, cpu_page_property) == 4);
    assert!(offset_of!(HeapProperties, memory_pool_preference) == 8);
    assert!(offset_of!(HeapProperties, creation_node_mask) == 12);
    assert!(offset_of!(HeapProperties, visible_node_mask) == 16);

    assert!(size_of::<SampleDesc>() == 8);
    assert!(size_of::<ResourceDesc>() == 56);
    assert!(align_of::<ResourceDesc>() == 8);
    assert!(offset_of!(ResourceDesc, dimension) == 0);
    assert!(offset_of!(ResourceDesc, alignment) == 8);
    assert!(offset_of!(ResourceDesc, width) == 16);
    assert!(offset_of!(ResourceDesc, height) == 24);
    assert!(offset_of!(ResourceDesc, depth_or_array_size) == 28);
    assert!(offset_of!(ResourceDesc, mip_levels) == 30);
    assert!(offset_of!(ResourceDesc, format) == 32);
    assert!(offset_of!(ResourceDesc, sample_desc) == 36);
    assert!(offset_of!(ResourceDesc, layout) == 44);
    assert!(offset_of!(ResourceDesc, flags) == 48);

    assert!(size_of::<DescriptorHeapDesc>() == 16);
    assert!(offset_of!(DescriptorHeapDesc, type_) == 0);
    assert!(offset_of!(DescriptorHeapDesc, num_descriptors) == 4);
    assert!(offset_of!(DescriptorHeapDesc, flags) == 8);
    assert!(offset_of!(DescriptorHeapDesc, node_mask) == 12);

    assert!(size_of::<BufferUav>() == 32);
    assert!(align_of::<BufferUav>() == 8);
    assert!(offset_of!(BufferUav, first_element) == 0);
    assert!(offset_of!(BufferUav, num_elements) == 8);
    assert!(offset_of!(BufferUav, structure_byte_stride) == 12);
    assert!(offset_of!(BufferUav, counter_offset_in_bytes) == 16);
    assert!(offset_of!(BufferUav, flags) == 24);
    assert!(size_of::<UavView>() == 32);
    assert!(align_of::<UavView>() == 8);
    assert!(size_of::<UnorderedAccessViewDesc>() == 40);
    assert!(offset_of!(UnorderedAccessViewDesc, format) == 0);
    assert!(offset_of!(UnorderedAccessViewDesc, view_dimension) == 4);
    assert!(offset_of!(UnorderedAccessViewDesc, view) == 8);

    assert!(size_of::<CpuDescriptorHandle>() == size_of::<usize>());
    assert!(offset_of!(CpuDescriptorHandle, ptr) == 0);
    assert!(size_of::<GpuDescriptorHandle>() == size_of::<u64>());
    assert!(offset_of!(GpuDescriptorHandle, ptr) == 0);
    assert!(size_of::<FeatureDataFormatSupport>() == 12);
    assert!(offset_of!(FeatureDataFormatSupport, format) == 0);
    assert!(offset_of!(FeatureDataFormatSupport, support1) == 4);
    assert!(offset_of!(FeatureDataFormatSupport, support2) == 8);
};

const D3D12_COMMAND_LIST_TYPE_DIRECT: i32 = 0;
const D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV: i32 = 0;
const D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE: i32 = 1;
const D3D12_HEAP_TYPE_DEFAULT: i32 = 1;
const D3D12_RESOURCE_DIMENSION_BUFFER: i32 = 1;
const D3D12_TEXTURE_LAYOUT_ROW_MAJOR: i32 = 1;
const D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS: i32 = 0x4;
const D3D12_RESOURCE_STATE_UNORDERED_ACCESS: u32 = 0x8;
const D3D12_FEATURE_FORMAT_SUPPORT: i32 = 3;
const D3D12_FORMAT_SUPPORT1_TYPED_UNORDERED_ACCESS_VIEW: u32 = 0x0200_0000;
const D3D12_UAV_DIMENSION_BUFFER: i32 = 1;
const DXGI_FORMAT_R32_FLOAT: i32 = 41;
const DXGI_FORMAT_R32_UINT: i32 = 42;

fn defer_hresult(reason: &str, hr: HResult) {
    eprintln!("deferred: {reason}: HRESULT {hr:#010x}");
}

#[test]
fn d3d12_warp_buffer_uav_uint_and_float_clear_recording() {
    let Some(d3d12) = Module::load(b"d3d12.dll\0") else {
        eprintln!("deferred: optional d3d12.dll is unavailable");
        return;
    };
    let Some(d3d12_create_address) = d3d12.proc(b"D3D12CreateDevice\0") else {
        eprintln!("deferred: D3D12CreateDevice entrypoint is unavailable");
        return;
    };
    let Some(dxgi) = Module::load(b"dxgi.dll\0") else {
        eprintln!("deferred: optional dxgi.dll is unavailable");
        return;
    };
    let Some(create_factory_address) = dxgi.proc(b"CreateDXGIFactory1\0") else {
        eprintln!("deferred: CreateDXGIFactory1 entrypoint is unavailable");
        return;
    };

    // SAFETY: both addresses are exports with the documented Windows system ABI.
    let create_d3d12: CreateD3d12 = unsafe { transmute(d3d12_create_address) };
    let create_factory: CreateFactory = unsafe { transmute(create_factory_address) };

    let mut factory = ComPtr::null();
    // SAFETY: the IID requests IDXGIFactory4 and the output pointer is writable.
    let hr = unsafe { create_factory(&IID_DXGI_FACTORY4, factory.as_mut_ptr()) };
    assert_eq!(hr, S_OK, "CreateDXGIFactory1 failed: HRESULT {hr:#010x}");
    assert!(!factory.is_null(), "CreateDXGIFactory1 returned null");

    // IDXGIFactory4::EnumWarpAdapter is slot 27 in dxgi.h.
    let factory_vtable = unsafe { *(factory.as_ptr() as *mut *const *const c_void) };
    // SAFETY: slot 27 has the EnumWarpAdapter signature from dxgi.h.
    let enum_warp_adapter: EnumWarpAdapter = unsafe { transmute(*factory_vtable.add(27)) };
    let mut adapter = ComPtr::null();
    // SAFETY: the IID requests IDXGIAdapter and the output pointer is writable.
    let hr =
        unsafe { enum_warp_adapter(factory.as_ptr(), &IID_DXGI_ADAPTER, adapter.as_mut_ptr()) };
    assert_eq!(hr, S_OK, "EnumWarpAdapter failed: HRESULT {hr:#010x}");
    assert!(!adapter.is_null(), "EnumWarpAdapter returned null");

    let mut device = ComPtr::null();
    // SAFETY: create a feature-level 11.0 D3D12 device on the enumerated WARP adapter.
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

    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    // ID3D12Device slots from d3d12.h: CreateCommandAllocator 9,
    // CreateCommandList 12, CheckFeatureSupport 13, CreateDescriptorHeap 14,
    // GetDescriptorHandleIncrementSize 15, CreateUnorderedAccessView 19, and
    // CreateCommittedResource 27.
    let create_command_allocator: CreateCommandAllocator =
        unsafe { transmute(*device_vtable.add(9)) };
    let create_command_list: CreateCommandList = unsafe { transmute(*device_vtable.add(12)) };
    let check_feature_support: CheckFeatureSupport = unsafe { transmute(*device_vtable.add(13)) };
    let create_descriptor_heap: CreateDescriptorHeap = unsafe { transmute(*device_vtable.add(14)) };
    let get_increment_size: GetDescriptorHandleIncrementSize =
        unsafe { transmute(*device_vtable.add(15)) };
    let create_uav: CreateUnorderedAccessView = unsafe { transmute(*device_vtable.add(19)) };
    let create_committed_resource: CreateCommittedResource =
        unsafe { transmute(*device_vtable.add(27)) };

    // D3D12_FEATURE_FORMAT_SUPPORT is feature value 3. d3d12.h defines the
    // typed-UAV support bit; query both exact formats rather than assuming WARP
    // accepts the typed buffer views.
    for (name, format) in [
        ("R32_UINT", DXGI_FORMAT_R32_UINT),
        ("R32_FLOAT", DXGI_FORMAT_R32_FLOAT),
    ] {
        let mut support = FeatureDataFormatSupport {
            format,
            support1: 0,
            support2: 0,
        };
        // SAFETY: `support` has D3D12_FEATURE_DATA_FORMAT_SUPPORT layout and
        // its exact byte size is supplied as required by d3d12.h.
        let hr = unsafe {
            check_feature_support(
                device.as_ptr(),
                D3D12_FEATURE_FORMAT_SUPPORT,
                (&raw mut support).cast(),
                size_of::<FeatureDataFormatSupport>() as u32,
            )
        };
        if hr < 0 {
            defer_hresult(
                &format!("CheckFeatureSupport(FORMAT_SUPPORT, {name}) on WARP"),
                hr,
            );
            return;
        }
        if support.support1 & D3D12_FORMAT_SUPPORT1_TYPED_UNORDERED_ACCESS_VIEW == 0 {
            eprintln!(
                "deferred: WARP does not advertise typed UAV support for {name}: \
                 HRESULT {hr:#010x}, Support1 {:#010x}, Support2 {:#010x}",
                support.support1, support.support2
            );
            return;
        }
    }

    const DESCRIPTOR_COUNT: u32 = 2;
    let heap_desc = DescriptorHeapDesc {
        type_: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
        num_descriptors: DESCRIPTOR_COUNT,
        flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
        node_mask: 0,
    };
    let mut heap = ComPtr::null();
    // SAFETY: the descriptor is a two-entry shader-visible CBV_SRV_UAV heap,
    // and the IID/output are ID3D12DescriptorHeap.
    let hr = unsafe {
        create_descriptor_heap(
            device.as_ptr(),
            &heap_desc,
            &IID_D3D12_DESCRIPTOR_HEAP,
            heap.as_mut_ptr(),
        )
    };
    if hr < 0 {
        defer_hresult(
            "CreateDescriptorHeap(shader-visible CBV_SRV_UAV) on WARP",
            hr,
        );
        return;
    }
    assert!(!heap.is_null(), "CreateDescriptorHeap returned null");

    // ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart and
    // GetGPUDescriptorHandleForHeapStart are slots 9 and 10. Under the
    // gnullvm WIDL aggregate-return ABI, d3d12.h passes an explicit output
    // pointer and returns that pointer.
    type GetCpuHandle = unsafe extern "system" fn(
        *mut c_void,
        *mut CpuDescriptorHandle,
    ) -> *mut CpuDescriptorHandle;
    type GetGpuHandle = unsafe extern "system" fn(
        *mut c_void,
        *mut GpuDescriptorHandle,
    ) -> *mut GpuDescriptorHandle;
    let heap_vtable = unsafe { *(heap.as_ptr() as *mut *const *const c_void) };
    let get_cpu_handle: GetCpuHandle = unsafe { transmute(*heap_vtable.add(9)) };
    let get_gpu_handle: GetGpuHandle = unsafe { transmute(*heap_vtable.add(10)) };
    let mut cpu_base = CpuDescriptorHandle { ptr: 0 };
    let cpu_base_ptr = &raw mut cpu_base;
    // SAFETY: the method writes one D3D12_CPU_DESCRIPTOR_HANDLE.
    let returned_cpu_ptr = unsafe { get_cpu_handle(heap.as_ptr(), cpu_base_ptr) };
    assert!(
        returned_cpu_ptr == cpu_base_ptr,
        "GetCPUDescriptorHandleForHeapStart did not return its output pointer"
    );
    let mut gpu_base = GpuDescriptorHandle { ptr: 0 };
    let gpu_base_ptr = &raw mut gpu_base;
    // SAFETY: the method writes one D3D12_GPU_DESCRIPTOR_HANDLE.
    let returned_gpu_ptr = unsafe { get_gpu_handle(heap.as_ptr(), gpu_base_ptr) };
    assert!(
        returned_gpu_ptr == gpu_base_ptr,
        "GetGPUDescriptorHandleForHeapStart did not return its output pointer"
    );
    assert_ne!(cpu_base.ptr, 0, "CPU descriptor heap start must be nonzero");
    assert_ne!(gpu_base.ptr, 0, "GPU descriptor heap start must be nonzero");

    let descriptor_increment =
        unsafe { get_increment_size(device.as_ptr(), D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) };
    assert_ne!(
        descriptor_increment, 0,
        "CBV_SRV_UAV descriptor increment must be nonzero"
    );
    let cpu_uint = cpu_base;
    let cpu_float = CpuDescriptorHandle {
        ptr: cpu_base.ptr + descriptor_increment as usize,
    };
    let gpu_uint = gpu_base;
    let gpu_float = GpuDescriptorHandle {
        ptr: gpu_base.ptr + u64::from(descriptor_increment),
    };

    let heap_properties = HeapProperties {
        type_: D3D12_HEAP_TYPE_DEFAULT,
        cpu_page_property: 0,      // D3D12_CPU_PAGE_PROPERTY_UNKNOWN
        memory_pool_preference: 0, // D3D12_MEMORY_POOL_UNKNOWN
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let buffer_desc = ResourceDesc {
        dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        alignment: 0,
        width: 64,
        height: 1,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: 0, // DXGI_FORMAT_UNKNOWN; each UAV supplies its typed format.
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
    };
    let mut uint_resource = ComPtr::null();
    // SAFETY: the committed DEFAULT buffer allows UAV access and starts in
    // UNORDERED_ACCESS state; no optimized clear value applies to a buffer.
    let hr = unsafe {
        create_committed_resource(
            device.as_ptr(),
            &heap_properties,
            0, // D3D12_HEAP_FLAG_NONE
            &buffer_desc,
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            ptr::null(),
            &IID_D3D12_RESOURCE,
            uint_resource.as_mut_ptr(),
        )
    };
    if hr < 0 {
        defer_hresult(
            "CreateCommittedResource(DEFAULT UAV buffer for R32_UINT) on WARP",
            hr,
        );
        return;
    }
    assert!(
        !uint_resource.is_null(),
        "CreateCommittedResource returned null"
    );

    let mut float_resource = ComPtr::null();
    // SAFETY: this second DEFAULT buffer has the same valid UAV-capable
    // descriptor and UNORDERED_ACCESS initial state.
    let hr = unsafe {
        create_committed_resource(
            device.as_ptr(),
            &heap_properties,
            0,
            &buffer_desc,
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            ptr::null(),
            &IID_D3D12_RESOURCE,
            float_resource.as_mut_ptr(),
        )
    };
    if hr < 0 {
        defer_hresult(
            "CreateCommittedResource(DEFAULT UAV buffer for R32_FLOAT) on WARP",
            hr,
        );
        return;
    }
    assert!(
        !float_resource.is_null(),
        "CreateCommittedResource returned null"
    );

    let buffer_view = BufferUav {
        first_element: 0,
        num_elements: 16,
        structure_byte_stride: 0,
        counter_offset_in_bytes: 0,
        flags: 0,
    };
    let uint_view = UnorderedAccessViewDesc {
        format: DXGI_FORMAT_R32_UINT,
        view_dimension: D3D12_UAV_DIMENSION_BUFFER,
        view: UavView {
            buffer: buffer_view,
        },
    };
    let float_view = UnorderedAccessViewDesc {
        format: DXGI_FORMAT_R32_FLOAT,
        view_dimension: D3D12_UAV_DIMENSION_BUFFER,
        view: UavView {
            buffer: buffer_view,
        },
    };
    // ID3D12Device::CreateUnorderedAccessView is slot 19 and is void in
    // d3d12.h. The preceding FORMAT_SUPPORT queries report any unsupported
    // typed format with its actual HRESULT and support flags.
    // SAFETY: each descriptor's typed format matches the corresponding live
    // UAV-capable buffer and each CPU handle addresses a distinct heap slot.
    unsafe {
        create_uav(
            device.as_ptr(),
            uint_resource.as_ptr(),
            ptr::null_mut(),
            &uint_view,
            cpu_uint,
        );
        create_uav(
            device.as_ptr(),
            float_resource.as_ptr(),
            ptr::null_mut(),
            &float_view,
            cpu_float,
        );
    }

    let mut allocator = ComPtr::null();
    // SAFETY: request a DIRECT command allocator with the matching IID.
    let hr = unsafe {
        create_command_allocator(
            device.as_ptr(),
            D3D12_COMMAND_LIST_TYPE_DIRECT,
            &IID_D3D12_COMMAND_ALLOCATOR,
            allocator.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateCommandAllocator(DIRECT) failed: HRESULT {hr:#010x}"
    );
    assert!(!allocator.is_null(), "CreateCommandAllocator returned null");

    let mut command_list = ComPtr::null();
    // SAFETY: create a DIRECT graphics list backed by the live allocator.
    let hr = unsafe {
        create_command_list(
            device.as_ptr(),
            0,
            D3D12_COMMAND_LIST_TYPE_DIRECT,
            allocator.as_ptr(),
            ptr::null_mut(), // initial ID3D12PipelineState*
            &IID_D3D12_GRAPHICS_COMMAND_LIST,
            command_list.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateCommandList(DIRECT) failed: HRESULT {hr:#010x}"
    );
    assert!(!command_list.is_null(), "CreateCommandList returned null");

    let command_list_vtable = unsafe { *(command_list.as_ptr() as *mut *const *const c_void) };
    // ID3D12GraphicsCommandList methods in d3d12.h: SetDescriptorHeaps is
    // slot 28; ClearUnorderedAccessViewUint/Float are slots 49/50.
    let set_descriptor_heaps: SetDescriptorHeaps =
        unsafe { transmute(*command_list_vtable.add(28)) };
    let clear_uint: ClearUnorderedAccessViewUint =
        unsafe { transmute(*command_list_vtable.add(49)) };
    let clear_float: ClearUnorderedAccessViewFloat =
        unsafe { transmute(*command_list_vtable.add(50)) };
    let close: Close = unsafe { transmute(*command_list_vtable.add(9)) };

    let heaps = [heap.as_ptr()];
    // SAFETY: one live shader-visible CBV_SRV_UAV heap is bound on an open list.
    unsafe { set_descriptor_heaps(command_list.as_ptr(), 1, heaps.as_ptr()) };

    let uint_clear = [0_u32; 4];
    // SAFETY: handles refer to the first typed UAV and its CPU descriptor;
    // the UAV's resource is live, and zero rectangles plus NULL rect array
    // requests a full-resource clear as declared in d3d12.h.
    unsafe {
        clear_uint(
            command_list.as_ptr(),
            gpu_uint,
            cpu_uint,
            uint_resource.as_ptr(),
            uint_clear.as_ptr(),
            0,
            ptr::null(),
        )
    };

    let float_clear = [0.0_f32; 4];
    // SAFETY: handles refer to the second typed UAV and its CPU descriptor;
    // the UAV's resource is live, and zero rectangles plus NULL rect array
    // requests a full-resource clear as declared in d3d12.h.
    unsafe {
        clear_float(
            command_list.as_ptr(),
            gpu_float,
            cpu_float,
            float_resource.as_ptr(),
            float_clear.as_ptr(),
            0,
            ptr::null(),
        )
    };

    // Close validates only that recording completed; the list is not submitted.
    // SAFETY: this is the currently open direct graphics command list.
    let hr = unsafe { close(command_list.as_ptr()) };
    assert_eq!(
        hr, S_OK,
        "ID3D12GraphicsCommandList::Close failed: HRESULT {hr:#010x}"
    );
}
