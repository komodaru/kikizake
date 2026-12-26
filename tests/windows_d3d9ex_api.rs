//! Native smoke coverage for the Direct3D 9Ex device and swap-chain extensions.

#![cfg(windows)]

mod native {
    pub mod d3d9_fixture;
}

use native::d3d9_fixture::{
    ComPtr, D3DERR_INVALIDCALL, D3DERR_NOTAVAILABLE, D3DFMT_A1, D3DFMT_A8R8G8B8, D3DFMT_D16,
    D3DPOOL_DEFAULT, D3DPOOL_SCRATCH, D3DPOOL_SYSTEMMEM, DisplayModeEx, ExFixture, HResult,
    IID_IDIRECT3DSWAPCHAIN9EX, PresentParameters, PresentStats, Rect, create_texture,
    create_vertex_buffer, ex_fixture, get_swap_chain, query_interface, vtable_method,
};

use std::ffi::c_void;
use std::mem::{offset_of, size_of};
use std::ptr;

type SetConvolutionMonoKernel =
    unsafe extern "system" fn(*mut c_void, u32, u32, *mut f32, *mut f32) -> HResult;
type ComposeRects = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *mut c_void,
    u32,
    *mut c_void,
    u32,
    i32,
    i32,
) -> HResult;
type PresentEx = unsafe extern "system" fn(
    *mut c_void,
    *const Rect,
    *const Rect,
    *mut c_void,
    *const c_void,
    u32,
) -> HResult;
type GetGpuThreadPriority = unsafe extern "system" fn(*mut c_void, *mut i32) -> HResult;
type SetGpuThreadPriority = unsafe extern "system" fn(*mut c_void, i32) -> HResult;
type WaitForVBlank = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
type CheckResourceResidency =
    unsafe extern "system" fn(*mut c_void, *mut *mut c_void, u32) -> HResult;
type SetMaximumFrameLatency = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
type GetMaximumFrameLatency = unsafe extern "system" fn(*mut c_void, *mut u32) -> HResult;
type CheckDeviceState = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
type CreateRenderTargetEx = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    u32,
    i32,
    *mut *mut c_void,
    *mut *mut c_void,
    u32,
) -> HResult;
type CreateOffscreenPlainSurfaceEx = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
    u32,
) -> HResult;
type CreateDepthStencilSurfaceEx = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    u32,
    i32,
    *mut *mut c_void,
    *mut *mut c_void,
    u32,
) -> HResult;
type ResetEx =
    unsafe extern "system" fn(*mut c_void, *mut PresentParameters, *mut DisplayModeEx) -> HResult;
type GetDisplayModeEx =
    unsafe extern "system" fn(*mut c_void, u32, *mut DisplayModeEx, *mut u32) -> HResult;
type TextureGetSurfaceLevel =
    unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HResult;
type BufferLock =
    unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void, u32) -> HResult;
type BufferUnlock = unsafe extern "system" fn(*mut c_void) -> HResult;
type SwapChainGetLastPresentCount = unsafe extern "system" fn(*mut c_void, *mut u32) -> HResult;
type SwapChainGetPresentStats =
    unsafe extern "system" fn(*mut c_void, *mut PresentStats) -> HResult;
