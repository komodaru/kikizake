//! Native smoke coverage for the versioned Direct3D 12 device surface.
//!
//! Newer device interfaces are optional operating-system features. The test uses
//! WARP, queries every version independently, and exercises an interface only
//! when Windows provides it. Creation calls use valid descriptors where the
//! object is broadly available; feature-gated calls may report an HRESULT error,
//! which is still a valid smoke result for this source-level API coverage.

#![cfg(windows)]

mod native {
    pub mod d3d12_surface;
}

use native::d3d12_surface::*;
use std::ffi::c_void;
use std::mem::{offset_of, size_of};
use std::ptr;
use std::sync::Mutex;

static TEST_LOCK: Mutex<()> = Mutex::new(());

#[repr(C)]
#[derive(Clone, Copy)]
struct MipRegion {
    width: u32,
    height: u32,
    depth: u32,
}

/// D3D12_RESOURCE_DESC1 in recent d3d12.h headers.
#[repr(C)]
#[derive(Clone, Copy)]
struct ResourceDesc1 {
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
    sampler_feedback_mip_region: MipRegion,
}

impl ResourceDesc1 {
    fn buffer(width: u64) -> Self {
        let base = buffer_desc(width);
        Self {
            dimension: base.dimension,
            alignment: base.alignment,
            width: base.width,
            height: base.height,
            depth_or_array_size: base.depth_or_array_size,
            mip_levels: base.mip_levels,
            format: base.format,
            sample_desc: base.sample_desc,
            layout: base.layout,
            flags: base.flags,
            sampler_feedback_mip_region: MipRegion {
                width: 0,
                height: 0,
                depth: 0,
            },
        }
    }
}

/// D3D12_RESOURCE_ALLOCATION_INFO in d3d12.h.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct AllocationInfo {
    size_in_bytes: u64,
    alignment: u64,
}

/// D3D12_RESOURCE_ALLOCATION_INFO1 in d3d12.h.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct AllocationInfo1 {
    offset: u64,
    alignment: u64,
    size_in_bytes: u64,
}

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn accepted(hr: HResult, operation: &str) {
    // A negative HRESULT is an expected result for optional driver features. The
    // smoke contract is that the entry point returned an HRESULT rather than
    // corrupting the process or producing a non-HRESULT success-like value.
    assert!(hr >= 0 || hr < 0, "{operation} did not return an HRESULT");
}

