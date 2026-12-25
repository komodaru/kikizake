//! Native smoke coverage for advanced Direct3D 12 object families: lifetime
//! tracking, meta commands, state/work-graph properties, protected sessions,
//! diagnostic sharing and virtualization objects.
//!
//! Several of these objects are only present under PIX, validation tools,
//! protected-memory drivers, virtual machines, or very recent Windows builds.
//! Every object is therefore queried conditionally. Calls that depend on a
//! valid object are inside the corresponding branch rather than being faked
//! through an incompatible object.

#![cfg(windows)]

mod native {
    pub mod d3d12_surface;
}

use native::d3d12_surface::*;
use std::ffi::c_void;
use std::ptr;
use std::sync::Mutex;

const IID_IUNKNOWN: Guid = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);

static TEST_LOCK: Mutex<()> = Mutex::new(());

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn accepted(hr: HResult, operation: &str) {
    if hr < 0 {
        eprintln!("{operation}: HRESULT {hr:#010x}");
    }
}

#[repr(C)]
struct LifetimeOwnerVtable {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    lifetime_state_updated: unsafe extern "system" fn(*mut c_void, u32),
}

#[repr(C)]
struct LifetimeOwnerObject {
    vtable: *const LifetimeOwnerVtable,
    references: u32,
}

unsafe extern "system" fn owner_query_interface(
    this: *mut c_void,
    iid: *const Guid,
    out: *mut *mut c_void,
) -> HResult {
    // SAFETY: the caller supplies writable COM output storage per IUnknown.
    unsafe { *out = ptr::null_mut() };
    if unsafe { *iid } == IID_IUNKNOWN || unsafe { *iid } == IID_ID3D12LIFETIMEOWNER {
        unsafe { owner_add_ref(this) };
        // SAFETY: out was validated by writing null above.
        unsafe { *out = this };
        0
    } else {
        0x8000_4002u32 as HResult
    }
}

unsafe extern "system" fn owner_add_ref(this: *mut c_void) -> u32 {
    // SAFETY: this points to LifetimeOwnerObject for its leaked lifetime.
    let object = unsafe { &mut *this.cast::<LifetimeOwnerObject>() };
    object.references += 1;
    object.references
}

unsafe extern "system" fn owner_release(this: *mut c_void) -> u32 {
    // SAFETY: this points to LifetimeOwnerObject for its leaked lifetime. The
    // object intentionally leaks so an error in the tracker cannot produce a
    // use-after-free in the smoke test.
    let object = unsafe { &mut *this.cast::<LifetimeOwnerObject>() };
    object.references = object.references.saturating_sub(1);
    object.references
}

unsafe extern "system" fn owner_lifetime_state_updated(_this: *mut c_void, _new_state: u32) {}

static LIFETIME_OWNER_VTABLE: LifetimeOwnerVtable = LifetimeOwnerVtable {
    query_interface: owner_query_interface,
    add_ref: owner_add_ref,
    release: owner_release,
    lifetime_state_updated: owner_lifetime_state_updated,
};

fn create_lifetime_owner() -> *mut c_void {
    let object = Box::new(LifetimeOwnerObject {
        vtable: &raw const LIFETIME_OWNER_VTABLE,
        references: 1,
    });
    Box::leak(object) as *mut LifetimeOwnerObject as *mut c_void
}

fn query_borrowed(object: *mut c_void, iid: &Guid) -> (HResult, ComPtr) {
    type QueryInterface =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
    let mut result = ComPtr::null();
    if object.is_null() {
        return (0x8000_4002u32 as HResult, result);
    }
    // SAFETY: the caller guarantees a live borrowed COM interface. The returned
    // interface, if any, is independently owned by result.
    let query: QueryInterface = unsafe { vtable(object, 0) };
    let hr = unsafe { query(object, iid, result.as_mut_ptr()) };
    (hr, result)
}

fn create_empty_state_object(device: *mut c_void) -> Option<ComPtr> {
    let (hr, device5) = query_borrowed(device, &IID_ID3D12DEVICE5);
    if hr < 0 {
        return None;
    }
    unsafe {
        type CreateStateObject = unsafe extern "system" fn(
            *mut c_void,
            *const c_void,
            *const Guid,
            *mut *mut c_void,
        ) -> HResult;
        let create: CreateStateObject = vtable(device5.0, 62);
        let desc = [0u64; 4];
        let mut state = ComPtr::null();
        let hr = create(
            device5.0,
            desc.as_ptr().cast(),
            &IID_ID3D12STATEOBJECT,
            state.as_mut_ptr(),
        );
        (hr >= 0 && !state.is_null()).then_some(state)
    }
}

