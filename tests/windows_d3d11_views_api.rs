//! Native D3D11 Texture2D view creation and inherited GetResource using WARP.
//!
//! D3D11 is loaded dynamically so systems without the optional runtime can
//! skip this integration test. Descriptor layouts, signatures, and vtable
//! slots follow d3d11.h.

#![cfg(windows)]

use std::ffi::c_void;
use std::mem::{offset_of, size_of, transmute};
use std::ptr;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &'static [u8]) -> Option<Self> {
        // SAFETY: `name` is a nul-terminated DLL name.
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        // SAFETY: the module is live and `name` is a nul-terminated export name.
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

/// Owns one COM interface reference and releases it at scope exit.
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
            // SAFETY: this is an owned COM interface; IUnknown::Release is slot 2.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

#[repr(C)]
struct SampleDesc {
    count: u32,
    quality: u32,
}

// D3D11_TEXTURE2D_DESC field order and widths from d3d11.h.
#[repr(C)]
struct Texture2DDesc {
    width: u32,
    height: u32,
    mip_levels: u32,
    array_size: u32,
    format: i32,
    sample_desc: SampleDesc,
    usage: i32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
}

type D3d11CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    i32,
    *mut c_void,
    u32,
    *const u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut u32,
    *mut *mut c_void,
) -> i32;

type CreateTexture2D = unsafe extern "system" fn(
    *mut c_void,
    *const Texture2DDesc,
    *const c_void,
    *mut *mut c_void,
) -> i32;
type CreateShaderResourceView =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *const c_void, *mut *mut c_void) -> i32;
type CreateRenderTargetView =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *const c_void, *mut *mut c_void) -> i32;
type GetResource = unsafe extern "system" fn(*mut c_void, *mut *mut c_void);
type ClearRenderTargetView = unsafe extern "system" fn(*mut c_void, *mut c_void, *const f32);
type Flush = unsafe extern "system" fn(*mut c_void);

// ID3D11Device's IUnknown methods occupy slots 0..=2; CreateTexture2D=5,
// CreateShaderResourceView=7, and CreateRenderTargetView=9 in d3d11.h.
#[repr(C)]
struct DeviceVTable {
    methods_before_texture2d: [*const c_void; 5],
    create_texture2d: CreateTexture2D,
    methods_between_views: [*const c_void; 1],
    create_shader_resource_view: CreateShaderResourceView,
    create_unordered_access_view: *const c_void,
    create_render_target_view: CreateRenderTargetView,
}

// ID3D11View inherits IUnknown (0..=2) and ID3D11DeviceChild (3..=6);
// ID3D11View::GetResource is slot 7 and returns an AddRef'd resource pointer.
#[repr(C)]
struct ViewVTable {
    methods_before_get_resource: [*const c_void; 7],
    get_resource: GetResource,
}

// ID3D11DeviceContext inherits ID3D11DeviceChild; d3d11.h places
// ClearRenderTargetView at slot 50 and Flush at slot 111.
#[repr(C)]
struct DeviceContextVTable {
    methods_before_clear_render_target_view: [*const c_void; 50],
    clear_render_target_view: ClearRenderTargetView,
    methods_between_clear_and_flush: [*const c_void; 60],
    flush: Flush,
}

const _: () = {
    assert!(size_of::<SampleDesc>() == 8);
    assert!(size_of::<Texture2DDesc>() == 44);
    assert!(offset_of!(Texture2DDesc, width) == 0);
    assert!(offset_of!(Texture2DDesc, height) == 4);
    assert!(offset_of!(Texture2DDesc, mip_levels) == 8);
    assert!(offset_of!(Texture2DDesc, array_size) == 12);
    assert!(offset_of!(Texture2DDesc, format) == 16);
    assert!(offset_of!(Texture2DDesc, sample_desc) == 20);
    assert!(offset_of!(Texture2DDesc, usage) == 28);
    assert!(offset_of!(Texture2DDesc, bind_flags) == 32);
    assert!(offset_of!(Texture2DDesc, cpu_access_flags) == 36);
    assert!(offset_of!(Texture2DDesc, misc_flags) == 40);
    assert!(offset_of!(DeviceVTable, create_texture2d) == 5 * size_of::<*const c_void>());
    assert!(
        offset_of!(DeviceVTable, create_shader_resource_view) == 7 * size_of::<*const c_void>()
    );
    assert!(offset_of!(DeviceVTable, create_render_target_view) == 9 * size_of::<*const c_void>());
    assert!(offset_of!(ViewVTable, get_resource) == 7 * size_of::<*const c_void>());
    assert!(
        offset_of!(DeviceContextVTable, clear_render_target_view)
            == 50 * size_of::<*const c_void>()
    );
    assert!(offset_of!(DeviceContextVTable, flush) == 111 * size_of::<*const c_void>());
};

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;
const D3D11_USAGE_DEFAULT: i32 = 0;
const D3D11_BIND_SHADER_RESOURCE: u32 = 0x8;
const D3D11_BIND_RENDER_TARGET: u32 = 0x20;
const DXGI_FORMAT_R8G8B8A8_UNORM: i32 = 28;

