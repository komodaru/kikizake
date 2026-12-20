#![cfg(windows)]

//! Native smoke coverage for creating and querying a classic D3D9 HAL device.

mod pairs;
use pairs::zip_eq;

use std::{
    ffi::c_void,
    mem::{offset_of, size_of, transmute_copy},
    ptr,
};

type HResult = i32;
type Direct3DCreate9 = unsafe extern "system" fn(u32) -> *mut c_void;
type CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    *mut c_void,
    u32,
    *mut PresentParameters,
    *mut *mut c_void,
) -> HResult;
type TestCooperativeLevel = unsafe extern "system" fn(*mut c_void) -> HResult;
type GetAvailableTextureMem = unsafe extern "system" fn(*mut c_void) -> u32;
type GetDirect3D = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
type GetSwapChain = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HResult;
type GetNumberOfSwapChains = unsafe extern "system" fn(*mut c_void) -> u32;
type SwapChainGetDevice = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
type GetPresentParameters =
    unsafe extern "system" fn(*mut c_void, *mut PresentParameters) -> HResult;
type GetDisplayMode = unsafe extern "system" fn(*mut c_void, u32, *mut DisplayMode) -> HResult;
type GetBackBuffer =
    unsafe extern "system" fn(*mut c_void, u32, u32, u32, *mut *mut c_void) -> HResult;
type GetRenderTarget = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HResult;
type GetDepthStencilSurface = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
type SetScissorRect = unsafe extern "system" fn(*mut c_void, *const Rect) -> HResult;
type GetScissorRect = unsafe extern "system" fn(*mut c_void, *mut Rect) -> HResult;
type SceneMethod = unsafe extern "system" fn(*mut c_void) -> HResult;
type GetSurfaceDesc = unsafe extern "system" fn(*mut c_void, *mut SurfaceDesc) -> HResult;
type GetCreationParameters =
    unsafe extern "system" fn(*mut c_void, *mut DeviceCreationParameters) -> HResult;
type CreateVertexBuffer = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HResult;
type VertexBufferLock =
    unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void, u32) -> HResult;
type VertexBufferUnlock = unsafe extern "system" fn(*mut c_void) -> HResult;
type VertexBufferGetDesc = unsafe extern "system" fn(*mut c_void, *mut VertexBufferDesc) -> HResult;
type SetRenderState = unsafe extern "system" fn(*mut c_void, u32, u32) -> HResult;
type GetRenderState = unsafe extern "system" fn(*mut c_void, u32, *mut u32) -> HResult;
type SetClipPlane = unsafe extern "system" fn(*mut c_void, u32, *const f32) -> HResult;
type GetClipPlane = unsafe extern "system" fn(*mut c_void, u32, *mut f32) -> HResult;
type GetTexture = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HResult;
type SetTexture = unsafe extern "system" fn(*mut c_void, u32, *mut c_void) -> HResult;
type GetSamplerState = unsafe extern "system" fn(*mut c_void, u32, u32, *mut u32) -> HResult;
type SetSamplerState = unsafe extern "system" fn(*mut c_void, u32, u32, u32) -> HResult;
type SetTransform = unsafe extern "system" fn(*mut c_void, u32, *const D3dMatrix) -> HResult;
type GetTransform = unsafe extern "system" fn(*mut c_void, u32, *mut D3dMatrix) -> HResult;
type SetViewport = unsafe extern "system" fn(*mut c_void, *const D3dViewport) -> HResult;
type GetViewport = unsafe extern "system" fn(*mut c_void, *mut D3dViewport) -> HResult;

/// D3DPRESENT_PARAMETERS as declared in d3d9.h.
#[repr(C)]
#[derive(Default)]
struct PresentParameters {
    back_buffer_width: u32,
    back_buffer_height: u32,
    back_buffer_format: u32,
    back_buffer_count: u32,
    multi_sample_type: u32,
    multi_sample_quality: u32,
    swap_effect: u32,
    device_window: *mut c_void,
    windowed: i32,
    enable_auto_depth_stencil: i32,
    auto_depth_stencil_format: u32,
    flags: u32,
    fullscreen_refresh_rate: u32,
    presentation_interval: u32,
}

/// D3DDEVICE_CREATION_PARAMETERS as declared in d3d9types.h.
#[repr(C)]
#[derive(Default)]
struct DeviceCreationParameters {
    adapter_ordinal: u32,
    device_type: u32,
    focus_window: *mut c_void,
    behavior_flags: u32,
}

/// D3DDISPLAYMODE as declared in d3d9types.h.
#[repr(C)]
#[derive(Default)]
struct DisplayMode {
    width: u32,
    height: u32,
    refresh_rate: u32,
    format: u32,
}

/// D3DSURFACE_DESC as declared in d3d9types.h.
#[repr(C)]
#[derive(Default)]
struct SurfaceDesc {
    format: u32,
    resource_type: u32,
    usage: u32,
    pool: u32,
    multi_sample_type: u32,
    multi_sample_quality: u32,
    width: u32,
    height: u32,
}

/// D3DVERTEXBUFFER_DESC as declared in d3d9types.h.
#[repr(C)]
#[derive(Default)]
struct VertexBufferDesc {
    format: u32,
    resource_type: u32,
    usage: u32,
    pool: u32,
    size: u32,
    fvf: u32,
}

/// Win32 RECT as declared in windef.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