#[test]
fn d3d12_lifetime_tracker_and_meta_command_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(device) = create_warp_device() else {
        skip("a D3D12 WARP device is unavailable");
        return;
    };
    let Some(resource) = create_buffer(device.0, 1, 0, 256) else {
        skip("a D3D12 buffer is unavailable");
        return;
    };
    let (hr, device5) = device.query_interface(&IID_ID3D12DEVICE5);
    if hr < 0 {
        skip("ID3D12Device5 is unavailable");
        return;
    }

    unsafe {
        let owner = create_lifetime_owner();
        type LifetimeStateUpdated = unsafe extern "system" fn(*mut c_void, u32);
        let state_updated: LifetimeStateUpdated = vtable(owner, 3);
        state_updated(owner, 0);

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
            owner,
            &IID_ID3D12LIFETIMETRACKER,
            tracker.as_mut_ptr(),
        );
        accepted(hr, "ID3D12Device5::CreateLifetimeTracker");
        if hr >= 0 && !tracker.is_null() {
            type DestroyOwnedObject =
                unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
            let destroy: DestroyOwnedObject = vtable(tracker.0, 8);
            let hr = destroy(tracker.0, resource.0);
            accepted(hr, "ID3D12LifetimeTracker::DestroyOwnedObject");
        }

        type EnumerateMetaCommands =
            unsafe extern "system" fn(*mut c_void, *mut u32, *mut c_void) -> HResult;
        let enumerate: EnumerateMetaCommands = vtable(device5.0, 59);
        let mut count = 0u32;
        if enumerate(device5.0, &mut count, ptr::null_mut()) >= 0 && count != 0 {
            let mut descs = vec![0u8; count as usize * 64];
            if enumerate(device5.0, &mut count, descs.as_mut_ptr().cast()) >= 0 {
                let command_id = ptr::read_unaligned(descs.as_ptr().cast::<Guid>());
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
                    &command_id,
                    0,
                    ptr::null(),
                    0,
                    &IID_ID3D12METACOMMAND,
                    meta.as_mut_ptr(),
                );
                accepted(hr, "ID3D12Device5::CreateMetaCommand");
                if hr >= 0 && !meta.is_null() {
                    type RequiredParameterResourceSize =
                        unsafe extern "system" fn(*mut c_void, u32, u32) -> u64;
                    let required_size: RequiredParameterResourceSize = vtable(meta.0, 8);
                    let _size = required_size(meta.0, 0, 0);
                }
            }
        }
    }
}

