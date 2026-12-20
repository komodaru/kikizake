//! WinRT Direct3D 11 interop coverage using a WARP device and texture.
//!
//! The WinRT interop and D3D11 exports are resolved dynamically so systems
//! without the relevant optional runtime surface can report an explicit skip.

#![cfg(windows)]

use std::{
    ffi::c_void,
    mem::{transmute, transmute_copy},
    ptr,
};

type HResult = i32;

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// SDK IIDs: IDXGIDevice, IDXGISurface, ID3D11Device,
// ID3D11Texture2D, and IDirect3DDxgiInterfaceAccess.
const IID_IDXGI_DEVICE: Guid = Guid {
    data1: 0x54ec_77fa,
    data2: 0x1377,
    data3: 0x44e6,
    data4: [0x8c, 0x32, 0x88, 0xfd, 0x5f, 0x44, 0xc8, 0x4c],
};
const IID_IDXGI_SURFACE: Guid = Guid {
    data1: 0xcafc_b56c,
    data2: 0x6ac3,
    data3: 0x4889,
    data4: [0xbf, 0x47, 0x9e, 0x23, 0xbb, 0xd2, 0x60, 0xec],
};
const IID_ID3D11_DEVICE: Guid = Guid {
    data1: 0xdb6f_6ddb,
    data2: 0xac77,
    data3: 0x4e88,
    data4: [0x82, 0x53, 0x81, 0x9d, 0xf9, 0xbb, 0xf1, 0x40],
};
const IID_ID3D11_TEXTURE2D: Guid = Guid {
    data1: 0x6f15_aaf2,
    data2: 0xd208,
    data3: 0x4e89,
    data4: [0x9a, 0xb4, 0x48, 0x95, 0x35, 0xd3, 0x4f, 0x9c],
};
const IID_DIRECT3D_DXGI_INTERFACE_ACCESS: Guid = Guid {
    data1: 0xa9b3_d012,
    data2: 0x3df2,
    data3: 0x4ee3,
    data4: [0xb8, 0xd1, 0x86, 0x95, 0xf4, 0x57, 0xd3, 0xc1],
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &'static [u16], description: &str) -> Option<Self> {
        // SAFETY: `name` is a nul-terminated UTF-16 DLL name.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        if module.is_null() {
            eprintln!("skipped: {description} could not be loaded");
            None
        } else {
            Some(Self(module))
        }
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        // SAFETY: the module is live and `name` is a nul-terminated export name.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: this handle was returned by LoadLibraryW and is released once.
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

    fn is_null(&self) -> bool {
        self.0.is_null()
    }

    fn query_interface(&self, iid: &Guid) -> (HResult, Self) {
        type QueryInterface =
            unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
        let vtable = unsafe { *(self.0 as *mut *const *const c_void) };
        // IUnknown::QueryInterface is vtable slot 0.
        let query_interface: QueryInterface = unsafe { transmute(*vtable) };
        let mut result = Self::null();
        // SAFETY: this is a live COM interface, `iid` is a valid GUID, and result is writable.
        let hr = unsafe { query_interface(self.0, iid, result.as_mut_ptr()) };
        (hr, result)
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: every stored pointer is an owned COM interface reference.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

struct WinRtApartment {
    uninitialize: unsafe extern "system" fn(),
}

impl Drop for WinRtApartment {
    fn drop(&mut self) {
        // SAFETY: RoInitialize succeeded (S_OK or S_FALSE), so this balances its
        // corresponding initialization on the current thread.
        unsafe { (self.uninitialize)() };
    }
}

#[repr(C)]
struct DxgiSampleDesc {
    count: u32,
    quality: u32,
}

#[repr(C)]
struct DxgiSurfaceDesc {
    width: u32,
    height: u32,
    format: u32,
    sample_desc: DxgiSampleDesc,
}

#[repr(C)]
struct Texture2DDesc {
    width: u32,
    height: u32,
    mip_levels: u32,
    array_size: u32,
    format: u32,
    sample_desc: DxgiSampleDesc,
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
}

#[repr(C)]
struct Texture2DDescOut {
    width: u32,
    height: u32,
    mip_levels: u32,
    array_size: u32,
    format: u32,
    sample_desc: DxgiSampleDesc,
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
}

type RoInitialize = unsafe extern "system" fn(u32) -> HResult;
type RoUninitialize = unsafe extern "system" fn();
type D3D11CreateDevice = unsafe extern "system" fn(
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
) -> HResult;
type CreateDirect3D11DeviceFromDxgiDevice =
    unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
type CreateDirect3D11SurfaceFromDxgiSurface =
    unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
type CreateTexture2D = unsafe extern "system" fn(
    *mut c_void,
    *const Texture2DDesc,
    *const c_void,
    *mut *mut c_void,
) -> HResult;
type GetFeatureLevel = unsafe extern "system" fn(*mut c_void) -> u32;
type GetTexture2DDesc = unsafe extern "system" fn(*mut c_void, *mut Texture2DDescOut);
type GetDevice = unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
type GetSurfaceDesc = unsafe extern "system" fn(*mut c_void, *mut DxgiSurfaceDesc) -> HResult;
type GetInterface =
    unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;

fn resolve<T: Copy>(address: *mut c_void) -> T {
    assert_eq!(
        std::mem::size_of::<T>(),
        std::mem::size_of_val(&address),
        "resolved function pointer has an unexpected ABI size"
    );
    // SAFETY: callers use this only for the documented signature of a resolved export.
    unsafe { transmute_copy(&address) }
}

#[test]
fn winrt_d3d11_interop_wraps_warp_device_and_dxgi_surface() {
    const COMBASE_DLL: &[u16] = &[
        b'c' as u16,
        b'o' as u16,
        b'm' as u16,
        b'b' as u16,
        b'a' as u16,
        b's' as u16,
        b'e' as u16,
        b'.' as u16,
        b'd' as u16,
        b'l' as u16,
        b'l' as u16,
        0,
    ];
    const D3D11_DLL: &[u16] = &[
        b'd' as u16,
        b'3' as u16,
        b'd' as u16,
        b'1' as u16,
        b'1' as u16,
        b'.' as u16,
        b'd' as u16,
        b'l' as u16,
        b'l' as u16,
        0,
    ];
    const RO_INIT_MULTITHREADED: u32 = 1;
    const D3D_DRIVER_TYPE_WARP: i32 = 5;
    const D3D11_SDK_VERSION: u32 = 7;
    const D3D11_FORMAT_R8G8B8A8_UNORM: u32 = 28;

    let Some(combase) = Module::load(COMBASE_DLL, "combase.dll") else {
        return;
    };
    let (Some(ro_initialize), Some(ro_uninitialize)) = (
        combase.proc(b"RoInitialize\0"),
        combase.proc(b"RoUninitialize\0"),
    ) else {
        eprintln!("skipped: combase.dll does not expose RoInitialize/RoUninitialize");
        return;
    };
    let ro_initialize: RoInitialize = resolve(ro_initialize);
    let ro_uninitialize: RoUninitialize = resolve(ro_uninitialize);
    // RoInitialize returns S_OK (0) or S_FALSE (1) when this thread is initialized;
    // both require one matching RoUninitialize. A pre-existing incompatible apartment
    // is reported explicitly rather than pretending WinRT interop was exercised.
    let apartment_hr = unsafe { ro_initialize(RO_INIT_MULTITHREADED) };
    if apartment_hr < 0 {
        const RPC_E_CHANGED_MODE: HResult = 0x8001_0106u32 as i32;
        if apartment_hr == RPC_E_CHANGED_MODE {
            eprintln!(
                "skipped: RoInitialize(MTA) found an incompatible existing apartment \
                 (HRESULT {apartment_hr:#010x})"
            );
            return;
        }
        panic!("RoInitialize(MTA) failed: HRESULT {apartment_hr:#010x}");
    }
    let _apartment = WinRtApartment {
        uninitialize: ro_uninitialize,
    };

    let Some(d3d11) = Module::load(D3D11_DLL, "d3d11.dll") else {
        return;
    };
    let (Some(create_device), Some(wrap_device), Some(wrap_surface)) = (
        d3d11.proc(b"D3D11CreateDevice\0"),
        d3d11.proc(b"CreateDirect3D11DeviceFromDXGIDevice\0"),
        d3d11.proc(b"CreateDirect3D11SurfaceFromDXGISurface\0"),
    ) else {
        eprintln!("skipped: d3d11.dll is missing a required D3D11/WinRT interop export");
        return;
    };
    let create_device: D3D11CreateDevice = resolve(create_device);
    let wrap_device: CreateDirect3D11DeviceFromDxgiDevice = resolve(wrap_device);
    let wrap_surface: CreateDirect3D11SurfaceFromDxgiSurface = resolve(wrap_surface);

    let mut raw_device = ptr::null_mut();
    let mut raw_context = ptr::null_mut();
    let mut feature_level = 0;
    // SAFETY: parameters follow D3D11CreateDevice; null adapter selects WARP.
    let hr = unsafe {
        create_device(
            ptr::null_mut(),
            D3D_DRIVER_TYPE_WARP,
            ptr::null_mut(),
            0,
            ptr::null(),
            0,
            D3D11_SDK_VERSION,
            &mut raw_device,
            &mut feature_level,
            &mut raw_context,
        )
    };
    let device = ComPtr(raw_device);
    let context = ComPtr(raw_context);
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

    let (hr, dxgi_device) = device.query_interface(&IID_IDXGI_DEVICE);
    assert!(
        hr >= 0,
        "ID3D11Device::QueryInterface(IDXGIDevice) failed: HRESULT {hr:#010x}"
    );
    assert!(!dxgi_device.is_null(), "IDXGIDevice QI returned null");

    let mut raw_device_wrapper = ptr::null_mut();
    // SAFETY: dxgi_device is a live IDXGIDevice and the output slot is writable.
    let hr = unsafe { wrap_device(dxgi_device.0, &mut raw_device_wrapper) };
    let device_wrapper = ComPtr(raw_device_wrapper);
    assert!(
        hr >= 0,
        "CreateDirect3D11DeviceFromDXGIDevice failed: HRESULT {hr:#010x}"
    );
    assert!(!device_wrapper.is_null(), "device wrapper is null");

    let (hr, device_access) = device_wrapper.query_interface(&IID_DIRECT3D_DXGI_INTERFACE_ACCESS);
    assert!(
        hr >= 0,
        "device wrapper QI(IDirect3DDxgiInterfaceAccess) failed: HRESULT {hr:#010x}"
    );
    assert!(!device_access.is_null(), "device access interface is null");
    // IInspectable starts with IUnknown's 3 entries; GetInterface is slot 3.
    let access_vtable = unsafe { *(device_access.0 as *mut *const *const c_void) };
    let get_device_interface: GetInterface = unsafe { transmute(*access_vtable.add(3)) };
    let mut raw_unwrapped_device = ptr::null_mut();
    // SAFETY: exact SDK IID and GetInterface ABI; successful output is an owned COM reference.
    let hr = unsafe {
        get_device_interface(
            device_access.0,
            &IID_ID3D11_DEVICE,
            &mut raw_unwrapped_device,
        )
    };
    let unwrapped_device = ComPtr(raw_unwrapped_device);
    assert!(
        hr >= 0,
        "device wrapper GetInterface(ID3D11Device) failed: HRESULT {hr:#010x}"
    );
    assert!(!unwrapped_device.is_null(), "unwrapped device is null");
    let unwrapped_vtable = unsafe { *(unwrapped_device.0 as *mut *const *const c_void) };
    // ID3D11Device::GetFeatureLevel is slot 37.
    let get_feature_level: GetFeatureLevel = unsafe { transmute(*unwrapped_vtable.add(37)) };
    assert_eq!(
        unsafe { get_feature_level(unwrapped_device.0) },
        feature_level,
        "device wrapper returned a different device than the WARP source"
    );

    let desc = Texture2DDesc {
        width: 16,
        height: 8,
        mip_levels: 1,
        array_size: 1,
        format: D3D11_FORMAT_R8G8B8A8_UNORM,
        sample_desc: DxgiSampleDesc {
            count: 1,
            quality: 0,
        },
        usage: 0, // D3D11_USAGE_DEFAULT
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    // ID3D11Device::CreateTexture2D occupies vtable slot 5.
    let device_vtable = unsafe { *(device.0 as *mut *const *const c_void) };
    let create_texture2d: CreateTexture2D = unsafe { transmute(*device_vtable.add(5)) };
    let mut raw_texture = ptr::null_mut();
    // SAFETY: descriptor is a valid single-sample default 2D texture description.
    let hr = unsafe { create_texture2d(device.0, &desc, ptr::null(), &mut raw_texture) };
    let texture = ComPtr(raw_texture);
    assert!(
        hr >= 0,
        "ID3D11Device::CreateTexture2D failed: HRESULT {hr:#010x}"
    );
    assert!(!texture.is_null(), "CreateTexture2D returned null");

    let (hr, dxgi_surface) = texture.query_interface(&IID_IDXGI_SURFACE);
    assert!(
        hr >= 0,
        "ID3D11Texture2D::QueryInterface(IDXGISurface) failed: HRESULT {hr:#010x}"
    );
    assert!(!dxgi_surface.is_null(), "IDXGISurface QI returned null");

    // IDXGISurface inherits IDXGIDeviceSubObject::GetDevice. In dxgi.h this
    // follows IUnknown (3) and IDXGIObject (4), at vtable slot 7; its ABI is
    // HRESULT GetDevice(REFIID, void**).
    let surface_vtable = unsafe { *(dxgi_surface.0 as *mut *const *const c_void) };
    let get_dxgi_device: GetDevice = unsafe { transmute(*surface_vtable.add(7)) };
    let mut raw_surface_device = ptr::null_mut();
    // SAFETY: dxgi_surface is a live IDXGISurface and the exact requested IID/output ABI is used.
    let hr =
        unsafe { get_dxgi_device(dxgi_surface.0, &IID_ID3D11_DEVICE, &mut raw_surface_device) };
    let surface_device = ComPtr(raw_surface_device);
    assert!(
        hr >= 0,
        "IDXGISurface::GetDevice(ID3D11Device) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !surface_device.is_null(),
        "IDXGISurface::GetDevice succeeded with a null ID3D11Device"
    );
    let surface_device_vtable = unsafe { *(surface_device.0 as *mut *const *const c_void) };
    // ID3D11Device::GetFeatureLevel occupies vtable slot 37.
    let get_surface_device_feature_level: GetFeatureLevel =
        unsafe { transmute(*surface_device_vtable.add(37)) };
    assert_eq!(
        unsafe { get_surface_device_feature_level(surface_device.0) },
        feature_level,
        "IDXGISurface::GetDevice returned a device with a different feature level"
    );

    // IDXGISurface::GetDesc follows inherited IDXGIDeviceSubObject::GetDevice,
    // at slot 8; dxgi.h declares HRESULT GetDesc(DXGI_SURFACE_DESC*).
    let get_surface_desc: GetSurfaceDesc = unsafe { transmute(*surface_vtable.add(8)) };
    let mut surface_desc = DxgiSurfaceDesc {
        width: 0,
        height: 0,
        format: 0,
        sample_desc: DxgiSampleDesc {
            count: 0,
            quality: 0,
        },
    };
    // SAFETY: dxgi_surface is a live IDXGISurface and surface_desc matches the
    // DXGI_SURFACE_DESC C layout and is writable.
    let hr = unsafe { get_surface_desc(dxgi_surface.0, &mut surface_desc) };
    assert!(hr >= 0, "IDXGISurface::GetDesc failed: HRESULT {hr:#010x}");
    assert_eq!(surface_desc.width, desc.width);
    assert_eq!(surface_desc.height, desc.height);
    assert_eq!(surface_desc.format, desc.format);
    assert_eq!(surface_desc.sample_desc.count, desc.sample_desc.count);

    let mut raw_surface_wrapper = ptr::null_mut();
    // SAFETY: dxgi_surface is a live IDXGISurface and the output slot is writable.
    let hr = unsafe { wrap_surface(dxgi_surface.0, &mut raw_surface_wrapper) };
    let surface_wrapper = ComPtr(raw_surface_wrapper);
    assert!(
        hr >= 0,
        "CreateDirect3D11SurfaceFromDXGISurface failed: HRESULT {hr:#010x}"
    );
    assert!(!surface_wrapper.is_null(), "surface wrapper is null");

    let (hr, surface_access) = surface_wrapper.query_interface(&IID_DIRECT3D_DXGI_INTERFACE_ACCESS);
    assert!(
        hr >= 0,
        "surface wrapper QI(IDirect3DDxgiInterfaceAccess) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !surface_access.is_null(),
        "surface access interface is null"
    );
    let surface_access_vtable = unsafe { *(surface_access.0 as *mut *const *const c_void) };
    let get_surface_interface: GetInterface = unsafe { transmute(*surface_access_vtable.add(3)) };
    let mut raw_unwrapped_texture = ptr::null_mut();
    // SAFETY: exact SDK IID and GetInterface ABI; successful output is an owned COM reference.
    let hr = unsafe {
        get_surface_interface(
            surface_access.0,
            &IID_ID3D11_TEXTURE2D,
            &mut raw_unwrapped_texture,
        )
    };
    let unwrapped_texture = ComPtr(raw_unwrapped_texture);
    assert!(
        hr >= 0,
        "surface wrapper GetInterface(ID3D11Texture2D) failed: HRESULT {hr:#010x}"
    );
    assert!(!unwrapped_texture.is_null(), "unwrapped texture is null");

    // ID3D11Texture2D::GetDesc is slot 10 (IUnknown + DeviceChild + Resource methods).
    let texture_vtable = unsafe { *(unwrapped_texture.0 as *mut *const *const c_void) };
    let get_desc: GetTexture2DDesc = unsafe { transmute(*texture_vtable.add(10)) };
    let mut returned_desc = Texture2DDescOut {
        width: 0,
        height: 0,
        mip_levels: 0,
        array_size: 0,
        format: 0,
        sample_desc: DxgiSampleDesc {
            count: 0,
            quality: 0,
        },
        usage: 0,
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    // SAFETY: unwrapped_texture is ID3D11Texture2D and returned_desc is writable.
    unsafe { get_desc(unwrapped_texture.0, &mut returned_desc) };
    assert_eq!(returned_desc.width, desc.width);
    assert_eq!(returned_desc.height, desc.height);
    assert_eq!(returned_desc.format, desc.format);
    assert_eq!(returned_desc.sample_desc.count, desc.sample_desc.count);
}
