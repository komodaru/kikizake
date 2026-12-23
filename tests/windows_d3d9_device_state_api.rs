//! Native smoke coverage for Direct3D 9 device state, presentation and transfer APIs.

#![cfg(windows)]

mod native {
    pub mod d3d9_fixture;
}

use native::d3d9_fixture::{
    ClassicFixture, ClipStatus, ColorValue, ComPtr, D3DBACKBUFFER_TYPE_MONO, D3DFMT_A8R8G8B8,
    D3DFVF_XYZ, D3DPOOL_DEFAULT, D3DPOOL_MANAGED, D3DPOOL_SYSTEMMEM, D3DTS_WORLD, DisplayMode,
    GammaRamp, HResult, Light, Material, Matrix, Point, PresentParameters, RasterStatus, Rect,
    Vector, classic_fixture, create_additional_swap_chain, create_offscreen_plain_surface,
    create_render_target, create_texture, get_swap_chain, vtable_method,
};

use std::ffi::c_void;
use std::mem::{offset_of, size_of};
use std::ptr;

// The fixture module exposes matrix constants through its D3DTS_WORLD import;
// d3d9types.h's numeric value is stable and this assertion keeps it explicit.
const _: () = assert!(D3DTS_WORLD == 256);

type NoArgMethod = unsafe extern "system" fn(*mut c_void) -> HResult;
type SetCursorProperties = unsafe extern "system" fn(*mut c_void, u32, u32, *mut c_void) -> HResult;
type SetCursorPosition = unsafe extern "system" fn(*mut c_void, i32, i32, u32);
type ShowCursor = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type Reset = unsafe extern "system" fn(*mut c_void, *mut PresentParameters) -> HResult;
type Present = unsafe extern "system" fn(
    *mut c_void,
    *const Rect,
    *const Rect,
    *mut c_void,
    *const c_void,
) -> HResult;
type DeviceGetRasterStatus =
    unsafe extern "system" fn(*mut c_void, u32, *mut RasterStatus) -> HResult;
type DeviceGammaRamp = unsafe extern "system" fn(*mut c_void, u32, u32, *const GammaRamp);
type DeviceGetGammaRamp = unsafe extern "system" fn(*mut c_void, u32, *mut GammaRamp);
type DeviceGetDisplayMode =
    unsafe extern "system" fn(*mut c_void, u32, *mut DisplayMode) -> HResult;
type UpdateSurface = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *const Rect,
    *mut c_void,
    *const Point,
) -> HResult;
type UpdateTexture = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> HResult;
type GetRenderTargetData =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> HResult;
type GetFrontBufferData = unsafe extern "system" fn(*mut c_void, u32, *mut c_void) -> HResult;
type ColorFill = unsafe extern "system" fn(*mut c_void, *mut c_void, *const Rect, u32) -> HResult;
type MultiplyTransform = unsafe extern "system" fn(*mut c_void, u32, *const Matrix) -> HResult;
type GetTransform = unsafe extern "system" fn(*mut c_void, u32, *mut Matrix) -> HResult;
type SetMaterial = unsafe extern "system" fn(*mut c_void, *const Material) -> HResult;
type GetMaterial = unsafe extern "system" fn(*mut c_void, *mut Material) -> HResult;
type SetLight = unsafe extern "system" fn(*mut c_void, u32, *const Light) -> HResult;
type GetLight = unsafe extern "system" fn(*mut c_void, u32, *mut Light) -> HResult;
type LightEnable = unsafe extern "system" fn(*mut c_void, u32, i32) -> HResult;
type GetLightEnable = unsafe extern "system" fn(*mut c_void, u32, *mut i32) -> HResult;
type SetClipStatus = unsafe extern "system" fn(*mut c_void, *const ClipStatus) -> HResult;
type GetClipStatus = unsafe extern "system" fn(*mut c_void, *mut ClipStatus) -> HResult;
type ValidateDevice = unsafe extern "system" fn(*mut c_void, *mut u32) -> HResult;
type SetFvf = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
type SetTextureStageState = unsafe extern "system" fn(*mut c_void, u32, u32, u32) -> HResult;
type SetPaletteEntries =
    unsafe extern "system" fn(*mut c_void, u32, *const PaletteEntry) -> HResult;