/// D3DMATRIX as declared in d3d9types.h; the C union's float[4][4] view.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct D3dMatrix {
    m: [[f32; 4]; 4],
}

/// D3DVIEWPORT9 as declared in d3d9types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct D3dViewport {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    min_z: f32,
    max_z: f32,
}

const D3D_SDK_VERSION: u32 = 32;
const D3DDEVTYPE_HAL: u32 = 1;
const D3DCREATE_SOFTWARE_VERTEXPROCESSING: u32 = 0x20;
const D3DCREATE_HARDWARE_VERTEXPROCESSING: u32 = 0x40;
const D3DCREATE_MIXED_VERTEXPROCESSING: u32 = 0x80;
const D3DSWAPEFFECT_DISCARD: u32 = 1;
const D3DFMT_UNKNOWN: u32 = 0;
const D3DBACKBUFFER_TYPE_MONO: u32 = 0;
const D3DPOOL_SYSTEMMEM: u32 = 2;
const D3DFVF_XYZ: u32 = 0x0002;
const D3DERR_NOTAVAILABLE: HResult = 0x8876_086a_u32 as HResult;
const D3DERR_INVALIDCALL: HResult = 0x8876_086c_u32 as HResult;
const D3DERR_NOTFOUND: HResult = 0x8876_0866_u32 as HResult;
const D3DRS_ZWRITEENABLE: u32 = 14;
const D3DSAMP_MINFILTER: u32 = 6;
const D3DTEXF_POINT: u32 = 1;
const D3DTS_WORLD: u32 = 256;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetDesktopWindow() -> *mut c_void;
}

struct Runtime(*mut c_void);

impl Runtime {
    fn load() -> Result<Self, &'static str> {
        let name = [b'd' as u16, b'3' as u16, b'd' as u16, b'9' as u16, 0];
        // SAFETY: name is a valid NUL-terminated UTF-16 library name.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        if module.is_null() {
            return Err("d3d9.dll is unavailable");
        }
        Ok(Self(module))
    }

    unsafe fn direct3d_create9(&self) -> Option<Direct3DCreate9> {
        // SAFETY: self owns the loaded module and the export name is NUL-terminated.
        let address = unsafe { GetProcAddress(self.0, b"Direct3DCreate9\0".as_ptr()) };
        if address.is_null() {
            None
        } else {
            // SAFETY: Direct3DCreate9 has the documented WINAPI signature above.
            Some(unsafe { transmute_copy::<*mut c_void, Direct3DCreate9>(&address) })
        }
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: This handle was returned by LoadLibraryW and is released once.
            unsafe {
                FreeLibrary(self.0);
            }
        }
    }
}

struct ComPtr(*mut c_void);

impl ComPtr {
    fn as_ptr(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: This is a successful COM reference; IUnknown::Release is slot 2.
            unsafe {
                let table = *(self.0 as *mut *const *const c_void);
                let address = *table.add(2);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute_copy(&address);
                release(self.0);
            }
        }
    }
}

unsafe fn vtable_method<T: Copy>(object: *mut c_void, slot: usize) -> T {
    // SAFETY: object is a live COM interface and slot is a documented method slot.
    let table = unsafe { *(object as *mut *const *const c_void) };
    // SAFETY: Caller selects the documented slot and matching function type.
    let address = unsafe { *table.add(slot) };
    // SAFETY: The selected vtable entry has the requested ABI and signature.
    unsafe { transmute_copy::<*const c_void, T>(&address) }
}

