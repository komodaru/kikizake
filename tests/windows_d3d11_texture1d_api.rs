//! Native D3D11 Texture1D creation and inherited resource methods using WARP.
//!
//! D3D11 is loaded dynamically so systems without the optional runtime can
//! skip this integration test. Descriptor layouts and vtable slots follow
//! d3d11.h.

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

// D3D11_TEXTURE1D_DESC field order and widths from d3d11.h.
#[repr(C)]
struct Texture1DDesc {
    width: u32,
    mip_levels: u32,
    array_size: u32,
    format: u32,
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

// ID3D11Device::CreateTexture1D from d3d11.h.
type CreateTexture1D = unsafe extern "system" fn(
    *mut c_void,
    *const Texture1DDesc,
    *const c_void,
    *mut *mut c_void,
) -> i32;

// ID3D11Texture1D::GetDesc from d3d11.h.
type GetTexture1DDesc = unsafe extern "system" fn(*mut c_void, *mut Texture1DDesc);

// ID3D11DeviceChild::GetDevice from d3d11.h.
type GetDevice = unsafe extern "system" fn(*mut c_void, *mut *mut c_void);

// ID3D11Resource::GetType from d3d11.h.
type GetResourceType = unsafe extern "system" fn(*mut c_void, *mut u32);

// ID3D11DeviceContext::SetResourceMinLOD and GetResourceMinLOD from d3d11.h.
type SetResourceMinLod = unsafe extern "system" fn(*mut c_void, *mut c_void, f32);
type GetResourceMinLod = unsafe extern "system" fn(*mut c_void, *mut c_void) -> f32;

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;
const D3D11_USAGE_DEFAULT: u32 = 0;
const DXGI_FORMAT_R8G8B8A8_UNORM: u32 = 28;
const D3D11_RESOURCE_DIMENSION_TEXTURE1D: u32 = 2;

#[test]
fn d3d11_warp_texture1d_create_desc_device_and_resource_type() {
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
    // SAFETY: all pointers are valid output/input pointers for D3D11CreateDevice.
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

    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    // ID3D11Device::CreateTexture1D is slot 4, after IUnknown and CreateBuffer.
    let create_texture1d: CreateTexture1D = unsafe { transmute(*device_vtable.add(4)) };
    let desc = Texture1DDesc {
        width: 17,
        mip_levels: 1,
        array_size: 1,
        format: DXGI_FORMAT_R8G8B8A8_UNORM,
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let mut texture = ComPtr::null();
    // SAFETY: the descriptor matches d3d11.h and texture is a writable output.
    let hr = unsafe { create_texture1d(device.as_ptr(), &desc, ptr::null(), texture.as_mut_ptr()) };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateTexture1D failed: HRESULT {hr:#010x}"
    );
    assert!(
        !texture.is_null(),
        "CreateTexture1D succeeded with a null ID3D11Texture1D"
    );

    let texture_vtable = unsafe { *(texture.as_ptr() as *mut *const *const c_void) };
    // ID3D11Texture1D inherits IUnknown(3), DeviceChild(4), and Resource(3);
    // GetDesc is therefore vtable slot 10.
    let get_desc: GetTexture1DDesc = unsafe { transmute(*texture_vtable.add(10)) };
    let mut actual_desc = Texture1DDesc {
        width: 0,
        mip_levels: 0,
        array_size: 0,
        format: 0,
        usage: 0,
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    // SAFETY: actual_desc has the exact D3D11_TEXTURE1D_DESC layout.
    unsafe { get_desc(texture.as_ptr(), &mut actual_desc) };
    assert_eq!(actual_desc.width, desc.width, "Texture1D width mismatch");
    assert_eq!(
        actual_desc.mip_levels, desc.mip_levels,
        "Texture1D mip count mismatch"
    );
    assert_eq!(
        actual_desc.array_size, desc.array_size,
        "Texture1D array size mismatch"
    );
    assert_eq!(actual_desc.format, desc.format, "Texture1D format mismatch");

    // ID3D11DeviceChild::GetDevice is vtable slot 3 and returns an AddRef'd
    // ID3D11Device pointer, owned by the second ComPtr.
    let get_device: GetDevice = unsafe { transmute(*texture_vtable.add(3)) };
    let mut texture_device = ComPtr::null();
    // SAFETY: texture is live and texture_device is a writable COM output pointer.
    unsafe { get_device(texture.as_ptr(), texture_device.as_mut_ptr()) };
    assert!(
        !texture_device.is_null(),
        "ID3D11DeviceChild::GetDevice returned null"
    );
    assert_eq!(
        texture_device.as_ptr(),
        device.as_ptr(),
        "Texture1D was not created by the WARP device"
    );

    // ID3D11Resource::GetType is vtable slot 7 after IUnknown and
    // ID3D11DeviceChild's four methods.
    let get_resource_type: GetResourceType = unsafe { transmute(*texture_vtable.add(7)) };
    let mut resource_type = 0;
    // SAFETY: resource_type is a writable D3D11_RESOURCE_DIMENSION output.
    unsafe { get_resource_type(texture.as_ptr(), &mut resource_type) };
    assert_eq!(
        resource_type, D3D11_RESOURCE_DIMENSION_TEXTURE1D,
        "ID3D11Resource::GetType did not report TEXTURE1D"
    );

    let context_vtable = unsafe { *(context.as_ptr() as *mut *const *const c_void) };
    // d3d11.h places SetResourceMinLOD and GetResourceMinLOD at slots 55 and
    // 56 respectively. Their signatures take ID3D11Resource* and FLOAT.
    let set_resource_min_lod: SetResourceMinLod = unsafe { transmute(*context_vtable.add(55)) };
    let get_resource_min_lod: GetResourceMinLod = unsafe { transmute(*context_vtable.add(56)) };
    // SAFETY: context and texture are live interfaces, and the one-mip texture
    // accepts a minimum LOD of zero.
    unsafe { set_resource_min_lod(context.as_ptr(), texture.as_ptr(), 0.0) };
    // SAFETY: both COM interfaces remain live for the call.
    let minimum_lod = unsafe { get_resource_min_lod(context.as_ptr(), texture.as_ptr()) };
    assert_eq!(
        minimum_lod, 0.0,
        "ID3D11DeviceContext::GetResourceMinLOD did not return the set LOD"
    );
}
