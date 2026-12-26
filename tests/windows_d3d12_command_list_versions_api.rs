//! Native smoke coverage for versioned Direct3D 12 graphics command lists.
//!
//! Command-list interfaces are cumulative operating-system features. Each
//! version is queried independently. Commands are recorded but not submitted;
//! zero-count forms are used where the API defines them, and feature-gated
//! validation failures are acceptable for smoke coverage.

#![cfg(windows)]

mod native {
    pub mod d3d12_surface;
}

use native::d3d12_surface::*;
use std::ffi::c_void;
use std::ptr;
use std::sync::Mutex;

static TEST_LOCK: Mutex<()> = Mutex::new(());

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

struct ListFixture {
    device: ComPtr,
    allocator: ComPtr,
    list: ComPtr,
    source: ComPtr,
    destination: ComPtr,
}

fn fixture() -> Option<ListFixture> {
    let device = create_warp_device()?;
    let (allocator, list) = create_command_list_pair(device.0)?;
    // Buffers are valid non-null resource objects for commands that require
    // resource references. They are never submitted to a queue.
    let source = create_buffer(device.0, 1, 0, 256)?;
    let destination = create_buffer(device.0, 1, 0, 256)?;
    Some(ListFixture {
        device,
        allocator,
        list,
        source,
        destination,
    })
}

fn query_list(list: *mut c_void, iid: &Guid) -> Option<ComPtr> {
    let (hr, result) = query_interface_borrowed(list, iid);
    (hr >= 0 && !result.is_null()).then_some(result)
}

#[test]
fn d3d12_graphics_command_list1_and_list2_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(fx) = fixture() else {
        skip("a D3D12 command-list fixture is unavailable");
        return;
    };

    if let Some(list1) = query_list(fx.list.0, &IID_ID3D12GRAPHICSCOMMANDLIST1) {
        unsafe {
            type AtomicCopy = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                u64,
                *mut c_void,
                u64,
                u32,
                *const *mut c_void,
                *const c_void,
            );
            let atomic32: AtomicCopy = vtable(list1.0, 60);
            atomic32(
                list1.0,
                fx.destination.0,
                0,
                fx.source.0,
                0,
                0,
                ptr::null(),
                ptr::null(),
            );
            let atomic64: AtomicCopy = vtable(list1.0, 61);
            atomic64(
                list1.0,
                fx.destination.0,
                0,
                fx.source.0,
                0,
                0,
                ptr::null(),
                ptr::null(),
            );

            type OmSetDepthBounds = unsafe extern "system" fn(*mut c_void, f32, f32);
            let depth_bounds: OmSetDepthBounds = vtable(list1.0, 62);
            depth_bounds(list1.0, 0.0, 1.0);

            type SetSamplePositions =
                unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void);
            let sample_positions: SetSamplePositions = vtable(list1.0, 63);
            sample_positions(list1.0, 0, 0, ptr::null());

            type ResolveSubresourceRegion = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                u32,
                u32,
                u32,
                *mut c_void,
                u32,
                *const c_void,
                u32,
                u32,
            );
            let resolve_region: ResolveSubresourceRegion = vtable(list1.0, 64);
            resolve_region(
                list1.0,
                fx.destination.0,
                0,
                0,
                0,
                fx.source.0,
                0,
                ptr::null(),
                0,
                0,
            );

            type SetViewInstanceMask = unsafe extern "system" fn(*mut c_void, u32);
            let view_mask: SetViewInstanceMask = vtable(list1.0, 65);
            view_mask(list1.0, 0);
        }
    } else {
        skip("ID3D12GraphicsCommandList1 is unavailable");
    }

    if let Some(list2) = query_list(fx.list.0, &IID_ID3D12GRAPHICSCOMMANDLIST2) {
        unsafe {
            type WriteBufferImmediate =
                unsafe extern "system" fn(*mut c_void, u32, *const c_void, *const u32);
            let write_immediate: WriteBufferImmediate = vtable(list2.0, 66);
            write_immediate(list2.0, 0, ptr::null(), ptr::null());
        }
    } else {
        skip("ID3D12GraphicsCommandList2 is unavailable");
    }

    let _ = &fx.device;
    let _ = &fx.allocator;
}

