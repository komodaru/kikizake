//! Native D3D10 Texture1D creation and inherited resource methods using WARP.
//!
//! The runtime is loaded dynamically. ABI declarations and vtable positions
//! in this test follow d3d10.h.

#![cfg(windows)]

use std::ffi::{c_char, c_void};
use std::mem::{offset_of, size_of, transmute_copy};
use std::ptr;

type HResult = i32;
type D3D10DriverType = i32;
type D3D10Usage = i32;
type DxgiFormat = i32;
type D3D10ResourceDimension = i32;
type D3D10Map = i32;

#[repr(C)]
struct D3D10Texture1DDesc {
    width: u32,
    mip_levels: u32,
    array_size: u32,
    format: DxgiFormat,
    usage: D3D10Usage,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
}

#[repr(C)]
struct D3D10SubresourceData {
    sys_mem: *const c_void,
    sys_mem_pitch: u32,
    sys_mem_slice_pitch: u32,
}

// D3D10_TEXTURE1D_DESC and D3D10_SUBRESOURCE_DATA field order, size, and
// offsets as declared in d3d10.h. These checks also catch pointer-width ABI
// differences for SUBRESOURCE_DATA.
const _: () = {
    assert!(size_of::<D3D10Texture1DDesc>() == 32);
    assert!(offset_of!(D3D10Texture1DDesc, width) == 0);
    assert!(offset_of!(D3D10Texture1DDesc, mip_levels) == 4);
    assert!(offset_of!(D3D10Texture1DDesc, array_size) == 8);
    assert!(offset_of!(D3D10Texture1DDesc, format) == 12);
    assert!(offset_of!(D3D10Texture1DDesc, usage) == 16);
    assert!(offset_of!(D3D10Texture1DDesc, bind_flags) == 20);
    assert!(offset_of!(D3D10Texture1DDesc, cpu_access_flags) == 24);
    assert!(offset_of!(D3D10Texture1DDesc, misc_flags) == 28);
    assert!(size_of::<D3D10SubresourceData>() == size_of::<*const c_void>() + 8);
    assert!(offset_of!(D3D10SubresourceData, sys_mem) == 0);
    assert!(offset_of!(D3D10SubresourceData, sys_mem_pitch) == size_of::<*const c_void>());
    assert!(
        offset_of!(D3D10SubresourceData, sys_mem_slice_pitch) == size_of::<*const c_void>() + 4
    );
};

#[repr(C)]
struct ComObject {
    vtable: *const *const c_void,
}

type Release = unsafe extern "system" fn(*mut ComObject) -> u32;

/// Owns one COM interface reference and releases it at scope exit.
struct ComGuard(*mut ComObject);

impl ComGuard {
    fn null() -> Self {
        Self(ptr::null_mut())
    }

    fn as_mut_ptr(&mut self) -> *mut *mut ComObject {
        &mut self.0
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this guard owns a live COM interface. IUnknown::Release
            // is slot 2 for all D3D10 interfaces.
            unsafe {
                let release: Release = transmute_copy(&*(*self.0).vtable.add(2));
                release(self.0);
            }
        }
    }
}

// d3d10.h: HRESULT WINAPI D3D10CreateDevice(
//   IDXGIAdapter *, D3D10_DRIVER_TYPE, HMODULE, UINT, UINT, ID3D10Device **).
type D3D10CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    D3D10DriverType,
    *mut c_void,
    u32,
    u32,
    *mut *mut ComObject,
) -> HResult;

// d3d10.h: ID3D10Device::CreateTexture1D, vtable slot 72.
type CreateTexture1D = unsafe extern "system" fn(
    *mut ComObject,
    *const D3D10Texture1DDesc,
    *const D3D10SubresourceData,
    *mut *mut ComObject,
) -> HResult;

type GetDevice = unsafe extern "system" fn(*mut ComObject, *mut *mut ComObject);
type GetResourceType = unsafe extern "system" fn(*mut ComObject, *mut D3D10ResourceDimension);
type Texture1DMap =
    unsafe extern "system" fn(*mut ComObject, u32, D3D10Map, u32, *mut *mut c_void) -> HResult;