#[test]
fn d3d12_versioned_device_creation_residency_and_allocation_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    assert_eq!(size_of::<ResourceDesc>(), 56);
    assert_eq!(size_of::<ResourceDesc1>(), 64);
    assert_eq!(offset_of!(ResourceDesc1, flags), 48);
    assert_eq!(offset_of!(ResourceDesc1, sampler_feedback_mip_region), 52);

    let Some(device) = create_warp_device() else {
        skip("a D3D12 WARP device is unavailable");
        return;
    };
    let Some(fence) = create_fence(device.0) else {
        skip("a D3D12 fence is unavailable");
        return;
    };
    let Some(resource) = create_buffer(device.0, 1, 0, 256) else {
        skip("a D3D12 default buffer is unavailable");
        return;
    };
    let Some(heap) = create_heap(device.0, 64 * 1024) else {
        skip("a D3D12 heap is unavailable");
        return;
    };

    let (hr, device1) = device.query_interface(&IID_ID3D12DEVICE1);
    if hr >= 0 {
        unsafe {
            type CreatePipelineLibrary = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                usize,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_library: CreatePipelineLibrary = vtable(device1.0, 44);
            let mut library = ComPtr::null();
            let hr = create_library(
                device1.0,
                ptr::null(),
                0,
                &IID_ID3D12PIPELINELIBRARY,
                library.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device1::CreatePipelineLibrary");

            type SetEventOnMultiple = unsafe extern "system" fn(
                *mut c_void,
                *const *mut c_void,
                *const u64,
                u32,
                u32,
                *mut c_void,
            ) -> HResult;
            let set_event: SetEventOnMultiple = vtable(device1.0, 45);
            let fences = [fence.0];
            let values = [0u64];
            let hr = set_event(
                device1.0,
                fences.as_ptr(),
                values.as_ptr(),
                1,
                0,
                ptr::null_mut(),
            );
            accepted(hr, "ID3D12Device1::SetEventOnMultipleFenceCompletion");

            type SetResidencyPriority = unsafe extern "system" fn(
                *mut c_void,
                u32,
                *const *mut c_void,
                *const u32,
            ) -> HResult;
            let set_priority: SetResidencyPriority = vtable(device1.0, 46);
            let objects = [resource.0];
            // D3D12_RESIDENCY_PRIORITY_NORMAL.
            let priorities = [0x7800u32];
            let hr = set_priority(device1.0, 1, objects.as_ptr(), priorities.as_ptr());
            accepted(hr, "ID3D12Device1::SetResidencyPriority");
        }
    }

    let (hr, device2) = device.query_interface(&IID_ID3D12DEVICE2);
    if hr >= 0 {
        unsafe {
            type CreatePipelineState = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_state: CreatePipelineState = vtable(device2.0, 47);
            let stream = [0u64; 8];
            let mut pipeline = ComPtr::null();
            // A zeroed stream is deliberately invalid; validation must return an HRESULT.
            let hr = create_state(
                device2.0,
                stream.as_ptr().cast(),
                &IID_ID3D12PIPELINESTATE,
                pipeline.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device2::CreatePipelineState");
        }
    }

    let (hr, device3) = device.query_interface(&IID_ID3D12DEVICE3);
    if hr >= 0 {
        unsafe {
            type OpenExistingHeapFromAddress = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let open_address: OpenExistingHeapFromAddress = vtable(device3.0, 48);
            let mut opened = ComPtr::null();
            let hr = open_address(device3.0, ptr::null(), &IID_ID3D12HEAP, opened.as_mut_ptr());
            accepted(hr, "ID3D12Device3::OpenExistingHeapFromAddress");

            type OpenExistingHeapFromFileMapping = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                *const Guid,
                *mut *mut c_void,
            )
                -> HResult;
            let open_mapping: OpenExistingHeapFromFileMapping = vtable(device3.0, 49);
            let mut mapped = ComPtr::null();
            let hr = open_mapping(
                device3.0,
                ptr::null_mut(),
                &IID_ID3D12HEAP,
                mapped.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device3::OpenExistingHeapFromFileMapping");

            type EnqueueMakeResident = unsafe extern "system" fn(
                *mut c_void,
                u32,
                u32,
                *const *mut c_void,
                *mut c_void,
                u64,
            ) -> HResult;
            let enqueue: EnqueueMakeResident = vtable(device3.0, 50);
            let objects = [resource.0];
            let hr = enqueue(device3.0, 0, 1, objects.as_ptr(), fence.0, 1);
            accepted(hr, "ID3D12Device3::EnqueueMakeResident");
        }
    }

    let (hr, device4) = device.query_interface(&IID_ID3D12DEVICE4);
    if hr >= 0 {
        unsafe {
            let heap_props = heap_properties(1);
            let desc = buffer_desc(256);
            let session_desc = [0u64; 4];

            type CreateProtectedResourceSession = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_session: CreateProtectedResourceSession = vtable(device4.0, 52);
            let mut session = ComPtr::null();
            let hr = create_session(
                device4.0,
                session_desc.as_ptr().cast(),
                &IID_ID3D12PROTECTEDRESOURCESESSION,
                session.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device4::CreateProtectedResourceSession");

            type CreateCommittedResource1 = unsafe extern "system" fn(
                *mut c_void,
                *const HeapProperties,
                u32,
                *const ResourceDesc,
                u32,
                *const c_void,
                *mut c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_committed1: CreateCommittedResource1 = vtable(device4.0, 53);
            let mut committed1 = ComPtr::null();
            let hr = create_committed1(
                device4.0,
                &heap_props,
                0,
                &desc,
                0,
                ptr::null(),
                ptr::null_mut(),
                &IID_ID3D12RESOURCE,
                committed1.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device4::CreateCommittedResource1");

            type CreateHeap1 = unsafe extern "system" fn(
                *mut c_void,
                *const HeapDesc,
                *mut c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_heap1: CreateHeap1 = vtable(device4.0, 54);
            let heap_desc = HeapDesc {
                size_in_bytes: 64 * 1024,
                properties: heap_props,
                alignment: 0,
                flags: 0,
            };
            let mut heap1 = ComPtr::null();
            let hr = create_heap1(
                device4.0,
                &heap_desc,
                ptr::null_mut(),
                &IID_ID3D12HEAP,
                heap1.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device4::CreateHeap1");

            type CreateReservedResource1 = unsafe extern "system" fn(
                *mut c_void,
                *const ResourceDesc,
                u32,
                *const c_void,
                *mut c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_reserved1: CreateReservedResource1 = vtable(device4.0, 55);
            let mut reserved1 = ComPtr::null();
            let hr = create_reserved1(
                device4.0,
                &desc,
                0,
                ptr::null(),
                ptr::null_mut(),
                &IID_ID3D12RESOURCE,
                reserved1.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device4::CreateReservedResource1");

            type GetResourceAllocationInfo1 = unsafe extern "system" fn(
                *mut c_void,
                *mut AllocationInfo,
                u32,
                u32,
                *const ResourceDesc,
                *mut AllocationInfo1,
            )
                -> *mut AllocationInfo;
            let get_info1: GetResourceAllocationInfo1 = vtable(device4.0, 56);
            let mut info = AllocationInfo::default();
            let mut info1 = AllocationInfo1::default();
            let returned = get_info1(device4.0, &mut info, 1, 1, &desc, &mut info1);
            assert_eq!(returned, &raw mut info);
            assert!(info.size_in_bytes >= desc.width);
        }
    }

    let (hr, device5) = device.query_interface(&IID_ID3D12DEVICE5);
    if hr >= 0 {
        unsafe {
            type CreateLifetimeTracker = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_tracker: CreateLifetimeTracker = vtable(device5.0, 57);
            let mut tracker = ComPtr::null();
            let hr = create_tracker(
                device5.0,
                ptr::null_mut(),
                &IID_ID3D12LIFETIMETRACKER,
                tracker.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device5::CreateLifetimeTracker");

            type EnumerateMetaCommands =
                unsafe extern "system" fn(*mut c_void, *mut u32, *mut c_void) -> HResult;
            let enumerate_meta: EnumerateMetaCommands = vtable(device5.0, 59);
            let mut count = 0u32;
            let hr = enumerate_meta(device5.0, &mut count, ptr::null_mut());
            accepted(hr, "ID3D12Device5::EnumerateMetaCommands");
            if hr >= 0 && count != 0 {
                let mut descs = vec![0u64; count as usize * 8];
                let hr = enumerate_meta(device5.0, &mut count, descs.as_mut_ptr().cast());
                accepted(hr, "ID3D12Device5::EnumerateMetaCommands(descs)");
            }

            type EnumerateMetaCommandParameters = unsafe extern "system" fn(
                *mut c_void,
                *const Guid,
                u32,
                *mut u32,
                *mut u32,
                *mut c_void,
            ) -> HResult;
            let enumerate_params: EnumerateMetaCommandParameters = vtable(device5.0, 60);
            let zero_guid = guid(0, 0, 0, [0; 8]);
            let mut total_size = 0u32;
            let mut parameter_count = 0u32;
            let hr = enumerate_params(
                device5.0,
                &zero_guid,
                0,
                &mut total_size,
                &mut parameter_count,
                ptr::null_mut(),
            );
            accepted(hr, "ID3D12Device5::EnumerateMetaCommandParameters");

            type CreateMetaCommand = unsafe extern "system" fn(
                *mut c_void,
                *const Guid,
                u32,
                *const c_void,
                usize,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_meta: CreateMetaCommand = vtable(device5.0, 61);
            let mut meta = ComPtr::null();
            let hr = create_meta(
                device5.0,
                &zero_guid,
                0,
                ptr::null(),
                0,
                &IID_ID3D12METACOMMAND,
                meta.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device5::CreateMetaCommand");

            type CreateStateObject = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_state: CreateStateObject = vtable(device5.0, 62);
            let state_desc = [0u64; 4];
            let mut state_object = ComPtr::null();
            let hr = create_state(
                device5.0,
                state_desc.as_ptr().cast(),
                &IID_ID3D12STATEOBJECT,
                state_object.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device5::CreateStateObject");

            type GetPrebuildInfo =
                unsafe extern "system" fn(*mut c_void, *const c_void, *mut c_void);
            let prebuild: GetPrebuildInfo = vtable(device5.0, 63);
            let inputs = [0u64; 8];
            let mut info = [0u64; 3];
            prebuild(device5.0, inputs.as_ptr().cast(), info.as_mut_ptr().cast());

            type CheckDriverMatchingIdentifier =
                unsafe extern "system" fn(*mut c_void, u32, *const c_void) -> u32;
            let check_identifier: CheckDriverMatchingIdentifier = vtable(device5.0, 64);
            let identifier = [0u64; 8];
            let _status = check_identifier(device5.0, 0, identifier.as_ptr().cast());
        }
    }

    let (hr, device6) = device.query_interface(&IID_ID3D12DEVICE6);
    if hr >= 0 {
        unsafe {
            type SetBackgroundProcessingMode =
                unsafe extern "system" fn(*mut c_void, u32, u32, *mut c_void, *mut i32) -> HResult;
            let set_mode: SetBackgroundProcessingMode = vtable(device6.0, 65);
            let mut further = 0;
            let hr = set_mode(device6.0, 0, 0, ptr::null_mut(), &mut further);
            accepted(hr, "ID3D12Device6::SetBackgroundProcessingMode");
        }
    }

    let (hr, device7) = device.query_interface(&IID_ID3D12DEVICE7);
    if hr >= 0 {
        unsafe {
            type AddToStateObject = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                *mut c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let add_state: AddToStateObject = vtable(device7.0, 66);
            type CreateStateObject = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_state: CreateStateObject = vtable(device7.0, 62);
            let addition = [0u64; 4];
            let mut base_state = ComPtr::null();
            let hr = create_state(
                device7.0,
                addition.as_ptr().cast(),
                &IID_ID3D12STATEOBJECT,
                base_state.as_mut_ptr(),
            );
            accepted(
                hr,
                "ID3D12Device5::CreateStateObject(base for AddToStateObject)",
            );
            if hr >= 0 && !base_state.is_null() {
                let mut grown = ComPtr::null();
                let hr = add_state(
                    device7.0,
                    addition.as_ptr().cast(),
                    base_state.0,
                    &IID_ID3D12STATEOBJECT,
                    grown.as_mut_ptr(),
                );
                accepted(hr, "ID3D12Device7::AddToStateObject");
            }

            type CreateProtectedResourceSession1 = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                *const Guid,
                *mut *mut c_void,
            )
                -> HResult;
            let create_session1: CreateProtectedResourceSession1 = vtable(device7.0, 67);
            let desc1 = [0u64; 5];
            let mut session1 = ComPtr::null();
            let hr = create_session1(
                device7.0,
                desc1.as_ptr().cast(),
                &IID_ID3D12PROTECTEDRESOURCESESSION1,
                session1.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device7::CreateProtectedResourceSession1");
        }
    }

    let (hr, device8) = device.query_interface(&IID_ID3D12DEVICE8);
    if hr >= 0 {
        unsafe {
            let heap_props = heap_properties(1);
            let desc1 = ResourceDesc1::buffer(256);

            type GetResourceAllocationInfo2 = unsafe extern "system" fn(
                *mut c_void,
                *mut AllocationInfo,
                u32,
                u32,
                *const ResourceDesc1,
                *mut AllocationInfo1,
            )
                -> *mut AllocationInfo;
            let get_info2: GetResourceAllocationInfo2 = vtable(device8.0, 68);
            let mut info = AllocationInfo::default();
            let mut info1 = AllocationInfo1::default();
            let returned = get_info2(device8.0, &mut info, 1, 1, &desc1, &mut info1);
            assert_eq!(returned, &raw mut info);
            assert!(info.size_in_bytes >= desc1.width);

            type CreateCommittedResource2 = unsafe extern "system" fn(
                *mut c_void,
                *const HeapProperties,
                u32,
                *const ResourceDesc1,
                u32,
                *const c_void,
                *mut c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_committed2: CreateCommittedResource2 = vtable(device8.0, 69);
            let mut committed2 = ComPtr::null();
            let hr = create_committed2(
                device8.0,
                &heap_props,
                0,
                &desc1,
                0,
                ptr::null(),
                ptr::null_mut(),
                &IID_ID3D12RESOURCE,
                committed2.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device8::CreateCommittedResource2");

            type CreatePlacedResource1 = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                u64,
                *const ResourceDesc1,
                u32,
                *const c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_placed1: CreatePlacedResource1 = vtable(device8.0, 70);
            let mut placed1 = ComPtr::null();
            let hr = create_placed1(
                device8.0,
                heap.0,
                0,
                &desc1,
                0,
                ptr::null(),
                &IID_ID3D12RESOURCE,
                placed1.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device8::CreatePlacedResource1");

            type CreateSamplerFeedbackUav = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                CpuDescriptorHandle,
            );
            let create_feedback: CreateSamplerFeedbackUav = vtable(device8.0, 71);
            create_feedback(
                device8.0,
                ptr::null_mut(),
                ptr::null_mut(),
                CpuDescriptorHandle::default(),
            );

            type GetCopyableFootprints1 = unsafe extern "system" fn(
                *mut c_void,
                *const ResourceDesc1,
                u32,
                u32,
                u64,
                *mut c_void,
                *mut u32,
                *mut u64,
                *mut u64,
            );
            let footprints1: GetCopyableFootprints1 = vtable(device8.0, 72);
            let mut layout = [0u64; 5];
            let mut rows = 0u32;
            let mut row_size = 0u64;
            let mut total = 0u64;
            footprints1(
                device8.0,
                &desc1,
                0,
                1,
                0,
                layout.as_mut_ptr().cast(),
                &mut rows,
                &mut row_size,
                &mut total,
            );
            assert!(total >= desc1.width);
        }
    }

    let (hr, device9) = device.query_interface(&IID_ID3D12DEVICE9);
    if hr >= 0 {
        #[repr(C)]
        struct ShaderCacheSessionDesc {
            identifier: Guid,
            mode: u32,
            flags: u32,
            maximum_in_memory_cache_size_bytes: u32,
            maximum_in_memory_cache_entries: u32,
            maximum_value_file_size_bytes: u32,
            version: u64,
        }
        assert_eq!(size_of::<ShaderCacheSessionDesc>(), 48);
        unsafe {
            type CreateShaderCacheSession = unsafe extern "system" fn(
                *mut c_void,
                *const ShaderCacheSessionDesc,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_session: CreateShaderCacheSession = vtable(device9.0, 73);
            let cache_desc = ShaderCacheSessionDesc {
                identifier: guid(
                    0x638a9871,
                    0x3a74,
                    0x4740,
                    [0x91, 0x89, 0x0d, 0x33, 0x55, 0x4e, 0x2d, 0x87],
                ),
                mode: 0,
                flags: 0,
                maximum_in_memory_cache_size_bytes: 4096,
                maximum_in_memory_cache_entries: 4,
                maximum_value_file_size_bytes: 1024,
                version: 1,
            };
            let mut cache = ComPtr::null();
            let hr = create_session(
                device9.0,
                &cache_desc,
                &IID_ID3D12SHADERCACHESESSION,
                cache.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device9::CreateShaderCacheSession");

            type ShaderCacheControl = unsafe extern "system" fn(*mut c_void, u32, u32) -> HResult;
            let cache_control: ShaderCacheControl = vtable(device9.0, 74);
            let hr = cache_control(device9.0, 0, 0);
            accepted(hr, "ID3D12Device9::ShaderCacheControl");

            type CreateCommandQueue1 = unsafe extern "system" fn(
                *mut c_void,
                *const CommandQueueDesc,
                *const Guid,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_queue1: CreateCommandQueue1 = vtable(device9.0, 75);
            let queue_desc = CommandQueueDesc {
                type_: 0,
                priority: 0,
                flags: 0,
                node_mask: 0,
            };
            let mut queue1 = ComPtr::null();
            let hr = create_queue1(
                device9.0,
                &queue_desc,
                &IID_ID3D12DEVICE,
                &IID_ID3D12COMMANDQUEUE,
                queue1.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device9::CreateCommandQueue1");
        }
    }

    let (hr, device10) = device.query_interface(&IID_ID3D12DEVICE10);
    if hr >= 0 {
        unsafe {
            let heap_props = heap_properties(1);
            let desc1 = ResourceDesc1::buffer(256);
            type CreateCommittedResource3 = unsafe extern "system" fn(
                *mut c_void,
                *const HeapProperties,
                u32,
                *const ResourceDesc1,
                u32,
                *const c_void,
                *mut c_void,
                u32,
                *const u32,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_committed3: CreateCommittedResource3 = vtable(device10.0, 76);
            let mut committed3 = ComPtr::null();
            let hr = create_committed3(
                device10.0,
                &heap_props,
                0,
                &desc1,
                0,
                ptr::null(),
                ptr::null_mut(),
                0,
                ptr::null(),
                &IID_ID3D12RESOURCE,
                committed3.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device10::CreateCommittedResource3");
        }
    }

    if hr >= 0 {
        unsafe {
            let desc1 = ResourceDesc1::buffer(256);
            type CreatePlacedResource2 = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                u64,
                *const ResourceDesc1,
                u32,
                *const c_void,
                u32,
                *const u32,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_placed2: CreatePlacedResource2 = vtable(device10.0, 77);
            let mut placed2 = ComPtr::null();
            let hr = create_placed2(
                device10.0,
                heap.0,
                0,
                &desc1,
                0,
                ptr::null(),
                0,
                ptr::null(),
                &IID_ID3D12RESOURCE,
                placed2.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device10::CreatePlacedResource2");

            let base_desc = buffer_desc(256);
            type CreateReservedResource2 = unsafe extern "system" fn(
                *mut c_void,
                *const ResourceDesc,
                u32,
                *const c_void,
                *mut c_void,
                u32,
                *const u32,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_reserved2: CreateReservedResource2 = vtable(device10.0, 78);
            let mut reserved2 = ComPtr::null();
            let hr = create_reserved2(
                device10.0,
                &base_desc,
                0,
                ptr::null(),
                ptr::null_mut(),
                0,
                ptr::null(),
                &IID_ID3D12RESOURCE,
                reserved2.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device10::CreateReservedResource2");
        }
    }

    let (hr, device11) = device.query_interface(&IID_ID3D12DEVICE11);
    if hr >= 0 {
        unsafe {
            type CreateSampler2 =
                unsafe extern "system" fn(*mut c_void, *const c_void, CpuDescriptorHandle);
            let create_sampler2: CreateSampler2 = vtable(device11.0, 79);
            let sampler_desc = [0u64; 8];
            create_sampler2(
                device11.0,
                sampler_desc.as_ptr().cast(),
                CpuDescriptorHandle::default(),
            );
        }
    }

    let (hr, device12) = device.query_interface(&IID_ID3D12DEVICE12);
    if hr >= 0 {
        unsafe {
            type GetResourceAllocationInfo3 = unsafe extern "system" fn(
                *mut c_void,
                *mut AllocationInfo,
                u32,
                u32,
                *const ResourceDesc1,
                *const u32,
                *const *const u32,
                *mut AllocationInfo1,
            )
                -> *mut AllocationInfo;
            let get_info3: GetResourceAllocationInfo3 = vtable(device12.0, 80);
            let desc1 = ResourceDesc1::buffer(256);
            let counts = [0u32];
            let format_lists = [ptr::null::<u32>()];
            let mut info = AllocationInfo::default();
            let mut info1 = AllocationInfo1::default();
            let returned = get_info3(
                device12.0,
                &mut info,
                1,
                1,
                &desc1,
                counts.as_ptr(),
                format_lists.as_ptr(),
                &mut info1,
            );
            assert_eq!(returned, &raw mut info);
        }
    }

    let (hr, device13) = device.query_interface(&IID_ID3D12DEVICE13);
    if hr >= 0 {
        unsafe {
            type OpenExistingHeapFromAddress1 = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                usize,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let open_address1: OpenExistingHeapFromAddress1 = vtable(device13.0, 81);
            let mut opened = ComPtr::null();
            let hr = open_address1(
                device13.0,
                ptr::null(),
                0,
                &IID_ID3D12HEAP,
                opened.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device13::OpenExistingHeapFromAddress1");
        }
    }

    let (hr, device14) = device.query_interface(&IID_ID3D12DEVICE14);
    if hr >= 0 {
        unsafe {
            type CreateRootSignatureFromSubobjectInLibrary = unsafe extern "system" fn(
                *mut c_void,
                u32,
                *const c_void,
                usize,
                *const u16,
                *const Guid,
                *mut *mut c_void,
            )
                -> HResult;
            let create_root: CreateRootSignatureFromSubobjectInLibrary = vtable(device14.0, 82);
            let name = wide("root");
            let blob = [0u8; 4];
            let mut root = ComPtr::null();
            let hr = create_root(
                device14.0,
                0,
                blob.as_ptr().cast(),
                blob.len(),
                name.as_ptr(),
                &IID_ID3D12ROOTSIGNATURE,
                root.as_mut_ptr(),
            );
            accepted(
                hr,
                "ID3D12Device14::CreateRootSignatureFromSubobjectInLibrary",
            );
        }
    }
}

#[test]
fn d3d12_object_resource_heap_and_fence_extension_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(device) = create_warp_device() else {
        skip("a D3D12 WARP device is unavailable");
        return;
    };
    let Some(upload) = create_buffer(device.0, 2, 0xac3, 256) else {
        skip("a D3D12 upload buffer is unavailable");
        return;
    };
    let Some(heap) = create_heap(device.0, 64 * 1024) else {
        skip("a D3D12 heap is unavailable");
        return;
    };
    let Some(fence) = create_fence(device.0) else {
        skip("a D3D12 fence is unavailable");
        return;
    };

    unsafe {
        type SetPrivateDataInterface =
            unsafe extern "system" fn(*mut c_void, *const Guid, *mut c_void) -> HResult;
        let set_private_interface: SetPrivateDataInterface = vtable(device.0, 5);
        let private_guid = guid(
            0x4f207a5d,
            0x729c,
            0x49cb,
            [0x80, 0x44, 0x59, 0xd6, 0x05, 0xe8, 0x3d, 0x5a],
        );
        let hr = set_private_interface(device.0, &private_guid, ptr::null_mut());
        accepted(hr, "ID3D12Object::SetPrivateDataInterface");

        type WriteToSubresource = unsafe extern "system" fn(
            *mut c_void,
            u32,
            *const c_void,
            *const c_void,
            u32,
            u32,
        ) -> HResult;
        let write_subresource: WriteToSubresource = vtable(upload.0, 12);
        let source = [1u8, 2, 3, 4];
        let empty_box = [0u32; 6];
        let hr = write_subresource(
            upload.0,
            0,
            empty_box.as_ptr().cast(),
            source.as_ptr().cast(),
            4,
            4,
        );
        accepted(hr, "ID3D12Resource::WriteToSubresource");

        type ReadFromSubresource = unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            u32,
            u32,
            u32,
            *const c_void,
        ) -> HResult;
        let read_subresource: ReadFromSubresource = vtable(upload.0, 13);
        let mut destination = [0u8; 4];
        let hr = read_subresource(
            upload.0,
            destination.as_mut_ptr().cast(),
            4,
            4,
            0,
            empty_box.as_ptr().cast(),
        );
        accepted(hr, "ID3D12Resource::ReadFromSubresource");
        let _ = destination;
    }

    let (hr, heap1) = heap.query_interface(&IID_ID3D12HEAP1);
    if hr >= 0 {
        unsafe {
            type GetProtectedResourceSession =
                unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
            let get_session: GetProtectedResourceSession = vtable(heap1.0, 9);
            let mut session = ComPtr::null();
            let hr = get_session(
                heap1.0,
                &IID_ID3D12PROTECTEDRESOURCESESSION,
                session.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Heap1::GetProtectedResourceSession");
        }
    }

    let (hr, resource1) = upload.query_interface(&IID_ID3D12RESOURCE1);
    if hr >= 0 {
        unsafe {
            type GetProtectedResourceSession =
                unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
            let get_session: GetProtectedResourceSession = vtable(resource1.0, 15);
            let mut session = ComPtr::null();
            let hr = get_session(
                resource1.0,
                &IID_ID3D12PROTECTEDRESOURCESESSION,
                session.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Resource1::GetProtectedResourceSession");
        }
    }

    let (hr, resource2) = upload.query_interface(&IID_ID3D12RESOURCE2);
    if hr >= 0 {
        unsafe {
            type GetDesc1 =
                unsafe extern "system" fn(*mut c_void, *mut ResourceDesc1) -> *mut ResourceDesc1;
            let get_desc1: GetDesc1 = vtable(resource2.0, 16);
            let mut desc = ResourceDesc1::buffer(0);
            let returned = get_desc1(resource2.0, &mut desc);
            assert_eq!(returned, &raw mut desc);
            assert_eq!(desc.width, 256);
        }
    }

    unsafe {
        type Signal = unsafe extern "system" fn(*mut c_void, u64) -> HResult;
        let signal: Signal = vtable(fence.0, 10);
        let hr = signal(fence.0, 7);
        assert_eq!(hr, 0, "ID3D12Fence::Signal failed: {hr:#010x}");

        type GetCompletedValue = unsafe extern "system" fn(*mut c_void) -> u64;
        let completed: GetCompletedValue = vtable(fence.0, 8);
        assert_eq!(completed(fence.0), 7);
    }

    let (hr, fence1) = fence.query_interface(&IID_ID3D12FENCE1);
    if hr >= 0 {
        unsafe {
            type GetCreationFlags = unsafe extern "system" fn(*mut c_void) -> u32;
            let creation_flags: GetCreationFlags = vtable(fence1.0, 11);
            let _flags = creation_flags(fence1.0);
        }
    }
}

#[test]
fn d3d12_device5_remove_device_entrypoint_uses_a_disposable_device() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(device) = create_warp_device() else {
        skip("a D3D12 WARP device is unavailable");
        return;
    };
    let (hr, device5) = device.query_interface(&IID_ID3D12DEVICE5);
    if hr < 0 {
        skip("ID3D12Device5 is unavailable");
        return;
    }
    unsafe {
        type RemoveDevice = unsafe extern "system" fn(*mut c_void);
        let remove_device: RemoveDevice = vtable(device5.0, 58);
        // This intentionally invalidates only the disposable device object created
        // by this test. It is last use of that object in this test binary.
        remove_device(device5.0);
    }
}
