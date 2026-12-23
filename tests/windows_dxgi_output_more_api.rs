//! Native DXGI output interface-chain and desktop-duplication smoke coverage.
//!
//! Display ownership, gamma, scanout and duplication are driver/desktop dependent. The
//! test uses valid objects and conservative arguments, accepts the documented failure
//! results on windowed or remote desktops, and restores or releases any state it acquires.

#![cfg(windows)]

mod native {
    pub mod dxgi_util;
}

use native::dxgi_util::*;
use std::{ffi::c_void, ptr};

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct OutputDesc {
    device_name: [u16; 32],
    desktop_coordinates: Rect,
    attached_to_desktop: i32,
    rotation: i32,
    monitor: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct OutputDesc1 {
    base: OutputDesc,
    bits_per_color: u32,
    color_space: i32,
    red_primary: [f32; 2],
    green_primary: [f32; 2],
    blue_primary: [f32; 2],
    white_point: [f32; 2],
    min_luminance: f32,
    max_luminance: f32,
    max_full_frame_luminance: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct GammaControlCapabilities {
    scale_and_offset_supported: i32,
    max_converted_value: f32,
    min_converted_value: f32,
    num_gamma_control_points: u32,
    control_point_positions: [f32; 1025],
}

impl Default for GammaControlCapabilities {
    fn default() -> Self {
        Self {
            scale_and_offset_supported: 0,
            max_converted_value: 0.0,
            min_converted_value: 0.0,
            num_gamma_control_points: 0,
            control_point_positions: [0.0; 1025],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rgb {
    red: f32,
    green: f32,
    blue: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct GammaControl {
    scale: Rgb,
    offset: Rgb,
    gamma_curve: [Rgb; 1025],
}

impl Default for GammaControl {
    fn default() -> Self {
        Self {
            scale: Rgb::default(),
            offset: Rgb::default(),
            gamma_curve: [Rgb::default(); 1025],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FrameStatistics {
    present_count: u32,
    present_refresh_count: u32,
    sync_refresh_count: u32,
    sync_qpc_time: i64,
    sync_gpu_time: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct OutduplDesc {
    mode_desc: ModeDesc,
    rotation: i32,
    desktop_image_in_system_memory: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct OutduplPointerPosition {
    position: Point,
    visible: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct OutduplFrameInfo {
    last_present_time: i64,
    last_mouse_update_time: i64,
    accumulated_frames: u32,
    rects_coalesced: i32,
    protected_content_masked_out: i32,
    pointer_position: OutduplPointerPosition,
    total_metadata_buffer_size: u32,
    pointer_shape_buffer_size: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct OutduplMoveRect {
    source_point: Point,
    destination_rect: Rect,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct OutduplPointerShapeInfo {
    type_: u32,
    width: u32,
    height: u32,
    pitch: u32,
    hot_spot: Point,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct MappedRect {
    pitch: i32,
    bits: *mut u8,
}

const _: () = {
    assert!(std::mem::size_of::<GammaControlCapabilities>() == 4116);
    assert!(std::mem::size_of::<GammaControl>() == 12324);
    assert!(std::mem::size_of::<ModeDesc>() == 28);
};

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn first_output(factory: &ComPtr) -> Option<ComPtr> {
    unsafe {
        type EnumAdapters1 = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
        type EnumOutputs = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
        let enum_adapters: EnumAdapters1 = vtable(factory.0, 12);
        for adapter_index in 0..16 {
            let mut adapter = ComPtr::null();
            if enum_adapters(factory.0, adapter_index, adapter.as_mut_ptr()) < 0
                || adapter.is_null()
            {
                break;
            }
            let enum_outputs: EnumOutputs = vtable(adapter.0, 7);
            let mut output = ComPtr::null();
            if enum_outputs(adapter.0, 0, output.as_mut_ptr()) == 0 && !output.is_null() {
                return Some(output);
            }
        }
    }
    None
}

#[test]
fn dxgi_output_complete_interface_chain_is_exercised() {
    let Some(factory) = create_factory2() else {
        skip("IDXGIFactory2 is unavailable");
        return;
    };
    let Some(output) = first_output(&factory) else {
        skip("no DXGI output is available");
        return;
    };
    let Some((device, _context)) = create_d3d11_device(1).or_else(|| create_warp_device()) else {
        skip("no D3D11 device is available");
        return;
    };

    unsafe {
        type GetOutputDesc = unsafe extern "system" fn(*mut c_void, *mut OutputDesc) -> i32;
        type GetModeList =
            unsafe extern "system" fn(*mut c_void, i32, u32, *mut u32, *mut ModeDesc) -> i32;
        type ClosestMode = unsafe extern "system" fn(
            *mut c_void,
            *const ModeDesc,
            *mut ModeDesc,
            *mut c_void,
        ) -> i32;
        type WaitVBlank = unsafe extern "system" fn(*mut c_void) -> i32;
        type TakeOwnership = unsafe extern "system" fn(*mut c_void, *mut c_void, i32) -> i32;
        type ReleaseOwnership = unsafe extern "system" fn(*mut c_void);
        type GammaCaps =
            unsafe extern "system" fn(*mut c_void, *mut GammaControlCapabilities) -> i32;
        type Gamma = unsafe extern "system" fn(*mut c_void, *mut GammaControl) -> i32;
        type SetGamma = unsafe extern "system" fn(*mut c_void, *const GammaControl) -> i32;
        type DisplaySurface = unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32;
        type FrameStats = unsafe extern "system" fn(*mut c_void, *mut FrameStatistics) -> i32;

        let get_desc: GetOutputDesc = vtable(output.0, 7);
        let get_modes: GetModeList = vtable(output.0, 8);
        let closest: ClosestMode = vtable(output.0, 9);
        let wait_vblank: WaitVBlank = vtable(output.0, 10);
        let take_ownership: TakeOwnership = vtable(output.0, 11);
        let release_ownership: ReleaseOwnership = vtable(output.0, 12);
        let gamma_caps: GammaCaps = vtable(output.0, 13);
        let set_gamma: SetGamma = vtable(output.0, 14);
        let get_gamma: Gamma = vtable(output.0, 15);
        let set_surface: DisplaySurface = vtable(output.0, 16);
        let get_surface_data: DisplaySurface = vtable(output.0, 17);
        let frame_stats: FrameStats = vtable(output.0, 18);

        let mut desc = OutputDesc::default();
        assert_eq!(get_desc(output.0, &mut desc), 0);
        let mut count = 0;
        let hr = get_modes(output.0, 87, 0, &mut count, ptr::null_mut());
        assert!(hr == 0 || hr == 0x887a0002u32 as i32);
        let mode = ModeDesc {
            width: 64,
            height: 64,
            format: 87,
            ..ModeDesc::default()
        };
        let mut matched = ModeDesc::default();
        let _hr = closest(output.0, &mode, &mut matched, device.0);
        let _hr = wait_vblank(output.0);
        if take_ownership(output.0, device.0, 0) >= 0 {
            release_ownership(output.0);
        }
        let mut caps = GammaControlCapabilities::default();
        let _hr = gamma_caps(output.0, &mut caps);
        let mut gamma = GammaControl::default();
        if get_gamma(output.0, &mut gamma) >= 0 {
            // Restore exactly what Windows reported; never install synthetic zero ramps.
            let _hr = set_gamma(output.0, &gamma);
        }

        let (_texture_hr, texture) = create_texture2d(&device, 8, 8, 87);
        let (_surface_qi, surface) = texture.query_interface(&IID_IDXGI_SURFACE);
        let (_resource_qi, resource) = texture.query_interface(&IID_IDXGI_RESOURCE);
        let _hr = set_surface(output.0, surface.0);
        let _hr = get_surface_data(output.0, surface.0);
        let mut stats = FrameStatistics::default();
        let _hr = frame_stats(output.0, &mut stats);

        // Keep the resource for the Output1 display-surface query below.
        let (hr, output1) = output.query_interface(&IID_IDXGI_OUTPUT1);
        assert_eq!(
            hr, 0,
            "QueryInterface(IDXGIOutput1) failed: HRESULT {hr:#010x}"
        );
        type GetModeList1 =
            unsafe extern "system" fn(*mut c_void, i32, u32, *mut u32, *mut ModeDesc1) -> i32;
        type ClosestMode1 = unsafe extern "system" fn(
            *mut c_void,
            *const ModeDesc1,
            *mut ModeDesc1,
            *mut c_void,
        ) -> i32;
        type DuplicateOutput =
            unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32;
        let get_modes1: GetModeList1 = vtable(output1.0, 19);
        let closest1: ClosestMode1 = vtable(output1.0, 20);
        let get_surface_data1: DisplaySurface = vtable(output1.0, 21);
        let duplicate: DuplicateOutput = vtable(output1.0, 22);
        count = 0;
        let _hr = get_modes1(output1.0, 87, 0, &mut count, ptr::null_mut());
        let mode1 = ModeDesc1 {
            width: 64,
            height: 64,
            format: 87,
            ..ModeDesc1::default()
        };
        let mut matched1 = ModeDesc1::default();
        let _hr = closest1(output1.0, &mode1, &mut matched1, device.0);
        let _hr = get_surface_data1(output1.0, resource.0);

        let mut duplication = ComPtr::null();
        let duplicate_hr = duplicate(output1.0, device.0, duplication.as_mut_ptr());
        eprintln!("IDXGIOutput1::DuplicateOutput result: {duplicate_hr:#010x}");
        if duplicate_hr >= 0 {
            exercise_duplication(&duplication);
        }
    }

    let (hr, output2) = output.query_interface(&IID_IDXGI_OUTPUT2);
    if hr >= 0 {
        unsafe {
            type SupportsOverlays = unsafe extern "system" fn(*mut c_void) -> i32;
            let supports: SupportsOverlays = vtable(output2.0, 23);
            let _overlays = supports(output2.0);
        }
    }
    let (hr, output3) = output.query_interface(&IID_IDXGI_OUTPUT3);
    if hr >= 0 {
        unsafe {
            type CheckOverlay =
                unsafe extern "system" fn(*mut c_void, i32, *mut c_void, *mut u32) -> i32;
            let check: CheckOverlay = vtable(output3.0, 24);
            let mut flags = 0;
            let _hr = check(output3.0, 87, device.0, &mut flags);
        }
    }
    let (hr, output4) = output.query_interface(&IID_IDXGI_OUTPUT4);
    if hr >= 0 {
        unsafe {
            type CheckOverlayColor =
                unsafe extern "system" fn(*mut c_void, i32, i32, *mut c_void, *mut u32) -> i32;
            let check: CheckOverlayColor = vtable(output4.0, 25);
            let mut flags = 0;
            let _hr = check(output4.0, 87, 0, device.0, &mut flags);
        }
    }
    let (hr, output5) = output.query_interface(&IID_IDXGI_OUTPUT5);
    if hr >= 0 {
        unsafe {
            type DuplicateOutput1 = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                u32,
                u32,
                *const i32,
                *mut *mut c_void,
            ) -> i32;
            let duplicate1: DuplicateOutput1 = vtable(output5.0, 26);
            let formats = [87, 28];
            let mut duplication1 = ComPtr::null();
            let hr = duplicate1(
                output5.0,
                device.0,
                0,
                formats.len() as u32,
                formats.as_ptr(),
                duplication1.as_mut_ptr(),
            );
            eprintln!("IDXGIOutput5::DuplicateOutput1 result: {hr:#010x}");
            if hr >= 0 {
                exercise_duplication(&duplication1);
            }
        }
    }
    let (hr, output6) = output.query_interface(&IID_IDXGI_OUTPUT6);
    if hr >= 0 {
        unsafe {
            type GetOutputDesc1 = unsafe extern "system" fn(*mut c_void, *mut OutputDesc1) -> i32;
            type CheckHardwareComposition = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
            let get_desc1: GetOutputDesc1 = vtable(output6.0, 27);
            let check_hardware: CheckHardwareComposition = vtable(output6.0, 28);
            let mut desc1 = OutputDesc1::default();
            let _hr = get_desc1(output6.0, &mut desc1);
            let mut flags = 0;
            let _hr = check_hardware(output6.0, &mut flags);
        }
    }
}

fn exercise_duplication(duplication: &ComPtr) {
    unsafe {
        type GetDesc = unsafe extern "system" fn(*mut c_void, *mut OutduplDesc);
        type Acquire = unsafe extern "system" fn(
            *mut c_void,
            u32,
            *mut OutduplFrameInfo,
            *mut *mut c_void,
        ) -> i32;
        type Dirty = unsafe extern "system" fn(*mut c_void, u32, *mut Rect, *mut u32) -> i32;
        type Move =
            unsafe extern "system" fn(*mut c_void, u32, *mut OutduplMoveRect, *mut u32) -> i32;
        type PointerShape = unsafe extern "system" fn(
            *mut c_void,
            u32,
            *mut u8,
            *mut u32,
            *mut OutduplPointerShapeInfo,
        ) -> i32;
        type Map = unsafe extern "system" fn(*mut c_void, *mut MappedRect) -> i32;
        type Unmap = unsafe extern "system" fn(*mut c_void) -> i32;
        type ReleaseFrame = unsafe extern "system" fn(*mut c_void) -> i32;
        let get_desc: GetDesc = vtable(duplication.0, 7);
        let acquire: Acquire = vtable(duplication.0, 8);
        let dirty: Dirty = vtable(duplication.0, 9);
        let move_rects: Move = vtable(duplication.0, 10);
        let pointer_shape: PointerShape = vtable(duplication.0, 11);
        let map_surface: Map = vtable(duplication.0, 12);
        let unmap_surface: Unmap = vtable(duplication.0, 13);
        let release_frame: ReleaseFrame = vtable(duplication.0, 14);

        let mut desc = OutduplDesc::default();
        get_desc(duplication.0, &mut desc);
        let mut frame = OutduplFrameInfo::default();
        let mut desktop = ComPtr::null();
        let hr = acquire(duplication.0, 1, &mut frame, desktop.as_mut_ptr());
        let mut required = 0;
        let mut dirty_rects = [Rect::default(); 8];
        let _hr = dirty(duplication.0, 8, dirty_rects.as_mut_ptr(), &mut required);
        required = 0;
        let mut moves = [OutduplMoveRect::default(); 8];
        let _hr = move_rects(duplication.0, 8, moves.as_mut_ptr(), &mut required);
        required = 0;
        let mut shape_bytes = [0u8; 256];
        let mut shape = OutduplPointerShapeInfo::default();
        let _hr = pointer_shape(
            duplication.0,
            shape_bytes.len() as u32,
            shape_bytes.as_mut_ptr(),
            &mut required,
            &mut shape,
        );
        let mut mapped = MappedRect::default();
        if map_surface(duplication.0, &mut mapped) >= 0 {
            let _hr = unmap_surface(duplication.0);
        }
        if hr >= 0 {
            let _hr = release_frame(duplication.0);
        }
    }
}