type Texture1DUnmap = unsafe extern "system" fn(*mut ComObject, u32);
type GetTexture1DDesc = unsafe extern "system" fn(*mut ComObject, *mut D3D10Texture1DDesc);

// ID3D10DeviceVtbl has 72 entries before CreateTexture1D (including
// IUnknown); retaining them as pointer-sized entries preserves slot 72.
#[repr(C)]
struct D3D10DeviceVTable {
    methods_before_create_texture1d: [*const c_void; 72],
    create_texture1d: CreateTexture1D,
}

// ID3D10Texture1D inherits IUnknown (0..=2), ID3D10DeviceChild (3..=6),
// and ID3D10Resource (7..=9), then declares Map=10, Unmap=11, GetDesc=12.
#[repr(C)]
struct D3D10Texture1DVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: Release,
    get_device: GetDevice,
    get_private_data: *const c_void,
    set_private_data: *const c_void,
    set_private_data_interface: *const c_void,
    get_type: GetResourceType,
    set_eviction_priority: *const c_void,
    get_eviction_priority: *const c_void,
    map: Texture1DMap,
    unmap: Texture1DUnmap,
    get_desc: GetTexture1DDesc,
}

const _: () = {
    assert!(offset_of!(D3D10DeviceVTable, create_texture1d) == 72 * size_of::<*const c_void>());
    assert!(offset_of!(D3D10Texture1DVTable, get_device) == 3 * size_of::<*const c_void>());
    assert!(offset_of!(D3D10Texture1DVTable, get_type) == 7 * size_of::<*const c_void>());
    assert!(offset_of!(D3D10Texture1DVTable, map) == 10 * size_of::<*const c_void>());
    assert!(offset_of!(D3D10Texture1DVTable, unmap) == 11 * size_of::<*const c_void>());
    assert!(offset_of!(D3D10Texture1DVTable, get_desc) == 12 * size_of::<*const c_void>());
};

struct Library(*mut c_void);

impl Library {
    fn load() -> Result<Self, u32> {
        // SAFETY: this is a nul-terminated UTF-16 system DLL name.
        let module =
            unsafe { LoadLibraryW("d3d10.dll\0".encode_utf16().collect::<Vec<_>>().as_ptr()) };
        if module.is_null() {
            // SAFETY: reports the LoadLibraryW failure immediately above.
            Err(unsafe { GetLastError() })
        } else {
            Ok(Self(module))
        }
    }

