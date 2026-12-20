//! Native D3D11 Texture3D creation and inherited resource methods using WARP.
//!
//! D3D11 is loaded dynamically so systems without the optional runtime can
//! skip this integration test. Descriptor layouts and vtable slots follow
//! d3d11.h.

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

// D3D11_TEXTURE3D_DESC field order and widths from d3d11.h.
#[repr(C)]
struct Texture3DDesc {
    width: u32,
    height: u32,
    depth: u32,
    mip_levels: u32,
    format: i32,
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

type CreateTexture3D = unsafe extern "system" fn(
    *mut c_void,
    *const Texture3DDesc,
    *const c_void,
    *mut *mut c_void,
) -> i32;
type GetTexture3DDesc = unsafe extern "system" fn(*mut c_void, *mut Texture3DDesc);
type GetDevice = unsafe extern "system" fn(*mut c_void, *mut *mut c_void);
type GetResourceType = unsafe extern "system" fn(*mut c_void, *mut u32);

// d3d11.h: ID3D11Device's IUnknown methods occupy slots 0..=2,
// CreateBuffer=3, CreateTexture1D=4, CreateTexture2D=5, CreateTexture3D=6.
#[repr(C)]
struct DeviceVTable {
    methods_before_create_texture3d: [*const c_void; 6],
    create_texture3d: CreateTexture3D,
}

// ID3D11Texture3D inherits IUnknown (0..=2), ID3D11DeviceChild (3..=6),
// and ID3D11Resource (7..=9), then declares GetDesc at slot 10.
#[repr(C)]
struct Texture3DVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: *const c_void,
    get_device: GetDevice,
    get_private_data: *const c_void,
    set_private_data: *const c_void,
    set_private_data_interface: *const c_void,
    get_type: GetResourceType,
    set_eviction_priority: *const c_void,
    get_eviction_priority: *const c_void,
    get_desc: GetTexture3DDesc,
}

// D3D11_TEXTURE3D_DESC has nine consecutive UINT/DXGI_FORMAT/usage fields.
// Vtable offsets verify the d3d11.h method slots independent of call sites.
const _: () = {
    assert!(size_of::<Texture3DDesc>() == 36);
    assert!(offset_of!(Texture3DDesc, width) == 0);
    assert!(offset_of!(Texture3DDesc, height) == 4);
    assert!(offset_of!(Texture3DDesc, depth) == 8);
    assert!(offset_of!(Texture3DDesc, mip_levels) == 12);
    assert!(offset_of!(Texture3DDesc, format) == 16);
    assert!(offset_of!(Texture3DDesc, usage) == 20);
    assert!(offset_of!(Texture3DDesc, bind_flags) == 24);
    assert!(offset_of!(Texture3DDesc, cpu_access_flags) == 28);
    assert!(offset_of!(Texture3DDesc, misc_flags) == 32);
    assert!(offset_of!(DeviceVTable, create_texture3d) == 6 * size_of::<*const c_void>());
    assert!(offset_of!(Texture3DVTable, get_device) == 3 * size_of::<*const c_void>());
    assert!(offset_of!(Texture3DVTable, get_type) == 7 * size_of::<*const c_void>());
    assert!(offset_of!(Texture3DVTable, get_desc) == 10 * size_of::<*const c_void>());
};

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;
const D3D11_USAGE_DEFAULT: i32 = 0;
const DXGI_FORMAT_R8G8B8A8_UNORM: i32 = 28;
const D3D11_RESOURCE_DIMENSION_TEXTURE3D: u32 = 4;

#[test]
fn d3d11_warp_texture3d_create_desc_device_and_resource_type() {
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
    // SAFETY: pointers and arguments match D3D11CreateDevice; a null adapter
    // with D3D_DRIVER_TYPE_WARP selects WARP.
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
    assert_ne!(
        feature_level, 0,
        "D3D11CreateDevice returned no feature level"
    );

    let device_vtable =
        unsafe { &*(*(device.as_ptr() as *mut *const *const c_void)).cast::<DeviceVTable>() };
    let desc = Texture3DDesc {
        width: 4,
        height: 3,
        depth: 2,
        mip_levels: 1,
        format: DXGI_FORMAT_R8G8B8A8_UNORM,
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let mut texture = ComPtr::null();
    // SAFETY: desc has the exact d3d11.h layout; default-usage textures need
    // no initial data, and texture owns any returned COM reference.
    let hr = unsafe {
        (device_vtable.create_texture3d)(device.as_ptr(), &desc, ptr::null(), texture.as_mut_ptr())
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateTexture3D failed: HRESULT {hr:#010x}"
    );
    assert!(
        !texture.is_null(),
        "CreateTexture3D succeeded with a null ID3D11Texture3D"
    );

    let texture_vtable =
        unsafe { &*(*(texture.as_ptr() as *mut *const *const c_void)).cast::<Texture3DVTable>() };
    let mut actual_desc = Texture3DDesc {
        width: 0,
        height: 0,
        depth: 0,
        mip_levels: 0,
        format: 0,
        usage: 0,
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    // SAFETY: actual_desc is writable and has the exact D3D11_TEXTURE3D_DESC layout.
    unsafe { (texture_vtable.get_desc)(texture.as_ptr(), &mut actual_desc) };
    assert_eq!(actual_desc.width, desc.width, "Texture3D width mismatch");
    assert_eq!(actual_desc.height, desc.height, "Texture3D height mismatch");
    assert_eq!(actual_desc.depth, desc.depth, "Texture3D depth mismatch");
    assert_eq!(
        actual_desc.mip_levels, desc.mip_levels,
        "Texture3D mip count mismatch"
    );
    assert_eq!(actual_desc.format, desc.format, "Texture3D format mismatch");
    assert_eq!(actual_desc.usage, desc.usage, "Texture3D usage mismatch");
    assert_eq!(
        actual_desc.bind_flags, desc.bind_flags,
        "Texture3D bind flags mismatch"
    );
    assert_eq!(
        actual_desc.cpu_access_flags, desc.cpu_access_flags,
        "Texture3D CPU access flags mismatch"
    );
    assert_eq!(
        actual_desc.misc_flags, desc.misc_flags,
        "Texture3D misc flags mismatch"
    );

    // GetDevice is inherited from ID3D11DeviceChild at slot 3 and returns an
    // AddRef'd device reference, owned by texture_device.
    let mut texture_device = ComPtr::null();
    // SAFETY: texture_vtable is the ID3D11Texture3D vtable; the output is writable.
    unsafe { (texture_vtable.get_device)(texture.as_ptr(), texture_device.as_mut_ptr()) };
    assert!(
        !texture_device.is_null(),
        "ID3D11DeviceChild::GetDevice returned null"
    );
    assert_eq!(
        texture_device.as_ptr(),
        device.as_ptr(),
        "Texture3D was not created by the WARP device"
    );

    // GetType is inherited from ID3D11Resource at vtable slot 7.
    let mut resource_type = 0;
    // SAFETY: resource_type is a writable D3D11_RESOURCE_DIMENSION output.
    unsafe { (texture_vtable.get_type)(texture.as_ptr(), &mut resource_type) };
    assert_eq!(
        resource_type, D3D11_RESOURCE_DIMENSION_TEXTURE3D,
        "ID3D11Resource::GetType did not report TEXTURE3D"
    );
}