#[test]
fn d3d12_graphics_command_list3_and_list4_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(fx) = fixture() else {
        skip("a D3D12 command-list fixture is unavailable");
        return;
    };

    if let Some(list3) = query_list(fx.list.0, &IID_ID3D12GRAPHICSCOMMANDLIST3) {
        unsafe {
            type SetProtectedResourceSession = unsafe extern "system" fn(*mut c_void, *mut c_void);
            let set_session: SetProtectedResourceSession = vtable(list3.0, 67);
            set_session(list3.0, ptr::null_mut());
        }
    } else {
        skip("ID3D12GraphicsCommandList3 is unavailable");
    }

    if let Some(list4) = query_list(fx.list.0, &IID_ID3D12GRAPHICSCOMMANDLIST4) {
        unsafe {
            type BeginRenderPass =
                unsafe extern "system" fn(*mut c_void, u32, *const c_void, *const c_void, u32);
            let begin_render_pass: BeginRenderPass = vtable(list4.0, 68);
            begin_render_pass(list4.0, 0, ptr::null(), ptr::null(), 0);
            type EndRenderPass = unsafe extern "system" fn(*mut c_void);
            let end_render_pass: EndRenderPass = vtable(list4.0, 69);
            end_render_pass(list4.0);

            // Try to instantiate the first enumerated meta command. The set is
            // driver-dependent and may legitimately be empty.
            let mut meta = ComPtr::null();
            let (device5_hr, device5) = fx.device.query_interface(&IID_ID3D12DEVICE5);
            if device5_hr >= 0 {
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
                        )
                            -> HResult;
                        let create_meta: CreateMetaCommand = vtable(device5.0, 61);
                        let _hr = create_meta(
                            device5.0,
                            &command_id,
                            0,
                            ptr::null(),
                            0,
                            &IID_ID3D12METACOMMAND,
                            meta.as_mut_ptr(),
                        );
                    }
                }
            }

            type MetaCommandCall =
                unsafe extern "system" fn(*mut c_void, *mut c_void, *const c_void, usize);
            let initialize_meta: MetaCommandCall = vtable(list4.0, 70);
            let execute_meta: MetaCommandCall = vtable(list4.0, 71);
            if !meta.is_null() {
                initialize_meta(list4.0, meta.0, ptr::null(), 0);
                execute_meta(list4.0, meta.0, ptr::null(), 0);
            }

            let build_desc = [0u64; 8];
            type BuildRaytracing =
                unsafe extern "system" fn(*mut c_void, *const c_void, u32, *const c_void);
            let build: BuildRaytracing = vtable(list4.0, 72);
            build(list4.0, build_desc.as_ptr().cast(), 0, ptr::null());

            let postbuild_desc = [0u64; 2];
            type EmitPostbuildInfo =
                unsafe extern "system" fn(*mut c_void, *const c_void, u32, *const u64);
            let emit: EmitPostbuildInfo = vtable(list4.0, 73);
            emit(list4.0, postbuild_desc.as_ptr().cast(), 0, ptr::null());

            type CopyRaytracing = unsafe extern "system" fn(*mut c_void, u64, u64, u32);
            let copy_rt: CopyRaytracing = vtable(list4.0, 74);
            copy_rt(list4.0, 0, 0, 0);

            // An empty collection state object is valid to construct on current
            // WARP and gives SetPipelineState1 a real non-null object.
            let mut state_object = ComPtr::null();
            let (device5_hr, device5) = fx.device.query_interface(&IID_ID3D12DEVICE5);
            if device5_hr >= 0 {
                type CreateStateObject = unsafe extern "system" fn(
                    *mut c_void,
                    *const c_void,
                    *const Guid,
                    *mut *mut c_void,
                ) -> HResult;
                let create_state: CreateStateObject = vtable(device5.0, 62);
                let state_desc = [0u64; 4];
                let _hr = create_state(
                    device5.0,
                    state_desc.as_ptr().cast(),
                    &IID_ID3D12STATEOBJECT,
                    state_object.as_mut_ptr(),
                );
            }
            if !state_object.is_null() {
                type SetPipelineState1 = unsafe extern "system" fn(*mut c_void, *mut c_void);
                let set_state_object: SetPipelineState1 = vtable(list4.0, 75);
                set_state_object(list4.0, state_object.0);
            }

            let dispatch_desc = [0u64; 16];
            type DispatchRays = unsafe extern "system" fn(*mut c_void, *const c_void);
            let dispatch_rays: DispatchRays = vtable(list4.0, 76);
            dispatch_rays(list4.0, dispatch_desc.as_ptr().cast());
        }
    } else {
        skip("ID3D12GraphicsCommandList4 is unavailable");
    }

    let _ = &fx.allocator;
}