    fn create_device(&self) -> Result<D3D10CreateDevice, u32> {
        // SAFETY: module is live; the export name is NUL-terminated ASCII.
        let address = unsafe { GetProcAddress(self.0, c"D3D10CreateDevice".as_ptr()) };
        if address.is_null() {
            // SAFETY: reports the GetProcAddress failure immediately above.
            Err(unsafe { GetLastError() })
        } else {
            assert_eq!(
                size_of::<D3D10CreateDevice>(),
                std::mem::size_of_val(&address)
            );
            // SAFETY: this export has the documented D3D10CreateDevice signature.
            Ok(unsafe { transmute_copy(&address) })
        }
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: this module handle was returned by LoadLibraryW and is released once.
        unsafe { FreeLibrary(self.0) };
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn GetLastError() -> u32;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

const D3D10_DRIVER_TYPE_WARP: D3D10DriverType = 5;
const D3D10_SDK_VERSION: u32 = 29;
const D3D10_USAGE_DEFAULT: D3D10Usage = 0;
const DXGI_FORMAT_R8G8B8A8_UNORM: DxgiFormat = 28;
const D3D10_RESOURCE_DIMENSION_TEXTURE1D: D3D10ResourceDimension = 2;

#[test]
fn d3d10_warp_texture1d_create_desc_device_and_resource_type() {
    let library = match Library::load() {
        Ok(library) => library,
        Err(error) => {
            eprintln!("skip: LoadLibraryW(d3d10.dll) failed with Win32 error {error}");
            return;
        }
    };
    let create_device = match library.create_device() {
        Ok(create_device) => create_device,
        Err(error) => {
            eprintln!("skip: GetProcAddress(D3D10CreateDevice) failed with Win32 error {error}");
            return;
        }
    };

    let mut device = ComGuard::null();
    // SAFETY: null adapter/software select WARP; arguments and output match
    // D3D10CreateDevice in d3d10.h. `device` owns any returned interface.
    let device_hr = unsafe {
        create_device(
            ptr::null_mut(),
            D3D10_DRIVER_TYPE_WARP,
            ptr::null_mut(),
            0,
            D3D10_SDK_VERSION,
            device.as_mut_ptr(),
        )
    };
    if device_hr < 0 {
        const DXGI_ERROR_UNSUPPORTED: u32 = 0x887a_0004;
        const E_INVALIDARG: u32 = 0x8007_0057;
        assert!(
            device.0.is_null(),
            "failed D3D10CreateDevice returned a non-null device ({device_hr:#010x})"
        );
        let hr = device_hr as u32;
        if hr == DXGI_ERROR_UNSUPPORTED || hr == E_INVALIDARG {
            eprintln!("skip: D3D10CreateDevice(WARP) is unsupported ({hr:#010x})");
            return;
        }
        panic!("D3D10CreateDevice(WARP) failed with HRESULT {hr:#010x}");
    }
    assert!(
        !device.0.is_null(),
        "D3D10CreateDevice succeeded with a null device"
    );

    let device_vtable = unsafe { &*((*device.0).vtable.cast::<D3D10DeviceVTable>()) };
    let desc = D3D10Texture1DDesc {
        width: 17,
        mip_levels: 1,
        array_size: 1,
        format: DXGI_FORMAT_R8G8B8A8_UNORM,
        usage: D3D10_USAGE_DEFAULT,
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let mut texture = ComGuard::null();
    // SAFETY: descriptor has the d3d10.h layout, default-usage texture needs
    // no initial data, and output is a writable COM pointer.
    let create_hr = unsafe {
        (device_vtable.create_texture1d)(device.0, &desc, ptr::null(), texture.as_mut_ptr())
    };
    assert!(
        create_hr >= 0,
        "ID3D10Device::CreateTexture1D failed: HRESULT {create_hr:#010x}"
    );
    assert!(
        !texture.0.is_null(),
        "CreateTexture1D succeeded with a null ID3D10Texture1D"
    );

    let texture_vtable = unsafe { &*((*texture.0).vtable.cast::<D3D10Texture1DVTable>()) };
    let mut actual_desc = D3D10Texture1DDesc {
        width: 0,
        mip_levels: 0,
        array_size: 0,
        format: 0,
        usage: 0,
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    // SAFETY: actual_desc is writable and has the exact D3D10_TEXTURE1D_DESC layout.
    unsafe { (texture_vtable.get_desc)(texture.0, &mut actual_desc) };
    assert_eq!(actual_desc.width, desc.width, "Texture1D width mismatch");
    assert_eq!(actual_desc.format, desc.format, "Texture1D format mismatch");
    assert_eq!(
        actual_desc.mip_levels, desc.mip_levels,
        "Texture1D mip count mismatch"
    );
    assert_eq!(
        actual_desc.array_size, desc.array_size,
        "Texture1D array size mismatch"
    );
    assert_eq!(
        actual_desc.usage, D3D10_USAGE_DEFAULT,
        "Texture1D usage mismatch"
    );

    let mut owning_device = ComGuard::null();
    // SAFETY: GetDevice is ID3D10DeviceChild slot 3; the returned interface
    // carries an owned COM reference and is held by `owning_device`.
    unsafe { (texture_vtable.get_device)(texture.0, owning_device.as_mut_ptr()) };
    assert!(
        !owning_device.0.is_null(),
        "ID3D10DeviceChild::GetDevice returned a null owning device"
    );
    assert_eq!(
        owning_device.0, device.0,
        "Texture1D::GetDevice returned a different device"
    );

    let mut resource_type: D3D10ResourceDimension = 0;
    // SAFETY: GetType is ID3D10Resource slot 7 and resource_type is writable.
    unsafe { (texture_vtable.get_type)(texture.0, &mut resource_type) };
    assert_eq!(
        resource_type, D3D10_RESOURCE_DIMENSION_TEXTURE1D,
        "ID3D10Resource::GetType did not report TEXTURE1D"
    );
}
