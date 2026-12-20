//! Native coverage for D3D12 resource inspection, mapping, and fence state.
//!
//! The test uses WARP and dynamically loads the runtime, so it does not require
//! a hardware adapter or a link-time dependency on D3D12.

#![cfg(windows)]

use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::mem::transmute;
use std::ptr;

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
const IID_D3D12_RESOURCE: Guid = Guid {
    data1: 0x6964_42be,
    data2: 0xa72e,
    data3: 0x4059,
    data4: [0xbc, 0x79, 0x5b, 0x5c, 0x98, 0x04, 0x0f, 0xad],
};
const IID_D3D12_FENCE: Guid = Guid {
    data1: 0x0a75_3dcf,
    data2: 0xc4d8,
    data3: 0x4b91,
    data4: [0xad, 0xf6, 0xbe, 0x5a, 0x60, 0xd9, 0x5a, 0x76],
};
const IID_D3D12_COMMAND_SIGNATURE: Guid = Guid {
    data1: 0xc36a_797c,
    data2: 0xec80,
    data3: 0x4f0a,
    data4: [0x89, 0x85, 0xa7, 0xb2, 0x47, 0x50, 0x82, 0xd1],
};
const IID_D3D_DESTRUCTION_NOTIFIER: Guid = Guid {
    data1: 0xa06e_b39a,
    data2: 0x50da,
    data3: 0x425b,
    data4: [0x8c, 0x31, 0x4e, 0xec, 0xd6, 0xc2, 0x70, 0xf3],
};
const IID_TEST_RESOURCE_PRIVATE_DATA: Guid = Guid {
    data1: 0x5e7b_936a,
    data2: 0x6244,
    data3: 0x4db9,
    data4: [0x9a, 0x35, 0x01, 0x49, 0x8f, 0xa8, 0x25, 0x6d],
};

/// Windows LUID from winnt.h.
#[repr(C)]
#[derive(Clone, Copy)]
struct Luid {
    low_part: u32,
    high_part: i32,
}

/// D3D12_INDIRECT_ARGUMENT_DESC from d3d12.h.
#[repr(C)]
struct IndirectArgumentDesc {
    type_: i32,
    payload: [u32; 3],
}

/// D3D12_COMMAND_SIGNATURE_DESC from d3d12.h.
#[repr(C)]
struct CommandSignatureDesc {
    byte_stride: u32,
    argument_desc_count: u32,
    argument_descs: *const IndirectArgumentDesc,
    node_mask: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
    fn CloseHandle(handle: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &'static [u8]) -> Option<Self> {
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}

struct ComOut(*mut c_void);

impl ComOut {
    fn new() -> Self {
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
}

impl Drop for ComOut {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

struct KernelHandle(*mut c_void);

impl KernelHandle {
    fn is_non_null(&self) -> bool {
        !self.0.is_null()
    }
}

impl Drop for KernelHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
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
struct SampleDesc {
    count: u32,
    quality: u32,
}

// D3D12_RESOURCE_DESC from d3d12.h. These are the non-union fields in SDK order.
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
struct PackedMipInfo {
    num_standard_mips: u8,
    num_packed_mips: u8,
    num_tiles_for_packed_mips: u32,
    start_tile_index_in_overall_resource: u32,
}

#[repr(C)]
struct TileShape {
    width_in_texels: u32,
    height_in_texels: u32,
    depth_in_texels: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SubresourceTiling {
    width_in_tiles: u32,
    height_in_tiles: u16,
    depth_in_tiles: u16,
    start_tile_index_in_overall_resource: u32,
}

#[repr(C)]
struct Range {
    begin: usize,
    end: usize,
}

#[repr(C)]
struct FeatureDataArchitecture {
    node_index: u32,
    tile_based_renderer: i32,
    uma: i32,
    cache_coherent_uma: i32,
}

/// A successful Map is paired with Unmap even if a later assertion unwinds.
struct MappedResource {
    resource: *mut c_void,
    data: *mut c_void,
    written: Range,
}

impl MappedResource {
    fn data(&self) -> *mut c_void {
        self.data
    }