type GetPaletteEntries = unsafe extern "system" fn(*mut c_void, u32, *mut PaletteEntry) -> HResult;
type SetCurrentTexturePalette = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
type GetCurrentTexturePalette = unsafe extern "system" fn(*mut c_void, *mut u32) -> HResult;
type SetSoftwareVertexProcessing = unsafe extern "system" fn(*mut c_void, i32) -> HResult;
type GetSoftwareVertexProcessing = unsafe extern "system" fn(*mut c_void) -> i32;
type SetNPatchMode = unsafe extern "system" fn(*mut c_void, f32) -> HResult;
type GetNPatchMode = unsafe extern "system" fn(*mut c_void) -> f32;
type SetDialogBoxMode = unsafe extern "system" fn(*mut c_void, i32) -> HResult;
type SwapChainPresent = unsafe extern "system" fn(
    *mut c_void,
    *const Rect,
    *const Rect,
    *mut c_void,
    *const c_void,
    u32,
) -> HResult;
type SwapChainGetFrontBufferData = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
type SwapChainGetBackBuffer =
    unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void) -> HResult;
type SwapChainGetRasterStatus =
    unsafe extern "system" fn(*mut c_void, *mut RasterStatus) -> HResult;
type SwapChainGetDisplayMode = unsafe extern "system" fn(*mut c_void, *mut DisplayMode) -> HResult;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PaletteEntry {
    red: u8,
    green: u8,
    blue: u8,
    flags: u8,
}

const D3DLIGHT_DIRECTIONAL: u32 = 3;
const D3DTSS_COLOROP: u32 = 1;
const D3DTSS_ALPHAOP: u32 = 4;
const D3DTOP_DISABLE: u32 = 1;

fn fixture_or_skip(test: &str) -> Option<ClassicFixture> {
    match classic_fixture() {
        Ok(fixture) => Some(fixture),
        Err(reason) => {
            eprintln!("skipped {test}: Direct3D 9 fixture is unavailable: {reason:?}");
            None
        }
    }
}

fn assert_layouts() {
    assert_eq!(size_of::<PaletteEntry>(), 4);
    assert_eq!(size_of::<Material>(), 68);
    assert_eq!(offset_of!(Material, power), 64);
    assert_eq!(size_of::<Light>(), 104);
    assert_eq!(offset_of!(Light, phi), 100);
    assert_eq!(size_of::<ClipStatus>(), 8);
    assert_eq!(size_of::<GammaRamp>(), 1536);
    assert_eq!(size_of::<RasterStatus>(), 8);
}

