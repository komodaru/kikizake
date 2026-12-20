//! Native D3D10 Texture2D creation and inherited resource methods using WARP.
//!
//! The runtime is loaded dynamically. ABI declarations and vtable positions
//! in this test follow d3d10.h.

#![cfg(windows)]

use std::ffi::{c_char, c_void};
use std::mem::{offset_of, size_of, size_of_val, transmute_copy};
use std::ptr;

type HResult = i32;
type D3D10DriverType = i32;
type D3D10Usage = i32;
type DxgiFormat = i32;
type D3D10ResourceDimension = i32;

#[repr(C)]
struct DxgiSampleDesc {
    count: u32,
    quality: u32,
}

#[repr(C)]
struct D3D10Texture2DDesc {
    width: u32,
    height: u32,
    mip_levels: u32,
    array_size: u32,
    format: DxgiFormat,
    sample_desc: DxgiSampleDesc,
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

#[repr(C)]
union D3D10ShaderResourceViewUnion {
    // D3D10's largest SRV union members contain four UINT fields.
    layout: [u32; 4],
}

#[repr(C)]
struct D3D10ShaderResourceViewDesc {
    format: DxgiFormat,
    view_dimension: i32,
    dimension: D3D10ShaderResourceViewUnion,
}

// d3d10.h / dxgitype.h layout checks for D3D10_TEXTURE2D_DESC,
// D3D10_SUBRESOURCE_DATA, D3D10_SHADER_RESOURCE_VIEW_DESC, and DXGI_SAMPLE_DESC.
const _: () = {
    assert!(size_of::<DxgiSampleDesc>() == 8);
    assert!(offset_of!(DxgiSampleDesc, count) == 0);
    assert!(offset_of!(DxgiSampleDesc, quality) == 4);
    assert!(size_of::<D3D10Texture2DDesc>() == 44);
    assert!(offset_of!(D3D10Texture2DDesc, width) == 0);
    assert!(offset_of!(D3D10Texture2DDesc, height) == 4);
    assert!(offset_of!(D3D10Texture2DDesc, mip_levels) == 8);
    assert!(offset_of!(D3D10Texture2DDesc, array_size) == 12);
    assert!(offset_of!(D3D10Texture2DDesc, format) == 16);
    assert!(offset_of!(D3D10Texture2DDesc, sample_desc) == 20);
    assert!(offset_of!(D3D10Texture2DDesc, usage) == 28);
    assert!(offset_of!(D3D10Texture2DDesc, bind_flags) == 32);
    assert!(offset_of!(D3D10Texture2DDesc, cpu_access_flags) == 36);
    assert!(offset_of!(D3D10Texture2DDesc, misc_flags) == 40);
    assert!(size_of::<D3D10SubresourceData>() == size_of::<*const c_void>() + 8);
    assert!(offset_of!(D3D10SubresourceData, sys_mem) == 0);
    assert!(offset_of!(D3D10SubresourceData, sys_mem_pitch) == size_of::<*const c_void>());
    assert!(
        offset_of!(D3D10SubresourceData, sys_mem_slice_pitch) == size_of::<*const c_void>() + 4
    );
    assert!(size_of::<D3D10ShaderResourceViewUnion>() == 16);
    assert!(offset_of!(D3D10ShaderResourceViewDesc, format) == 0);
    assert!(offset_of!(D3D10ShaderResourceViewDesc, view_dimension) == 4);
    assert!(offset_of!(D3D10ShaderResourceViewDesc, dimension) == 8);
    assert!(size_of::<D3D10ShaderResourceViewDesc>() == 24);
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

// d3d10.h: ID3D10Device::CreateTexture2D, vtable slot 73.
type CreateTexture2D = unsafe extern "system" fn(
    *mut ComObject,
    *const D3D10Texture2DDesc,
    *const D3D10SubresourceData,
    *mut *mut ComObject,
) -> HResult;
// d3d10.h: HRESULT ID3D10Device::CreateShaderResourceView(
//   ID3D10Resource *, const D3D10_SHADER_RESOURCE_VIEW_DESC *,
//   ID3D10ShaderResourceView **), vtable slot 75.
type CreateShaderResourceView = unsafe extern "system" fn(
    *mut ComObject,
    *mut ComObject,
    *const D3D10ShaderResourceViewDesc,
    *mut *mut ComObject,
) -> HResult;

type GetDevice = unsafe extern "system" fn(*mut ComObject, *mut *mut ComObject);
type GetResourceType = unsafe extern "system" fn(*mut ComObject, *mut D3D10ResourceDimension);
type GetTexture2DDesc = unsafe extern "system" fn(*mut ComObject, *mut D3D10Texture2DDesc);
// d3d10.h: void ID3D10View::GetResource(ID3D10Resource **), vtable slot 7.
type GetResource = unsafe extern "system" fn(*mut ComObject, *mut *mut ComObject);

// ID3D10DeviceVtbl slots 73-75 are CreateTexture2D, CreateTexture3D, and
// CreateShaderResourceView respectively.
#[repr(C)]
struct D3D10DeviceVTable {
    methods_before_create_texture2d: [*const c_void; 73],
    create_texture2d: CreateTexture2D,
    create_texture3d: *const c_void,
    create_shader_resource_view: CreateShaderResourceView,
}

// ID3D10Texture2D inherits IUnknown (0..=2), ID3D10DeviceChild (3..=6),
// and ID3D10Resource (7..=9), then declares Map=10, Unmap=11, GetDesc=12.
#[repr(C)]
struct D3D10Texture2DVTable {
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
    map: *const c_void,
    unmap: *const c_void,
    get_desc: GetTexture2DDesc,
}

// ID3D10View inherits ID3D10DeviceChild (slots 0..=6), then declares
// GetResource at slot 7.
#[repr(C)]
struct D3D10ViewVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: Release,
    get_device: GetDevice,
    get_private_data: *const c_void,
    set_private_data: *const c_void,
    set_private_data_interface: *const c_void,
    get_resource: GetResource,
}

const _: () = {
    assert!(offset_of!(D3D10DeviceVTable, create_texture2d) == 73 * size_of::<*const c_void>());
    assert!(
        offset_of!(D3D10DeviceVTable, create_shader_resource_view)
            == 75 * size_of::<*const c_void>()
    );
    assert!(offset_of!(D3D10Texture2DVTable, get_device) == 3 * size_of::<*const c_void>());
    assert!(offset_of!(D3D10Texture2DVTable, get_type) == 7 * size_of::<*const c_void>());
    assert!(offset_of!(D3D10Texture2DVTable, map) == 10 * size_of::<*const c_void>());
    assert!(offset_of!(D3D10Texture2DVTable, unmap) == 11 * size_of::<*const c_void>());
    assert!(offset_of!(D3D10Texture2DVTable, get_desc) == 12 * size_of::<*const c_void>());
    assert!(offset_of!(D3D10ViewVTable, get_resource) == 7 * size_of::<*const c_void>());
};

struct Library(*mut c_void);

impl Library {
    fn load() -> Result<Self, u32> {
        let name: Vec<u16> = "d3d10.dll".encode_utf16().chain(Some(0)).collect();
        // SAFETY: name is a nul-terminated UTF-16 system DLL name.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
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
            assert_eq!(size_of::<D3D10CreateDevice>(), size_of_val(&address));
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
const D3D10_RESOURCE_DIMENSION_TEXTURE2D: D3D10ResourceDimension = 3;
const D3D10_BIND_SHADER_RESOURCE: u32 = 0x8;

#[test]
fn d3d10_warp_texture2d_create_desc_device_and_resource_type() {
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

    // ID3D10Device::CreateTexture2D is vtable slot 73.
    let device_vtable = unsafe { &*((*device.0).vtable.cast::<D3D10DeviceVTable>()) };
    let desc = D3D10Texture2DDesc {
        width: 8,
        height: 4,
        mip_levels: 1,
        array_size: 1,
        format: DXGI_FORMAT_R8G8B8A8_UNORM,
        sample_desc: DxgiSampleDesc {
            count: 1,
            quality: 0,
        },
        usage: D3D10_USAGE_DEFAULT,
        bind_flags: D3D10_BIND_SHADER_RESOURCE,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let mut texture = ComGuard::null();
    // SAFETY: desc has the exact d3d10.h layout; default-usage textures need
    // no initial data; output owns the returned COM reference.
    let create_hr = unsafe {
        (device_vtable.create_texture2d)(device.0, &desc, ptr::null(), texture.as_mut_ptr())
    };
    assert!(
        create_hr >= 0,
        "ID3D10Device::CreateTexture2D failed: HRESULT {create_hr:#010x}"
    );
    assert!(
        !texture.0.is_null(),
        "CreateTexture2D succeeded with a null ID3D10Texture2D"
    );

    let texture_vtable = unsafe { &*((*texture.0).vtable.cast::<D3D10Texture2DVTable>()) };
    let mut actual_desc = D3D10Texture2DDesc {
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
    // SAFETY: actual_desc is writable and has the exact D3D10_TEXTURE2D_DESC layout.
    unsafe { (texture_vtable.get_desc)(texture.0, &mut actual_desc) };
    assert_eq!(actual_desc.width, desc.width, "Texture2D width mismatch");
    assert_eq!(actual_desc.height, desc.height, "Texture2D height mismatch");
    assert_eq!(
        actual_desc.mip_levels, desc.mip_levels,
        "Texture2D mip count mismatch"
    );
    assert_eq!(
        actual_desc.array_size, desc.array_size,
        "Texture2D array size mismatch"
    );
    assert_eq!(actual_desc.format, desc.format, "Texture2D format mismatch");
    assert_eq!(
        actual_desc.sample_desc.count, desc.sample_desc.count,
        "Texture2D sample count mismatch"
    );
    assert_eq!(
        actual_desc.sample_desc.quality, desc.sample_desc.quality,
        "Texture2D sample quality mismatch"
    );
    assert_eq!(actual_desc.usage, desc.usage, "Texture2D usage mismatch");
    assert_eq!(
        actual_desc.bind_flags, desc.bind_flags,
        "Texture2D bind flags mismatch"
    );
    assert_eq!(
        actual_desc.cpu_access_flags, desc.cpu_access_flags,
        "Texture2D CPU access flags mismatch"
    );
    assert_eq!(
        actual_desc.misc_flags, desc.misc_flags,
        "Texture2D misc flags mismatch"
    );

    let mut owning_device = ComGuard::null();
    // SAFETY: GetDevice is ID3D10DeviceChild slot 3; the returned interface
    // carries an owned COM reference and is guarded.
    unsafe { (texture_vtable.get_device)(texture.0, owning_device.as_mut_ptr()) };
    assert!(
        !owning_device.0.is_null(),
        "ID3D10DeviceChild::GetDevice returned a null owning device"
    );
    assert_eq!(
        owning_device.0, device.0,
        "Texture2D::GetDevice returned a different device"
    );

    let mut resource_type: D3D10ResourceDimension = 0;
    // SAFETY: GetType is ID3D10Resource slot 7 and resource_type is writable.
    unsafe { (texture_vtable.get_type)(texture.0, &mut resource_type) };
    assert_eq!(
        resource_type, D3D10_RESOURCE_DIMENSION_TEXTURE2D,
        "ID3D10Resource::GetType did not report TEXTURE2D"
    );

    let mut shader_resource_view = ComGuard::null();
    // SAFETY: the texture has D3D10_BIND_SHADER_RESOURCE; a null view descriptor
    // requests the default view as permitted by ID3D10Device::CreateShaderResourceView.
    let create_view_hr = unsafe {
        (device_vtable.create_shader_resource_view)(
            device.0,
            texture.0,
            ptr::null(),
            shader_resource_view.as_mut_ptr(),
        )
    };
    assert!(
        create_view_hr >= 0,
        "ID3D10Device::CreateShaderResourceView failed: HRESULT {create_view_hr:#010x}"
    );
    assert!(
        !shader_resource_view.0.is_null(),
        "CreateShaderResourceView succeeded with a null view"
    );

    let view_vtable = unsafe { &*((*shader_resource_view.0).vtable.cast::<D3D10ViewVTable>()) };
    let mut viewed_resource = ComGuard::null();
    // SAFETY: ID3D10View::GetResource is slot 7 and returns an owned resource
    // reference, which viewed_resource releases on scope exit.
    unsafe { (view_vtable.get_resource)(shader_resource_view.0, viewed_resource.as_mut_ptr()) };
    assert!(
        !viewed_resource.0.is_null(),
        "ID3D10View::GetResource returned a null resource"
    );
    assert_eq!(
        viewed_resource.0, texture.0,
        "ID3D10View::GetResource returned a different resource"
    );
}
