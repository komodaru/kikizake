//! A multisampled-to-single-sample texture resolve through a D3D11 WARP device.
//!
//! D3D11 is loaded dynamically so systems without the optional runtime can
//! skip this integration test. Descriptor layouts, signatures, and vtable
//! slots follow d3d11.h.

#![cfg(windows)]

use std::ffi::c_void;
use std::mem::transmute;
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

// DXGI_SAMPLE_DESC field order and widths from dxgitype.h.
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
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
}

// D3D11CreateDevice declaration from d3d11.h.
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

// ID3D11Device methods from d3d11.h.
type CheckMultisampleQualityLevels =
    unsafe extern "system" fn(*mut c_void, i32, u32, *mut u32) -> i32;
type CreateTexture2D = unsafe extern "system" fn(
    *mut c_void,
    *const Texture2DDesc,
    *const c_void,
    *mut *mut c_void,
) -> i32;

// ID3D11DeviceContext methods from d3d11.h.
type ResolveSubresource =
    unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut c_void, u32, i32);
type Flush = unsafe extern "system" fn(*mut c_void);

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;
const D3D11_USAGE_DEFAULT: u32 = 0;
const D3D11_BIND_RENDER_TARGET: u32 = 0x20;
const DXGI_FORMAT_R8G8B8A8_UNORM: i32 = 28;
const WIDTH: u32 = 16;
const HEIGHT: u32 = 16;

#[test]
fn d3d11_warp_resolve_multisampled_texture() {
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
    // SAFETY: a null adapter with D3D_DRIVER_TYPE_WARP selects the software
    // WARP device; all output pointers are writable and correctly typed.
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
        "D3D11CreateDevice succeeded with a null device"
    );
    assert!(
        !context.is_null(),
        "D3D11CreateDevice succeeded with a null immediate context"
    );
    assert_ne!(
        feature_level, 0,
        "D3D11CreateDevice returned no feature level"
    );

    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    // d3d11.h declares CheckMultisampleQualityLevels as device slot 30.
    let check_multisample_quality_levels: CheckMultisampleQualityLevels =
        unsafe { transmute(*device_vtable.add(30)) };

    // Prefer 4x MSAA, falling back to 2x only when the format reports no
    // quality levels at 4x. HRESULT failures are errors, not capability skips.
    let mut sample_count = 4;
    let mut quality_levels = 0;
    let hr = unsafe {
        check_multisample_quality_levels(
            device.as_ptr(),
            DXGI_FORMAT_R8G8B8A8_UNORM,
            sample_count,
            &mut quality_levels,
        )
    };
    assert!(
        hr >= 0,
        "CheckMultisampleQualityLevels(R8G8B8A8_UNORM, 4) failed: HRESULT {hr:#010x}"
    );
    if quality_levels == 0 {
        sample_count = 2;
        let hr = unsafe {
            check_multisample_quality_levels(
                device.as_ptr(),
                DXGI_FORMAT_R8G8B8A8_UNORM,
                sample_count,
                &mut quality_levels,
            )
        };
        assert!(
            hr >= 0,
            "CheckMultisampleQualityLevels(R8G8B8A8_UNORM, 2) failed: HRESULT {hr:#010x}"
        );
    }
    if quality_levels == 0 {
        eprintln!("skipped: WARP supports neither 4x nor 2x multisampling for R8G8B8A8_UNORM");
        return;
    }

    // ID3D11Device::CreateTexture2D is device slot 5. The multisampled
    // render-target descriptor uses the highest supported quality index.
    let create_texture2d: CreateTexture2D = unsafe { transmute(*device_vtable.add(5)) };
    let source_desc = Texture2DDesc {
        width: WIDTH,
        height: HEIGHT,
        mip_levels: 1,
        array_size: 1,
        format: DXGI_FORMAT_R8G8B8A8_UNORM,
        sample_desc: SampleDesc {
            count: sample_count,
            quality: quality_levels - 1,
        },
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: D3D11_BIND_RENDER_TARGET,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let mut source = ComPtr::null();
    // SAFETY: source_desc has the D3D11_TEXTURE2D_DESC layout and the output
    // pointer is writable; no initial data is required for DEFAULT usage.
    let hr = unsafe {
        create_texture2d(
            device.as_ptr(),
            &source_desc,
            ptr::null(),
            source.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateTexture2D(multisampled render target) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !source.is_null(),
        "CreateTexture2D succeeded with a null multisampled texture"
    );

    let destination_desc = Texture2DDesc {
        width: WIDTH,
        height: HEIGHT,
        mip_levels: 1,
        array_size: 1,
        format: DXGI_FORMAT_R8G8B8A8_UNORM,
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let mut destination = ComPtr::null();
    // SAFETY: destination_desc has the same width, height, and format as the
    // multisampled source and the output pointer is writable.
    let hr = unsafe {
        create_texture2d(
            device.as_ptr(),
            &destination_desc,
            ptr::null(),
            destination.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateTexture2D(resolve destination) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !destination.is_null(),
        "CreateTexture2D succeeded with a null resolve destination"
    );

    let context_vtable = unsafe { *(context.as_ptr() as *mut *const *const c_void) };
    // d3d11.h places ResolveSubresource and Flush at context slots 57 and 111.
    // ResolveSubresource takes destination first, then source and DXGI_FORMAT.
    let resolve_subresource: ResolveSubresource = unsafe { transmute(*context_vtable.add(57)) };
    let flush: Flush = unsafe { transmute(*context_vtable.add(111)) };

    // SAFETY: both textures are live ID3D11Resource-compatible interfaces,
    // share dimensions and format, and use valid source/destination samples.
    unsafe {
        resolve_subresource(
            context.as_ptr(),
            destination.as_ptr(),
            0,
            source.as_ptr(),
            0,
            DXGI_FORMAT_R8G8B8A8_UNORM,
        );
        flush(context.as_ptr());
    }
}