#[test]
fn d3d9_device_transform_material_light_clip_validate_and_processing_state() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("device state test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // EvictManagedResources is slot 5. Give it one managed resource to evict.
    // SAFETY: device is live and the texture parameters are valid.
    let (hr, managed_texture) =
        unsafe { create_texture(device, 2, 2, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED) };
    assert_eq!(hr, 0, "managed CreateTexture failed: {hr:#010x}");
    // SAFETY: device is live.
    let evict: NoArgMethod = unsafe { vtable_method(device, 5) };
    // SAFETY: same live device.
    let hr = unsafe { evict(device) };
    assert_eq!(hr, 0, "EvictManagedResources failed: {hr:#010x}");
    drop(managed_texture);

    // MultiplyTransform is slot 46; GetTransform is slot 45. The initial world
    // transform is identity, so multiplying by this translation yields it exactly.
    // SAFETY: device is live.
    let multiply_transform: MultiplyTransform = unsafe { vtable_method(device, 46) };
    // SAFETY: same live device.
    let get_transform: GetTransform = unsafe { vtable_method(device, 45) };
    let mut translation = Matrix::identity();
    translation.m[3][0] = 2.0;
    translation.m[3][1] = 3.0;
    translation.m[3][2] = 4.0;
    // SAFETY: translation has the row-major D3DMATRIX layout.
    let hr = unsafe { multiply_transform(device, D3DTS_WORLD, &translation) };
    assert_eq!(hr, 0, "MultiplyTransform failed: {hr:#010x}");
    let mut actual = Matrix::identity();
    // SAFETY: output is writable and D3DTS_WORLD is valid.
    let hr = unsafe { get_transform(device, D3DTS_WORLD, &mut actual) };
    assert_eq!(
        hr, 0,
        "GetTransform after MultiplyTransform failed: {hr:#010x}"
    );
    assert_eq!(actual, translation);

    // Material methods are slots 49 and 50.
    // SAFETY: device is live.
    let set_material: SetMaterial = unsafe { vtable_method(device, 49) };
    // SAFETY: same live device.
    let get_material: GetMaterial = unsafe { vtable_method(device, 50) };
    let material = Material {
        diffuse: ColorValue {
            r: 0.25,
            g: 0.5,
            b: 0.75,
            a: 1.0,
        },
        ambient: ColorValue {
            r: 0.1,
            g: 0.2,
            b: 0.3,
            a: 1.0,
        },
        specular: ColorValue {
            r: 0.0,
            g: 0.1,
            b: 0.2,
            a: 1.0,
        },
        emissive: ColorValue {
            r: 0.01,
            g: 0.02,
            b: 0.03,
            a: 1.0,
        },
        power: 7.5,
    };
    // SAFETY: material has the verified D3DMATERIAL9 layout.
    let hr = unsafe { set_material(device, &material) };
    assert_eq!(hr, 0, "SetMaterial failed: {hr:#010x}");
    let mut actual_material = Material::default();
    // SAFETY: output is writable.
    let hr = unsafe { get_material(device, &mut actual_material) };
    assert_eq!(hr, 0, "GetMaterial failed: {hr:#010x}");
    assert_eq!(actual_material, material);

    // Light methods are slots 51 through 54. Directional lights need only a
    // direction vector and color; the rest of the structure is zero/valid.
    // SAFETY: device is live.
    let set_light: SetLight = unsafe { vtable_method(device, 51) };
    // SAFETY: same live device.
    let get_light: GetLight = unsafe { vtable_method(device, 52) };
    // SAFETY: same live device.
    let light_enable: LightEnable = unsafe { vtable_method(device, 53) };
    // SAFETY: same live device.
    let get_light_enable: GetLightEnable = unsafe { vtable_method(device, 54) };
    let light = Light {
        light_type: D3DLIGHT_DIRECTIONAL,
        diffuse: ColorValue {
            r: 1.0,
            g: 0.8,
            b: 0.6,
            a: 1.0,
        },
        direction: Vector {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        ..Light::default()
    };
    // SAFETY: light has the verified D3DLIGHT9 layout and index zero is valid.
    let hr = unsafe { set_light(device, 0, &light) };
    assert_eq!(hr, 0, "SetLight failed: {hr:#010x}");
    let mut actual_light = Light::default();
    // SAFETY: output is writable.
    let hr = unsafe { get_light(device, 0, &mut actual_light) };
    assert_eq!(hr, 0, "GetLight failed: {hr:#010x}");
    assert_eq!(actual_light.light_type, D3DLIGHT_DIRECTIONAL);
    assert_eq!(actual_light.diffuse, light.diffuse);
    assert_eq!(actual_light.direction, light.direction);

    // SAFETY: light zero was populated above.
    let hr = unsafe { light_enable(device, 0, 1) };
    assert_eq!(hr, 0, "LightEnable(TRUE) failed: {hr:#010x}");
    let mut enabled = -1;
    // SAFETY: output is writable.
    let hr = unsafe { get_light_enable(device, 0, &mut enabled) };
    assert_eq!(hr, 0, "GetLightEnable failed: {hr:#010x}");
    // Windows returns the internal enabled bit (commonly 0x80), not a normalized BOOL.
    assert_ne!(enabled, 0);
    // SAFETY: restore the usual disabled state before the fixture drops.
    let hr = unsafe { light_enable(device, 0, 0) };
    assert_eq!(hr, 0, "LightEnable(FALSE) failed: {hr:#010x}");

    // Clip-status methods are slots 62 and 63.
    // SAFETY: device is live.
    let set_clip_status: SetClipStatus = unsafe { vtable_method(device, 62) };
    // SAFETY: same live device.
    let get_clip_status: GetClipStatus = unsafe { vtable_method(device, 63) };
    let clip_status = ClipStatus {
        clip_union: 1,
        clip_intersection: 3,
    };
    // SAFETY: bit masks use valid user clip-plane bits.
    let hr = unsafe { set_clip_status(device, &clip_status) };
    assert_eq!(hr, 0, "SetClipStatus failed: {hr:#010x}");
    let mut actual_clip = ClipStatus::default();
    // SAFETY: output is writable.
    let hr = unsafe { get_clip_status(device, &mut actual_clip) };
    assert_eq!(hr, 0, "GetClipStatus failed: {hr:#010x}");
    assert_eq!(actual_clip, clip_status);

    // Software vertex processing methods are slots 77 and 78. This fixture was
    // created only for software processing, so TRUE is the valid round-trip.
    // SAFETY: device is live.
    let set_software: SetSoftwareVertexProcessing = unsafe { vtable_method(device, 77) };
    // SAFETY: same live device.
    let get_software: GetSoftwareVertexProcessing = unsafe { vtable_method(device, 78) };
    // SAFETY: TRUE requests the mode this device was created to support.
    let hr = unsafe { set_software(device, 1) };
    assert_eq!(
        hr, 0,
        "SetSoftwareVertexProcessing(TRUE) failed: {hr:#010x}"
    );
    // SAFETY: device is live.
    let software = unsafe { get_software(device) };
    assert_eq!(software, 1, "software vertex processing did not round-trip");

    // N-patch mode methods are slots 79 and 80.
    // SAFETY: device is live.
    let set_npatch: SetNPatchMode = unsafe { vtable_method(device, 79) };
    // SAFETY: same live device.
    let get_npatch: GetNPatchMode = unsafe { vtable_method(device, 80) };
    // SAFETY: a positive segment count is a valid scalar state even when the
    // driver cannot tessellate patches in hardware.
    let hr = unsafe { set_npatch(device, 2.5) };
    assert_eq!(hr, 0, "SetNPatchMode failed: {hr:#010x}");
    // SAFETY: device is live.
    let segments = unsafe { get_npatch(device) };
    assert_eq!(segments, 2.5, "NPatchMode did not round-trip");

    // ValidateDevice is slot 70. Give the fixed-function validator a concrete
    // vertex format and disabled texture stages; otherwise current d3d9.dll
    // reports E_FAIL for the empty default state.
    // SAFETY: device is live.
    let set_fvf: SetFvf = unsafe { vtable_method(device, 89) };
    // SAFETY: D3DFVF_XYZ is a valid fixed-function format.
    let hr = unsafe { set_fvf(device, D3DFVF_XYZ) };
    assert_eq!(hr, 0, "SetFVF before ValidateDevice failed: {hr:#010x}");
    // SAFETY: device is live.
    let set_tss: SetTextureStageState = unsafe { vtable_method(device, 67) };
    // SAFETY: DISABLE is valid for both color and alpha stage operations.
    let hr = unsafe { set_tss(device, 0, D3DTSS_COLOROP, D3DTOP_DISABLE) };
    assert_eq!(hr, 0, "SetTextureStageState(COLOROP) failed: {hr:#010x}");
    // SAFETY: same valid stage and operation.
    let hr = unsafe { set_tss(device, 0, D3DTSS_ALPHAOP, D3DTOP_DISABLE) };
    assert_eq!(hr, 0, "SetTextureStageState(ALPHAOP) failed: {hr:#010x}");

    // SAFETY: device is live.
    let validate_device: ValidateDevice = unsafe { vtable_method(device, 70) };
    let mut passes = u32::MAX;
    // SAFETY: passes is a writable DWORD output.
    let hr = unsafe { validate_device(device, &mut passes) };
    assert_eq!(hr, 0, "ValidateDevice failed: {hr:#010x}");
    assert_eq!(passes, 1, "ValidateDevice reported {passes} passes");
}

#[test]
fn d3d9_device_palette_gamma_cursor_and_dialog_state() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("palette/gamma/cursor test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // Palette entry methods are slots 71 through 74. Index zero is the palette
    // used below; all 256 entries are mandatory for SetPaletteEntries.
    let mut entries = [PaletteEntry::default(); 256];
    for (index, entry) in entries.iter_mut().enumerate() {
        *entry = PaletteEntry {
            red: index as u8,
            green: 255 - index as u8,
            blue: (index * 3) as u8,
            flags: 0,
        };
    }
    // SAFETY: device is live.
    let set_palette: SetPaletteEntries = unsafe { vtable_method(device, 71) };
    // SAFETY: entries points to 256 valid PALETTEENTRY structures.
    let hr = unsafe { set_palette(device, 0, entries.as_ptr()) };
    assert_eq!(hr, 0, "SetPaletteEntries failed: {hr:#010x}");

    // SAFETY: device is live.
    let get_palette: GetPaletteEntries = unsafe { vtable_method(device, 72) };
    let mut actual_entries = [PaletteEntry::default(); 256];
    // SAFETY: output has room for the palette initialized above.
    let hr = unsafe { get_palette(device, 0, actual_entries.as_mut_ptr()) };
    assert_eq!(hr, 0, "GetPaletteEntries failed: {hr:#010x}");
    assert_eq!(
        actual_entries, entries,
        "palette entries did not round-trip"
    );

    // SAFETY: device is live.
    let set_current_palette: SetCurrentTexturePalette = unsafe { vtable_method(device, 73) };
    // SAFETY: palette zero was initialized above.
    let hr = unsafe { set_current_palette(device, 0) };
    assert_eq!(hr, 0, "SetCurrentTexturePalette failed: {hr:#010x}");
    // SAFETY: device is live.
    let get_current_palette: GetCurrentTexturePalette = unsafe { vtable_method(device, 74) };
    let mut current_palette = u32::MAX;
    // SAFETY: output is writable.
    let hr = unsafe { get_current_palette(device, &mut current_palette) };
    assert_eq!(hr, 0, "GetCurrentTexturePalette failed: {hr:#010x}");
    assert_eq!(current_palette, 0);

    // Gamma methods are slots 21 and 22. Preserve and restore the device's
    // original ramp even though the window is hidden.
    // SAFETY: device is live.
    let get_gamma: DeviceGetGammaRamp = unsafe { vtable_method(device, 22) };
    // SAFETY: same live device.
    let set_gamma: DeviceGammaRamp = unsafe { vtable_method(device, 21) };
    let mut original = GammaRamp::default();
    // SAFETY: output is a full D3DGAMMARAMP allocation.
    unsafe { get_gamma(device, 0, &mut original) };
    let linear = GammaRamp::default();
    // SAFETY: linear is a complete ramp; flags zero selects normal calibration.
    unsafe { set_gamma(device, 0, 0, &linear) };
    let mut actual_ramp = GammaRamp::default();
    // SAFETY: output is writable.
    unsafe { get_gamma(device, 0, &mut actual_ramp) };
    assert_eq!(actual_ramp, linear, "linear gamma ramp did not round-trip");
    // SAFETY: restore the ramp read at test entry.
    unsafe { set_gamma(device, 0, 0, &original) };

    // Cursor methods are slots 10, 11, and 12. The bitmap must be a 32-bit
    // A8R8G8B8 surface; a system-memory offscreen surface is valid.
    // SAFETY: device is live.
    let (hr, cursor) =
        unsafe { create_offscreen_plain_surface(device, 8, 8, D3DFMT_A8R8G8B8, D3DPOOL_SYSTEMMEM) };
    assert_eq!(hr, 0, "cursor surface creation failed: {hr:#010x}");
    // SAFETY: device is live.
    let set_cursor_properties: SetCursorProperties = unsafe { vtable_method(device, 10) };
    // SAFETY: hotspot (0,0) is inside the 8x8 cursor bitmap.
    let hr = unsafe { set_cursor_properties(device, 0, 0, cursor.as_ptr()) };
    assert_eq!(hr, 0, "SetCursorProperties failed: {hr:#010x}");
    // SAFETY: SetCursorPosition has no result; flags zero is the normal move.
    let set_cursor_position: SetCursorPosition = unsafe { vtable_method(device, 11) };
    // SAFETY: coordinates are valid screen coordinates for this hidden device.
    unsafe { set_cursor_position(device, 0, 0, 0) };
    // SAFETY: ShowCursor(TRUE) is nondestructive and returns the previous state.
    let show_cursor: ShowCursor = unsafe { vtable_method(device, 12) };
    // SAFETY: true only requests visibility; this does not hide the user's cursor.
    let previous = unsafe { show_cursor(device, 1) };
    assert!(
        previous == 0 || previous == 1,
        "ShowCursor returned {previous}"
    );

    // SetDialogBoxMode is slot 20. Return the device to normal mode afterwards.
    // SAFETY: device is live.
    let set_dialog: SetDialogBoxMode = unsafe { vtable_method(device, 20) };
    // SAFETY: TRUE enables the documented dialog mode.
    let hr = unsafe { set_dialog(device, 1) };
    assert_eq!(hr, 0, "SetDialogBoxMode(TRUE) failed: {hr:#010x}");
    // SAFETY: FALSE restores normal mode.
    let hr = unsafe { set_dialog(device, 0) };
    assert_eq!(hr, 0, "SetDialogBoxMode(FALSE) failed: {hr:#010x}");
}

#[test]
fn d3d9_device_and_swapchain_transfer_present_and_raster_methods() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("transfer/present test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // CreateAdditionalSwapChain is slot 13 through the fixture helper.
    let mut additional_parameters = PresentParameters::windowed(fixture.window.hwnd(), 1, 1);
    // SAFETY: parameters describe a valid hidden windowed swap chain.
    let (hr, additional_chain) =
        unsafe { create_additional_swap_chain(device, &mut additional_parameters) };
    assert_eq!(hr, 0, "CreateAdditionalSwapChain failed: {hr:#010x}");
    assert!(!additional_chain.is_null());

    // Use the implicit chain for the per-chain queries.
    // SAFETY: device is live and chain zero always exists.
    let (hr, swap_chain) = unsafe { get_swap_chain(device, 0) };
    assert_eq!(hr, 0, "GetSwapChain(0) failed: {hr:#010x}");
    assert!(!swap_chain.is_null());
    let chain = swap_chain.as_ptr();

    // IDirect3DSwapChain9::GetBackBuffer is slot 5.
    // SAFETY: chain is live and output receives the backbuffer reference.
    let chain_back_buffer: SwapChainGetBackBuffer = unsafe { vtable_method(chain, 5) };
    let mut back_buffer = ComPtr::null();
    // SAFETY: mono backbuffer zero exists in this fixture.
    let hr =
        unsafe { chain_back_buffer(chain, 0, D3DBACKBUFFER_TYPE_MONO, back_buffer.as_mut_ptr()) };
    assert_eq!(
        hr, 0,
        "IDirect3DSwapChain9::GetBackBuffer failed: {hr:#010x}"
    );
    assert!(!back_buffer.is_null());

    // Swap-chain raster/display methods are slots 6 and 7.
    // SAFETY: chain is live.
    let chain_raster: SwapChainGetRasterStatus = unsafe { vtable_method(chain, 6) };
    // SAFETY: same live chain.
    let chain_mode: SwapChainGetDisplayMode = unsafe { vtable_method(chain, 7) };
    let mut chain_status = RasterStatus::default();
    // SAFETY: output is writable.
    let hr = unsafe { chain_raster(chain, &mut chain_status) };
    assert_eq!(
        hr, 0,
        "IDirect3DSwapChain9::GetRasterStatus failed: {hr:#010x}"
    );
    let mut chain_display = DisplayMode::default();
    // SAFETY: output is writable.
    let hr = unsafe { chain_mode(chain, &mut chain_display) };
    assert_eq!(
        hr, 0,
        "IDirect3DSwapChain9::GetDisplayMode failed: {hr:#010x}"
    );
    assert!(chain_display.width > 0 && chain_display.height > 0);

    // The device-level raster query is slot 19.
    // SAFETY: device is live.
    let device_raster: DeviceGetRasterStatus = unsafe { vtable_method(device, 19) };
    let mut device_status = RasterStatus::default();
    // SAFETY: swap chain zero is valid and output is writable.
    let hr = unsafe { device_raster(device, 0, &mut device_status) };
    assert_eq!(
        hr, 0,
        "IDirect3DDevice9::GetRasterStatus failed: {hr:#010x}"
    );

    // Front-buffer copies require a desktop-sized A8R8G8B8 system-memory
    // surface in windowed mode. Query the mode from the device (slot 8).
    // SAFETY: device is live.
    let get_display_mode: DeviceGetDisplayMode = unsafe { vtable_method(device, 8) };
    let mut desktop_mode = DisplayMode::default();
    // SAFETY: swap chain zero is valid and output is writable.
    let hr = unsafe { get_display_mode(device, 0, &mut desktop_mode) };
    assert_eq!(hr, 0, "device GetDisplayMode failed: {hr:#010x}");
    // SAFETY: device is live and A8R8G8B8 is the documented conversion format.
    let (hr, front_copy) = unsafe {
        create_offscreen_plain_surface(
            device,
            desktop_mode.width,
            desktop_mode.height,
            D3DFMT_A8R8G8B8,
            D3DPOOL_SYSTEMMEM,
        )
    };
    assert_eq!(hr, 0, "desktop-sized front-copy surface failed: {hr:#010x}");

    // Device GetFrontBufferData is slot 33; swap-chain GetFrontBufferData slot 4.
    // SAFETY: device is live and destination has the documented desktop size.
    let device_front_data: GetFrontBufferData = unsafe { vtable_method(device, 33) };
    // SAFETY: output surface is not locked.
    let hr = unsafe { device_front_data(device, 0, front_copy.as_ptr()) };
    assert_eq!(
        hr, 0,
        "IDirect3DDevice9::GetFrontBufferData failed: {hr:#010x}"
    );

    // SAFETY: chain is live and destination has the documented desktop size.
    let chain_front_data: SwapChainGetFrontBufferData = unsafe { vtable_method(chain, 4) };
    // SAFETY: output surface is not locked.
    let hr = unsafe { chain_front_data(chain, front_copy.as_ptr()) };
    assert_eq!(
        hr, 0,
        "IDirect3DSwapChain9::GetFrontBufferData failed: {hr:#010x}"
    );

    // Render-target transfer methods. All surfaces are 2x2 A8R8G8B8 so the
    // copy paths have exact matching dimensions and format.
    // SAFETY: device is live and lockable TRUE allows readback.
    let (hr, render_target) =
        unsafe { create_render_target(device, 2, 2, D3DFMT_A8R8G8B8, 0, 0, 1) };
    assert_eq!(hr, 0, "CreateRenderTarget failed: {hr:#010x}");
    // SAFETY: device is live.
    let (hr, system_surface) =
        unsafe { create_offscreen_plain_surface(device, 2, 2, D3DFMT_A8R8G8B8, D3DPOOL_SYSTEMMEM) };
    assert_eq!(hr, 0, "source surface creation failed: {hr:#010x}");
    // SAFETY: device is live.
    let (hr, readback) =
        unsafe { create_offscreen_plain_surface(device, 2, 2, D3DFMT_A8R8G8B8, D3DPOOL_SYSTEMMEM) };
    assert_eq!(hr, 0, "readback surface creation failed: {hr:#010x}");

    // ColorFill is slot 35.
    // SAFETY: null rect selects the full render-target surface.
    let color_fill: ColorFill = unsafe { vtable_method(device, 35) };
    // SAFETY: render_target is a valid render-target surface.
    let hr = unsafe { color_fill(device, render_target.as_ptr(), ptr::null(), 0xff11_2233) };
    assert_eq!(hr, 0, "ColorFill failed: {hr:#010x}");

    // UpdateSurface is slot 30: system-memory source to default-pool target.
    // SAFETY: both surfaces are 2x2 A8R8G8B8 and not locked.
    let update_surface: UpdateSurface = unsafe { vtable_method(device, 30) };
    // SAFETY: null rectangles select the full matching surfaces at point (0,0).
    let hr = unsafe {
        update_surface(
            device,
            system_surface.as_ptr(),
            ptr::null(),
            render_target.as_ptr(),
            ptr::null(),
        )
    };
    assert_eq!(hr, 0, "UpdateSurface failed: {hr:#010x}");

    // GetRenderTargetData is slot 32.
    // SAFETY: render_target is a render target and readback is system memory.
    let get_rt_data: GetRenderTargetData = unsafe { vtable_method(device, 32) };
    // SAFETY: surfaces have matching size and format.
    let hr = unsafe { get_rt_data(device, render_target.as_ptr(), readback.as_ptr()) };
    assert_eq!(hr, 0, "GetRenderTargetData failed: {hr:#010x}");

    // UpdateTexture is slot 31 with matching system-memory and default-pool textures.
    // SAFETY: device is live.
    let (hr, source_texture) =
        unsafe { create_texture(device, 2, 2, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_SYSTEMMEM) };
    assert_eq!(hr, 0, "source CreateTexture failed: {hr:#010x}");
    // SAFETY: device is live.
    let (hr, destination_texture) =
        unsafe { create_texture(device, 2, 2, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_DEFAULT) };
    assert_eq!(hr, 0, "destination CreateTexture failed: {hr:#010x}");
    // SAFETY: the two textures have matching levels, dimensions and format.
    let update_texture: UpdateTexture = unsafe { vtable_method(device, 31) };
    // SAFETY: source is system-memory and destination is device-accessible memory.
    let hr = unsafe {
        update_texture(
            device,
            source_texture.as_ptr(),
            destination_texture.as_ptr(),
        )
    };
    assert_eq!(hr, 0, "UpdateTexture failed: {hr:#010x}");

    // Device Present is slot 17; swap-chain Present is slot 3. Both target the
    // hidden fixture window with null dirty regions, so nothing is painted onscreen.
    // SAFETY: device is live.
    let device_present: Present = unsafe { vtable_method(device, 17) };
    // SAFETY: null rectangles and dirty region are valid for a full-window present.
    let hr = unsafe {
        device_present(
            device,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
        )
    };
    assert_eq!(hr, 0, "IDirect3DDevice9::Present failed: {hr:#010x}");

    // SAFETY: chain is live.
    let chain_present: SwapChainPresent = unsafe { vtable_method(chain, 3) };
    // SAFETY: null rectangles and dirty region are valid for a full-window present.
    let hr = unsafe {
        chain_present(
            chain,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            0,
        )
    };
    assert_eq!(hr, 0, "IDirect3DSwapChain9::Present failed: {hr:#010x}");
}

#[test]
fn d3d9_device_reset_round_trip() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("Reset test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // No default-pool resources are alive in this fixture, so Reset with the
    // same windowed parameters is legal. Reset is slot 16.
    let mut reset_parameters = PresentParameters::windowed(fixture.window.hwnd(), 1, 1);
    // SAFETY: device is live and parameters match its current hidden window.
    let reset: Reset = unsafe { vtable_method(device, 16) };
    // SAFETY: reset_parameters is writable and uses the same valid window.
    let hr = unsafe { reset(device, &mut reset_parameters) };
    assert_eq!(hr, 0, "IDirect3DDevice9::Reset failed: {hr:#010x}");

    // SAFETY: device is live after reset.
    let test_cooperative: NoArgMethod = unsafe { vtable_method(device, 3) };
    // SAFETY: same live reset device.
    let hr = unsafe { test_cooperative(device) };
    assert_eq!(hr, 0, "TestCooperativeLevel after Reset failed: {hr:#010x}");
}
