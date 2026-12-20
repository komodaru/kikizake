//! D3D11 sampler-state creation and descriptor retrieval on a WARP device.
//!
//! D3D11 is loaded dynamically so systems without the optional runtime can
//! skip this integration test. The descriptor layout, method signatures, and
//! vtable slots follow d3d11.h; no rendering is performed.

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
        // SAFETY: this module is live and `name` is a nul-terminated export name.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: this handle was returned by LoadLibraryA and is released once.
        unsafe { FreeLibrary(self.0) };
    }
}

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
            // SAFETY: this is an owned COM interface pointer; IUnknown::Release is slot 2.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;
const D3D11_FILTER_MIN_MAG_MIP_POINT: u32 = 0;
const D3D11_TEXTURE_ADDRESS_CLAMP: u32 = 3;

// D3D11CreateDevice from d3d11.h. The context and feature-level outputs are
// optional for this test, which only needs the returned device.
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

// D3D11_SAMPLER_DESC, in its d3d11.h declaration order and C layout.
#[repr(C)]
#[derive(Clone, Copy)]
struct D3d11SamplerDesc {
    filter: u32,
    address_u: u32,
    address_v: u32,
    address_w: u32,
    mip_lod_bias: f32,
    max_anisotropy: u32,
    comparison_func: u32,
    border_color: [f32; 4],
    min_lod: f32,
    max_lod: f32,
}

// ID3D11Device::CreateSamplerState(This, const D3D11_SAMPLER_DESC *,
// ID3D11SamplerState **), and ID3D11SamplerState::GetDesc(This,
// D3D11_SAMPLER_DESC *), as declared in d3d11.h.
type CreateSamplerState =
    unsafe extern "system" fn(*mut c_void, *const D3d11SamplerDesc, *mut *mut c_void) -> i32;
type GetSamplerDesc = unsafe extern "system" fn(*mut c_void, *mut D3d11SamplerDesc);

#[test]
fn d3d11_warp_sampler_state_create_get_desc() {
    let Some(d3d11) = Module::load(b"d3d11.dll\0") else {
        eprintln!("skipped: optional D3D11 runtime is unavailable");
        return;
    };
    let Some(create_device) = d3d11.proc(b"D3D11CreateDevice\0") else {
        eprintln!("skipped: D3D11CreateDevice entrypoint is unavailable");
        return;
    };
    // SAFETY: this export has the D3D11CreateDevice signature declared in d3d11.h.
    let create_device: D3d11CreateDevice = unsafe { transmute(create_device) };

    let mut device = ComPtr::null();
    // SAFETY: arguments match D3D11CreateDevice; a null adapter and WARP driver
    // type request a software device. This test does not need an immediate context.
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
            ptr::null_mut(),
            ptr::null_mut(),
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

    // Point filtering with clamp addressing uses the documented enum values.
    // MaxAnisotropy is unused for this non-anisotropic filter; WARP reports its
    // canonical zero value. The test observes the stable filter/address/
    // anisotropy/LOD fields returned by GetDesc.
    const SAMPLER_DESC: D3d11SamplerDesc = D3d11SamplerDesc {
        filter: D3D11_FILTER_MIN_MAG_MIP_POINT,
        address_u: D3D11_TEXTURE_ADDRESS_CLAMP,
        address_v: D3D11_TEXTURE_ADDRESS_CLAMP,
        address_w: D3D11_TEXTURE_ADDRESS_CLAMP,
        mip_lod_bias: 0.0,
        max_anisotropy: 0,
        comparison_func: 1, // D3D11_COMPARISON_NEVER
        border_color: [0.0, 0.0, 0.0, 0.0],
        min_lod: 0.25,
        max_lod: 8.0,
    };

    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    // ID3D11Device::CreateSamplerState is slot 23 in the d3d11.h vtable.
    let create_sampler_state: CreateSamplerState = unsafe { transmute(*device_vtable.add(23)) };
    let mut sampler = ComPtr::null();
    // SAFETY: `device` is a live ID3D11Device and the descriptor has the
    // D3D11_SAMPLER_DESC layout; the output guard owns any returned interface.
    let hr = unsafe { create_sampler_state(device.as_ptr(), &SAMPLER_DESC, sampler.as_mut_ptr()) };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateSamplerState failed: HRESULT {hr:#010x}"
    );
    assert!(
        !sampler.is_null(),
        "CreateSamplerState succeeded with a null ID3D11SamplerState"
    );

    let sampler_vtable = unsafe { *(sampler.as_ptr() as *mut *const *const c_void) };
    // ID3D11SamplerState inherits ID3D11DeviceChild: GetDevice=3,
    // GetPrivateData=4, SetPrivateData=5, SetPrivateDataInterface=6;
    // GetDesc is slot 7 in d3d11.h.
    let get_desc: GetSamplerDesc = unsafe { transmute(*sampler_vtable.add(7)) };
    let mut actual = SAMPLER_DESC;
    // SAFETY: `sampler` is a live ID3D11SamplerState and `actual` is writable
    // storage with the D3D11_SAMPLER_DESC layout required by GetDesc.
    unsafe {
        get_desc(sampler.as_ptr(), &mut actual);
    }

    assert_eq!(
        actual.filter, SAMPLER_DESC.filter,
        "GetDesc changed the sampler filter"
    );
    assert_eq!(
        actual.address_u, SAMPLER_DESC.address_u,
        "GetDesc changed AddressU"
    );
    assert_eq!(
        actual.address_v, SAMPLER_DESC.address_v,
        "GetDesc changed AddressV"
    );
    assert_eq!(
        actual.address_w, SAMPLER_DESC.address_w,
        "GetDesc changed AddressW"
    );
    assert_eq!(
        actual.max_anisotropy, SAMPLER_DESC.max_anisotropy,
        "GetDesc changed MaxAnisotropy"
    );
    assert_eq!(
        actual.min_lod, SAMPLER_DESC.min_lod,
        "GetDesc changed MinLOD"
    );
    assert_eq!(
        actual.max_lod, SAMPLER_DESC.max_lod,
        "GetDesc changed MaxLOD"
    );
}