type SwapChainGetDisplayModeEx =
    unsafe extern "system" fn(*mut c_void, *mut DisplayModeEx, *mut u32) -> HResult;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ComposeRectDesc {
    x: u16,
    y: u16,
    width: u16,
    height: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ComposeRectDestination {
    source_rect_index: u16,
    reserved: u16,
    x: i16,
    y: i16,
}

const D3DERR_PRESENT_STATISTICS_DISJOINT: HResult = 0x8876_0884_u32 as HResult;
const D3DCOMPOSERECTS_COPY: u32 = 1;
const D3DUSAGE_TEXTAPI: u32 = 0x1000_0000;

fn fixture_or_skip(test: &str) -> Option<ExFixture> {
    match ex_fixture() {
        Ok(fixture) => Some(fixture),
        Err(reason) => {
            eprintln!("skipped {test}: Direct3D 9Ex fixture is unavailable: {reason:?}");
            None
        }
    }
}

unsafe fn texture_surface_level(texture: *mut c_void, level: u32) -> (HResult, ComPtr) {
    // SAFETY: texture must be a live IDirect3DTexture9; GetSurfaceLevel is slot 18.
    let get_surface: TextureGetSurfaceLevel = unsafe { vtable_method(texture, 18) };
    let mut surface = ComPtr::null();
    // SAFETY: output receives one surface reference when the level exists.
    let hr = unsafe { get_surface(texture, level, surface.as_mut_ptr()) };
    (hr, surface)
}

fn assert_layouts() {
    assert_eq!(size_of::<ComposeRectDesc>(), 8);
    assert_eq!(offset_of!(ComposeRectDesc, height), 6);
    assert_eq!(size_of::<ComposeRectDestination>(), 8);
    assert_eq!(offset_of!(ComposeRectDestination, y), 6);
    assert_eq!(size_of::<PresentStats>(), 32);
    assert_eq!(offset_of!(PresentStats, sync_gpu_time), 24);
}

#[test]
fn d3d9ex_device_priority_latency_residency_convolution_and_state() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("Direct3D 9Ex device-state test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // SetConvolutionMonoKernel is Ex slot 119. Mono convolution is only useful
    // when the driver supports A1 text surfaces; current WDDM drivers commonly
    // reject it. Use valid arrays so either result is a coherent driver answer.
    // SAFETY: width/height one exactly matches both one-element arrays.
    let set_convolution: SetConvolutionMonoKernel = unsafe { vtable_method(device, 119) };
    let mut row = [1.0_f32];
    let mut column = [1.0_f32];
    // SAFETY: row/column remain valid for the call.
    let convolution_hr =
        unsafe { set_convolution(device, 1, 1, row.as_mut_ptr(), column.as_mut_ptr()) };
    assert!(
        convolution_hr == 0
            || convolution_hr == D3DERR_INVALIDCALL
            || convolution_hr == D3DERR_NOTAVAILABLE,
        "SetConvolutionMonoKernel returned unexpected HRESULT {convolution_hr:#010x}"
    );

    // GPU thread priority methods are slots 122 and 123.
    // SAFETY: device is live.
    let get_priority: GetGpuThreadPriority = unsafe { vtable_method(device, 122) };
    // SAFETY: same live device.
    let set_priority: SetGpuThreadPriority = unsafe { vtable_method(device, 123) };
    let mut original_priority = i32::MIN;
    // SAFETY: output is a writable INT.
    let hr = unsafe { get_priority(device, &mut original_priority) };
    assert_eq!(hr, 0, "GetGPUThreadPriority failed: {hr:#010x}");
    // SAFETY: restoring the queried priority is always in the accepted range.
    let hr = unsafe { set_priority(device, original_priority) };
    assert_eq!(hr, 0, "SetGPUThreadPriority failed: {hr:#010x}");
    let mut actual_priority = i32::MIN;
    // SAFETY: output is writable.
    let hr = unsafe { get_priority(device, &mut actual_priority) };
    assert_eq!(hr, 0, "second GetGPUThreadPriority failed: {hr:#010x}");
    assert_eq!(actual_priority, original_priority);

    // WaitForVBlank is slot 124. The hidden window still belongs to swapchain 0.
    // SAFETY: device is live.
    let wait_vblank: WaitForVBlank = unsafe { vtable_method(device, 124) };
    // SAFETY: swapchain zero exists.
    let hr = unsafe { wait_vblank(device, 0) };
    assert_eq!(hr, 0, "WaitForVBlank failed: {hr:#010x}");

    // CheckResourceResidency is slot 125. A default-pool texture is a real
    // device resource; nonnegative S_* values encode where it currently resides.
    // SAFETY: Ex does not implement MANAGED textures, so DEFAULT is the valid pool.
    let (hr, texture) =
        unsafe { create_texture(device, 2, 2, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_DEFAULT) };
    assert_eq!(hr, 0, "default-pool CreateTexture failed: {hr:#010x}");
    let mut resources = [texture.as_ptr()];
    // SAFETY: resources contains one live IDirect3DResource9-compatible pointer.
    let check_residency: CheckResourceResidency = unsafe { vtable_method(device, 125) };
    // SAFETY: array length exactly matches resource_count.
    let residency_hr = unsafe { check_residency(device, resources.as_mut_ptr(), 1) };
    assert!(
        residency_hr >= 0,
        "CheckResourceResidency failed: {residency_hr:#010x}"
    );

    // Frame latency methods are slots 126 and 127.
    // SAFETY: device is live.
    let get_latency: GetMaximumFrameLatency = unsafe { vtable_method(device, 127) };
    // SAFETY: same live device.
    let set_latency: SetMaximumFrameLatency = unsafe { vtable_method(device, 126) };
    let mut original_latency = u32::MAX;
    // SAFETY: output is writable.
    let hr = unsafe { get_latency(device, &mut original_latency) };
    assert_eq!(hr, 0, "GetMaximumFrameLatency failed: {hr:#010x}");
    // SAFETY: restoring the runtime-selected maximum is always valid.
    let hr = unsafe { set_latency(device, original_latency) };
    assert_eq!(hr, 0, "SetMaximumFrameLatency failed: {hr:#010x}");
    let mut actual_latency = 0;
    // SAFETY: output is writable.
    let hr = unsafe { get_latency(device, &mut actual_latency) };
    assert_eq!(hr, 0, "second GetMaximumFrameLatency failed: {hr:#010x}");
    assert_eq!(actual_latency, original_latency);

    // CheckDeviceState is slot 128. Pass the destination/focus hidden window.
    // SAFETY: device and HWND are live.
    let check_state: CheckDeviceState = unsafe { vtable_method(device, 128) };
    // SAFETY: fixture.window outlives the call.
    let hr = unsafe { check_state(device, fixture.window.hwnd()) };
    assert_eq!(hr, 0, "CheckDeviceState failed: {hr:#010x}");
}

#[test]
fn d3d9ex_compose_rects_entry_point_reports_driver_support() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("ComposeRects test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // First try the documented positive path: a TEXTAPI A1 offscreen source.
    // Current drivers often reject mono-text support, in which case SCRATCH A1
    // objects below still exercise ComposeRects' documented validation path.
    // SAFETY: device is live; CreateOffscreenPlainSurfaceEx is slot 130.
    let create_plain_ex: CreateOffscreenPlainSurfaceEx = unsafe { vtable_method(device, 130) };
    let mut source_surface = ComPtr::null();
    // SAFETY: null shared handle is valid and TEXTAPI is the documented usage.
    let source_hr = unsafe {
        create_plain_ex(
            device,
            8,
            8,
            D3DFMT_A1,
            D3DPOOL_DEFAULT,
            source_surface.as_mut_ptr(),
            ptr::null_mut(),
            D3DUSAGE_TEXTAPI,
        )
    };

    // Keep whichever texture objects back the fallback surfaces alive until the
    // ComposeRects call is complete. ComPtr intentionally has no Clone impl.
    let mut _source_texture_guard = ComPtr::null();
    if source_hr != 0 || source_surface.is_null() {
        // SAFETY: SCRATCH A1 is the portable software representation when the
        // driver has no device-native mono-text surface support.
        let (hr, texture) =
            unsafe { create_texture(device, 8, 8, 1, 0, D3DFMT_A1, D3DPOOL_SCRATCH) };
        assert_eq!(hr, 0, "fallback A1 source texture failed: {hr:#010x}");
        // SAFETY: texture is live and level zero exists.
        let (level_hr, surface) = unsafe { texture_surface_level(texture.as_ptr(), 0) };
        assert_eq!(
            level_hr, 0,
            "fallback source GetSurfaceLevel failed: {level_hr:#010x}"
        );
        source_surface = surface;
        _source_texture_guard = texture;
    }

    // The destination must be texture-backed. Try the device-native pool first;
    // SCRATCH still permits the validation path on drivers without device A1.
    // SAFETY: device is live.
    let (mut destination_hr, mut destination_texture) =
        unsafe { create_texture(device, 8, 8, 1, 0, D3DFMT_A1, D3DPOOL_DEFAULT) };
    if destination_hr != 0 || destination_texture.is_null() {
        // SAFETY: same dimensions/format in the portable CPU-memory pool.
        let (scratch_hr, scratch_texture) =
            unsafe { create_texture(device, 8, 8, 1, 0, D3DFMT_A1, D3DPOOL_SCRATCH) };
        destination_hr = scratch_hr;
        destination_texture = scratch_texture;
    }
    assert_eq!(
        destination_hr, 0,
        "A1 destination texture failed: {destination_hr:#010x}"
    );
    // SAFETY: destination texture is live and level zero exists.
    let (level_hr, destination_surface) =
        unsafe { texture_surface_level(destination_texture.as_ptr(), 0) };
    assert_eq!(
        level_hr, 0,
        "destination GetSurfaceLevel failed: {level_hr:#010x}"
    );
    assert!(!source_surface.is_null() && !destination_surface.is_null());

    // Create and populate the two eight-byte rectangle descriptor buffers.
    // SAFETY: device is live and eight bytes hold one D3DCOMPOSERECTDESC.
    let (hr, source_descs) = unsafe { create_vertex_buffer(device, 8, 0, 0, D3DPOOL_SYSTEMMEM) };
    assert_eq!(
        hr, 0,
        "source descriptor CreateVertexBuffer failed: {hr:#010x}"
    );
    // SAFETY: same live device.
    let (hr, destination_descs) =
        unsafe { create_vertex_buffer(device, 8, 0, 0, D3DPOOL_SYSTEMMEM) };
    assert_eq!(
        hr, 0,
        "destination descriptor CreateVertexBuffer failed: {hr:#010x}"
    );

    let source_rect = ComposeRectDesc {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    };
    let destination_rect = ComposeRectDestination {
        source_rect_index: 0,
        reserved: 0,
        x: 0,
        y: 0,
    };
    let source_bytes: [u8; 8] = unsafe { std::mem::transmute(source_rect) };
    let destination_bytes: [u8; 8] = unsafe { std::mem::transmute(destination_rect) };
    for (buffer, bytes) in [
        (source_descs.as_ptr(), source_bytes),
        (destination_descs.as_ptr(), destination_bytes),
    ] {
        // SAFETY: buffer is live; Lock/Unlock are vertex-buffer slots 11 and 12.
        let lock: BufferLock = unsafe { vtable_method(buffer, 11) };
        // SAFETY: same live buffer.
        let unlock: BufferUnlock = unsafe { vtable_method(buffer, 12) };
        let mut data = ptr::null_mut();
        // SAFETY: the full eight-byte buffer range is valid.
        let hr = unsafe { lock(buffer, 0, 8, &mut data, 0) };
        assert_eq!(hr, 0, "descriptor vertex-buffer Lock failed: {hr:#010x}");
        // SAFETY: locked memory has exactly eight writable bytes.
        unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), data.cast::<u8>(), 8) };
        // SAFETY: buffer was locked exactly once above.
        let hr = unsafe { unlock(buffer) };
        assert_eq!(hr, 0, "descriptor vertex-buffer Unlock failed: {hr:#010x}");
    }

    // ComposeRects is Ex slot 120. If TEXTAPI creation failed, the runtime is
    // expected to reject these closest-valid scratch objects; both outcomes are
    // coherent driver-dependent answers and the entry point is genuinely called.
    // SAFETY: all COM objects and descriptor ranges are valid and distinct.
    let compose_rects: ComposeRects = unsafe { vtable_method(device, 120) };
    // SAFETY: buffers contain exactly one descriptor, matching rect_count.
    let hr = unsafe {
        compose_rects(
            device,
            source_surface.as_ptr(),
            destination_surface.as_ptr(),
            source_descs.as_ptr(),
            1,
            destination_descs.as_ptr(),
            D3DCOMPOSERECTS_COPY,
            0,
            0,
        )
    };
    assert!(
        hr == 0 || hr == D3DERR_INVALIDCALL || hr == D3DERR_NOTAVAILABLE,
        "ComposeRects returned unexpected HRESULT {hr:#010x}"
    );
}