#[test]
fn d3d12_graphics_command_list5_through_list10_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(fx) = fixture() else {
        skip("a D3D12 command-list fixture is unavailable");
        return;
    };

    if let Some(list5) = query_list(fx.list.0, &IID_ID3D12GRAPHICSCOMMANDLIST5) {
        unsafe {
            type RsSetShadingRate = unsafe extern "system" fn(*mut c_void, u32, *const u32);
            let shading_rate: RsSetShadingRate = vtable(list5.0, 77);
            shading_rate(list5.0, 0, ptr::null());

            type RsSetShadingRateImage = unsafe extern "system" fn(*mut c_void, *mut c_void);
            let shading_rate_image: RsSetShadingRateImage = vtable(list5.0, 78);
            shading_rate_image(list5.0, ptr::null_mut());
        }
    }

    if let Some(list6) = query_list(fx.list.0, &IID_ID3D12GRAPHICSCOMMANDLIST6) {
        unsafe {
            type DispatchMesh = unsafe extern "system" fn(*mut c_void, u32, u32, u32);
            let dispatch_mesh: DispatchMesh = vtable(list6.0, 79);
            dispatch_mesh(list6.0, 0, 0, 0);
        }
    }

    if let Some(list7) = query_list(fx.list.0, &IID_ID3D12GRAPHICSCOMMANDLIST7) {
        unsafe {
            type Barrier = unsafe extern "system" fn(*mut c_void, u32, *const c_void);
            let barrier: Barrier = vtable(list7.0, 80);
            barrier(list7.0, 0, ptr::null());
        }
    }

    if let Some(list8) = query_list(fx.list.0, &IID_ID3D12GRAPHICSCOMMANDLIST8) {
        unsafe {
            type OmSetFrontAndBackStencilRef = unsafe extern "system" fn(*mut c_void, u32, u32);
            let stencil_ref: OmSetFrontAndBackStencilRef = vtable(list8.0, 81);
            stencil_ref(list8.0, 0, 0);
        }
    }

    if let Some(list9) = query_list(fx.list.0, &IID_ID3D12GRAPHICSCOMMANDLIST9) {
        unsafe {
            type RsSetDepthBias = unsafe extern "system" fn(*mut c_void, f32, f32, f32);
            let depth_bias: RsSetDepthBias = vtable(list9.0, 82);
            depth_bias(list9.0, 0.0, 0.0, 0.0);

            type IaSetIndexBufferStripCutValue = unsafe extern "system" fn(*mut c_void, u32);
            let strip_cut: IaSetIndexBufferStripCutValue = vtable(list9.0, 83);
            strip_cut(list9.0, 0);
        }
    }

    if let Some(list10) = query_list(fx.list.0, &IID_ID3D12GRAPHICSCOMMANDLIST10) {
        unsafe {
            let program_desc = [0u64; 8];
            type SetProgram = unsafe extern "system" fn(*mut c_void, *const c_void);
            let set_program: SetProgram = vtable(list10.0, 84);
            set_program(list10.0, program_desc.as_ptr().cast());

            let graph_desc = [0u64; 8];
            type DispatchGraph = unsafe extern "system" fn(*mut c_void, *const c_void);
            let dispatch_graph: DispatchGraph = vtable(list10.0, 85);
            dispatch_graph(list10.0, graph_desc.as_ptr().cast());
        }
    }

    let _ = &fx.device;
    let _ = &fx.allocator;
    let _ = &fx.source;
    let _ = &fx.destination;
}
