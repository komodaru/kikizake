//! D3D12 WARP occlusion-query, reserved-query resolve, and resource discard.
//!
//! DXGI and D3D12 are loaded dynamically. The query and discard are recorded
//! and the list is closed, but never submitted, so no queue or draw is needed.

#![cfg(windows)]

mod native {
    pub mod com;
    pub mod load_ansi;
}

use std::{
    ffi::c_void,
    mem::{align_of, offset_of, size_of, transmute},
    ptr,
};

type HResult = i32;
const DXGI_ERROR_NOT_FOUND: HResult = 0x887a_0002u32 as i32;
const DXGI_ERROR_UNSUPPORTED: HResult = 0x887a_0004u32 as i32;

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
const IID_D3D12_QUERY_HEAP: Guid = Guid {
    data1: 0x0d96_58ae,
    data2: 0xed45,
    data3: 0x469e,
    data4: [0xa6, 0x1d, 0x97, 0x0e, 0xc5, 0x83, 0xca, 0xb4],
};
const IID_D3D12_COMMAND_QUEUE: Guid = Guid {
    data1: 0x0ec8_70a6,
    data2: 0x5d7e,
    data3: 0x4c22,
    data4: [0x8c, 0xfc, 0x5b, 0xaa, 0xe0, 0x76, 0x16, 0xed],
};
const IID_D3D12_HEAP: Guid = Guid {
    data1: 0x6b3b_2502,
    data2: 0x6e51,
    data3: 0x45b3,
    data4: [0x90, 0xee, 0x98, 0x84, 0x26, 0x5e, 0x8d, 0xf3],
};
const IID_D3D12_FENCE: Guid = Guid {
    data1: 0x0a75_3dcf,
    data2: 0xc4d8,
    data3: 0x4b91,
    data4: [0xad, 0xf6, 0xbe, 0x5a, 0x60, 0xd9, 0x5a, 0x76],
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
    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        // SAFETY: this module is live and `name` is a nul-terminated export name.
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

/// Owns one COM interface reference returned by an API call.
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

/// D3D12_QUERY_HEAP_DESC as declared in d3d12.h.
#[repr(C)]
struct QueryHeapDesc {
    type_: i32,
    count: u32,
    node_mask: u32,
}

/// D3D12_HEAP_PROPERTIES as declared in d3d12.h.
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

/// D3D12_RESOURCE_DESC as declared in d3d12.h.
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
struct CommandQueueDesc {
    type_: i32,
    priority: i32,
    flags: i32,
    node_mask: u32,
}

#[repr(C)]
struct HeapDesc {
    size_in_bytes: u64,
    properties: HeapProperties,
    alignment: u64,
    flags: i32,
}

#[repr(C)]
struct TiledResourceCoordinate {
    x: u32,
    y: u32,
    z: u32,
    subresource: u32,
}

#[repr(C)]
struct TileRegionSize {
    num_tiles: u32,
    use_box: i32,
    width: u32,
    height: u16,
    depth: u16,
}

#[repr(C)]
struct FeatureDataMultisampleQualityLevels {
    format: i32,
    sample_count: u32,
    flags: u32,
    num_quality_levels: u32,
}

type CreateFactory = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> HResult;
type EnumWarpAdapter =
    unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
type CreateD3d12 =
    unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> HResult;
type CreateQueryHeap = unsafe extern "system" fn(
    *mut c_void,
    *const QueryHeapDesc,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type CreateFence =
    unsafe extern "system" fn(*mut c_void, u64, u32, *const Guid, *mut *mut c_void) -> HResult;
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
type CreateCommandQueue = unsafe extern "system" fn(
    *mut c_void,
    *const CommandQueueDesc,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type QueueSetMarker = unsafe extern "system" fn(*mut c_void, u32, *const c_void, u32);
type GetTimestampFrequency = unsafe extern "system" fn(*mut c_void, *mut u64) -> HResult;
type GetClockCalibration = unsafe extern "system" fn(*mut c_void, *mut u64, *mut u64) -> HResult;
type QueueBeginEvent = unsafe extern "system" fn(*mut c_void, u32, *const c_void, u32);
type QueueEndEvent = unsafe extern "system" fn(*mut c_void);
type CreateHeap = unsafe extern "system" fn(
    *mut c_void,
    *const HeapDesc,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type CreateReservedResource = unsafe extern "system" fn(
    *mut c_void,
    *const ResourceDesc,
    u32,
    *const c_void,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type UpdateTileMappings = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    u32,
    *const TiledResourceCoordinate,
    *const TileRegionSize,
    *mut c_void,
    u32,
    *const i32,
    *const u32,
    *const u32,
    i32,
);
type CopyTileMappings = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *const TiledResourceCoordinate,
    *mut c_void,
    *const TiledResourceCoordinate,
    *const TileRegionSize,
    i32,
);
type CheckFeatureSupport = unsafe extern "system" fn(*mut c_void, i32, *mut c_void, u32) -> HResult;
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
type BeginOrEndQuery = unsafe extern "system" fn(*mut c_void, *mut c_void, i32, u32);
type ResolveQueryData =
    unsafe extern "system" fn(*mut c_void, *mut c_void, i32, u32, u32, *mut c_void, u64);
type ResolveSubresource =
    unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut c_void, u32, i32);
type DiscardResource = unsafe extern "system" fn(*mut c_void, *mut c_void, *const c_void);
type CopyTiles = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *const TiledResourceCoordinate,
    *const TileRegionSize,
    *mut c_void,
    u64,
    i32,
);
type Close = unsafe extern "system" fn(*mut c_void) -> HResult;

/// Holds all live runtime modules and COM objects for the recording fixture.
///
/// COM fields precede module fields so interfaces are released before their
/// dynamically loaded runtimes are unloaded.
struct OcclusionQueryFixture {
    _factory: ComPtr,
    _adapter: ComPtr,
    _device: ComPtr,
    _query_heap: ComPtr,
    _fence: ComPtr,
    _resolve_target: ComPtr,
    _discard_target: ComPtr,
    _resolve_source_texture: ComPtr,
    _resolve_destination_texture: ComPtr,
    _tile_queue: ComPtr,
    _tile_heap: ComPtr,
    _tiled_resource: ComPtr,
    _tiled_mapping_copy_target: ComPtr,
    _tile_copy_buffer: ComPtr,
    _allocator: ComPtr,
    command_list: ComPtr,
    begin_query: BeginOrEndQuery,
    end_query: BeginOrEndQuery,
    resolve_query_data: ResolveQueryData,
    resolve_subresource: ResolveSubresource,
    discard_resource: DiscardResource,
    copy_tiles: CopyTiles,
    close: Close,
    _d3d12: Module,
    _dxgi: Module,
}

impl OcclusionQueryFixture {
    fn new() -> Option<Self> {
        let d3d12 = Module::load(b"d3d12.dll\0", "optional d3d12.dll")?;
        let Some(create_d3d12_address) = d3d12.proc(b"D3D12CreateDevice\0") else {
            eprintln!("skipped: D3D12CreateDevice export is unavailable");
            return None;
        };
        let dxgi = Module::load(b"dxgi.dll\0", "optional dxgi.dll")?;
        let Some(create_factory_address) = dxgi.proc(b"CreateDXGIFactory1\0") else {
            eprintln!("skipped: CreateDXGIFactory1 export is unavailable");
            return None;
        };

        // SAFETY: these addresses are documented exports with the Windows system ABI.
        let create_d3d12: CreateD3d12 = unsafe { transmute(create_d3d12_address) };
        // SAFETY: CreateDXGIFactory1 has this signature in dxgi.h.
        let create_factory: CreateFactory = unsafe { transmute(create_factory_address) };

        let mut factory = ComPtr::null();
        // SAFETY: request IDXGIFactory4 and provide writable output storage.
        let hr = unsafe { create_factory(&IID_DXGI_FACTORY4, factory.as_mut_ptr()) };
        assert!(hr >= 0, "CreateDXGIFactory1 failed: HRESULT {hr:#010x}");
        assert!(!factory.is_null(), "CreateDXGIFactory1 returned null");

        // IDXGIFactory4::EnumWarpAdapter is slot 27 in dxgi.h.
        let factory_vtable = unsafe { *(factory.as_ptr() as *mut *const *const c_void) };
        // SAFETY: slot 27 has EnumWarpAdapter's documented signature.
        let enum_warp_adapter: EnumWarpAdapter = unsafe { transmute(*factory_vtable.add(27)) };
        let mut adapter = ComPtr::null();
        // SAFETY: request IDXGIAdapter and provide writable output storage.
        let hr =
            unsafe { enum_warp_adapter(factory.as_ptr(), &IID_DXGI_ADAPTER, adapter.as_mut_ptr()) };
        if hr == DXGI_ERROR_NOT_FOUND || hr == DXGI_ERROR_UNSUPPORTED {
            eprintln!("skipped: DXGI reports that the WARP adapter is unavailable");
            return None;
        }
        assert_eq!(hr, 0, "EnumWarpAdapter failed: HRESULT {hr:#010x}");
        assert!(!adapter.is_null(), "EnumWarpAdapter returned null");

        let mut device = ComPtr::null();
        // SAFETY: request a feature-level 11.0 D3D12 device on the WARP adapter.
        let hr = unsafe {
            create_d3d12(
                adapter.as_ptr(),
                0xb000, // D3D_FEATURE_LEVEL_11_0
                &IID_D3D12_DEVICE,
                device.as_mut_ptr(),
            )
        };
        if hr == DXGI_ERROR_UNSUPPORTED {
            eprintln!("skipped: D3D12 is unsupported by the available WARP runtime");
            return None;
        }
        assert_eq!(hr, 0, "D3D12CreateDevice(WARP) failed: HRESULT {hr:#010x}");
        assert!(!device.is_null(), "D3D12CreateDevice returned null");

        let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
        // Query 4x, then 2x quality levels for the resolve format. WARP may
        // expose either count; skip only if both report no supported levels.
        assert_eq!(size_of::<FeatureDataMultisampleQualityLevels>(), 16);
        let check_feature_support: CheckFeatureSupport =
            unsafe { transmute(*device_vtable.add(13)) };
        let mut resolve_sample_count = 0;
        for sample_count in [4_u32, 2] {
            let mut quality_levels = FeatureDataMultisampleQualityLevels {
                format: 28, // DXGI_FORMAT_R8G8B8A8_UNORM
                sample_count,
                flags: 0,
                num_quality_levels: 0,
            };
            let hr = unsafe {
                check_feature_support(
                    device.as_ptr(),
                    4, // D3D12_FEATURE_MULTISAMPLE_QUALITY_LEVELS
                    (&raw mut quality_levels).cast(),
                    size_of::<FeatureDataMultisampleQualityLevels>() as u32,
                )
            };
            assert_eq!(
                hr, 0,
                "CheckFeatureSupport(MULTISAMPLE_QUALITY_LEVELS) failed: HRESULT {hr:#010x}"
            );
            if quality_levels.num_quality_levels > 0 {
                resolve_sample_count = sample_count;
                break;
            }
        }
        if resolve_sample_count == 0 {
            eprintln!("skipped: WARP has no 2x/4x RGBA8 MSAA quality levels for resolve");
            return None;
        }

        // ID3D12Device::CreateQueryHeap is slot 39. d3d12.h declares
        // HRESULT(desc, REFIID, void**) with D3D12_QUERY_HEAP_DESC by pointer.
        // SAFETY: slot 39 and this signature match ID3D12Device in d3d12.h.
        let create_query_heap: CreateQueryHeap = unsafe { transmute(*device_vtable.add(39)) };
        let query_heap_desc = QueryHeapDesc {
            type_: 0, // D3D12_QUERY_HEAP_TYPE_OCCLUSION
            count: 1,
            node_mask: 0,
        };
        let mut query_heap = ComPtr::null();
        // SAFETY: this is a valid single-slot occlusion heap on the single-node WARP device.
        let hr = unsafe {
            create_query_heap(
                device.as_ptr(),
                &query_heap_desc,
                &IID_D3D12_QUERY_HEAP,
                query_heap.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, 0,
            "CreateQueryHeap(OCCLUSION) failed: HRESULT {hr:#010x}"
        );
        assert!(!query_heap.is_null(), "CreateQueryHeap returned null");
        let create_fence: CreateFence = unsafe { transmute(*device_vtable.add(36)) };
        let mut fence = ComPtr::null();
        let hr =
            unsafe { create_fence(device.as_ptr(), 0, 0, &IID_D3D12_FENCE, fence.as_mut_ptr()) };
        assert_eq!(hr, 0, "CreateFence failed: HRESULT {hr:#010x}");
        assert!(!fence.is_null(), "CreateFence returned null");

        // Create a readback-heap buffer in COPY_DEST for the 64-bit query result.
        // ID3D12Device::CreateCommittedResource is vtable slot 27.
        let create_committed_resource: CreateCommittedResource =
            unsafe { transmute(*device_vtable.add(27)) };
        // A DIRECT queue provides the tiled-resource mapping operation used by
        // the later CopyTiles recording.
        let create_command_queue: CreateCommandQueue = unsafe { transmute(*device_vtable.add(8)) };
        let queue_desc = CommandQueueDesc {
            type_: 0, // D3D12_COMMAND_LIST_TYPE_DIRECT
            priority: 0,
            flags: 0,
            node_mask: 0,
        };
        let mut tile_queue = ComPtr::null();
        let hr = unsafe {
            create_command_queue(
                device.as_ptr(),
                &queue_desc,
                &IID_D3D12_COMMAND_QUEUE,
                tile_queue.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, 0,
            "CreateCommandQueue(DIRECT tile mapping) failed: HRESULT {hr:#010x}"
        );
        assert!(!tile_queue.is_null(), "CreateCommandQueue returned null");
        // ID3D12CommandQueue::Wait is slot 15. Value zero is already satisfied
        // by the new fence, so this validates the queue wait path without blocking.
        let tile_queue_vtable = unsafe { *(tile_queue.as_ptr() as *mut *const *const c_void) };
        let wait_for_fence: unsafe extern "system" fn(*mut c_void, *mut c_void, u64) -> HResult =
            unsafe { transmute(*tile_queue_vtable.add(15)) };
        let hr = unsafe { wait_for_fence(tile_queue.as_ptr(), fence.as_ptr(), 0) };
        assert_eq!(hr, 0, "ID3D12CommandQueue::Wait failed: HRESULT {hr:#010x}");
        // ID3D12CommandQueue::GetTimestampFrequency is slot 16.
        let tile_queue_vtable = unsafe { *(tile_queue.as_ptr() as *mut *const *const c_void) };
        let get_timestamp_frequency: GetTimestampFrequency =
            unsafe { transmute(*tile_queue_vtable.add(16)) };
        let mut timestamp_frequency = 0_u64;
        let hr = unsafe { get_timestamp_frequency(tile_queue.as_ptr(), &mut timestamp_frequency) };
        assert_eq!(
            hr, 0,
            "ID3D12CommandQueue::GetTimestampFrequency failed: HRESULT {hr:#010x}"
        );
        assert!(
            timestamp_frequency > 0,
            "GetTimestampFrequency returned zero for the DIRECT WARP queue"
        );
        // ID3D12CommandQueue::SetMarker follows CopyTileMappings at slot 11.
        let set_queue_marker: QueueSetMarker = unsafe { transmute(*tile_queue_vtable.add(11)) };
        // The marker payload is optional when its size is zero.
        unsafe { set_queue_marker(tile_queue.as_ptr(), 0, ptr::null(), 0) };
        // ID3D12CommandQueue::GetClockCalibration follows at slot 17.
        let get_clock_calibration: GetClockCalibration =
            unsafe { transmute(*tile_queue_vtable.add(17)) };
        let mut gpu_timestamp = 0_u64;
        let mut cpu_timestamp = 0_u64;
        let hr = unsafe {
            get_clock_calibration(tile_queue.as_ptr(), &mut gpu_timestamp, &mut cpu_timestamp)
        };
        assert_eq!(
            hr, 0,
            "ID3D12CommandQueue::GetClockCalibration failed: HRESULT {hr:#010x}"
        );

        let tiled_texture_desc = ResourceDesc {
            dimension: 3, // D3D12_RESOURCE_DIMENSION_TEXTURE2D
            alignment: 0,
            width: 128,
            height: 128,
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
        let create_reserved_resource: CreateReservedResource =
            unsafe { transmute(*device_vtable.add(30)) };
        let mut tiled_resource = ComPtr::null();
        let hr = unsafe {
            create_reserved_resource(
                device.as_ptr(),
                &tiled_texture_desc,
                0x400, // D3D12_RESOURCE_STATE_COPY_DEST
                ptr::null(),
                &IID_D3D12_RESOURCE,
                tiled_resource.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, 0,
            "CreateReservedResource(CopyTiles) failed: HRESULT {hr:#010x}"
        );
        assert!(
            !tiled_resource.is_null(),
            "CreateReservedResource returned null"
        );
        let mut tiled_mapping_copy_target = ComPtr::null();
        let hr = unsafe {
            create_reserved_resource(
                device.as_ptr(),
                &tiled_texture_desc,
                0x400, // D3D12_RESOURCE_STATE_COPY_DEST
                ptr::null(),
                &IID_D3D12_RESOURCE,
                tiled_mapping_copy_target.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, 0,
            "CreateReservedResource(mapping-copy target) failed: HRESULT {hr:#010x}"
        );
        assert!(
            !tiled_mapping_copy_target.is_null(),
            "CreateReservedResource(mapping-copy target) returned null"
        );

        let create_heap: CreateHeap = unsafe { transmute(*device_vtable.add(28)) };
        let tile_heap_desc = HeapDesc {
            size_in_bytes: 65_536, // one 64-KiB tile
            properties: HeapProperties {
                type_: 1, // D3D12_HEAP_TYPE_DEFAULT
                cpu_page_property: 0,
                memory_pool_preference: 0,
                creation_node_mask: 1,
                visible_node_mask: 1,
            },
            alignment: 0,
            flags: 0, // D3D12_HEAP_FLAG_NONE
        };
        let mut tile_heap = ComPtr::null();
        let hr = unsafe {
            create_heap(
                device.as_ptr(),
                &tile_heap_desc,
                &IID_D3D12_HEAP,
                tile_heap.as_mut_ptr(),
            )
        };
        assert_eq!(hr, 0, "CreateHeap(tile heap) failed: HRESULT {hr:#010x}");
        assert!(!tile_heap.is_null(), "CreateHeap returned null");

        let tile_coordinate = TiledResourceCoordinate {
            x: 0,
            y: 0,
            z: 0,
            subresource: 0,
        };
        let one_tile_region = TileRegionSize {
            num_tiles: 1,
            use_box: 0, // FALSE
            width: 0,
            height: 0,
            depth: 0,
        };
        let range_flags = [0_i32]; // D3D12_TILE_RANGE_FLAG_NONE
        let heap_offsets = [0_u32];
        let range_tile_counts = [1_u32];
        let update_tile_mappings: UpdateTileMappings =
            unsafe { transmute(*(*(tile_queue.as_ptr() as *mut *const *const c_void)).add(8)) };
        let tile_queue_vtable = unsafe { *(tile_queue.as_ptr() as *mut *const *const c_void) };
        let copy_tile_mappings: CopyTileMappings = unsafe { transmute(*tile_queue_vtable.add(9)) };
        let begin_queue_event: QueueBeginEvent = unsafe { transmute(*tile_queue_vtable.add(12)) };
        let end_queue_event: QueueEndEvent = unsafe { transmute(*tile_queue_vtable.add(13)) };
        unsafe {
            begin_queue_event(tile_queue.as_ptr(), 0, ptr::null(), 0);
            update_tile_mappings(
                tile_queue.as_ptr(),
                tiled_resource.as_ptr(),
                1,
                &tile_coordinate,
                &one_tile_region,
                tile_heap.as_ptr(),
                1,
                range_flags.as_ptr(),
                heap_offsets.as_ptr(),
                range_tile_counts.as_ptr(),
                0, // D3D12_TILE_MAPPING_FLAG_NONE
            );
            copy_tile_mappings(
                tile_queue.as_ptr(),
                tiled_mapping_copy_target.as_ptr(),
                &tile_coordinate,
                tiled_resource.as_ptr(),
                &tile_coordinate,
                &one_tile_region,
                0, // D3D12_TILE_MAPPING_FLAG_NONE
            );
            end_queue_event(tile_queue.as_ptr());
        }

        let tile_copy_buffer_desc = ResourceDesc {
            dimension: 1, // D3D12_RESOURCE_DIMENSION_BUFFER
            alignment: 0,
            width: 65_536,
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
        let tile_copy_heap_properties = HeapProperties {
            type_: 1, // D3D12_HEAP_TYPE_DEFAULT
            cpu_page_property: 0,
            memory_pool_preference: 0,
            creation_node_mask: 1,
            visible_node_mask: 1,
        };
        let mut tile_copy_buffer = ComPtr::null();
        let hr = unsafe {
            create_committed_resource(
                device.as_ptr(),
                &tile_copy_heap_properties,
                0,
                &tile_copy_buffer_desc,
                0x800, // D3D12_RESOURCE_STATE_COPY_SOURCE
                ptr::null(),
                &IID_D3D12_RESOURCE,
                tile_copy_buffer.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, 0,
            "CreateCommittedResource(CopyTiles buffer) failed: HRESULT {hr:#010x}"
        );
        assert!(
            !tile_copy_buffer.is_null(),
            "CreateCommittedResource(CopyTiles buffer) returned null"
        );

        let heap_properties = HeapProperties {
            type_: 3, // D3D12_HEAP_TYPE_READBACK
            cpu_page_property: 0,
            memory_pool_preference: 0,
            creation_node_mask: 1,
            visible_node_mask: 1,
        };
        let resolve_target_desc = ResourceDesc {
            dimension: 1, // D3D12_RESOURCE_DIMENSION_BUFFER
            alignment: 0,
            width: 8,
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
        let mut resolve_target = ComPtr::null();
        let hr = unsafe {
            create_committed_resource(
                device.as_ptr(),
                &heap_properties,
                0, // D3D12_HEAP_FLAG_NONE
                &resolve_target_desc,
                0x400, // D3D12_RESOURCE_STATE_COPY_DEST
                ptr::null(),
                &IID_D3D12_RESOURCE,
                resolve_target.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, 0,
            "CreateCommittedResource(READBACK query result) failed: HRESULT {hr:#010x}"
        );
        assert!(
            !resolve_target.is_null(),
            "CreateCommittedResource succeeded with a null resolve target"
        );

        let resolve_heap_properties = HeapProperties {
            type_: 1, // D3D12_HEAP_TYPE_DEFAULT
            cpu_page_property: 0,
            memory_pool_preference: 0,
            creation_node_mask: 1,
            visible_node_mask: 1,
        };
        let resolve_source_desc = ResourceDesc {
            dimension: 3, // D3D12_RESOURCE_DIMENSION_TEXTURE2D
            alignment: 0,
            width: 64,
            height: 64,
            depth_or_array_size: 1,
            mip_levels: 1,
            format: 28, // DXGI_FORMAT_R8G8B8A8_UNORM
            sample_desc: SampleDesc {
                count: resolve_sample_count,
                quality: 0,
            },
            layout: 0, // D3D12_TEXTURE_LAYOUT_UNKNOWN
            flags: 1,  // D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET
        };
        let resolve_destination_desc = ResourceDesc {
            sample_desc: SampleDesc {
                count: 1,
                quality: 0,
            },
            ..resolve_source_desc
        };
        let mut resolve_source_texture = ComPtr::null();
        let hr = unsafe {
            create_committed_resource(
                device.as_ptr(),
                &resolve_heap_properties,
                0,
                &resolve_source_desc,
                0x2000, // D3D12_RESOURCE_STATE_RESOLVE_SOURCE
                ptr::null(),
                &IID_D3D12_RESOURCE,
                resolve_source_texture.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, 0,
            "CreateCommittedResource(MSAA resolve source) failed: HRESULT {hr:#010x}"
        );
        assert!(
            !resolve_source_texture.is_null(),
            "CreateCommittedResource(MSAA resolve source) returned null"
        );
        let mut resolve_destination_texture = ComPtr::null();
        let hr = unsafe {
            create_committed_resource(
                device.as_ptr(),
                &resolve_heap_properties,
                0,
                &resolve_destination_desc,
                0x1000, // D3D12_RESOURCE_STATE_RESOLVE_DEST
                ptr::null(),
                &IID_D3D12_RESOURCE,
                resolve_destination_texture.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, 0,
            "CreateCommittedResource(resolve destination) failed: HRESULT {hr:#010x}"
        );
        assert!(
            !resolve_destination_texture.is_null(),
            "CreateCommittedResource(resolve destination) returned null"
        );

        let discard_target_desc = ResourceDesc {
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
        let render_target_heap_properties = HeapProperties {
            type_: 1, // D3D12_HEAP_TYPE_DEFAULT
            cpu_page_property: 0,
            memory_pool_preference: 0,
            creation_node_mask: 1,
            visible_node_mask: 1,
        };
        let mut discard_target = ComPtr::null();
        let hr = unsafe {
            create_committed_resource(
                device.as_ptr(),
                &render_target_heap_properties,
                0, // D3D12_HEAP_FLAG_NONE
                &discard_target_desc,
                0x4, // D3D12_RESOURCE_STATE_RENDER_TARGET
                ptr::null(),
                &IID_D3D12_RESOURCE,
                discard_target.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, 0,
            "CreateCommittedResource(render-target discard fixture) failed: HRESULT {hr:#010x}"
        );
        assert!(
            !discard_target.is_null(),
            "CreateCommittedResource(render-target discard fixture) returned null"
        );

        // ID3D12Device::CreateCommandAllocator and CreateCommandList are slots
        // 9 and 12, respectively; both signatures match d3d12.h.
        // SAFETY: device slots 9 and 12 have the documented creation signatures.
        let create_allocator: CreateCommandAllocator = unsafe { transmute(*device_vtable.add(9)) };
        let create_command_list: CreateCommandList = unsafe { transmute(*device_vtable.add(12)) };
        let mut allocator = ComPtr::null();
        // SAFETY: create a DIRECT allocator with its matching IID.
        let hr = unsafe {
            create_allocator(
                device.as_ptr(),
                0, // D3D12_COMMAND_LIST_TYPE_DIRECT
                &IID_D3D12_COMMAND_ALLOCATOR,
                allocator.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, 0,
            "CreateCommandAllocator(DIRECT) failed: HRESULT {hr:#010x}"
        );
        assert!(!allocator.is_null(), "CreateCommandAllocator returned null");

        let mut command_list = ComPtr::null();
        // SAFETY: create an open DIRECT graphics list backed by the live allocator.
        let hr = unsafe {
            create_command_list(
                device.as_ptr(),
                0,
                0, // D3D12_COMMAND_LIST_TYPE_DIRECT
                allocator.as_ptr(),
                ptr::null_mut(), // optional initial pipeline state
                &IID_D3D12_GRAPHICS_COMMAND_LIST,
                command_list.as_mut_ptr(),
            )
        };
        assert_eq!(
            hr, 0,
            "CreateCommandList(DIRECT) failed: HRESULT {hr:#010x}"
        );
        assert!(!command_list.is_null(), "CreateCommandList returned null");

        let command_list_vtable = unsafe { *(command_list.as_ptr() as *mut *const *const c_void) };
        // ResolveSubresource is slot 19 in ID3D12GraphicsCommandList.
        let resolve_subresource: ResolveSubresource =
            unsafe { transmute(*command_list_vtable.add(19)) };
        // ID3D12GraphicsCommandList::BeginQuery and EndQuery are slots 52 and
        // 53; both are void(this, ID3D12QueryHeap*, D3D12_QUERY_TYPE, UINT).
        // SAFETY: these slots and their parameter order match d3d12.h.
        let begin_query: BeginOrEndQuery = unsafe { transmute(*command_list_vtable.add(52)) };
        let end_query: BeginOrEndQuery = unsafe { transmute(*command_list_vtable.add(53)) };
        // ResolveQueryData follows EndQuery at slot 54.
        let resolve_query_data: ResolveQueryData =
            unsafe { transmute(*command_list_vtable.add(54)) };
        // ID3D12GraphicsCommandList::Close is slot 9 and returns HRESULT.
        // SAFETY: slot 9 has the documented Close signature.
        let close: Close = unsafe { transmute(*command_list_vtable.add(9)) };
        // DiscardResource is slot 51 in d3d12.h.
        let discard_resource: DiscardResource = unsafe { transmute(*command_list_vtable.add(51)) };
        // CopyTiles is a graphics command-list method in d3d12.h.
        let copy_tiles: CopyTiles = unsafe { transmute(*command_list_vtable.add(18)) };

        Some(Self {
            _factory: factory,
            _adapter: adapter,
            _device: device,
            _query_heap: query_heap,
            _fence: fence,
            _resolve_target: resolve_target,
            _discard_target: discard_target,
            _resolve_source_texture: resolve_source_texture,
            _resolve_destination_texture: resolve_destination_texture,
            _tile_queue: tile_queue,
            _tile_heap: tile_heap,
            _tiled_resource: tiled_resource,
            _tiled_mapping_copy_target: tiled_mapping_copy_target,
            _tile_copy_buffer: tile_copy_buffer,
            _allocator: allocator,
            command_list,
            begin_query,
            end_query,
            resolve_query_data,
            resolve_subresource,
            discard_resource,
            copy_tiles,
            close,
            _d3d12: d3d12,
            _dxgi: dxgi,
        })
    }

    fn record_and_close(&self) {
        // The list is open, the heap contains query index zero, and occlusion
        // queries can be recorded without a render target or draw call.
        // SAFETY: the pointers and enum/index values describe the created heap.
        unsafe {
            (self.begin_query)(
                self.command_list.as_ptr(),
                self._query_heap.as_ptr(),
                0, // D3D12_QUERY_TYPE_OCCLUSION
                0,
            );
            (self.end_query)(
                self.command_list.as_ptr(),
                self._query_heap.as_ptr(),
                0, // D3D12_QUERY_TYPE_OCCLUSION
                0,
            );
            (self.resolve_query_data)(
                self.command_list.as_ptr(),
                self._query_heap.as_ptr(),
                0, // D3D12_QUERY_TYPE_OCCLUSION
                0, // start query index
                1, // resolve one query
                self._resolve_target.as_ptr(),
                0, // destination buffer offset (8-byte aligned)
            );
            (self.resolve_subresource)(
                self.command_list.as_ptr(),
                self._resolve_destination_texture.as_ptr(),
                0,
                self._resolve_source_texture.as_ptr(),
                0,
                28, // DXGI_FORMAT_R8G8B8A8_UNORM
            );
            // Null region discards the entire RT-capable resource; it was
            // created in RENDER_TARGET state and is not otherwise in use.
            (self.discard_resource)(
                self.command_list.as_ptr(),
                self._discard_target.as_ptr(),
                ptr::null(),
            );
            (self.copy_tiles)(
                self.command_list.as_ptr(),
                self._tiled_resource.as_ptr(),
                &TiledResourceCoordinate {
                    x: 0,
                    y: 0,
                    z: 0,
                    subresource: 0,
                },
                &TileRegionSize {
                    num_tiles: 1,
                    use_box: 0, // FALSE
                    width: 0,
                    height: 0,
                    depth: 0,
                },
                self._tile_copy_buffer.as_ptr(),
                0,
                2, // D3D12_TILE_COPY_FLAG_LINEAR_BUFFER_TO_SWIZZLED_TILED_RESOURCE
            );
        }

        // Close the recorded list without submitting it to a command queue.
        // SAFETY: this is the newly created, still-open graphics command list.
        let hr = unsafe { (self.close)(self.command_list.as_ptr()) };
        assert_eq!(
            hr, 0,
            "ID3D12GraphicsCommandList::Close failed: HRESULT {hr:#010x}"
        );
    }
}

#[test]
fn d3d12_warp_occlusion_query_heap_discard_and_recording() {
    // Verify the descriptor's C ABI layout used by ID3D12Device::CreateQueryHeap.
    assert_eq!(size_of::<QueryHeapDesc>(), 12);
    assert_eq!(align_of::<QueryHeapDesc>(), 4);
    assert_eq!(offset_of!(QueryHeapDesc, type_), 0);
    assert_eq!(offset_of!(QueryHeapDesc, count), 4);
    assert_eq!(offset_of!(QueryHeapDesc, node_mask), 8);
    assert_eq!(size_of::<HeapProperties>(), 20);
    assert_eq!(align_of::<HeapProperties>(), 4);
    assert_eq!(size_of::<HeapDesc>(), 48);
    assert_eq!(offset_of!(HeapDesc, size_in_bytes), 0);
    assert_eq!(offset_of!(HeapDesc, properties), 8);
    assert_eq!(offset_of!(HeapDesc, alignment), 32);
    assert_eq!(offset_of!(HeapDesc, flags), 40);
    assert_eq!(size_of::<SampleDesc>(), 8);
    assert_eq!(size_of::<ResourceDesc>(), 56);
    assert_eq!(align_of::<ResourceDesc>(), 8);

    if let Some(fixture) = OcclusionQueryFixture::new() {
        fixture.record_and_close();
    }
}
