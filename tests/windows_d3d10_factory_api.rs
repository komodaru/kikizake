//! Native Direct3D 10 factory, swap-chain, device1, sharing and multithread coverage.

#![cfg(windows)]

mod native {
    pub mod d3d10_util;
    pub mod dxgi_util;
}

use std::{ffi::c_void, ptr};

use native::d3d10_util::{
    ComPtr, IID_ID3D10_MULTITHREAD, Module, create_device1, create_texture2d, guid, resolve,
    texture2d_rtv_desc, texture2d_srv_desc, vtable,
};
use native::dxgi_util::{Window, swapchain_desc};

macro_rules! vcall {
    ($object:expr, $slot:expr, () -> $ret:ty, ()) => {{
        type F = unsafe extern "system" fn(*mut c_void) -> $ret;
        let f: F = unsafe { vtable($object, $slot) };
        unsafe { f($object) }
    }};
    ($object:expr, $slot:expr, ($($ty:ty),+) -> $ret:ty, ($($arg:expr),+ $(,)?)) => {{
        type F = unsafe extern "system" fn(*mut c_void, $($ty),+) -> $ret;
        let f: F = unsafe { vtable($object, $slot) };
        unsafe { f($object, $($arg),+) }
    }};
}

fn d3d10_proc<T: Copy>(module_name: &str, export: &'static [u8]) -> Option<T> {
    let module = Module::load(module_name)?;
    let address = module.proc(export)?;
    Some(resolve(address))
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RenderTargetBlendDesc1 {
    blend_enable: i32,
    src_blend: u32,
    dest_blend: u32,
    blend_op: u32,
    src_blend_alpha: u32,
    dest_blend_alpha: u32,
    blend_op_alpha: u32,
    render_target_write_mask: u8,
}

impl Default for RenderTargetBlendDesc1 {
    fn default() -> Self {
        Self {
            blend_enable: 0,
            src_blend: 2,
            dest_blend: 1,
            blend_op: 1,
            src_blend_alpha: 2,
            dest_blend_alpha: 1,
            blend_op_alpha: 1,
            render_target_write_mask: 0xf,
        }
    }
}

#[repr(C)]
struct BlendDesc1 {
    alpha_to_coverage_enable: i32,
    independent_blend_enable: i32,
    render_target: [RenderTargetBlendDesc1; 8],
}

impl Default for BlendDesc1 {
    fn default() -> Self {
        Self {
            alpha_to_coverage_enable: 0,
            independent_blend_enable: 0,
            render_target: [RenderTargetBlendDesc1::default(); 8],
        }
    }
}

#[repr(C)]
union ShaderResourceViewDimension1 {
    words: [u32; 5],
}

#[repr(C)]
struct ShaderResourceViewDesc1 {
    format: u32,
    view_dimension: u32,
    dimension: ShaderResourceViewDimension1,
}

impl Default for ShaderResourceViewDesc1 {
    fn default() -> Self {
        Self {
            format: 0,
            view_dimension: 0,
            dimension: ShaderResourceViewDimension1 { words: [0; 5] },
        }
    }
}

#[test]
fn d3d10_create_device_and_swapchain_flat_entry_points() {
    type CreateDevice =
        unsafe extern "system" fn(*mut c_void, u32, *mut c_void, u32, u32, *mut *mut c_void) -> i32;
    if let Some(create_device) = d3d10_proc::<CreateDevice>("d3d10.dll", b"D3D10CreateDevice\0") {
        let mut device = ComPtr::null();
        let hr = unsafe {
            create_device(
                ptr::null_mut(),
                5,
                ptr::null_mut(),
                0,
                29,
                device.as_mut_ptr(),
            )
        };
        assert!(hr >= 0);
        assert!(!device.is_null());
    }
    if let Some(create_device1) = d3d10_proc::<
        unsafe extern "system" fn(
            *mut c_void,
            u32,
            *mut c_void,
            u32,
            u32,
            u32,
            *mut *mut c_void,
        ) -> i32,
    >("d3d10_1.dll", b"D3D10CreateDevice1\0")
    {
        let mut device = ComPtr::null();
        let hr = unsafe {
            create_device1(
                ptr::null_mut(),
                5,
                ptr::null_mut(),
                0,
                0xa000,
                0x20,
                device.as_mut_ptr(),
            )
        };
        assert!(hr >= 0);
        assert!(!device.is_null());
    }

    type CreateSwap = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *mut c_void,
        u32,
        u32,
        *const native::dxgi_util::SwapChainDesc,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    if let Some(create_swap) =
        d3d10_proc::<CreateSwap>("d3d10.dll", b"D3D10CreateDeviceAndSwapChain\0")
    {
        let Some(window) = Window::new() else { return };
        let mut desc = swapchain_desc(window.0);
        desc.buffer_desc.format = 28;
        let mut chain = ComPtr::null();
        let mut device = ComPtr::null();
        let hr = unsafe {
            create_swap(
                ptr::null_mut(),
                5,
                ptr::null_mut(),
                0,
                29,
                &desc,
                chain.as_mut_ptr(),
                device.as_mut_ptr(),
            )
        };
        assert!(
            hr >= 0,
            "D3D10CreateDeviceAndSwapChain failed: HRESULT {hr:#010x}"
        );
        assert!(!chain.is_null() && !device.is_null());
    }

    type CreateSwap1 = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *mut c_void,
        u32,
        u32,
        u32,
        *const native::dxgi_util::SwapChainDesc,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    if let Some(create_swap1) =
        d3d10_proc::<CreateSwap1>("d3d10_1.dll", b"D3D10CreateDeviceAndSwapChain1\0")
    {
        let Some(window) = Window::new() else { return };
        let mut desc = swapchain_desc(window.0);
        desc.buffer_desc.format = 28;
        let mut chain = ComPtr::null();
        let mut device = ComPtr::null();
        let hr = unsafe {
            create_swap1(
                ptr::null_mut(),
                5,
                ptr::null_mut(),
                0,
                0xa000,
                0x20,
                &desc,
                chain.as_mut_ptr(),
                device.as_mut_ptr(),
            )
        };
        assert!(
            hr >= 0,
            "D3D10CreateDeviceAndSwapChain1 failed: HRESULT {hr:#010x}"
        );
        assert!(!chain.is_null() && !device.is_null());
    }
}

#[test]
fn d3d10_device1_feature_level_extended_views_blend_and_shared_resource() {
    let Some(device) = create_device1(0xa000).or_else(|| create_device1(0xa100)) else {
        eprintln!("skipped: no D3D10.1 WARP device");
        return;
    };

    let feature_level = vcall!(device.0, 100, () -> u32, ());
    assert!(matches!(feature_level, 0xa000 | 0xa100));

    let mut desc = texture2d_srv_desc(8, 8);
    desc.misc_flags = 0;
    let (texture_hr, texture) = create_texture2d(&device, &desc);
    assert_eq!(texture_hr, 0);
    let mut srv1 = ComPtr::null();
    let hr = vcall!(
        device.0,
        98,
        (*mut c_void, *const c_void, *mut *mut c_void) -> i32,
        (texture.0, ptr::null(), srv1.as_mut_ptr())
    );
    assert_eq!(hr, 0);
    assert!(!srv1.is_null());
    let mut srv_desc1 = ShaderResourceViewDesc1::default();
    vcall!(srv1.0, 8, (*mut ShaderResourceViewDesc1) -> (), (&raw mut srv_desc1));

    let blend_desc = BlendDesc1::default();
    let mut blend1 = ComPtr::null();
    let hr = vcall!(
        device.0,
        99,
        (*const BlendDesc1, *mut *mut c_void) -> i32,
        (&blend_desc, blend1.as_mut_ptr())
    );
    assert_eq!(hr, 0);
    assert!(!blend1.is_null());
    let mut blend_desc_out = BlendDesc1::default();
    vcall!(blend1.0, 8, (*mut BlendDesc1) -> (), (&raw mut blend_desc_out));

    // Create a shareable texture, obtain its DXGI handle through IDXGIResource, then pass that
    // handle back to ID3D10Device1::OpenSharedResource.
    let mut shared_desc = texture2d_rtv_desc(8, 8);
    shared_desc.misc_flags = 2;
    let (shared_texture_hr, shared_texture) = create_texture2d(&device, &shared_desc);
    assert_eq!(shared_texture_hr, 0);
    let iid_dxgi_resource = guid(
        0x035f3ab4,
        0x482e,
        0x4e50,
        [0xb4, 0x1f, 0x8a, 0x7f, 0x8b, 0xd8, 0x96, 0x0b],
    );
    let (qi_hr, dxgi_resource) = shared_texture.query_interface(&iid_dxgi_resource);
    assert_eq!(qi_hr, 0);
    let mut handle = ptr::null_mut::<c_void>();
    let handle_hr = vcall!(dxgi_resource.0, 8, (*mut *mut c_void) -> i32, (&raw mut handle));
    assert_eq!(handle_hr, 0);
    assert!(!handle.is_null());
    let iid_texture2d = guid(
        0x9b7e4c04,
        0x342c,
        0x4106,
        [0xa1, 0x9f, 0x4f, 0x27, 0x04, 0xf6, 0x89, 0xf0],
    );
    let mut opened = ComPtr::null();
    let open_hr = vcall!(
        device.0,
        95,
        (*mut c_void, *const native::d3d10_util::Guid, *mut *mut c_void) -> i32,
        (handle, &iid_texture2d, opened.as_mut_ptr())
    );
    // WARP accepts the legacy shared-handle path on current Windows. If a future minimal driver
    // refuses it, the well-formed call itself is still the ABI probe; no fallback is needed here.
    assert!(
        open_hr >= 0,
        "OpenSharedResource failed: HRESULT {open_hr:#010x}"
    );
    assert!(!opened.is_null());
}

#[test]
fn d3d10_multithread_interface_roundtrip() {
    let Some(device) = create_device1(0xa000).or_else(|| create_device1(0xa100)) else {
        eprintln!("skipped: no D3D10.1 WARP device");
        return;
    };
    let (hr, multithread) = device.query_interface(&IID_ID3D10_MULTITHREAD);
    if hr < 0 || multithread.is_null() {
        eprintln!("skipped: ID3D10Multithread unavailable: HRESULT {hr:#010x}");
        return;
    }
    let original = vcall!(multithread.0, 6, () -> i32, ());
    let previous = vcall!(multithread.0, 5, (i32) -> i32, (1));
    let _ = previous;
    assert_eq!(vcall!(multithread.0, 6, () -> i32, ()), 1);
    vcall!(multithread.0, 3, () -> (), ());
    vcall!(multithread.0, 4, () -> (), ());
    let _ = vcall!(multithread.0, 5, (i32) -> i32, (original));
}