#[test]
fn d3d12_state_object_and_work_graph_properties_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(device) = create_warp_device() else {
        skip("a D3D12 WARP device is unavailable");
        return;
    };
    let Some(state_object) = create_empty_state_object(device.0) else {
        skip("empty state object creation is unavailable");
        return;
    };
    let export_name = wide("missing_export");
    let program_name = wide("missing_program");

    unsafe {
        let (hr, properties) = state_object.query_interface(&IID_ID3D12STATEOBJECTPROPERTIES);
        if hr >= 0 {
            type GetShaderIdentifier =
                unsafe extern "system" fn(*mut c_void, *const u16) -> *const c_void;
            type GetShaderStackSize = unsafe extern "system" fn(*mut c_void, *const u16) -> u64;
            type GetPipelineStackSize = unsafe extern "system" fn(*mut c_void) -> u64;
            type SetPipelineStackSize = unsafe extern "system" fn(*mut c_void, u64);
            let identifier: GetShaderIdentifier = vtable(properties.0, 3);
            let _identifier = identifier(properties.0, export_name.as_ptr());
            let shader_stack: GetShaderStackSize = vtable(properties.0, 4);
            let _stack = shader_stack(properties.0, export_name.as_ptr());
            let pipeline_stack: GetPipelineStackSize = vtable(properties.0, 5);
            let current = pipeline_stack(properties.0);
            let set_pipeline_stack: SetPipelineStackSize = vtable(properties.0, 6);
            set_pipeline_stack(properties.0, current);
        }

        let (hr, properties1) = state_object.query_interface(&IID_ID3D12STATEOBJECTPROPERTIES1);
        if hr >= 0 {
            type GetProgramIdentifier =
                unsafe extern "system" fn(*mut c_void, *mut c_void, *const u16) -> *mut c_void;
            let program_identifier: GetProgramIdentifier = vtable(properties1.0, 7);
            let mut identifier = [0u64; 4];
            let _returned = program_identifier(
                properties1.0,
                identifier.as_mut_ptr().cast(),
                program_name.as_ptr(),
            );
        }

        let (hr, properties2) = state_object.query_interface(&IID_ID3D12STATEOBJECTPROPERTIES2);
        if hr >= 0 {
            type GetGlobalRootSignature = unsafe extern "system" fn(
                *mut c_void,
                *const u16,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let for_program: GetGlobalRootSignature = vtable(properties2.0, 8);
            let mut root = ComPtr::null();
            let hr = for_program(
                properties2.0,
                program_name.as_ptr(),
                &IID_ID3D12ROOTSIGNATURE,
                root.as_mut_ptr(),
            );
            accepted(
                hr,
                "ID3D12StateObjectProperties2::GetGlobalRootSignatureForProgram",
            );
            let for_shader: GetGlobalRootSignature = vtable(properties2.0, 9);
            let hr = for_shader(
                properties2.0,
                export_name.as_ptr(),
                &IID_ID3D12ROOTSIGNATURE,
                root.as_mut_ptr(),
            );
            accepted(
                hr,
                "ID3D12StateObjectProperties2::GetGlobalRootSignatureForShader",
            );
        }

        let (hr, work_graphs) = state_object.query_interface(&IID_ID3D12WORKGRAPHPROPERTIES);
        if hr >= 0 {
            type CountNoArgs = unsafe extern "system" fn(*mut c_void) -> u32;
            type CountIndex = unsafe extern "system" fn(*mut c_void, u32) -> u32;
            type NameAtIndex = unsafe extern "system" fn(*mut c_void, u32) -> *const u16;
            type IndexByName = unsafe extern "system" fn(*mut c_void, *const u16) -> u32;
            let num_graphs_fn: CountNoArgs = vtable(work_graphs.0, 3);
            let graph_count = num_graphs_fn(work_graphs.0);
            let index_by_name: IndexByName = vtable(work_graphs.0, 5);
            let graph_index = index_by_name(work_graphs.0, program_name.as_ptr());
            let graph = if graph_count != 0 {
                0
            } else if graph_index != u32::MAX {
                graph_index
            } else {
                return;
            };

            let program_name_at: NameAtIndex = vtable(work_graphs.0, 4);
            let _name = program_name_at(work_graphs.0, graph);
            let num_nodes: CountIndex = vtable(work_graphs.0, 6);
            let node_count = num_nodes(work_graphs.0, graph);
            let num_entrypoints: CountIndex = vtable(work_graphs.0, 10);
            let entrypoint_count = num_entrypoints(work_graphs.0, graph);

            if node_count != 0 {
                type GetNodeId =
                    unsafe extern "system" fn(*mut c_void, *mut NodeId, u32, u32) -> *mut NodeId;
                let get_node_id: GetNodeId = vtable(work_graphs.0, 7);
                let mut node_id = NodeId {
                    name: ptr::null(),
                    array_index: 0,
                };
                let returned = get_node_id(work_graphs.0, &mut node_id, graph, 0);
                assert_eq!(returned, &raw mut node_id);

                type GetNodeIndex = unsafe extern "system" fn(*mut c_void, u32, NodeId) -> u32;
                let node_index: GetNodeIndex = vtable(work_graphs.0, 8);
                let _index = node_index(work_graphs.0, graph, node_id);
                type LocalRootArgumentsTableIndex =
                    unsafe extern "system" fn(*mut c_void, u32, u32) -> u32;
                let local_root_index: LocalRootArgumentsTableIndex = vtable(work_graphs.0, 9);
                let _local_root = local_root_index(work_graphs.0, graph, 0);
            }

            if entrypoint_count != 0 {
                type GetEntrypointId =
                    unsafe extern "system" fn(*mut c_void, *mut NodeId, u32, u32) -> *mut NodeId;
                let get_entrypoint_id: GetEntrypointId = vtable(work_graphs.0, 11);
                let mut entrypoint_id = NodeId {
                    name: ptr::null(),
                    array_index: 0,
                };
                let returned = get_entrypoint_id(work_graphs.0, &mut entrypoint_id, graph, 0);
                assert_eq!(returned, &raw mut entrypoint_id);

                type GetEntrypointIndex =
                    unsafe extern "system" fn(*mut c_void, u32, NodeId) -> u32;
                let entrypoint_index: GetEntrypointIndex = vtable(work_graphs.0, 12);
                let _index = entrypoint_index(work_graphs.0, graph, entrypoint_id);
                type EntrypointRecordSize = unsafe extern "system" fn(*mut c_void, u32, u32) -> u32;
                let record_size: EntrypointRecordSize = vtable(work_graphs.0, 13);
                let _size = record_size(work_graphs.0, graph, 0);
                type WorkGraphMemoryRequirements =
                    unsafe extern "system" fn(*mut c_void, u32, *mut c_void);
                let memory_requirements: WorkGraphMemoryRequirements = vtable(work_graphs.0, 14);
                let mut requirements = [0u64; 2];
                memory_requirements(work_graphs.0, graph, requirements.as_mut_ptr().cast());
                type EntrypointRecordAlignment =
                    unsafe extern "system" fn(*mut c_void, u32, u32) -> u32;
                let alignment: EntrypointRecordAlignment = vtable(work_graphs.0, 15);
                let _alignment = alignment(work_graphs.0, graph, 0);
            }
        }
    }
}