    fn set_written(&mut self, begin: usize, end: usize) {
        self.written = Range { begin, end };
    }
}

impl Drop for MappedResource {
    fn drop(&mut self) {
        // ID3D12Resource::Unmap is vtable slot 9.
        unsafe {
            let vtable = *(self.resource as *mut *const *const c_void);
            let unmap: unsafe extern "system" fn(*mut c_void, u32, *const Range) =
                transmute(*vtable.add(9));
            unmap(self.resource, 0, &self.written);
        }
    }
}

#[test]
fn d3d12_resource_description_map_device_heap_and_fence_value() {
    let Some(d3d12) = Module::load(b"d3d12.dll\0") else {
        eprintln!("skipped: optional d3d12.dll is unavailable");
        return;
    };
    let Some(create_d3d12) = d3d12.proc(b"D3D12CreateDevice\0") else {
        eprintln!("skipped: D3D12CreateDevice entrypoint is unavailable");
        return;
    };
    let Some(dxgi) = Module::load(b"dxgi.dll\0") else {
        eprintln!("skipped: optional dxgi.dll is unavailable");
        return;
    };
    let Some(create_factory) = dxgi.proc(b"CreateDXGIFactory1\0") else {
        eprintln!("skipped: CreateDXGIFactory1 entrypoint is unavailable");
        return;
    };

    type CreateFactory = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> i32;
    type EnumWarpAdapter =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    type CreateD3D12 =
        unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> i32;
    type CreateCommittedResource = unsafe extern "system" fn(
        *mut c_void,
        *const HeapProperties,
        u32,
        *const ResourceDesc,
        u32,
        *const c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    type CreateSharedHandle = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *const c_void,
        u32,
        *const u16,
        *mut *mut c_void,
    ) -> i32;
    type OpenSharedHandle =
        unsafe extern "system" fn(*mut c_void, *mut c_void, *const Guid, *mut *mut c_void) -> i32;
    type OpenSharedHandleByName =
        unsafe extern "system" fn(*mut c_void, *const u16, u32, *mut *mut c_void) -> i32;
    type CreateReservedResource = unsafe extern "system" fn(
        *mut c_void,
        *const ResourceDesc,
        u32,
        *const c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    type GetResourceTiling = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *mut u32,
        *mut PackedMipInfo,
        *mut TileShape,
        *mut u32,
        u32,
        *mut SubresourceTiling,
    );
    type CreateFence =
        unsafe extern "system" fn(*mut c_void, u64, u32, *const Guid, *mut *mut c_void) -> i32;
    type GetDeviceRemovedReason = unsafe extern "system" fn(*mut c_void) -> i32;
    type MakeResident = unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void) -> i32;
    type Evict = unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void) -> i32;
    type GetAdapterLuid = unsafe extern "system" fn(*mut c_void, *mut Luid) -> *mut Luid;
    type GetCustomHeapProperties = unsafe extern "system" fn(
        *mut c_void,
        *mut HeapProperties,
        u32,
        i32,
    ) -> *mut HeapProperties;
    type CreateCommandSignature = unsafe extern "system" fn(
        *mut c_void,
        *const CommandSignatureDesc,
        *mut c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    type GetNodeCount = unsafe extern "system" fn(*mut c_void) -> u32;
    type CheckFeatureSupport = unsafe extern "system" fn(*mut c_void, i32, *mut c_void, u32) -> i32;
    type GetDescriptorHandleIncrementSize = unsafe extern "system" fn(*mut c_void, i32) -> u32;
    type GetDevice = unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    // llvm-mingw's d3d12.h represents this aggregate return with an explicit
    // output pointer (WIDL_EXPLICIT_AGGREGATE_RETURNS).
    type GetDesc = unsafe extern "system" fn(*mut c_void, *mut ResourceDesc) -> *mut ResourceDesc;
    type Map = unsafe extern "system" fn(*mut c_void, u32, *const Range, *mut *mut c_void) -> i32;
    type GetGpuVirtualAddress = unsafe extern "system" fn(*mut c_void) -> u64;
    type GetHeapProperties =
        unsafe extern "system" fn(*mut c_void, *mut HeapProperties, *mut i32) -> i32;
    type GetCompletedValue = unsafe extern "system" fn(*mut c_void) -> u64;
    type QueryInterface =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    type DestructionCallback = unsafe extern "system" fn(*mut c_void);
    type RegisterDestructionCallback = unsafe extern "system" fn(
        *mut c_void,
        Option<DestructionCallback>,
        *mut c_void,
        *mut u32,
    ) -> i32;
    type UnregisterDestructionCallback = unsafe extern "system" fn(*mut c_void, u32) -> i32;

    let create_factory: CreateFactory = unsafe { transmute(create_factory) };
    let create_d3d12: CreateD3D12 = unsafe { transmute(create_d3d12) };

    let mut factory = ComOut::new();
    let hr = unsafe { create_factory(&IID_DXGI_FACTORY4, factory.as_mut_ptr()) };
    assert!(hr >= 0, "CreateDXGIFactory1 failed: HRESULT {hr:#010x}");
    assert!(
        factory.is_non_null(),
        "CreateDXGIFactory1 returned a null factory"
    );

    // IDXGIFactory4::EnumWarpAdapter is vtable slot 27.
    let factory_vtable = unsafe { *(factory.as_ptr() as *mut *const *const c_void) };
    let enum_warp_adapter: EnumWarpAdapter = unsafe { transmute(*factory_vtable.add(27)) };
    let mut adapter = ComOut::new();
    let hr =
        unsafe { enum_warp_adapter(factory.as_ptr(), &IID_DXGI_ADAPTER, adapter.as_mut_ptr()) };
    assert!(hr >= 0, "EnumWarpAdapter failed: HRESULT {hr:#010x}");
    assert!(
        adapter.is_non_null(),
        "EnumWarpAdapter returned a null adapter"
    );

    let mut device = ComOut::new();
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
        "D3D12CreateDevice (WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(
        device.is_non_null(),
        "D3D12CreateDevice returned a null device"
    );