#[test]
fn d3d9ex_extended_surface_creation_display_mode_and_reset() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("Direct3D 9Ex creation/reset test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // CreateRenderTargetEx is slot 129.
    // SAFETY: device is live and output/shared-handle arguments follow d3d9.h.
    let create_rt_ex: CreateRenderTargetEx = unsafe { vtable_method(device, 129) };
    let mut render_target = ComPtr::null();
    // SAFETY: null shared handle and usage zero create an ordinary target.
    let hr = unsafe {
        create_rt_ex(
            device,
            2,
            2,
            D3DFMT_A8R8G8B8,
            0,
            0,
            1,
            render_target.as_mut_ptr(),
            ptr::null_mut(),
            0,
        )
    };
    assert_eq!(hr, 0, "CreateRenderTargetEx failed: {hr:#010x}");
    assert!(!render_target.is_null());

    // CreateOffscreenPlainSurfaceEx is slot 130.
    // SAFETY: device is live.
    let create_plain_ex: CreateOffscreenPlainSurfaceEx = unsafe { vtable_method(device, 130) };
    let mut plain = ComPtr::null();
    // SAFETY: system-memory scratch usage and null shared handle are valid.
    let hr = unsafe {
        create_plain_ex(
            device,
            2,
            2,
            D3DFMT_A8R8G8B8,
            D3DPOOL_SCRATCH,
            plain.as_mut_ptr(),
            ptr::null_mut(),
            0,
        )
    };
    assert_eq!(hr, 0, "CreateOffscreenPlainSurfaceEx failed: {hr:#010x}");
    assert!(!plain.is_null());

    // CreateDepthStencilSurfaceEx is slot 131.
    // SAFETY: device is live.
    let create_depth_ex: CreateDepthStencilSurfaceEx = unsafe { vtable_method(device, 131) };
    let mut depth = ComPtr::null();
    // SAFETY: D16/no-multisample is universally supported by the HAL fixture.
    let hr = unsafe {
        create_depth_ex(
            device,
            2,
            2,
            D3DFMT_D16,
            0,
            0,
            0,
            depth.as_mut_ptr(),
            ptr::null_mut(),
            0,
        )
    };
    assert_eq!(hr, 0, "CreateDepthStencilSurfaceEx failed: {hr:#010x}");
    assert!(!depth.is_null());

    // Device GetDisplayModeEx is slot 133. The size field is an input.
    // SAFETY: device is live.
    let get_display_mode_ex: GetDisplayModeEx = unsafe { vtable_method(device, 133) };
    let mut mode = DisplayModeEx {
        size: size_of::<DisplayModeEx>() as u32,
        ..DisplayModeEx::default()
    };
    let mut rotation = 0;
    // SAFETY: both outputs are writable and swapchain zero exists.
    let hr = unsafe { get_display_mode_ex(device, 0, &mut mode, &mut rotation) };
    assert_eq!(
        hr, 0,
        "IDirect3DDevice9Ex::GetDisplayModeEx failed: {hr:#010x}"
    );
    assert!(mode.width > 0 && mode.height > 0);
    assert!(
        (1..=4).contains(&rotation),
        "unexpected display rotation {rotation}"
    );

    // Default-pool objects must be released before ResetEx. ComPtr::drop is the
    // normal Release path; system/scratch objects may remain alive.
    drop(render_target);
    drop(depth);
    drop(plain);

    // ResetEx is slot 132. Recreate the same hidden windowed FLIPEX parameters.
    let mut reset_parameters = PresentParameters::windowed(fixture.window.hwnd(), 1, 1);
    reset_parameters.swap_effect = fixture.present.swap_effect;
    // SAFETY: device is live, parameters are valid, and null mode selects windowed.
    let reset_ex: ResetEx = unsafe { vtable_method(device, 132) };
    // SAFETY: reset_parameters is writable for the call.
    let hr = unsafe { reset_ex(device, &mut reset_parameters, ptr::null_mut()) };
    assert_eq!(hr, 0, "ResetEx failed: {hr:#010x}");
}

