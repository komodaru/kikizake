//! Native DXGI swap-chain interface-chain smoke coverage.
//!
//! The tests use real D3D11-backed HWND, composition-surface and (when the driver accepts
//! it) decode swap chains. Calls whose state is composition-only are still made with
//! well-formed arguments on the HWND chain; their documented error result is part of the ABI.

#![cfg(windows)]

mod native {
    pub mod dxgi_util;
}

use native::dxgi_util::*;
use std::{ffi::c_void, ptr};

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
struct FrameStatisticsMedia {
    base: FrameStatistics,
    composition_mode: i32,
    approved_present_duration: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rgba {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Matrix3x2 {
    f11: f32,
    f12: f32,
    f21: f32,
    f22: f32,
    f31: f32,
    f32: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct PresentParameters {
    dirty_rects_count: u32,
    dirty_rects: *const Rect,
    scroll_rect: *const Rect,
    scroll_offset: *const Point,
}

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn fixture() -> Option<(ComPtr, ComPtr, ComPtr, Window)> {
    let factory = create_factory2()?;
    let (device, context) = create_warp_device()?;
    let window = Window::new()?;
    let (hr, swapchain) = create_hwnd_swapchain(&factory, &device, &window);
    if hr < 0 || swapchain.is_null() {
        eprintln!("skipped: CreateSwapChainForHwnd failed: HRESULT {hr:#010x}");
        return None;
    }
    Some((device, context, swapchain, window))
}

#[test]
fn dxgi_hwnd_swapchain_complete_interface_chain_is_exercised() {
    let Some((_device, _context, chain, window)) = fixture() else {
        skip("a D3D11 HWND swap chain is unavailable");
        return;
    };

    unsafe {
        type Present = unsafe extern "system" fn(*mut c_void, u32, u32) -> i32;
        type GetBuffer =
            unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> i32;
        type SetFullscreen = unsafe extern "system" fn(*mut c_void, i32, *mut c_void) -> i32;
        type GetFullscreen =
            unsafe extern "system" fn(*mut c_void, *mut i32, *mut *mut c_void) -> i32;
        type GetDesc = unsafe extern "system" fn(*mut c_void, *mut SwapChainDesc) -> i32;
        type ResizeBuffers = unsafe extern "system" fn(*mut c_void, u32, u32, u32, i32, u32) -> i32;
        type ResizeTarget = unsafe extern "system" fn(*mut c_void, *const ModeDesc) -> i32;
        type GetOutput = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
        type GetFrameStatistics =
            unsafe extern "system" fn(*mut c_void, *mut FrameStatistics) -> i32;
        type GetCount = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;

        let present: Present = vtable(chain.0, 8);
        let get_buffer: GetBuffer = vtable(chain.0, 9);
        let set_fullscreen: SetFullscreen = vtable(chain.0, 10);
        let get_fullscreen: GetFullscreen = vtable(chain.0, 11);
        let get_desc: GetDesc = vtable(chain.0, 12);
        let resize_buffers: ResizeBuffers = vtable(chain.0, 13);
        let resize_target: ResizeTarget = vtable(chain.0, 14);
        let get_output: GetOutput = vtable(chain.0, 15);
        let get_stats: GetFrameStatistics = vtable(chain.0, 16);
        let get_count: GetCount = vtable(chain.0, 17);

        let mut desc = swapchain_desc(window.0);
        assert_eq!(
            get_desc(chain.0, &mut desc),
            0,
            "IDXGISwapChain::GetDesc failed"
        );
        assert_eq!(desc.output_window, window.0);
        let mut buffer = ComPtr::null();
        let hr = get_buffer(chain.0, 0, &IID_IDXGI_SURFACE, buffer.as_mut_ptr());
        assert_eq!(
            hr, 0,
            "IDXGISwapChain::GetBuffer(0) failed: HRESULT {hr:#010x}"
        );
        drop(buffer);

        let mut fullscreen = -1;
        let mut target = ComPtr::null();
        let _hr = get_fullscreen(chain.0, &mut fullscreen, target.as_mut_ptr());
        let _hr = set_fullscreen(chain.0, 0, ptr::null_mut());
        let _hr = present(chain.0, 0, 0);
        let mode = ModeDesc {
            width: 64,
            height: 64,
            format: 87,
            ..ModeDesc::default()
        };
        let _hr = resize_target(chain.0, &mode);
        let mut output = ComPtr::null();
        let _hr = get_output(chain.0, output.as_mut_ptr());
        let mut stats = FrameStatistics::default();
        let _hr = get_stats(chain.0, &mut stats);
        let mut count = 0;
        let _hr = get_count(chain.0, &mut count);
        let _hr = resize_buffers(chain.0, 2, 64, 64, 87, 0);
    }

    let (hr, chain1) = chain.query_interface(&IID_IDXGI_SWAP_CHAIN1);
    assert_eq!(
        hr, 0,
        "QueryInterface(IDXGISwapChain1) failed: HRESULT {hr:#010x}"
    );
    unsafe {
        type GetDesc1 = unsafe extern "system" fn(*mut c_void, *mut SwapChainDesc1) -> i32;
        type GetFullscreenDesc =
            unsafe extern "system" fn(*mut c_void, *mut SwapChainFullscreenDesc) -> i32;
        type GetHwnd = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
        type GetCoreWindow =
            unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
        type Present1 =
            unsafe extern "system" fn(*mut c_void, u32, u32, *const PresentParameters) -> i32;
        type Bool0 = unsafe extern "system" fn(*mut c_void) -> i32;
        type GetRestrict = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
        type Color = unsafe extern "system" fn(*mut c_void, *const Rgba) -> i32;
        type GetColor = unsafe extern "system" fn(*mut c_void, *mut Rgba) -> i32;
        type SetRotation = unsafe extern "system" fn(*mut c_void, i32) -> i32;
        type GetRotation = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;

        let get_desc1: GetDesc1 = vtable(chain1.0, 18);
        let get_fullscreen_desc: GetFullscreenDesc = vtable(chain1.0, 19);
        let get_hwnd: GetHwnd = vtable(chain1.0, 20);
        let get_core_window: GetCoreWindow = vtable(chain1.0, 21);
        let present1: Present1 = vtable(chain1.0, 22);
        let temporary_mono: Bool0 = vtable(chain1.0, 23);
        let get_restrict: GetRestrict = vtable(chain1.0, 24);
        let set_background: Color = vtable(chain1.0, 25);
        let get_background: GetColor = vtable(chain1.0, 26);
        let set_rotation: SetRotation = vtable(chain1.0, 27);
        let get_rotation: GetRotation = vtable(chain1.0, 28);

        let mut desc1 = SwapChainDesc1::default();
        assert_eq!(get_desc1(chain1.0, &mut desc1), 0);
        let mut fullscreen_desc = SwapChainFullscreenDesc::default();
        assert_eq!(get_fullscreen_desc(chain1.0, &mut fullscreen_desc), 0);
        let mut hwnd = ptr::null_mut();
        assert_eq!(get_hwnd(chain1.0, &mut hwnd), 0);
        assert_eq!(hwnd, window.0);
        let mut core_window = ComPtr::null();
        let _hr = get_core_window(chain1.0, &IID_IDXGI_OBJECT, core_window.as_mut_ptr());
        let parameters = PresentParameters::default();
        let _hr = present1(chain1.0, 0, 0, &parameters);
        let _mono = temporary_mono(chain1.0);
        let mut restrict = ComPtr::null();
        let _hr = get_restrict(chain1.0, restrict.as_mut_ptr());
        let color = Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
        let _hr = set_background(chain1.0, &color);
        let mut read_color = Rgba::default();
        let _hr = get_background(chain1.0, &mut read_color);
        let _hr = set_rotation(chain1.0, 1); // DXGI_MODE_ROTATION_IDENTITY
        let mut rotation = 0;
        let _hr = get_rotation(chain1.0, &mut rotation);
    }

    let (hr, chain2) = chain.query_interface(&IID_IDXGI_SWAP_CHAIN2);
    if hr >= 0 {
        unsafe {
            type SetSourceSize = unsafe extern "system" fn(*mut c_void, u32, u32) -> i32;
            type GetSourceSize = unsafe extern "system" fn(*mut c_void, *mut u32, *mut u32) -> i32;
            type SetLatency = unsafe extern "system" fn(*mut c_void, u32) -> i32;
            type GetLatency = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
            type Waitable = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
            type Matrix = unsafe extern "system" fn(*mut c_void, *const Matrix3x2) -> i32;
            type GetMatrix = unsafe extern "system" fn(*mut c_void, *mut Matrix3x2) -> i32;
            let set_source: SetSourceSize = vtable(chain2.0, 29);
            let get_source: GetSourceSize = vtable(chain2.0, 30);
            let set_latency: SetLatency = vtable(chain2.0, 31);
            let get_latency: GetLatency = vtable(chain2.0, 32);
            let waitable: Waitable = vtable(chain2.0, 33);
            let set_matrix: Matrix = vtable(chain2.0, 34);
            let get_matrix: GetMatrix = vtable(chain2.0, 35);

            let (mut width, mut height) = (0, 0);
            if get_source(chain2.0, &mut width, &mut height) == 0 {
                let _hr = set_source(chain2.0, width, height);
            } else {
                let _hr = set_source(chain2.0, 64, 64);
            }
            let mut latency = 0;
            if get_latency(chain2.0, &mut latency) == 0 {
                let _hr = set_latency(chain2.0, latency);
            }
            let _handle = waitable(chain2.0);
            let identity = Matrix3x2 {
                f11: 1.0,
                f22: 1.0,
                ..Matrix3x2::default()
            };
            let _hr = set_matrix(chain2.0, &identity);
            let mut matrix = Matrix3x2::default();
            let _hr = get_matrix(chain2.0, &mut matrix);
        }
    }

    let (hr, chain3) = chain.query_interface(&IID_IDXGI_SWAP_CHAIN3);
    if hr >= 0 {
        unsafe {
            type BackBufferIndex = unsafe extern "system" fn(*mut c_void) -> u32;
            type CheckColorSpace = unsafe extern "system" fn(*mut c_void, i32, *mut u32) -> i32;
            type SetColorSpace = unsafe extern "system" fn(*mut c_void, i32) -> i32;
            type ResizeBuffers1 = unsafe extern "system" fn(
                *mut c_void,
                u32,
                u32,
                u32,
                i32,
                u32,
                *const u32,
                *const *mut c_void,
            ) -> i32;
            let index: BackBufferIndex = vtable(chain3.0, 36);
            let check_color: CheckColorSpace = vtable(chain3.0, 37);
            let set_color: SetColorSpace = vtable(chain3.0, 38);
            let resize1: ResizeBuffers1 = vtable(chain3.0, 39);
            assert!(index(chain3.0) < 2);
            let mut support = 0;
            let _hr = check_color(chain3.0, 0, &mut support);
            let _hr = set_color(chain3.0, 0);
            let _hr = resize1(chain3.0, 2, 64, 64, 87, 0, ptr::null(), ptr::null());
        }
    }

    let (hr, chain4) = chain.query_interface(&IID_IDXGI_SWAP_CHAIN4);
    if hr >= 0 {
        unsafe {
            type SetHdr = unsafe extern "system" fn(*mut c_void, i32, u32, *const c_void) -> i32;
            let set_hdr: SetHdr = vtable(chain4.0, 40);
            let _hr = set_hdr(chain4.0, 0, 0, ptr::null());
        }
    }

    let (hr, chain5) = chain.query_interface(&IID_IDXGI_SWAP_CHAIN5);
    if hr >= 0 {
        unsafe {
            type GetDesc2 = unsafe extern "system" fn(*mut c_void, *mut SwapChainDesc2) -> i32;
            type GetColorSpace = unsafe extern "system" fn(*mut c_void) -> i32;
            type ResizeBuffers2 = unsafe extern "system" fn(
                *mut c_void,
                u32,
                u32,
                u32,
                i32,
                u32,
                *const u32,
                *const *mut c_void,
                i32,
            ) -> i32;
            let get_desc2: GetDesc2 = vtable(chain5.0, 41);
            let get_color: GetColorSpace = vtable(chain5.0, 42);
            let resize2: ResizeBuffers2 = vtable(chain5.0, 43);
            let mut desc2 = SwapChainDesc2::default();
            let _hr = get_desc2(chain5.0, &mut desc2);
            let _color = get_color(chain5.0);
            let _hr = resize2(chain5.0, 2, 64, 64, 87, 0, ptr::null(), ptr::null(), 0);
        }
    }
}

#[test]
fn dxgi_media_and_decode_swapchain_interfaces_are_exercised_when_created() {
    let Some(factory) = create_factory2() else {
        skip("IDXGIFactory2 is unavailable");
        return;
    };
    let hardware = create_d3d11_device_flags(1, 0x800); // D3D11_CREATE_DEVICE_VIDEO_SUPPORT
    eprintln!("hardware D3D11 device available: {}", hardware.is_some());
    let Some((device, _context)) = hardware.or_else(|| create_warp_device()) else {
        skip("a D3D11 device is unavailable");
        return;
    };
    let (hr, mut media_factory) = factory.query_interface(&IID_IDXGI_FACTORY_MEDIA);
    if hr >= 0 {
        // Decode swap chains are tied to the device's adapter lineage; prefer that
        // factory over the independently created factory when it is exposed.
        let (_device_qi, dxgi_device) = device.query_interface(&IID_IDXGI_DEVICE);
        if !dxgi_device.is_null() {
            unsafe {
                type GetAdapter = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
                type GetParent =
                    unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
                let get_adapter: GetAdapter = vtable(dxgi_device.0, 7);
                let mut adapter = ComPtr::null();
                if get_adapter(dxgi_device.0, adapter.as_mut_ptr()) >= 0 {
                    let get_parent: GetParent = vtable(adapter.0, 6);
                    let mut parent_factory = ComPtr::null();
                    let parent_hr = get_parent(
                        adapter.0,
                        &IID_IDXGI_FACTORY_MEDIA,
                        parent_factory.as_mut_ptr(),
                    );
                    eprintln!("adapter-lineage media factory query: {parent_hr:#010x}");
                    if parent_hr >= 0 {
                        media_factory = parent_factory;
                    }
                }
            }
        }
    }
    if hr < 0 {
        skip("IDXGIFactoryMedia is unavailable");
        return;
    }
    let Some(surface) = create_composition_surface() else {
        skip("a DirectComposition surface handle is unavailable");
        return;
    };

    unsafe {
        type CreateMediaSwapChain = unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *const SwapChainDesc1,
            *mut c_void,
            *mut *mut c_void,
        ) -> i32;
        let create_media: CreateMediaSwapChain = vtable(media_factory.0, 3);
        let desc = swapchain_desc1(64, 64, 0x100); // DXGI_SWAP_CHAIN_FLAG_FULLSCREEN_VIDEO
        let mut media_chain = ComPtr::null();
        let hr = create_media(
            media_factory.0,
            device.0,
            surface.0,
            &desc,
            ptr::null_mut(),
            media_chain.as_mut_ptr(),
        );
        eprintln!("media swap-chain creation: {hr:#010x}");
        if hr >= 0 && !media_chain.is_null() {
            let (_qi_hr, media) = media_chain.query_interface(&IID_IDXGI_SWAP_CHAIN_MEDIA);
            if !media.is_null() {
                type GetMediaStats =
                    unsafe extern "system" fn(*mut c_void, *mut FrameStatisticsMedia) -> i32;
                type SetDuration = unsafe extern "system" fn(*mut c_void, u32) -> i32;
                type CheckDuration =
                    unsafe extern "system" fn(*mut c_void, u32, *mut u32, *mut u32) -> i32;
                let get_stats: GetMediaStats = vtable(media.0, 3);
                let set_duration: SetDuration = vtable(media.0, 4);
                let check_duration: CheckDuration = vtable(media.0, 5);
                let mut stats = FrameStatisticsMedia::default();
                let _hr = get_stats(media.0, &mut stats);
                let mut smaller = 0;
                let mut larger = 0;
                if check_duration(media.0, 0, &mut smaller, &mut larger) == 0 {
                    let _hr = set_duration(media.0, smaller);
                } else {
                    let _hr = set_duration(media.0, 0);
                }
            }
        }

        type CreateDecodeSwapChain = unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *const DecodeSwapChainDesc,
            *mut c_void,
            *mut c_void,
            *mut *mut c_void,
        ) -> i32;
        let create_decode: CreateDecodeSwapChain = vtable(media_factory.0, 4);
        let (texture_hr, texture) = create_texture2d_ex(&device, 64, 64, 103, 2, 0x200, 0); // DXGI_FORMAT_NV12 + D3D11_BIND_DECODER
        if texture_hr < 0 {
            eprintln!("skipped: NV12 decode texture creation failed: HRESULT {texture_hr:#010x}");
            return;
        }
        let Some(decode_surface) = create_composition_surface() else {
            eprintln!("skipped: a second DirectComposition surface handle is unavailable");
            return;
        };
        let (_qi_hr, resource) = texture.query_interface(&IID_IDXGI_RESOURCE);
        let decode_desc = DecodeSwapChainDesc { flags: 0x100 };
        let mut decode_chain = ComPtr::null();
        let hr = create_decode(
            media_factory.0,
            device.0,
            decode_surface.0,
            &decode_desc,
            resource.0,
            ptr::null_mut(),
            decode_chain.as_mut_ptr(),
        );
        eprintln!("decode swap-chain creation: {hr:#010x}");
        if hr < 0 || decode_chain.is_null() {
            return;
        }

        type PresentBuffer = unsafe extern "system" fn(*mut c_void, u32, u32, u32) -> i32;
        type SetRect = unsafe extern "system" fn(*mut c_void, *const Rect) -> i32;
        type SetSize = unsafe extern "system" fn(*mut c_void, u32, u32) -> i32;
        type GetRect = unsafe extern "system" fn(*mut c_void, *mut Rect) -> i32;
        type GetSize = unsafe extern "system" fn(*mut c_void, *mut u32, *mut u32) -> i32;
        type SetDecodeColor = unsafe extern "system" fn(*mut c_void, i32) -> i32;
        type GetDecodeColor = unsafe extern "system" fn(*mut c_void) -> i32;
        let present_buffer: PresentBuffer = vtable(decode_chain.0, 3);
        let set_source: SetRect = vtable(decode_chain.0, 4);
        let set_target: SetRect = vtable(decode_chain.0, 5);
        let set_dest: SetSize = vtable(decode_chain.0, 6);
        let get_source: GetRect = vtable(decode_chain.0, 7);
        let get_target: GetRect = vtable(decode_chain.0, 8);
        let get_dest: GetSize = vtable(decode_chain.0, 9);
        let set_color: SetDecodeColor = vtable(decode_chain.0, 10);
        let get_color: GetDecodeColor = vtable(decode_chain.0, 11);
        let rect = Rect {
            left: 0,
            top: 0,
            right: 64,
            bottom: 64,
        };
        let _hr = set_source(decode_chain.0, &rect);
        let _hr = set_target(decode_chain.0, &rect);
        let _hr = set_dest(decode_chain.0, 64, 64);
        let mut read_rect = Rect::default();
        let _hr = get_source(decode_chain.0, &mut read_rect);
        let _hr = get_target(decode_chain.0, &mut read_rect);
        let (mut width, mut height) = (0, 0);
        let _hr = get_dest(decode_chain.0, &mut width, &mut height);
        let old_color = get_color(decode_chain.0);
        let _hr = set_color(decode_chain.0, old_color);
        let _hr = present_buffer(decode_chain.0, 0, 0, 0);
    }
}