#[test]
fn d3d11_warp_shader_resource_and_render_target_views_get_source_resource() {
    let Some(d3d11) = Module::load(b"d3d11.dll\0") else {
        eprintln!("skipped: optional D3D11 runtime is unavailable");
        return;
    };
    let Some(create_device) = d3d11.proc(b"D3D11CreateDevice\0") else {
        eprintln!("skipped: D3D11CreateDevice entrypoint is unavailable");
        return;
    };
    // SAFETY: the resolved export has D3D11CreateDevice's d3d11.h signature.
    let create_device: D3d11CreateDevice = unsafe { transmute(create_device) };

    let mut device = ComPtr::null();
    let mut context = ComPtr::null();
    let mut feature_level = 0;
    // SAFETY: pointers and arguments match D3D11CreateDevice; null adapter plus
    // D3D_DRIVER_TYPE_WARP selects WARP.
    let hr = unsafe {
        create_device(
            ptr::null_mut(),
            D3D_DRIVER_TYPE_WARP,
            ptr::null_mut(),
            0,
            ptr::null(),
            0,
            D3D11_SDK_VERSION,
            device.as_mut_ptr(),
            &mut feature_level,
            context.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "D3D11CreateDevice(WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !device.is_null(),
        "D3D11CreateDevice returned a null device"
    );
    assert!(
        !context.is_null(),
        "D3D11CreateDevice returned a null immediate context"
    );

    let device_vtable =
        unsafe { &*(*(device.as_ptr() as *mut *const *const c_void)).cast::<DeviceVTable>() };
    let desc = Texture2DDesc {
        width: 8,
        height: 4,
        mip_levels: 1,
        array_size: 1,
        format: DXGI_FORMAT_R8G8B8A8_UNORM,
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: D3D11_BIND_SHADER_RESOURCE | D3D11_BIND_RENDER_TARGET,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let mut texture = ComPtr::null();
    // SAFETY: desc has the d3d11.h layout; default-usage texture needs no
    // initial data, and texture owns the returned COM reference.
    let hr = unsafe {
        (device_vtable.create_texture2d)(device.as_ptr(), &desc, ptr::null(), texture.as_mut_ptr())
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateTexture2D failed: HRESULT {hr:#010x}"
    );
    assert!(
        !texture.is_null(),
        "CreateTexture2D succeeded with a null ID3D11Texture2D"
    );

    // d3d11.h declares both view methods with a const descriptor pointer.
    // Passing null requests the runtime's default view for the resource.
    let mut shader_resource_view = ComPtr::null();
    // SAFETY: texture is a live ID3D11Resource, null selects the default SRV
    // descriptor, and shader_resource_view is a writable COM output.
    let hr = unsafe {
        (device_vtable.create_shader_resource_view)(
            device.as_ptr(),
            texture.as_ptr(),
            ptr::null(),
            shader_resource_view.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateShaderResourceView failed: HRESULT {hr:#010x}"
    );
    assert!(
        !shader_resource_view.is_null(),
        "CreateShaderResourceView succeeded with a null ID3D11ShaderResourceView"
    );

    let mut render_target_view = ComPtr::null();
    // SAFETY: texture is a live ID3D11Resource, null selects the default RTV
    // descriptor, and render_target_view is a writable COM output.
    let hr = unsafe {
        (device_vtable.create_render_target_view)(
            device.as_ptr(),
            texture.as_ptr(),
            ptr::null(),
            render_target_view.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateRenderTargetView failed: HRESULT {hr:#010x}"
    );
    assert!(
        !render_target_view.is_null(),
        "CreateRenderTargetView succeeded with a null ID3D11RenderTargetView"
    );

    for (name, view) in [
        ("shader-resource", shader_resource_view.as_ptr()),
        ("render-target", render_target_view.as_ptr()),
    ] {
        // SAFETY: each interface is an ID3D11View with the d3d11.h vtable layout.
        let view_vtable = unsafe { &*(*(view as *mut *const *const c_void)).cast::<ViewVTable>() };
        let mut resource = ComPtr::null();
        // SAFETY: view is live and resource is a writable output. GetResource
        // returns an AddRef'd ID3D11Resource, owned and released by ComPtr.
        unsafe { (view_vtable.get_resource)(view, resource.as_mut_ptr()) };
        assert!(
            !resource.is_null(),
            "{name} ID3D11View::GetResource returned null"
        );
        assert_eq!(
            resource.as_ptr(),
            texture.as_ptr(),
            "{name} ID3D11View::GetResource returned a different resource"
        );
    }

    let context_vtable = unsafe {
        &*(*(context.as_ptr() as *mut *const *const c_void)).cast::<DeviceContextVTable>()
    };
    // A finite, normalized RGBA clear color; d3d11.h declares the color
    // parameter as `const FLOAT ColorRGBA[4]` (a pointer to four FLOATs).
    let clear_color = [0.125_f32, 0.25, 0.5, 1.0];
    // SAFETY: context and RTV are live; clear_color contains four readable
    // FLOATs. This issues a clear only—there is no readback or pixel assertion.
    unsafe {
        (context_vtable.clear_render_target_view)(
            context.as_ptr(),
            render_target_view.as_ptr(),
            clear_color.as_ptr(),
        );
        (context_vtable.flush)(context.as_ptr());
    }
}