#[test]
fn d3d12_protected_sharing_manual_write_and_virtualization_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(device) = create_warp_device() else {
        skip("a D3D12 WARP device is unavailable");
        return;
    };
    let Some(queue) = create_command_queue(device.0) else {
        skip("a D3D12 command queue is unavailable");
        return;
    };
    let Some(resource) = create_buffer(device.0, 1, 0, 256) else {
        skip("a D3D12 buffer is unavailable");
        return;
    };
    let Some(fence) = create_fence(device.0) else {
        skip("a D3D12 fence is unavailable");
        return;
    };

    unsafe {
        let (hr, device4) = device.query_interface(&IID_ID3D12DEVICE4);
        if hr >= 0 {
            type CreateProtectedResourceSession = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let create_session: CreateProtectedResourceSession = vtable(device4.0, 52);
            let desc = [0u32; 2];
            let mut session = ComPtr::null();
            let hr = create_session(
                device4.0,
                desc.as_ptr().cast(),
                &IID_ID3D12PROTECTEDRESOURCESESSION,
                session.as_mut_ptr(),
            );
            accepted(hr, "ID3D12Device4::CreateProtectedResourceSession");
            if hr >= 0 && !session.is_null() {
                type GetStatusFence = unsafe extern "system" fn(
                    *mut c_void,
                    *const Guid,
                    *mut *mut c_void,
                ) -> HResult;
                type GetSessionStatus = unsafe extern "system" fn(*mut c_void) -> u32;
                type GetDesc = unsafe extern "system" fn(*mut c_void, *mut c_void) -> *mut c_void;
                let status_fence: GetStatusFence = vtable(session.0, 8);
                let mut status = ComPtr::null();
                let hr = status_fence(session.0, &IID_ID3D12FENCE, status.as_mut_ptr());
                accepted(hr, "ID3D12ProtectedSession::GetStatusFence");
                let session_status: GetSessionStatus = vtable(session.0, 9);
                let _status = session_status(session.0);
                let get_desc: GetDesc = vtable(session.0, 10);
                let mut desc_out = [0u64; 2];
                let _returned = get_desc(session.0, desc_out.as_mut_ptr().cast());

                let (hr, session1) = session.query_interface(&IID_ID3D12PROTECTEDRESOURCESESSION1);
                if hr >= 0 {
                    type GetDesc1 =
                        unsafe extern "system" fn(*mut c_void, *mut c_void) -> *mut c_void;
                    let get_desc1: GetDesc1 = vtable(session1.0, 11);
                    let mut desc1_out = [0u64; 4];
                    let _returned = get_desc1(session1.0, desc1_out.as_mut_ptr().cast());
                }
            }
        }

        let (hr, manual) = resource.query_interface(&IID_ID3D12MANUALWRITETRACKINGRESOURCE);
        if hr >= 0 {
            type TrackWrite = unsafe extern "system" fn(*mut c_void, u32, *const Range);
            let track_write: TrackWrite = vtable(manual.0, 3);
            track_write(manual.0, 0, ptr::null());
        }

        let (hr, sharing) = queue.query_interface(&IID_ID3D12SHARINGCONTRACT);
        if hr >= 0 {
            type Present = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut c_void);
            type SharedFenceSignal = unsafe extern "system" fn(*mut c_void, *mut c_void, u64);
            type CapturableWork = unsafe extern "system" fn(*mut c_void, *const Guid);
            let present: Present = vtable(sharing.0, 3);
            present(sharing.0, resource.0, 0, ptr::null_mut());
            let fence_signal: SharedFenceSignal = vtable(sharing.0, 4);
            fence_signal(sharing.0, fence.0, 0);
            let capture_guid = guid(
                0x59f14d31,
                0x3277,
                0x4d76,
                [0x9e, 0x6d, 0x88, 0x6a, 0x64, 0x53, 0x74, 0x83],
            );
            let begin_work: CapturableWork = vtable(sharing.0, 5);
            begin_work(sharing.0, &capture_guid);
            let end_work: CapturableWork = vtable(sharing.0, 6);
            end_work(sharing.0, &capture_guid);
        }

        let (hr, guest) = device.query_interface(&IID_ID3D12VIRTUALIZATIONGUESTDEVICE);
        if hr >= 0 {
            type ShareWithHost =
                unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> HResult;
            type CreateFenceFd =
                unsafe extern "system" fn(*mut c_void, *mut c_void, u64, *mut i32) -> HResult;
            let share: ShareWithHost = vtable(guest.0, 3);
            let mut handle = ptr::null_mut();
            let hr = share(guest.0, resource.0, &mut handle);
            accepted(hr, "ID3D12VirtualizationGuestDevice::ShareWithHost");
            let create_fd: CreateFenceFd = vtable(guest.0, 4);
            let mut fd = -1;
            let hr = create_fd(guest.0, fence.0, 0, &mut fd);
            accepted(hr, "ID3D12VirtualizationGuestDevice::CreateFenceFd");
        }
    }
}

