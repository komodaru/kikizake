//! End-to-end D3D12 WARP buffer copy from an UPLOAD buffer to a READBACK buffer.
//!
//! DXGI and D3D12 are loaded dynamically. All structures, signatures, and
//! vtable indices below follow the Windows SDK's dxgi.h/d3d12.h declarations.

#![cfg(windows)]

use std::{
    ffi::c_void,
    mem::{align_of, offset_of, size_of, transmute},
    ptr,
};

type HResult = i32;
const S_OK: HResult = 0;
const DXGI_ERROR_NOT_FOUND: HResult = 0x887a_0002u32 as i32;
const DXGI_ERROR_UNSUPPORTED: HResult = 0x887a_0004u32 as i32;
const WAIT_OBJECT_0: u32 = 0;
const INFINITE: u32 = u32::MAX;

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
const IID_D3D12_COMMAND_QUEUE: Guid = Guid {
    data1: 0x0ec8_70a6,
    data2: 0x5d7e,
    data3: 0x4c22,
    data4: [0x8c, 0xfc, 0x5b, 0xaa, 0xe0, 0x76, 0x16, 0xed],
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
const IID_D3D12_FENCE: Guid = Guid {
    data1: 0x0a75_3dcf,
    data2: 0xc4d8,
    data3: 0x4b91,
    data4: [0xad, 0xf6, 0xbe, 0x5a, 0x60, 0xd9, 0x5a, 0x76],
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
    fn CreateEventW(
        event_attributes: *const c_void,
        manual_reset: i32,
        initial_state: i32,
        name: *const u16,
    ) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &'static [u8]) -> Option<Self> {
        // SAFETY: name is a nul-terminated DLL name.
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        // SAFETY: this is a live module and name is a nul-terminated export name.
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
            // SAFETY: this guard owns a live COM interface; IUnknown::Release is slot 2.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

/// D3D12_HEAP_PROPERTIES from d3d12.h.
#[repr(C)]
struct HeapProperties {
    type_: i32,
    cpu_page_property: i32,
    memory_pool_preference: i32,
    creation_node_mask: u32,
    visible_node_mask: u32,
}

/// DXGI_SAMPLE_DESC from dxgiformat.h.
#[repr(C)]
struct SampleDesc {
    count: u32,
    quality: u32,
}

/// D3D12_RESOURCE_DESC from d3d12.h (the buffer fields are not a union).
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

/// D3D12_COMMAND_QUEUE_DESC from d3d12.h.
#[repr(C)]
struct CommandQueueDesc {
    type_: i32,
    priority: i32,
    flags: i32,
    node_mask: u32,
}

/// D3D12_RANGE from d3d12.h.
#[repr(C)]
#[derive(Clone, Copy)]
struct Range {
    begin: usize,
    end: usize,
}

/// Closes a valid kernel event handle on all exits, including test panics.
struct Event(*mut c_void);

impl Event {
    fn new() -> Self {
        // SAFETY: null attributes/name request an unnamed auto-reset event.
        let handle = unsafe { CreateEventW(ptr::null(), 0, 0, ptr::null()) };
        assert!(!handle.is_null(), "CreateEventW failed");
        Self(handle)
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        // SAFETY: this is the valid handle returned by CreateEventW.
        unsafe { CloseHandle(self.0) };
    }
}

/// A successful ID3D12Resource::Map is paired with Unmap during unwinding.
struct MappedResource {
    resource: *mut c_void,
    data: *mut u8,
    written: Range,
}

impl MappedResource {
    fn data(&self) -> *mut u8 {
        self.data
    }

    fn set_written(&mut self, range: Range) {
        self.written = range;
    }

    fn bytes(&self, count: usize) -> &[u8] {
        // SAFETY: the successful Map remains active for the lifetime of this guard.
        unsafe { std::slice::from_raw_parts(self.data, count) }
    }
}

impl Drop for MappedResource {
    fn drop(&mut self) {
        // ID3D12Resource::Unmap is slot 9 (IUnknown + Object + DeviceChild + Map).
        unsafe {
            let vtable = *(self.resource as *mut *const *const c_void);
            let unmap: Unmap = transmute(*vtable.add(9));
            unmap(self.resource, 0, &self.written);
        }
    }
}

type CreateFactory = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> HResult;
type EnumWarpAdapter =
    unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
type CreateD3d12 =
    unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> HResult;
type CreateCommandQueue = unsafe extern "system" fn(
    *mut c_void,
    *const CommandQueueDesc,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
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
type CreateCommittedResource = unsafe extern "system" fn(
    *mut c_void,
    *const HeapProperties,
    i32,
    *const ResourceDesc,
    i32,
    *const c_void,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type CreateFence =
    unsafe extern "system" fn(*mut c_void, u64, i32, *const Guid, *mut *mut c_void) -> HResult;
type Map = unsafe extern "system" fn(*mut c_void, u32, *const Range, *mut *mut c_void) -> HResult;
type Unmap = unsafe extern "system" fn(*mut c_void, u32, *const Range);
type Close = unsafe extern "system" fn(*mut c_void) -> HResult;
type CopyBufferRegion =
    unsafe extern "system" fn(*mut c_void, *mut c_void, u64, *mut c_void, u64, u64);
type CopyResource = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void);
type ExecuteCommandLists = unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void);
type QueueSignal = unsafe extern "system" fn(*mut c_void, *mut c_void, u64) -> HResult;
type SetEventOnCompletion = unsafe extern "system" fn(*mut c_void, u64, *mut c_void) -> HResult;

#[test]
fn d3d12_warp_upload_to_readback_copy_preserves_exact_bytes() {
    // Verify the x64 SDK C ABI layouts passed to d3d12.h methods.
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

    assert_eq!(size_of::<CommandQueueDesc>(), 16);
    assert_eq!(align_of::<CommandQueueDesc>(), 4);
    assert_eq!(offset_of!(CommandQueueDesc, type_), 0);
    assert_eq!(offset_of!(CommandQueueDesc, priority), 4);
    assert_eq!(offset_of!(CommandQueueDesc, flags), 8);
    assert_eq!(offset_of!(CommandQueueDesc, node_mask), 12);

    assert_eq!(size_of::<Range>(), 2 * size_of::<usize>());
    assert_eq!(align_of::<Range>(), align_of::<usize>());
    assert_eq!(offset_of!(Range, begin), 0);
    assert_eq!(offset_of!(Range, end), size_of::<usize>());

    let Some(d3d12) = Module::load(b"d3d12.dll\0") else {
        eprintln!("skipped: optional d3d12.dll is unavailable");
        return;
    };
    let Some(create_d3d12_address) = d3d12.proc(b"D3D12CreateDevice\0") else {
        eprintln!("skipped: D3D12CreateDevice export is unavailable");
        return;
    };
    let Some(dxgi) = Module::load(b"dxgi.dll\0") else {
        eprintln!("skipped: optional dxgi.dll is unavailable");
        return;
    };
    let Some(create_factory_address) = dxgi.proc(b"CreateDXGIFactory1\0") else {
        eprintln!("skipped: CreateDXGIFactory1 export is unavailable");
        return;
    };

    // SAFETY: these are the documented exports and have the Windows system ABI.
    let create_d3d12: CreateD3d12 = unsafe { transmute(create_d3d12_address) };
    // SAFETY: CreateDXGIFactory1 has this dxgi.h signature.
    let create_factory: CreateFactory = unsafe { transmute(create_factory_address) };

    let mut factory = ComPtr::null();
    // SAFETY: request IDXGIFactory4 and provide writable interface output storage.
    let hr = unsafe { create_factory(&IID_DXGI_FACTORY4, factory.as_mut_ptr()) };
    assert_eq!(hr, S_OK, "CreateDXGIFactory1 failed: HRESULT {hr:#010x}");
    assert!(!factory.is_null(), "CreateDXGIFactory1 returned null");

    // IDXGIFactory4::EnumWarpAdapter is vtable slot 27 in dxgi.h.
    let factory_vtable = unsafe { *(factory.as_ptr() as *mut *const *const c_void) };
    // SAFETY: slot 27 has the dxgi.h EnumWarpAdapter signature.
    let enum_warp_adapter: EnumWarpAdapter = unsafe { transmute(*factory_vtable.add(27)) };
    let mut adapter = ComPtr::null();
    // SAFETY: request IDXGIAdapter and provide writable output storage.
    let hr =
        unsafe { enum_warp_adapter(factory.as_ptr(), &IID_DXGI_ADAPTER, adapter.as_mut_ptr()) };
    if hr == DXGI_ERROR_NOT_FOUND || hr == DXGI_ERROR_UNSUPPORTED {
        eprintln!("skipped: DXGI reports that the WARP adapter is unavailable");
        return;
    }
    assert_eq!(hr, S_OK, "EnumWarpAdapter failed: HRESULT {hr:#010x}");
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
        return;
    }
    assert_eq!(
        hr, S_OK,
        "D3D12CreateDevice(WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(!device.is_null(), "D3D12CreateDevice returned null");

    // ID3D12Device::CreateCommandQueue is slot 8 in d3d12.h.
    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    // SAFETY: slot 8 is CreateCommandQueue with this descriptor/IID/output signature.
    let create_command_queue: CreateCommandQueue = unsafe { transmute(*device_vtable.add(8)) };
    let queue_desc = CommandQueueDesc {
        type_: 0,    // D3D12_COMMAND_LIST_TYPE_DIRECT
        priority: 0, // D3D12_COMMAND_QUEUE_PRIORITY_NORMAL
        flags: 0,    // D3D12_COMMAND_QUEUE_FLAG_NONE
        node_mask: 0,
    };
    let mut queue = ComPtr::null();
    // SAFETY: the descriptor describes a direct queue on the single-node WARP device.
    let hr = unsafe {
        create_command_queue(
            device.as_ptr(),
            &queue_desc,
            &IID_D3D12_COMMAND_QUEUE,
            queue.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateCommandQueue(DIRECT) failed: HRESULT {hr:#010x}"
    );
    assert!(!queue.is_null(), "CreateCommandQueue returned null");

    // ID3D12Device::CreateCommandAllocator is slot 9.
    let create_command_allocator: CreateCommandAllocator =
        unsafe { transmute(*device_vtable.add(9)) };
    let mut allocator = ComPtr::null();
    // SAFETY: request a direct allocator with the corresponding SDK interface IID.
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
        "CreateCommandAllocator(DIRECT) failed: HRESULT {hr:#010x}"
    );
    assert!(!allocator.is_null(), "CreateCommandAllocator returned null");

    // ID3D12Device::CreateCommandList is slot 12. A new list starts open.
    let create_command_list: CreateCommandList = unsafe { transmute(*device_vtable.add(12)) };
    let mut command_list = ComPtr::null();
    // SAFETY: create a direct graphics list backed by the live direct allocator.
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
    assert_eq!(hr, S_OK, "CreateCommandList failed: HRESULT {hr:#010x}");
    assert!(!command_list.is_null(), "CreateCommandList returned null");

    // CreateCommittedResource is ID3D12Device slot 27; CreateFence is slot 36.
    let create_committed_resource: CreateCommittedResource =
        unsafe { transmute(*device_vtable.add(27)) };
    let create_fence: CreateFence = unsafe { transmute(*device_vtable.add(36)) };

    const BYTE_COUNT: usize = 257;
    let expected: Vec<u8> = (0..BYTE_COUNT)
        .map(|i| (i as u8).wrapping_mul(73).wrapping_add(0x31))
        .collect();
    let buffer_desc = ResourceDesc {
        dimension: 1, // D3D12_RESOURCE_DIMENSION_BUFFER
        alignment: 0,
        width: BYTE_COUNT as u64,
        height: 1,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: 0, // DXGI_FORMAT_UNKNOWN
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        layout: 1, // D3D12_TEXTURE_LAYOUT_ROW_MAJOR
        flags: 0,  // D3D12_RESOURCE_FLAG_NONE
    };
    let upload_properties = HeapProperties {
        type_: 2,                  // D3D12_HEAP_TYPE_UPLOAD
        cpu_page_property: 0,      // D3D12_CPU_PAGE_PROPERTY_UNKNOWN
        memory_pool_preference: 0, // D3D12_MEMORY_POOL_UNKNOWN
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let readback_properties = HeapProperties {
        type_: 3,                  // D3D12_HEAP_TYPE_READBACK
        cpu_page_property: 0,      // D3D12_CPU_PAGE_PROPERTY_UNKNOWN
        memory_pool_preference: 0, // D3D12_MEMORY_POOL_UNKNOWN
        creation_node_mask: 1,
        visible_node_mask: 1,
    };

    let mut source = ComPtr::null();
    // SAFETY: valid buffer descriptor and UPLOAD resources require GENERIC_READ.
    let hr = unsafe {
        create_committed_resource(
            device.as_ptr(),
            &upload_properties,
            0, // D3D12_HEAP_FLAG_NONE
            &buffer_desc,
            0xac3, // D3D12_RESOURCE_STATE_GENERIC_READ
            ptr::null(),
            &IID_D3D12_RESOURCE,
            source.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateCommittedResource(UPLOAD) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !source.is_null(),
        "UPLOAD CreateCommittedResource returned null"
    );

    let mut destination = ComPtr::null();
    // SAFETY: valid buffer descriptor and READBACK resources require COPY_DEST.
    let hr = unsafe {
        create_committed_resource(
            device.as_ptr(),
            &readback_properties,
            0, // D3D12_HEAP_FLAG_NONE
            &buffer_desc,
            0x400, // D3D12_RESOURCE_STATE_COPY_DEST
            ptr::null(),
            &IID_D3D12_RESOURCE,
            destination.as_mut_ptr(),
        )
    };
    assert_eq!(
        hr, S_OK,
        "CreateCommittedResource(READBACK) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !destination.is_null(),
        "READBACK CreateCommittedResource returned null"
    );

    // ID3D12Resource::Map is slot 8; Unmap is slot 9.
    let source_vtable = unsafe { *(source.as_ptr() as *mut *const *const c_void) };
    let source_map: Map = unsafe { transmute(*source_vtable.add(8)) };
    let mut source_data = ptr::null_mut();
    let no_cpu_reads = Range { begin: 0, end: 0 };
    // SAFETY: subresource zero is the only subresource in a buffer; range says no CPU reads.
    let hr = unsafe { source_map(source.as_ptr(), 0, &no_cpu_reads, &mut source_data) };
    assert_eq!(hr, S_OK, "UPLOAD Map failed: HRESULT {hr:#010x}");
    let mut mapped_source = MappedResource {
        resource: source.as_ptr(),
        data: source_data.cast(),
        written: Range { begin: 0, end: 0 },
    };
    assert!(!mapped_source.data().is_null(), "UPLOAD Map returned null");
    // SAFETY: the mapped UPLOAD buffer has BYTE_COUNT writable bytes.
    unsafe {
        ptr::copy_nonoverlapping(expected.as_ptr(), mapped_source.data(), BYTE_COUNT);
    }
    mapped_source.set_written(Range {
        begin: 0,
        end: BYTE_COUNT,
    });
    drop(mapped_source);

    // ID3D12GraphicsCommandList::Close is slot 9. d3d12.h declares
    // CopyBufferRegion at slot 15 with (dst, dstOffset, src, srcOffset, numBytes),
    // and CopyResource at slot 17 with void CopyResource(dst, src).
    let command_list_vtable = unsafe { *(command_list.as_ptr() as *mut *const *const c_void) };
    let close: Close = unsafe { transmute(*command_list_vtable.add(9)) };
    let copy_buffer_region: CopyBufferRegion = unsafe { transmute(*command_list_vtable.add(15)) };
    let copy_resource: CopyResource = unsafe { transmute(*command_list_vtable.add(17)) };
    // The descriptors have identical buffer dimensions. GENERIC_READ on the
    // UPLOAD source includes COPY_SOURCE, and COPY_DEST is the required
    // destination state for the READBACK buffer. These states support both
    // copy commands; neither command changes them.
    // SAFETY: the list is open and the matching buffers satisfy CopyResource's
    // same-resource-type/dimensions requirements and its source/destination states.
    unsafe {
        copy_resource(command_list.as_ptr(), destination.as_ptr(), source.as_ptr());
    }
    // SAFETY: the list is still open and the same states also permit this full-range copy.
    unsafe {
        copy_buffer_region(
            command_list.as_ptr(),
            destination.as_ptr(),
            0,
            source.as_ptr(),
            0,
            BYTE_COUNT as u64,
        )
    };
    // SAFETY: the direct graphics command list is open and has a valid copy command.
    let hr = unsafe { close(command_list.as_ptr()) };
    assert_eq!(
        hr, S_OK,
        "ID3D12GraphicsCommandList::Close failed: HRESULT {hr:#010x}"
    );

    // ID3D12CommandQueue::ExecuteCommandLists and ::Signal are slots 10 and 14.
    let queue_vtable = unsafe { *(queue.as_ptr() as *mut *const *const c_void) };
    let execute_command_lists: ExecuteCommandLists = unsafe { transmute(*queue_vtable.add(10)) };
    let queue_signal: QueueSignal = unsafe { transmute(*queue_vtable.add(14)) };
    let command_lists = [command_list.as_ptr()];
    // SAFETY: submit one closed direct list to a compatible direct command queue.
    unsafe { execute_command_lists(queue.as_ptr(), 1, command_lists.as_ptr()) };

    let mut fence = ComPtr::null();
    // SAFETY: create an initially-zero fence with no special flags.
    let hr = unsafe { create_fence(device.as_ptr(), 0, 0, &IID_D3D12_FENCE, fence.as_mut_ptr()) };
    assert_eq!(hr, S_OK, "CreateFence failed: HRESULT {hr:#010x}");
    assert!(!fence.is_null(), "CreateFence returned null");

    let event = Event::new();
    const FENCE_VALUE: u64 = 1;
    // SAFETY: the fence is live and a monotonic value is signaled after the copy submission.
    let hr = unsafe { queue_signal(queue.as_ptr(), fence.as_ptr(), FENCE_VALUE) };
    assert_eq!(
        hr, S_OK,
        "ID3D12CommandQueue::Signal failed: HRESULT {hr:#010x}"
    );

    // ID3D12Fence::SetEventOnCompletion is slot 9, after GetCompletedValue at slot 8.
    let fence_vtable = unsafe { *(fence.as_ptr() as *mut *const *const c_void) };
    let set_event_on_completion: SetEventOnCompletion = unsafe { transmute(*fence_vtable.add(9)) };
    // SAFETY: associate the valid event with the submitted fence value.
    let hr = unsafe { set_event_on_completion(fence.as_ptr(), FENCE_VALUE, event.0) };
    assert_eq!(
        hr, S_OK,
        "ID3D12Fence::SetEventOnCompletion failed: HRESULT {hr:#010x}"
    );
    // SAFETY: wait on the valid event; completion is signaled by the fence, not a sleep.
    let wait = unsafe { WaitForSingleObject(event.0, INFINITE) };
    assert_eq!(
        wait, WAIT_OBJECT_0,
        "WaitForSingleObject failed: result {wait:#x}"
    );

    // READBACK Map gives the range that the CPU will read; Unmap reports no CPU writes.
    let destination_vtable = unsafe { *(destination.as_ptr() as *mut *const *const c_void) };
    let destination_map: Map = unsafe { transmute(*destination_vtable.add(8)) };
    let cpu_read_range = Range {
        begin: 0,
        end: BYTE_COUNT,
    };
    let mut destination_data = ptr::null_mut();
    // SAFETY: GPU completion was observed and the range describes the bytes read below.
    let hr = unsafe {
        destination_map(
            destination.as_ptr(),
            0,
            &cpu_read_range,
            &mut destination_data,
        )
    };
    assert_eq!(hr, S_OK, "READBACK Map failed: HRESULT {hr:#010x}");
    let mapped_destination = MappedResource {
        resource: destination.as_ptr(),
        data: destination_data.cast(),
        written: Range { begin: 0, end: 0 },
    };
    assert!(
        !mapped_destination.data().is_null(),
        "READBACK Map returned null"
    );
    assert_eq!(
        mapped_destination.bytes(BYTE_COUNT),
        expected,
        "D3D12 WARP buffer copy changed the exact source byte sequence"
    );
}