fn assert_d3d9_layouts() {
    assert_eq!(offset_of!(PresentParameters, back_buffer_width), 0);
    assert_eq!(offset_of!(PresentParameters, swap_effect), 24);
    assert_eq!(
        offset_of!(PresentParameters, device_window),
        if size_of::<usize>() == 8 { 32 } else { 28 }
    );
    assert_eq!(
        offset_of!(PresentParameters, windowed),
        if size_of::<usize>() == 8 { 40 } else { 32 }
    );
    assert_eq!(
        offset_of!(PresentParameters, enable_auto_depth_stencil),
        if size_of::<usize>() == 8 { 44 } else { 36 }
    );
    assert_eq!(
        offset_of!(PresentParameters, auto_depth_stencil_format),
        if size_of::<usize>() == 8 { 48 } else { 40 }
    );
    assert_eq!(
        offset_of!(PresentParameters, flags),
        if size_of::<usize>() == 8 { 52 } else { 44 }
    );
    assert_eq!(
        offset_of!(PresentParameters, fullscreen_refresh_rate),
        if size_of::<usize>() == 8 { 56 } else { 48 }
    );
    assert_eq!(
        offset_of!(PresentParameters, presentation_interval),
        if size_of::<usize>() == 8 { 60 } else { 52 }
    );
    assert_eq!(
        size_of::<PresentParameters>(),
        if size_of::<usize>() == 8 { 64 } else { 56 }
    );

    assert_eq!(offset_of!(DeviceCreationParameters, adapter_ordinal), 0);
    assert_eq!(offset_of!(DeviceCreationParameters, device_type), 4);
    assert_eq!(offset_of!(DeviceCreationParameters, focus_window), 8);
    assert_eq!(
        offset_of!(DeviceCreationParameters, behavior_flags),
        if size_of::<usize>() == 8 { 16 } else { 12 }
    );
    assert_eq!(
        size_of::<DeviceCreationParameters>(),
        if size_of::<usize>() == 8 { 24 } else { 16 }
    );

    assert_eq!(size_of::<D3dMatrix>(), 64);
    assert_eq!(offset_of!(D3dMatrix, m), 0);
    assert_eq!(size_of::<D3dViewport>(), 24);
    assert_eq!(offset_of!(D3dViewport, x), 0);
    assert_eq!(offset_of!(D3dViewport, y), 4);
    assert_eq!(offset_of!(D3dViewport, width), 8);
    assert_eq!(offset_of!(D3dViewport, height), 12);
    assert_eq!(offset_of!(D3dViewport, min_z), 16);
    assert_eq!(offset_of!(D3dViewport, max_z), 20);
    assert_eq!(size_of::<DisplayMode>(), 16);
    assert_eq!(offset_of!(DisplayMode, width), 0);
    assert_eq!(offset_of!(DisplayMode, height), 4);
    assert_eq!(offset_of!(DisplayMode, refresh_rate), 8);
    assert_eq!(offset_of!(DisplayMode, format), 12);
    assert_eq!(size_of::<SurfaceDesc>(), 32);
    assert_eq!(offset_of!(SurfaceDesc, format), 0);
    assert_eq!(offset_of!(SurfaceDesc, resource_type), 4);
    assert_eq!(offset_of!(SurfaceDesc, usage), 8);
    assert_eq!(offset_of!(SurfaceDesc, pool), 12);
    assert_eq!(offset_of!(SurfaceDesc, multi_sample_type), 16);
    assert_eq!(offset_of!(SurfaceDesc, multi_sample_quality), 20);
    assert_eq!(offset_of!(SurfaceDesc, width), 24);
    assert_eq!(offset_of!(SurfaceDesc, height), 28);
    assert_eq!(size_of::<VertexBufferDesc>(), 24);
    assert_eq!(offset_of!(VertexBufferDesc, format), 0);
    assert_eq!(offset_of!(VertexBufferDesc, resource_type), 4);
    assert_eq!(offset_of!(VertexBufferDesc, usage), 8);
    assert_eq!(offset_of!(VertexBufferDesc, pool), 12);
    assert_eq!(offset_of!(VertexBufferDesc, size), 16);
    assert_eq!(offset_of!(VertexBufferDesc, fvf), 20);
    assert_eq!(size_of::<Rect>(), 16);
    assert_eq!(offset_of!(Rect, left), 0);
    assert_eq!(offset_of!(Rect, top), 4);
    assert_eq!(offset_of!(Rect, right), 8);
    assert_eq!(offset_of!(Rect, bottom), 12);
}