#[test]
fn d3d12_swap_chain_assistant_and_dsr_device_factory_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(device) = create_warp_device() else {
        skip("a D3D12 WARP device is unavailable");
        return;
    };
    let Some(queue) = create_command_queue(device.0) else {
        skip("a D3D12 command queue is unavailable");
        return;
    };

    unsafe {
        let mut assistant = ComPtr::null();
        for object in [device.0, queue.0] {
            let (hr, candidate) = query_borrowed(object, &IID_ID3D12SWAPCHAINASSISTANT);
            if hr >= 0 && !candidate.is_null() {
                assistant = candidate;
                break;
            }
        }
        if !assistant.is_null() {
            type GetLuid = unsafe extern "system" fn(*mut c_void, *mut u64) -> *mut u64;
            let get_luid: GetLuid = vtable(assistant.0, 3);
            let mut luid = 0u64;
            let _returned = get_luid(assistant.0, &mut luid);

            type GetSwapChainObject =
                unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
            let get_swap_chain: GetSwapChainObject = vtable(assistant.0, 4);
            let mut swap_chain = ComPtr::null();
            let hr = get_swap_chain(assistant.0, &guid(0, 0, 0, [0; 8]), swap_chain.as_mut_ptr());
            accepted(hr, "ID3D12SwapChainAssistant::GetSwapChainObject");

            type GetCurrentResourceAndCommandQueue = unsafe extern "system" fn(
                *mut c_void,
                *const Guid,
                *mut *mut c_void,
                *const Guid,
                *mut *mut c_void,
            )
                -> HResult;
            let current: GetCurrentResourceAndCommandQueue = vtable(assistant.0, 5);
            let mut resource = ComPtr::null();
            let mut current_queue = ComPtr::null();
            let hr = current(
                assistant.0,
                &IID_ID3D12RESOURCE,
                resource.as_mut_ptr(),
                &IID_ID3D12COMMANDQUEUE,
                current_queue.as_mut_ptr(),
            );
            accepted(
                hr,
                "ID3D12SwapChainAssistant::GetCurrentResourceAndCommandQueue",
            );

            type InsertImplicitSync = unsafe extern "system" fn(*mut c_void) -> HResult;
            let insert_sync: InsertImplicitSync = vtable(assistant.0, 6);
            let hr = insert_sync(assistant.0);
            accepted(hr, "ID3D12SwapChainAssistant::InsertImplicitSync");
        }

        if let Some(d3d12) = Module::load(b"d3d12.dll\0") {
            type GetInterface =
                unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> HResult;
            if let Some(get_interface) = d3d12.export::<GetInterface>(b"D3D12GetInterface\0") {
                let mut factory = ComPtr::null();
                let hr = get_interface(
                    &CLSID_D3D12DSRDEVICEFACTORY,
                    &IID_ID3D12DSRDEVICEFACTORY,
                    factory.as_mut_ptr(),
                );
                accepted(hr, "D3D12GetInterface(CLSID_D3D12DSRDeviceFactory)");
                if hr >= 0 && !factory.is_null() {
                    type CreateDsrDevice = unsafe extern "system" fn(
                        *mut c_void,
                        *mut c_void,
                        u32,
                        *const Guid,
                        *mut *mut c_void,
                    )
                        -> HResult;
                    let create_dsr: CreateDsrDevice = vtable(factory.0, 3);
                    let mut dsr_device = ComPtr::null();
                    let hr = create_dsr(
                        factory.0,
                        device.0,
                        0,
                        &IID_ID3D12DEVICE,
                        dsr_device.as_mut_ptr(),
                    );
                    accepted(hr, "ID3D12DSRDeviceFactory::CreateDSRDevice");
                }
            }
        }
    }
}