#[test]
fn d3d9ex_present_ex_and_swapchain_statistics() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("Direct3D 9Ex present-statistics test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // Get the implicit swap chain and query the Ex interface. The fixture uses
    // FLIPEX plus D3DCREATE_ENABLE_PRESENTSTATS, the documented statistics path.
    // SAFETY: device is live and swapchain zero exists.
    let (hr, swap_chain) = unsafe { get_swap_chain(device, 0) };
    assert_eq!(hr, 0, "GetSwapChain failed: {hr:#010x}");
    // SAFETY: swap_chain is a live IUnknown implementation.
    let (hr, swap_chain_ex) =
        unsafe { query_interface(swap_chain.as_ptr(), &IID_IDIRECT3DSWAPCHAIN9EX) };
    assert_eq!(
        hr, 0,
        "QueryInterface(IDirect3DSwapChain9Ex) failed: {hr:#010x}"
    );
    assert!(!swap_chain_ex.is_null());
    let chain_ex = swap_chain_ex.as_ptr();

    // IDirect3DSwapChain9Ex::GetLastPresentCount/GetPresentStats/GetDisplayModeEx
    // are slots 10, 11, and 12 after the nine base swap-chain methods.
    // SAFETY: chain_ex is live.
    let last_count: SwapChainGetLastPresentCount = unsafe { vtable_method(chain_ex, 10) };
    // SAFETY: same live object.
    let present_stats: SwapChainGetPresentStats = unsafe { vtable_method(chain_ex, 11) };
    // SAFETY: same live object.
    let chain_mode_ex: SwapChainGetDisplayModeEx = unsafe { vtable_method(chain_ex, 12) };

    let mut before_count = u32::MAX;
    // SAFETY: output is writable.
    let hr = unsafe { last_count(chain_ex, &mut before_count) };
    assert_eq!(hr, 0, "GetLastPresentCount failed: {hr:#010x}");

    let mut stats = PresentStats::default();
    // SAFETY: output is a complete D3DPRESENTSTATS allocation.
    let stats_hr = unsafe { present_stats(chain_ex, &mut stats) };
    assert!(
        stats_hr == 0
            || stats_hr == D3DERR_PRESENT_STATISTICS_DISJOINT
            || stats_hr == D3DERR_NOTAVAILABLE,
        "GetPresentStats returned unexpected HRESULT {stats_hr:#010x}"
    );

    let mut mode = DisplayModeEx {
        size: size_of::<DisplayModeEx>() as u32,
        ..DisplayModeEx::default()
    };
    let mut rotation = 0;
    // SAFETY: outputs are writable.
    let hr = unsafe { chain_mode_ex(chain_ex, &mut mode, &mut rotation) };
    assert_eq!(
        hr, 0,
        "IDirect3DSwapChain9Ex::GetDisplayModeEx failed: {hr:#010x}"
    );
    assert!(mode.width > 0 && mode.height > 0);
    assert!(
        (1..=4).contains(&rotation),
        "unexpected display rotation {rotation}"
    );

    // PresentEx is device slot 121. Null regions mean the full hidden window.
    // SAFETY: device is live.
    let present_ex: PresentEx = unsafe { vtable_method(device, 121) };
    // SAFETY: null dirty region/rectangles and flags zero are valid.
    let hr = unsafe {
        present_ex(
            device,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            0,
        )
    };
    assert_eq!(hr, 0, "PresentEx failed: {hr:#010x}");

    let mut after_count = 0;
    // SAFETY: output is writable.
    let hr = unsafe { last_count(chain_ex, &mut after_count) };
    assert_eq!(hr, 0, "second GetLastPresentCount failed: {hr:#010x}");
    assert!(
        after_count >= before_count,
        "present count regressed from {before_count} to {after_count}"
    );
}