    // ID3D12Device::GetDeviceRemovedReason follows CreateFence at slot 37.
    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    let get_device_removed_reason: GetDeviceRemovedReason =
        unsafe { transmute(*device_vtable.add(37)) };
    let hr = unsafe { get_device_removed_reason(device.as_ptr()) };
    assert!(
        hr >= 0,
        "ID3D12Device::GetDeviceRemovedReason failed for live WARP device: HRESULT {hr:#010x}"
    );

    // d3d12.h declares GetAdapterLuid after GetResourceTiling at slot 43.
    // llvm-mingw uses an explicit output pointer for this aggregate return.
    let get_adapter_luid: GetAdapterLuid = unsafe { transmute(*device_vtable.add(43)) };
    let mut adapter_luid = MaybeUninit::<Luid>::uninit();
    let returned_luid = unsafe { get_adapter_luid(device.as_ptr(), adapter_luid.as_mut_ptr()) };
    assert_eq!(
        returned_luid,
        adapter_luid.as_mut_ptr(),
        "ID3D12Device::GetAdapterLuid returned an unexpected aggregate pointer"
    );
    let adapter_luid = unsafe { adapter_luid.assume_init() };
    assert!(
        adapter_luid.low_part != 0 || adapter_luid.high_part != 0,
        "ID3D12Device::GetAdapterLuid returned a null adapter identifier"
    );

    // d3d12.h places GetCustomHeapProperties at slot 26. The SDK aggregate
    // return is passed through an explicit output pointer on llvm-mingw.
    let get_custom_heap_properties: GetCustomHeapProperties =
        unsafe { transmute(*device_vtable.add(26)) };
    let mut custom_heap_properties = MaybeUninit::<HeapProperties>::uninit();
    let returned_properties = unsafe {
        get_custom_heap_properties(
            device.as_ptr(),
            custom_heap_properties.as_mut_ptr(),
            1, // node mask with bit 0 selects the first node
            1, // D3D12_HEAP_TYPE_DEFAULT
        )
    };
    assert_eq!(
        returned_properties,
        custom_heap_properties.as_mut_ptr(),
        "ID3D12Device::GetCustomHeapProperties returned an unexpected aggregate pointer"
    );
    let custom_heap_properties = unsafe { custom_heap_properties.assume_init() };
    assert_eq!(
        custom_heap_properties.type_, 4,
        "GetCustomHeapProperties did not return D3D12_HEAP_TYPE_CUSTOM properties"
    );