#[test]
fn d3d9_hal_device_exposes_stable_device_apis() {
    assert_d3d9_layouts();
    let runtime = Runtime::load().unwrap_or_else(|reason| panic!("{reason}"));
    // SAFETY: runtime owns a loaded d3d9.dll.
    let create9 = unsafe {
        runtime
            .direct3d_create9()
            .unwrap_or_else(|| panic!("Direct3DCreate9 export is unavailable"))
    };

    // SAFETY: D3D_SDK_VERSION is the documented version for Direct3DCreate9.
    let d3d9 = ComPtr(unsafe { create9(D3D_SDK_VERSION) });
    assert!(
        !d3d9.as_ptr().is_null(),
        "Direct3DCreate9 failed to return IDirect3D9"
    );

    // GetDesktopWindow supplies an existing valid HWND, avoiding a test-owned window.
    // SAFETY: GetDesktopWindow takes no arguments and returns a system-owned window.
    let focus_window = unsafe { GetDesktopWindow() };
    assert!(!focus_window.is_null(), "GetDesktopWindow returned null");
    let mut present = PresentParameters {
        back_buffer_width: 1,
        back_buffer_height: 1,
        back_buffer_format: D3DFMT_UNKNOWN,
        back_buffer_count: 1,
        multi_sample_type: 0,
        multi_sample_quality: 0,
        swap_effect: D3DSWAPEFFECT_DISCARD,
        device_window: focus_window,
        windowed: 1,
        enable_auto_depth_stencil: 0,
        auto_depth_stencil_format: D3DFMT_UNKNOWN,
        flags: 0,
        fullscreen_refresh_rate: 0,
        presentation_interval: 0,
    };
    let mut raw_device = ptr::null_mut();

    // IDirect3D9::CreateDevice is slot 16, after IUnknown and methods 3–15.
    // SAFETY: d3d9 is a live IDirect3D9 and present/output are writable.
    let create_device: CreateDevice = unsafe { vtable_method(d3d9.as_ptr(), 16) };
    // SAFETY: These arguments request adapter 0's windowed HAL with software vertex processing.
    let hr = unsafe {
        create_device(
            d3d9.as_ptr(),
            0,
            D3DDEVTYPE_HAL,
            focus_window,
            D3DCREATE_SOFTWARE_VERTEXPROCESSING,
            &mut present,
            &mut raw_device,
        )
    };
    let device = ComPtr(raw_device);
    if hr == D3DERR_NOTAVAILABLE {
        eprintln!("skipped: D3D9 reports the windowed HAL device is not available");
        return;
    }
    assert_eq!(hr, 0, "IDirect3D9::CreateDevice failed: {hr:#010x}");
    assert!(
        !device.as_ptr().is_null(),
        "CreateDevice succeeded without returning IDirect3DDevice9"
    );

    // IDirect3DDevice9::GetBackBuffer is slot 18 in d3d9.h.
    // SAFETY: device is live and raw_backbuffer is a writable COM interface output.
    let get_back_buffer: GetBackBuffer = unsafe { vtable_method(device.as_ptr(), 18) };
    let mut raw_backbuffer = ptr::null_mut();
    // SAFETY: Swap chain zero/backbuffer zero with MONO identifies the fixture's implicit buffer.
    let hr = unsafe {
        get_back_buffer(
            device.as_ptr(),
            0,
            0,
            D3DBACKBUFFER_TYPE_MONO,
            &mut raw_backbuffer,
        )
    };
    let backbuffer = ComPtr(raw_backbuffer);
    assert_eq!(hr, 0, "GetBackBuffer(0, 0, MONO) failed: {hr:#010x}");
    assert!(
        !backbuffer.as_ptr().is_null(),
        "GetBackBuffer succeeded without returning IDirect3DSurface9"
    );

    // IDirect3DSurface9 inherits IUnknown (3 slots) and IDirect3DResource9 (8 slots);
    // GetContainer is slot 11 and GetDesc is slot 12 in d3d9.h.
    // SAFETY: backbuffer is a live IDirect3DSurface9 and desc is writable.
    let get_surface_desc: GetSurfaceDesc = unsafe { vtable_method(backbuffer.as_ptr(), 12) };
    let mut surface_desc = SurfaceDesc::default();
    // SAFETY: backbuffer is live and surface_desc has the d3d9types.h layout.
    let hr = unsafe { get_surface_desc(backbuffer.as_ptr(), &mut surface_desc) };
    assert_eq!(hr, 0, "IDirect3DSurface9::GetDesc failed: {hr:#010x}");
    assert_eq!(
        (surface_desc.width, surface_desc.height),
        (1, 1),
        "backbuffer dimensions did not match the 1x1 fixture"
    );
    assert_ne!(
        surface_desc.format, D3DFMT_UNKNOWN,
        "backbuffer GetDesc returned D3DFMT_UNKNOWN"
    );

    // IDirect3DDevice9::GetRenderTarget is slot 38 in d3d9.h.
    // SAFETY: device is live and raw_render_target is a writable interface output.
    let get_render_target: GetRenderTarget = unsafe { vtable_method(device.as_ptr(), 38) };
    let mut raw_render_target = ptr::null_mut();
    // SAFETY: RenderTargetIndex zero is the device's current primary render target.
    let hr = unsafe { get_render_target(device.as_ptr(), 0, &mut raw_render_target) };
    let render_target = ComPtr(raw_render_target);
    assert_eq!(hr, 0, "GetRenderTarget(0) failed: {hr:#010x}");
    assert!(
        !render_target.as_ptr().is_null(),
        "GetRenderTarget(0) succeeded without returning IDirect3DSurface9"
    );

    // IDirect3DSurface9::GetDesc is slot 12; do not assume this surface's COM
    // pointer is identical to the separately queried GetBackBuffer result.
    // SAFETY: render_target is live and render_target_desc has the verified layout.
    let mut render_target_desc = SurfaceDesc::default();
    let hr = unsafe { get_surface_desc(render_target.as_ptr(), &mut render_target_desc) };
    assert_eq!(hr, 0, "GetDesc(GetRenderTarget(0)) failed: {hr:#010x}");
    assert_eq!(
        (render_target_desc.width, render_target_desc.height),
        (1, 1),
        "primary render-target surface did not match the 1x1 fixture"
    );
    assert_ne!(
        render_target_desc.format, D3DFMT_UNKNOWN,
        "primary render-target GetDesc returned D3DFMT_UNKNOWN"
    );

    // IDirect3DDevice9::GetDepthStencilSurface is slot 40 in d3d9.h.
    // SAFETY: device is live and raw_depth_surface can receive an interface output.
    let get_depth_stencil_surface: GetDepthStencilSurface =
        unsafe { vtable_method(device.as_ptr(), 40) };
    let mut raw_depth_surface = ptr::null_mut();
    // SAFETY: device is live; this fixture disabled automatic depth-stencil and created none.
    let hr = unsafe { get_depth_stencil_surface(device.as_ptr(), &mut raw_depth_surface) };
    let depth_surface = ComPtr(raw_depth_surface);
    assert_eq!(
        hr, D3DERR_NOTFOUND,
        "GetDepthStencilSurface without a depth surface returned {hr:#010x}, expected D3DERR_NOTFOUND"
    );
    assert!(
        depth_surface.as_ptr().is_null(),
        "GetDepthStencilSurface returned a surface despite D3DERR_NOTFOUND"
    );

    // IDirect3DDevice9::SetScissorRect/GetScissorRect are slots 75/76.
    // SAFETY: device is live and signatures match d3d9.h.
    let set_scissor_rect: SetScissorRect = unsafe { vtable_method(device.as_ptr(), 75) };
    // SAFETY: Same live device and documented vtable.
    let get_scissor_rect: GetScissorRect = unsafe { vtable_method(device.as_ptr(), 76) };
    let scissor = Rect {
        left: 0,
        top: 0,
        right: 1,
        bottom: 1,
    };
    // SAFETY: scissor is a valid RECT wholly within the fixture's 1x1 render target.
    let hr = unsafe { set_scissor_rect(device.as_ptr(), &scissor) };
    assert_eq!(hr, 0, "SetScissorRect failed: {hr:#010x}");

    let mut actual_scissor = Rect {
        left: i32::MIN,
        top: i32::MIN,
        right: i32::MIN,
        bottom: i32::MIN,
    };
    // SAFETY: device is live and actual_scissor is writable.
    let hr = unsafe { get_scissor_rect(device.as_ptr(), &mut actual_scissor) };
    assert_eq!(hr, 0, "GetScissorRect failed: {hr:#010x}");
    assert_eq!(actual_scissor, scissor);

    // IDirect3DDevice9::GetDisplayMode is slot 8 in d3d9.h.
    // SAFETY: device is live and mode is a correctly laid-out writable structure.
    let get_display_mode: GetDisplayMode = unsafe { vtable_method(device.as_ptr(), 8) };
    let mut display_mode = DisplayMode::default();
    // SAFETY: Swap chain zero is the device's implicit swap chain.
    let hr = unsafe { get_display_mode(device.as_ptr(), 0, &mut display_mode) };
    assert_eq!(hr, 0, "GetDisplayMode(0) failed: {hr:#010x}");
    assert!(
        display_mode.width > 0 && display_mode.height > 0,
        "GetDisplayMode(0) returned invalid dimensions: {}x{}",
        display_mode.width,
        display_mode.height
    );
    assert_ne!(
        display_mode.format, D3DFMT_UNKNOWN,
        "GetDisplayMode(0) returned D3DFMT_UNKNOWN"
    );

    // IDirect3DDevice9::TestCooperativeLevel is slot 3 in d3d9.h.
    // SAFETY: device is a live IDirect3DDevice9 and the method has no extra arguments.
    let test_cooperative_level: TestCooperativeLevel = unsafe { vtable_method(device.as_ptr(), 3) };
    // A newly created device should be operational; lost/not-reset is not treated as a skip.
    // SAFETY: device is live.
    let hr = unsafe { test_cooperative_level(device.as_ptr()) };
    assert_eq!(hr, 0, "TestCooperativeLevel failed: {hr:#010x}");

    // IDirect3DDevice9::GetAvailableTextureMem is slot 4 and returns UINT.
    // Its value is an estimate, so assert only that a newly created device reports
    // some available texture memory; do not assume a particular capacity.
    // SAFETY: device is live and this method takes only the interface pointer.
    let get_available_texture_mem: GetAvailableTextureMem =
        unsafe { vtable_method(device.as_ptr(), 4) };
    // SAFETY: device is live.
    let available_texture_mem = unsafe { get_available_texture_mem(device.as_ptr()) };
    assert!(
        available_texture_mem > 0,
        "GetAvailableTextureMem returned no available texture memory"
    );

    // IDirect3DDevice9::GetDirect3D is slot 6 in d3d9.h.
    // SAFETY: device is live and d3d9 is a writable interface output.
    let get_direct3d: GetDirect3D = unsafe { vtable_method(device.as_ptr(), 6) };
    let mut raw_parent = ptr::null_mut();
    // SAFETY: device is live and raw_parent can receive the returned IDirect3D9 reference.
    let hr = unsafe { get_direct3d(device.as_ptr(), &mut raw_parent) };
    let parent = ComPtr(raw_parent);
    assert_eq!(hr, 0, "GetDirect3D failed: {hr:#010x}");
    assert!(
        !parent.as_ptr().is_null(),
        "GetDirect3D succeeded without returning IDirect3D9"
    );

    // IDirect3DDevice9::GetSwapChain and GetNumberOfSwapChains are slots 14 and 15.
    // SAFETY: device is live and these signatures match their d3d9.h declarations.
    let get_swap_chain: GetSwapChain = unsafe { vtable_method(device.as_ptr(), 14) };
    // SAFETY: Same live device and documented vtable.
    let get_number_of_swap_chains: GetNumberOfSwapChains =
        unsafe { vtable_method(device.as_ptr(), 15) };
    // SAFETY: GetNumberOfSwapChains takes only the live interface pointer.
    let swap_chain_count = unsafe { get_number_of_swap_chains(device.as_ptr()) };
    assert!(
        swap_chain_count >= 1,
        "windowed device reported no implicit swap chain"
    );

    let mut raw_swap_chain = ptr::null_mut();
    // SAFETY: Index zero is valid because the device reported at least one swap chain.
    let hr = unsafe { get_swap_chain(device.as_ptr(), 0, &mut raw_swap_chain) };
    let swap_chain = ComPtr(raw_swap_chain);
    assert_eq!(hr, 0, "GetSwapChain(0) failed: {hr:#010x}");
    assert!(
        !swap_chain.as_ptr().is_null(),
        "GetSwapChain(0) succeeded without returning IDirect3DSwapChain9"
    );

    // IDirect3DSwapChain9 inherits IUnknown; GetDevice and GetPresentParameters
    // are slots 8 and 9 in d3d9.h.
    // SAFETY: swap_chain is live and these signatures match the header declarations.
    let get_swap_chain_device: SwapChainGetDevice =
        unsafe { vtable_method(swap_chain.as_ptr(), 8) };
    // SAFETY: Same live swap chain and documented vtable.
    let get_present_parameters: GetPresentParameters =
        unsafe { vtable_method(swap_chain.as_ptr(), 9) };

    let mut raw_swap_chain_device = ptr::null_mut();
    // SAFETY: swap_chain is live and the output can receive an IDirect3DDevice9 reference.
    let hr = unsafe { get_swap_chain_device(swap_chain.as_ptr(), &mut raw_swap_chain_device) };
    let swap_chain_device = ComPtr(raw_swap_chain_device);
    assert_eq!(hr, 0, "IDirect3DSwapChain9::GetDevice failed: {hr:#010x}");
    assert!(
        !swap_chain_device.as_ptr().is_null(),
        "GetDevice succeeded without returning IDirect3DDevice9"
    );
    assert_eq!(
        swap_chain_device.as_ptr(),
        device.as_ptr(),
        "swap chain returned a different IDirect3DDevice9 pointer"
    );

    let mut swap_chain_parameters = PresentParameters::default();
    // SAFETY: swap_chain is live and parameters has the verified d3d9.h layout.
    let hr = unsafe { get_present_parameters(swap_chain.as_ptr(), &mut swap_chain_parameters) };
    assert_eq!(
        hr, 0,
        "IDirect3DSwapChain9::GetPresentParameters failed: {hr:#010x}"
    );
    assert_eq!(
        (
            swap_chain_parameters.back_buffer_width,
            swap_chain_parameters.back_buffer_height
        ),
        (1, 1),
        "swap chain presentation parameters did not retain the 1x1 fixture dimensions"
    );
    assert_eq!(swap_chain_parameters.windowed, 1);
    assert_eq!(swap_chain_parameters.swap_effect, D3DSWAPEFFECT_DISCARD);
    assert_ne!(
        swap_chain_parameters.back_buffer_format, D3DFMT_UNKNOWN,
        "swap chain presentation parameters returned D3DFMT_UNKNOWN"
    );

    // IDirect3DDevice9::GetCreationParameters is slot 9 in d3d9.h.
    // SAFETY: device is live and parameters is writable.
    let get_creation_parameters: GetCreationParameters =
        unsafe { vtable_method(device.as_ptr(), 9) };
    let mut parameters = DeviceCreationParameters::default();
    // SAFETY: device is live and parameters is a correctly laid-out output structure.
    let hr = unsafe { get_creation_parameters(device.as_ptr(), &mut parameters) };
    assert_eq!(hr, 0, "GetCreationParameters failed: {hr:#010x}");
    assert_eq!(parameters.adapter_ordinal, 0);
    assert_eq!(parameters.device_type, D3DDEVTYPE_HAL);
    assert_eq!(parameters.focus_window, focus_window);
    assert_ne!(
        parameters.behavior_flags & D3DCREATE_SOFTWARE_VERTEXPROCESSING,
        0,
        "device was not created with software vertex processing"
    );
    assert_eq!(
        parameters.behavior_flags
            & (D3DCREATE_HARDWARE_VERTEXPROCESSING | D3DCREATE_MIXED_VERTEXPROCESSING),
        0,
        "device creation flags also selected hardware or mixed vertex processing"
    );

    // IDirect3DDevice9::CreateVertexBuffer is slot 26 in d3d9.h.
    // SAFETY: device is live and raw_vertex_buffer is a writable interface output.
    let create_vertex_buffer: CreateVertexBuffer = unsafe { vtable_method(device.as_ptr(), 26) };
    const VERTEX_BUFFER_SIZE: u32 = 32;
    let mut raw_vertex_buffer = ptr::null_mut();
    // SAFETY: These are valid small system-memory buffer parameters; no shared handle is needed.
    let hr = unsafe {
        create_vertex_buffer(
            device.as_ptr(),
            VERTEX_BUFFER_SIZE,
            0,
            D3DFVF_XYZ,
            D3DPOOL_SYSTEMMEM,
            &mut raw_vertex_buffer,
            ptr::null_mut(),
        )
    };
    let vertex_buffer = ComPtr(raw_vertex_buffer);
    assert_eq!(hr, 0, "CreateVertexBuffer failed: {hr:#010x}");
    assert!(
        !vertex_buffer.as_ptr().is_null(),
        "CreateVertexBuffer succeeded without returning IDirect3DVertexBuffer9"
    );

    // IDirect3DVertexBuffer9 inherits 3 IUnknown and 8 resource slots;
    // Lock, Unlock, and GetDesc are slots 11, 12, and 13 in d3d9.h.
    // SAFETY: vertex_buffer is live and the selected signatures match d3d9.h.
    let lock_vertex_buffer: VertexBufferLock = unsafe { vtable_method(vertex_buffer.as_ptr(), 11) };
    // SAFETY: Same live vertex buffer and documented vtable.
    let unlock_vertex_buffer: VertexBufferUnlock =
        unsafe { vtable_method(vertex_buffer.as_ptr(), 12) };
    // SAFETY: Same live vertex buffer and documented vtable.
    let get_vertex_buffer_desc: VertexBufferGetDesc =
        unsafe { vtable_method(vertex_buffer.as_ptr(), 13) };

    let mut locked_data = ptr::null_mut();
    // SAFETY: The requested 8-byte range is within this 32-byte buffer; flags 0 is a normal lock.
    let hr = unsafe { lock_vertex_buffer(vertex_buffer.as_ptr(), 0, 8, &mut locked_data, 0) };
    assert_eq!(hr, 0, "IDirect3DVertexBuffer9::Lock failed: {hr:#010x}");
    if locked_data.is_null() {
        // SAFETY: Lock succeeded, so release that lock before reporting its invalid null pointer.
        let unlock_hr = unsafe { unlock_vertex_buffer(vertex_buffer.as_ptr()) };
        assert_eq!(
            unlock_hr, 0,
            "Unlock after a null Lock pointer failed: {unlock_hr:#010x}"
        );
        panic!("IDirect3DVertexBuffer9::Lock succeeded with a null data pointer");
    }
    let bytes = [0xa5, 0x5a, 0xc3, 0x3c];
    // SAFETY: Lock succeeded with a non-null pointer to the requested 8-byte range;
    // this copies four initialized bytes into that writable region.
    unsafe {
        ptr::copy_nonoverlapping(bytes.as_ptr(), locked_data.cast::<u8>(), bytes.len());
    }
    // SAFETY: The vertex buffer was successfully locked above.
    let hr = unsafe { unlock_vertex_buffer(vertex_buffer.as_ptr()) };
    assert_eq!(hr, 0, "IDirect3DVertexBuffer9::Unlock failed: {hr:#010x}");

    let mut vertex_buffer_desc = VertexBufferDesc::default();
    // SAFETY: vertex_buffer is live and the output has the verified d3d9types.h layout.
    let hr = unsafe { get_vertex_buffer_desc(vertex_buffer.as_ptr(), &mut vertex_buffer_desc) };
    assert_eq!(hr, 0, "IDirect3DVertexBuffer9::GetDesc failed: {hr:#010x}");
    assert_eq!(vertex_buffer_desc.size, VERTEX_BUFFER_SIZE);
    assert_eq!(vertex_buffer_desc.usage, 0);
    assert_eq!(vertex_buffer_desc.fvf, D3DFVF_XYZ);
    assert_eq!(vertex_buffer_desc.pool, D3DPOOL_SYSTEMMEM);

    // Set/GetRenderState are slots 57 and 58; ZWRITEENABLE is a standard BOOL state.
    // SAFETY: device is live; both selected vtable slots and signatures match d3d9.h.
    let set_render_state: SetRenderState = unsafe { vtable_method(device.as_ptr(), 57) };
    // SAFETY: Same live device and documented vtable.
    let get_render_state: GetRenderState = unsafe { vtable_method(device.as_ptr(), 58) };
    // D3DERR_NOTAVAILABLE is documented when a device cannot support a render state.
    // SAFETY: ZWRITEENABLE is a valid render state and FALSE is a valid BOOL value.
    let hr = unsafe { set_render_state(device.as_ptr(), D3DRS_ZWRITEENABLE, 0) };
    if hr == D3DERR_NOTAVAILABLE {
        eprintln!("skipped: D3D9 device reports ZWRITEENABLE is not available");
        return;
    }
    assert_eq!(hr, 0, "SetRenderState(ZWRITEENABLE) failed: {hr:#010x}");

    let mut state = u32::MAX;
    // SAFETY: device is live, ZWRITEENABLE is valid, and state is writable.
    let hr = unsafe { get_render_state(device.as_ptr(), D3DRS_ZWRITEENABLE, &mut state) };
    assert_eq!(hr, 0, "GetRenderState(ZWRITEENABLE) failed: {hr:#010x}");
    assert_eq!(state, 0, "GetRenderState did not return the value just set");

    // IDirect3DDevice9::GetSamplerState/SetSamplerState are slots 68/69.
    // SAFETY: device is live and these signatures match the d3d9.h declarations.
    let get_sampler_state: GetSamplerState = unsafe { vtable_method(device.as_ptr(), 68) };
    // SAFETY: Same live device and documented vtable.
    let set_sampler_state: SetSamplerState = unsafe { vtable_method(device.as_ptr(), 69) };
    // d3d9types.h defines D3DSAMP_MINFILTER=6 and D3DTEXF_POINT=1.
    // SAFETY: Sampler zero and the point minification filter are valid state/value inputs.
    let hr = unsafe { set_sampler_state(device.as_ptr(), 0, D3DSAMP_MINFILTER, D3DTEXF_POINT) };
    assert_eq!(
        hr, 0,
        "SetSamplerState(MINFILTER, POINT) failed: {hr:#010x}"
    );

    let mut min_filter = u32::MAX;
    // SAFETY: device is live, requested state is valid, and min_filter is writable.
    let hr = unsafe { get_sampler_state(device.as_ptr(), 0, D3DSAMP_MINFILTER, &mut min_filter) };
    assert_eq!(hr, 0, "GetSamplerState(MINFILTER) failed: {hr:#010x}");
    assert_eq!(
        min_filter, D3DTEXF_POINT,
        "GetSamplerState did not return the minification filter just set"
    );

    // IDirect3DDevice9::GetTexture/SetTexture are slots 64/65 in d3d9.h.
    // SAFETY: device is live and these signatures match the header declarations.
    let get_texture: GetTexture = unsafe { vtable_method(device.as_ptr(), 64) };
    // SAFETY: Same live device and documented vtable.
    let set_texture: SetTexture = unsafe { vtable_method(device.as_ptr(), 65) };
    // SAFETY: Stage zero is valid; a null base-texture pointer clears the binding.
    let hr = unsafe { set_texture(device.as_ptr(), 0, ptr::null_mut()) };
    assert_eq!(hr, 0, "SetTexture(0, NULL) failed: {hr:#010x}");

    let mut raw_texture = ptr::null_mut();
    // SAFETY: device is live and raw_texture is writable for an IDirect3DBaseTexture9 output.
    let hr = unsafe { get_texture(device.as_ptr(), 0, &mut raw_texture) };
    let texture = ComPtr(raw_texture);
    assert_eq!(hr, 0, "GetTexture(0) failed: {hr:#010x}");
    assert!(
        texture.as_ptr().is_null(),
        "GetTexture(0) returned a non-null texture after clearing the stage"
    );

    // IDirect3DDevice9::SetClipPlane/GetClipPlane are slots 55/56 in d3d9.h.
    // SAFETY: device is live and these signatures match the header declarations.
    let set_clip_plane: SetClipPlane = unsafe { vtable_method(device.as_ptr(), 55) };
    // SAFETY: Same live device and documented vtable.
    let get_clip_plane: GetClipPlane = unsafe { vtable_method(device.as_ptr(), 56) };
    let clip_plane = [1.0_f32, 0.0, 0.0, -0.5];
    // SAFETY: Plane zero is a valid user clip-plane index and clip_plane has four coefficients.
    let hr = unsafe { set_clip_plane(device.as_ptr(), 0, clip_plane.as_ptr()) };
    if hr == D3DERR_NOTAVAILABLE || hr == D3DERR_INVALIDCALL {
        eprintln!("skipped: SetClipPlane(0) is unsupported by this device ({hr:#010x})");
        return;
    }
    assert_eq!(hr, 0, "SetClipPlane(0) failed: {hr:#010x}");

    let mut actual_clip_plane = [f32::NAN; 4];
    // SAFETY: device is live, plane zero was successfully set, and the output is writable.
    let hr = unsafe { get_clip_plane(device.as_ptr(), 0, actual_clip_plane.as_mut_ptr()) };
    if hr == D3DERR_NOTAVAILABLE || hr == D3DERR_INVALIDCALL {
        eprintln!("skipped: GetClipPlane(0) is unsupported by this device ({hr:#010x})");
        return;
    }
    assert_eq!(hr, 0, "GetClipPlane(0) failed: {hr:#010x}");
    for (index, (actual, expected)) in zip_eq(actual_clip_plane, clip_plane).enumerate() {
        assert!(
            (actual - expected).abs() <= 1.0e-6,
            "GetClipPlane(0) coefficient {index} was {actual}, expected {expected}"
        );
    }

    // IDirect3DDevice9::Set/GetTransform are slots 44/45. D3DTS_WORLD is 256.
    // SAFETY: device is live and both slots/signatures match d3d9.h.
    let set_transform: SetTransform = unsafe { vtable_method(device.as_ptr(), 44) };
    // SAFETY: Same live device and documented vtable.
    let get_transform: GetTransform = unsafe { vtable_method(device.as_ptr(), 45) };
    let world_identity = D3dMatrix {
        m: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
    // SAFETY: D3DTS_WORLD is valid and world_identity is a correctly laid-out matrix.
    let hr = unsafe { set_transform(device.as_ptr(), D3DTS_WORLD, &world_identity) };
    assert_eq!(hr, 0, "SetTransform(D3DTS_WORLD) failed: {hr:#010x}");

    let mut actual_world = D3dMatrix {
        m: [[f32::NAN; 4]; 4],
    };
    // SAFETY: device is live, D3DTS_WORLD is valid, and actual_world is writable.
    let hr = unsafe { get_transform(device.as_ptr(), D3DTS_WORLD, &mut actual_world) };
    assert_eq!(hr, 0, "GetTransform(D3DTS_WORLD) failed: {hr:#010x}");
    assert_eq!(actual_world, world_identity);

    // IDirect3DDevice9::Set/GetViewport are slots 47/48 in d3d9.h.
    // SAFETY: device is live and both slots/signatures match d3d9.h.
    let set_viewport: SetViewport = unsafe { vtable_method(device.as_ptr(), 47) };
    // SAFETY: Same live device and documented vtable.
    let get_viewport: GetViewport = unsafe { vtable_method(device.as_ptr(), 48) };
    // Match the 1x1 backbuffer requested by this windowed fixture.
    let viewport = D3dViewport {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
        min_z: 0.0,
        max_z: 1.0,
    };
    // SAFETY: viewport is a valid 1x1 viewport for this device.
    let hr = unsafe { set_viewport(device.as_ptr(), &viewport) };
    assert_eq!(hr, 0, "SetViewport failed: {hr:#010x}");

    let mut actual_viewport = D3dViewport {
        x: u32::MAX,
        y: u32::MAX,
        width: 0,
        height: 0,
        min_z: f32::NAN,
        max_z: f32::NAN,
    };
    // SAFETY: device is live and actual_viewport is writable.
    let hr = unsafe { get_viewport(device.as_ptr(), &mut actual_viewport) };
    assert_eq!(hr, 0, "GetViewport failed: {hr:#010x}");
    assert_eq!(actual_viewport, viewport);

    // BeginScene and EndScene are slots 41 and 42 in d3d9.h. No rendering or
    // presentation is issued between the calls.
    // SAFETY: device is live and both methods take only the interface pointer.
    let begin_scene: SceneMethod = unsafe { vtable_method(device.as_ptr(), 41) };
    // SAFETY: Same live device and documented vtable.
    let end_scene: SceneMethod = unsafe { vtable_method(device.as_ptr(), 42) };
    // SAFETY: The device is not already inside a scene.
    let hr = unsafe { begin_scene(device.as_ptr()) };
    assert_eq!(hr, 0, "BeginScene failed: {hr:#010x}");
    // SAFETY: BeginScene succeeded immediately above, so this closes that scene.
    let hr = unsafe { end_scene(device.as_ptr()) };
    assert_eq!(hr, 0, "EndScene failed: {hr:#010x}");
}