    // A DRAW-only signature does not require a root signature. D3D12's command
    // signature structs and the DRAW argument type are defined in d3d12.h.
    assert_eq!(std::mem::size_of::<IndirectArgumentDesc>(), 16);
    assert_eq!(std::mem::size_of::<CommandSignatureDesc>(), 24);
    let draw_argument = IndirectArgumentDesc {
        type_: 0, // D3D12_INDIRECT_ARGUMENT_TYPE_DRAW
        payload: [0; 3],
    };
    let command_signature_desc = CommandSignatureDesc {
        byte_stride: 16, // D3D12_DRAW_ARGUMENTS
        argument_desc_count: 1,
        argument_descs: &draw_argument,
        node_mask: 0,
    };
    // ID3D12Device::CreateCommandSignature is vtable slot 41.
    let create_command_signature: CreateCommandSignature =
        unsafe { transmute(*device_vtable.add(41)) };
    let mut command_signature = ComOut::new();
    let hr = unsafe {
        create_command_signature(
            device.as_ptr(),
            &command_signature_desc,
            ptr::null_mut(),
            &IID_D3D12_COMMAND_SIGNATURE,
            command_signature.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Device::CreateCommandSignature(DRAW) failed: HRESULT {hr:#010x}"
    );
    assert!(
        command_signature.is_non_null(),
        "CreateCommandSignature succeeded with a null signature"
    );

    // ID3D12Device::GetNodeCount is the first device method, vtable slot 7.
    let get_node_count: GetNodeCount = unsafe { transmute(*device_vtable.add(7)) };
    let node_count = unsafe { get_node_count(device.as_ptr()) };
    assert!(
        node_count >= 1,
        "ID3D12Device::GetNodeCount must report at least one node"
    );

    // ID3D12Device::CheckFeatureSupport is vtable slot 13; d3d12.h defines
    // D3D12_FEATURE_ARCHITECTURE as 1 and this four-field structure in order.
    let check_feature_support: CheckFeatureSupport = unsafe { transmute(*device_vtable.add(13)) };
    let mut architecture = FeatureDataArchitecture {
        node_index: 0,
        tile_based_renderer: 0,
        uma: 0,
        cache_coherent_uma: 0,
    };
    let hr = unsafe {
        check_feature_support(
            device.as_ptr(),
            1, // D3D12_FEATURE_ARCHITECTURE
            &raw mut architecture as *mut c_void,
            std::mem::size_of::<FeatureDataArchitecture>() as u32,
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Device::CheckFeatureSupport(D3D12_FEATURE_ARCHITECTURE) failed: HRESULT {hr:#010x}"
    );
    for (name, value) in [
        ("TileBasedRenderer", architecture.tile_based_renderer),
        ("UMA", architecture.uma),
        ("CacheCoherentUMA", architecture.cache_coherent_uma),
    ] {
        assert!(
            value == 0 || value == 1,
            "D3D12_FEATURE_DATA_ARCHITECTURE::{name} should be a BOOL value (0 or 1), got {value}"
        );
    }

    // d3d12.h places GetDescriptorHandleIncrementSize at slot 15
    // (CreateDescriptorHeap is slot 14).
    let get_descriptor_handle_increment_size: GetDescriptorHandleIncrementSize =
        unsafe { transmute(*device_vtable.add(15)) };
    let descriptor_increment = unsafe { get_descriptor_handle_increment_size(device.as_ptr(), 0) }; // CBV_SRV_UAV
    assert_ne!(
        descriptor_increment, 0,
        "CBV_SRV_UAV descriptor increment must be nonzero"
    );

    // Create a small upload-heap buffer to exercise the resource APIs.
    let create_committed_resource: CreateCommittedResource =
        unsafe { transmute(*device_vtable.add(27)) };
    // ID3D12Device::CreateReservedResource is slot 30.
    let create_reserved_resource: CreateReservedResource =
        unsafe { transmute(*device_vtable.add(30)) };
    let create_fence: CreateFence = unsafe { transmute(*device_vtable.add(36)) };

    let reserved_texture_desc = ResourceDesc {
        dimension: 3, // D3D12_RESOURCE_DIMENSION_TEXTURE2D
        alignment: 0,
        width: 256,
        height: 256,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: 28, // DXGI_FORMAT_R8G8B8A8_UNORM
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        layout: 2, // D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE
        flags: 0,
    };
    let mut reserved_texture = ComOut::new();
    let hr = unsafe {
        create_reserved_resource(
            device.as_ptr(),
            &reserved_texture_desc,
            0, // D3D12_RESOURCE_STATE_COMMON
            ptr::null(),
            &IID_D3D12_RESOURCE,
            reserved_texture.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Device::CreateReservedResource failed: HRESULT {hr:#010x}"
    );
    assert!(
        reserved_texture.is_non_null(),
        "CreateReservedResource succeeded with a null texture"
    );

    assert_eq!(std::mem::size_of::<PackedMipInfo>(), 12);
    assert_eq!(std::mem::size_of::<TileShape>(), 12);
    assert_eq!(std::mem::size_of::<SubresourceTiling>(), 12);
    // ID3D12Device::GetResourceTiling is slot 42. First query the aggregate
    // tiling data and the number of subresource entries with an empty output.
    let get_resource_tiling: GetResourceTiling = unsafe { transmute(*device_vtable.add(42)) };
    let mut total_tile_count = 0_u32;
    let mut packed_mip_info = PackedMipInfo {
        num_standard_mips: 0,
        num_packed_mips: 0,
        num_tiles_for_packed_mips: 0,
        start_tile_index_in_overall_resource: 0,
    };
    let mut tile_shape = TileShape {
        width_in_texels: 0,
        height_in_texels: 0,
        depth_in_texels: 0,
    };
    let mut subresource_tiling_count = 0_u32;
    unsafe {
        get_resource_tiling(
            device.as_ptr(),
            reserved_texture.as_ptr(),
            &mut total_tile_count,
            &mut packed_mip_info,
            &mut tile_shape,
            &mut subresource_tiling_count,
            0,
            ptr::null_mut(),
        );
    }
    assert!(
        total_tile_count > 0,
        "GetResourceTiling returned no tiles for the nonempty reserved texture"
    );
    assert!(
        tile_shape.width_in_texels > 0
            && tile_shape.height_in_texels > 0
            && tile_shape.depth_in_texels > 0,
        "GetResourceTiling returned an empty standard tile shape"
    );
    if subresource_tiling_count > 0 {
        let mut subresource_tilings = vec![
            SubresourceTiling {
                width_in_tiles: 0,
                height_in_tiles: 0,
                depth_in_tiles: 0,
                start_tile_index_in_overall_resource: 0,
            };
            subresource_tiling_count as usize
        ];
        let mut returned_count = subresource_tiling_count;
        unsafe {
            get_resource_tiling(
                device.as_ptr(),
                reserved_texture.as_ptr(),
                &mut total_tile_count,
                &mut packed_mip_info,
                &mut tile_shape,
                &mut returned_count,
                0,
                subresource_tilings.as_mut_ptr(),
            );
        }
        assert!(
            returned_count > 0,
            "GetResourceTiling returned an empty tiling array on the filled query"
        );
        assert!(
            subresource_tilings[0].width_in_tiles > 0
                && subresource_tilings[0].height_in_tiles > 0
                && subresource_tilings[0].depth_in_tiles > 0,
            "GetResourceTiling returned an empty first subresource tiling"
        );
    }

    let heap_properties = HeapProperties {
        type_: 2,                  // D3D12_HEAP_TYPE_UPLOAD
        cpu_page_property: 0,      // D3D12_CPU_PAGE_PROPERTY_UNKNOWN
        memory_pool_preference: 0, // D3D12_MEMORY_POOL_UNKNOWN
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let buffer_desc = ResourceDesc {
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
    let mut resource = ComOut::new();
    let hr = unsafe {
        create_committed_resource(
            device.as_ptr(),
            &heap_properties,
            0, // D3D12_HEAP_FLAG_NONE
            &buffer_desc,
            0xac3, // D3D12_RESOURCE_STATE_GENERIC_READ
            ptr::null(),
            &IID_D3D12_RESOURCE,
            resource.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Device::CreateCommittedResource(upload buffer) failed: HRESULT {hr:#010x}"
    );
    assert!(
        resource.is_non_null(),
        "CreateCommittedResource succeeded with a null resource"
    );

    let shared_heap_properties = HeapProperties {
        type_: 1, // D3D12_HEAP_TYPE_DEFAULT
        cpu_page_property: 0,
        memory_pool_preference: 0,
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let shared_buffer_desc = ResourceDesc {
        dimension: 1, // D3D12_RESOURCE_DIMENSION_BUFFER
        alignment: 0,
        width: 64,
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
    let mut shared_resource = ComOut::new();
    let hr = unsafe {
        create_committed_resource(
            device.as_ptr(),
            &shared_heap_properties,
            1, // D3D12_HEAP_FLAG_SHARED
            &shared_buffer_desc,
            0, // D3D12_RESOURCE_STATE_COMMON
            ptr::null(),
            &IID_D3D12_RESOURCE,
            shared_resource.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateCommittedResource(SHARED buffer) failed: HRESULT {hr:#010x}"
    );
    assert!(
        shared_resource.is_non_null(),
        "CreateCommittedResource(SHARED buffer) returned null"
    );
    // ID3D12Device::CreateSharedHandle is slot 31. GENERIC_ALL is the access
    // mask required for a D3D12 resource shared handle. Give the object a
    // process-unique name for OpenSharedHandleByName below.
    let create_shared_handle: CreateSharedHandle = unsafe { transmute(*device_vtable.add(31)) };
    let shared_name: Vec<u16> = format!("kikizake-d3d12-share-{}", std::process::id())
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let mut raw_shared_handle = ptr::null_mut();
    let hr = unsafe {
        create_shared_handle(
            device.as_ptr(),
            shared_resource.as_ptr(),
            ptr::null(),
            0x1000_0000, // GENERIC_ALL
            shared_name.as_ptr(),
            &mut raw_shared_handle,
        )
    };
    let shared_handle = KernelHandle(raw_shared_handle);
    assert!(
        hr >= 0,
        "ID3D12Device::CreateSharedHandle failed: HRESULT {hr:#010x}"
    );
    assert!(
        shared_handle.is_non_null(),
        "CreateSharedHandle succeeded with a null handle"
    );
    // ID3D12Device::OpenSharedHandle is slot 32. Reopen the local shared
    // resource using its exact interface IID; both returned references are RAII-owned.
    let open_shared_handle: OpenSharedHandle = unsafe { transmute(*device_vtable.add(32)) };
    let mut reopened_resource = ComOut::new();
    let hr = unsafe {
        open_shared_handle(
            device.as_ptr(),
            shared_handle.0,
            &IID_D3D12_RESOURCE,
            reopened_resource.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Device::OpenSharedHandle failed: HRESULT {hr:#010x}"
    );
    assert!(
        reopened_resource.is_non_null(),
        "OpenSharedHandle succeeded with a null resource"
    );
    // ID3D12Device::OpenSharedHandleByName is slot 33.
    let open_shared_handle_by_name: OpenSharedHandleByName =
        unsafe { transmute(*device_vtable.add(33)) };
    let mut raw_named_handle = ptr::null_mut();
    let hr = unsafe {
        open_shared_handle_by_name(
            device.as_ptr(),
            shared_name.as_ptr(),
            0x1000_0000, // GENERIC_ALL
            &mut raw_named_handle,
        )
    };
    let named_handle = KernelHandle(raw_named_handle);
    assert!(
        hr >= 0,
        "ID3D12Device::OpenSharedHandleByName failed: HRESULT {hr:#010x}"
    );
    assert!(
        named_handle.is_non_null(),
        "OpenSharedHandleByName succeeded with a null handle"
    );

    // ID3D12Device::MakeResident is slot 34 and accepts an array of pageable
    // objects. The committed resource is already resident; the documented call
    // is still valid and must complete successfully.
    let make_resident: MakeResident = unsafe { transmute(*device_vtable.add(34)) };
    let resource_ptr = resource.as_ptr();
    let hr = unsafe { make_resident(device.as_ptr(), 1, &resource_ptr) };
    assert!(
        hr >= 0,
        "ID3D12Device::MakeResident(committed resource) failed: HRESULT {hr:#010x}"
    );

    // Create a separate DEFAULT-heap buffer, which is a pageable resource and
    // is not referenced by any submitted command list.
    let default_heap_properties = HeapProperties {
        type_: 1, // D3D12_HEAP_TYPE_DEFAULT
        cpu_page_property: 0,
        memory_pool_preference: 0,
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let default_buffer_desc = ResourceDesc {
        dimension: 1, // D3D12_RESOURCE_DIMENSION_BUFFER
        alignment: 0,
        width: 64,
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
    let mut evict_target = ComOut::new();
    let hr = unsafe {
        create_committed_resource(
            device.as_ptr(),
            &default_heap_properties,
            0, // D3D12_HEAP_FLAG_NONE
            &default_buffer_desc,
            0, // D3D12_RESOURCE_STATE_COMMON
            ptr::null(),
            &IID_D3D12_RESOURCE,
            evict_target.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateCommittedResource(DEFAULT evict target) failed: HRESULT {hr:#010x}"
    );
    assert!(
        evict_target.is_non_null(),
        "CreateCommittedResource(DEFAULT evict target) returned null"
    );
    // ID3D12Device::Evict is slot 35. The new DEFAULT-heap resource is not
    // in flight, so it is safe to request eviction before releasing it.
    let evict: Evict = unsafe { transmute(*device_vtable.add(35)) };
    let evict_target_ptr = evict_target.as_ptr();
    let hr = unsafe { evict(device.as_ptr(), 1, &evict_target_ptr) };
    assert!(
        hr >= 0,
        "ID3D12Device::Evict(DEFAULT resource) failed: HRESULT {hr:#010x}"
    );

    let resource_vtable = unsafe { *(resource.as_ptr() as *mut *const *const c_void) };
    // ID3D12Resource slots follow IUnknown, ID3D12Object, and ID3D12DeviceChild.
    // ID3D12Object contributes GetPrivateData/SetPrivateData/
    // SetPrivateDataInterface/SetName at slots 3/4/5/6.
    type SetName = unsafe extern "system" fn(*mut c_void, *const u16) -> i32;
    type GetPrivateData =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut u32, *mut c_void) -> i32;
    type SetPrivateData =
        unsafe extern "system" fn(*mut c_void, *const Guid, u32, *const c_void) -> i32;
    let get_private_data: GetPrivateData = unsafe { transmute(*resource_vtable.add(3)) };
    let set_private_data: SetPrivateData = unsafe { transmute(*resource_vtable.add(4)) };
    let set_name: SetName = unsafe { transmute(*resource_vtable.add(6)) };
    let name: Vec<u16> = "kikizake D3D12 upload fixture"
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let hr = unsafe { set_name(resource.as_ptr(), name.as_ptr()) };
    if hr == 0x887a_0002u32 as i32 {
        eprintln!(
            "ID3D12Object::SetName returned DXGI_ERROR_NOT_FOUND; \
             the runtime exposes no debug-name store"
        );
    } else {
        assert!(hr >= 0, "ID3D12Object::SetName failed: HRESULT {hr:#010x}");
    }

    let private_data = b"D3D12 resource private bytes";
    let hr = unsafe {
        set_private_data(
            resource.as_ptr(),
            &IID_TEST_RESOURCE_PRIVATE_DATA,
            private_data.len() as u32,
            private_data.as_ptr().cast(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Object::SetPrivateData failed: HRESULT {hr:#010x}"
    );
    // First query the required size with no output buffer, then allocate
    // exactly that amount before asking the runtime to copy the payload.
    let mut returned_size = 0u32;
    let hr = unsafe {
        get_private_data(
            resource.as_ptr(),
            &IID_TEST_RESOURCE_PRIVATE_DATA,
            &mut returned_size,
            ptr::null_mut(),
        )
    };
    assert!(
        hr == 0 || hr == 0x887a_0003u32 as i32, // S_OK or DXGI_ERROR_MORE_DATA
        "size-only GetPrivateData failed: HRESULT {hr:#010x}"
    );
    assert_eq!(returned_size as usize, private_data.len());
    let mut returned_private_data = vec![0u8; returned_size as usize];
    let hr = unsafe {
        get_private_data(
            resource.as_ptr(),
            &IID_TEST_RESOURCE_PRIVATE_DATA,
            &mut returned_size,
            returned_private_data.as_mut_ptr().cast(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Object::GetPrivateData failed: HRESULT {hr:#010x}"
    );
    assert_eq!(returned_size as usize, private_data.len());
    assert_eq!(returned_private_data, private_data);

    let get_device: GetDevice = unsafe { transmute(*resource_vtable.add(7)) };
    let map: Map = unsafe { transmute(*resource_vtable.add(8)) };
    let get_desc: GetDesc = unsafe { transmute(*resource_vtable.add(10)) };
    let get_gpu_virtual_address: GetGpuVirtualAddress =
        unsafe { transmute(*resource_vtable.add(11)) };
    let get_heap_properties: GetHeapProperties = unsafe { transmute(*resource_vtable.add(14)) };

    let mut desc_out = MaybeUninit::<ResourceDesc>::uninit();
    let desc_ptr = unsafe { get_desc(resource.as_ptr(), desc_out.as_mut_ptr()) };
    assert!(!desc_ptr.is_null(), "GetDesc returned a null descriptor");
    let desc = unsafe { desc_out.assume_init() };
    assert_eq!(desc.dimension, 1, "resource dimension should be BUFFER");
    assert_eq!(desc.width, buffer_desc.width);
    assert_eq!(desc.height, 1);
    assert_eq!(desc.depth_or_array_size, 1);
    assert_eq!(desc.mip_levels, 1);
    assert_eq!(desc.format, 0, "buffer format should be UNKNOWN");
    assert_eq!(desc.sample_desc.count, 1);
    assert_eq!(desc.sample_desc.quality, 0);
    assert_eq!(desc.layout, 1, "buffer layout should be ROW_MAJOR");
    assert_eq!(desc.flags, 0);

    let mut returned_device = ComOut::new();
    let hr = unsafe {
        get_device(
            resource.as_ptr(),
            &IID_D3D12_DEVICE,
            returned_device.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Resource::GetDevice failed: HRESULT {hr:#010x}"
    );
    assert!(
        returned_device.is_non_null(),
        "GetDevice succeeded with a null device"
    );

    let mut returned_heap_properties = HeapProperties {
        type_: 0,
        cpu_page_property: 0,
        memory_pool_preference: 0,
        creation_node_mask: 0,
        visible_node_mask: 0,
    };
    let mut heap_flags = 0;
    let hr = unsafe {
        get_heap_properties(
            resource.as_ptr(),
            &mut returned_heap_properties,
            &mut heap_flags,
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Resource::GetHeapProperties failed: HRESULT {hr:#010x}"
    );
    assert_eq!(
        returned_heap_properties.type_, 2,
        "resource should report its UPLOAD heap type"
    );
    assert_eq!(
        heap_flags, 0xc0,
        "upload buffer heap should report ALLOW_ONLY_BUFFERS"
    );

    let gpu_address = unsafe { get_gpu_virtual_address(resource.as_ptr()) };
    assert_ne!(
        gpu_address, 0,
        "non-empty buffer should have a nonzero GPU virtual address"
    );

    // An empty read range tells D3D12 the CPU will not read preexisting contents.
    let no_reads = Range { begin: 0, end: 0 };
    let mut mapped_ptr = ptr::null_mut();
    let hr = unsafe { map(resource.as_ptr(), 0, &no_reads, &mut mapped_ptr) };
    assert!(hr >= 0, "ID3D12Resource::Map failed: HRESULT {hr:#010x}");
    let mut mapped = MappedResource {
        resource: resource.as_ptr(),
        data: mapped_ptr,
        written: Range { begin: 0, end: 0 },
    };
    assert!(
        !mapped.data().is_null(),
        "Map succeeded with a null pointer"
    );
    let payload = [0x12u8, 0x34, 0x56, 0x78];
    unsafe {
        ptr::copy_nonoverlapping(payload.as_ptr(), mapped.data() as *mut u8, payload.len());
    }
    mapped.set_written(0, payload.len());
    drop(mapped);

    let mut fence = ComOut::new();
    let initial_fence_value = 7u64;
    let hr = unsafe {
        create_fence(
            device.as_ptr(),
            initial_fence_value,
            0,
            &IID_D3D12_FENCE,
            fence.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Device::CreateFence failed: HRESULT {hr:#010x}"
    );
    assert!(
        fence.is_non_null(),
        "CreateFence succeeded with a null fence"
    );

    // ID3D12Fence::GetCompletedValue is vtable slot 8.
    let fence_vtable = unsafe { *(fence.as_ptr() as *mut *const *const c_void) };
    let get_completed_value: GetCompletedValue = unsafe { transmute(*fence_vtable.add(8)) };
    let completed_value = unsafe { get_completed_value(fence.as_ptr()) };
    assert_eq!(
        completed_value, initial_fence_value,
        "new fence must report its documented initial completed value"
    );

    // d3dcommon.h declares this optional IUnknown interface and its exact
    // callback ABI as void (__stdcall *)(void *data). Probe the device first,
    // then the resource; older runtimes may expose neither interface.
    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    let query_interface: QueryInterface = unsafe { transmute(*device_vtable) };
    let mut notifier = ComOut::new();
    let mut notifier_hr = unsafe {
        query_interface(
            device.as_ptr(),
            &IID_D3D_DESTRUCTION_NOTIFIER,
            notifier.as_mut_ptr(),
        )
    };
    if notifier_hr == 0x8000_4002u32 as i32 {
        notifier_hr = unsafe {
            query_interface(
                resource.as_ptr(),
                &IID_D3D_DESTRUCTION_NOTIFIER,
                notifier.as_mut_ptr(),
            )
        };
    }
    if notifier_hr == 0x8000_4002u32 as i32 {
        eprintln!(
            "skipped ID3DDestructionNotifier: WARP device/resource does not expose the interface"
        );
    } else {
        assert!(
            notifier_hr >= 0,
            "QueryInterface(ID3DDestructionNotifier) failed: HRESULT {notifier_hr:#010x}"
        );
        assert!(
            notifier.is_non_null(),
            "QueryInterface succeeded with a null ID3DDestructionNotifier"
        );

        // The notifier interface adds Register/Unregister at slots 3 and 4.
        let notifier_vtable = unsafe { *(notifier.as_ptr() as *mut *const *const c_void) };
        let register: RegisterDestructionCallback = unsafe { transmute(*notifier_vtable.add(3)) };
        let unregister: UnregisterDestructionCallback =
            unsafe { transmute(*notifier_vtable.add(4)) };
        let mut callback_id = 0u32;
        let hr = unsafe {
            register(
                notifier.as_ptr(),
                Some(noop_destruction_callback),
                ptr::null_mut(),
                &mut callback_id,
            )
        };
        assert!(
            hr >= 0,
            "ID3DDestructionNotifier::RegisterDestructionCallback failed: HRESULT {hr:#010x}"
        );
        let hr = unsafe { unregister(notifier.as_ptr(), callback_id) };
        assert!(
            hr >= 0,
            "ID3DDestructionNotifier::UnregisterDestructionCallback failed: HRESULT {hr:#010x}"
        );
    }
}

unsafe extern "system" fn noop_destruction_callback(_data: *mut c_void) {}
