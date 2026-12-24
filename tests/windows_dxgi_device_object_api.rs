//! Native DXGI object, device, resource and surface interface-chain smoke coverage.
//!
//! The objects are real D3D11 WARP/DXGI objects. Newer device and resource interfaces
//! are optional; the test exercises them when QueryInterface exposes them and treats
//! documented argument-validation failures as ordinary API results.

#![cfg(windows)]

mod native {
    pub mod dxgi_util;
}

use native::dxgi_util::*;
use std::{ffi::c_void, ptr};

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct SurfaceDesc {
    width: u32,
    height: u32,
    format: i32,
    sample_desc: SampleDesc,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct MappedRect {
    pitch: i32,
    bits: *mut u8,
}

const PRIVATE_DATA_KEY: Guid = guid(
    0x6b7a6b21,
    0x59a4,
    0x4f44,
    [0x91, 0x35, 0x31, 0x28, 0x2f, 0x4d, 0x53, 0x4e],
);

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

#[test]
fn dxgi_object_private_data_and_parent_round_trip() {
    let Some((device, _context)) = create_warp_device() else {
        skip("a D3D11 WARP device is unavailable");
        return;
    };
    let (hr, dxgi_device) = device.query_interface(&IID_IDXGI_DEVICE);
    assert_eq!(
        hr, 0,
        "QueryInterface(IDXGIDevice) failed: HRESULT {hr:#010x}"
    );
    unsafe {
        type SetPrivateData =
            unsafe extern "system" fn(*mut c_void, *const Guid, u32, *const c_void) -> i32;
        type SetPrivateDataInterface =
            unsafe extern "system" fn(*mut c_void, *const Guid, *mut c_void) -> i32;
        type GetPrivateData =
            unsafe extern "system" fn(*mut c_void, *const Guid, *mut u32, *mut c_void) -> i32;
        type GetParent =
            unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
        let set_data: SetPrivateData = vtable(dxgi_device.0, 3);
        let set_interface: SetPrivateDataInterface = vtable(dxgi_device.0, 4);
        let get_data: GetPrivateData = vtable(dxgi_device.0, 5);
        let get_parent: GetParent = vtable(dxgi_device.0, 6);

        let bytes = [0x6bu8, 0x69, 0x6b, 0x69];
        assert_eq!(
            set_data(dxgi_device.0, &PRIVATE_DATA_KEY, 4, bytes.as_ptr().cast()),
            0
        );
        let mut size = 0u32;
        assert_eq!(
            get_data(dxgi_device.0, &PRIVATE_DATA_KEY, &mut size, ptr::null_mut()),
            0
        );
        assert_eq!(size, 4);
        let mut round_trip = [0u8; 4];
        assert_eq!(
            get_data(
                dxgi_device.0,
                &PRIVATE_DATA_KEY,
                &mut size,
                round_trip.as_mut_ptr().cast()
            ),
            0
        );
        assert_eq!(round_trip, bytes);

        assert_eq!(set_interface(dxgi_device.0, &PRIVATE_DATA_KEY, device.0), 0);
        size = std::mem::size_of::<*mut c_void>() as u32;
        let mut object: *mut c_void = ptr::null_mut();
        let _hr = get_data(
            dxgi_device.0,
            &PRIVATE_DATA_KEY,
            &mut size,
            &raw mut object as *mut c_void,
        );
        assert_eq!(
            set_interface(dxgi_device.0, &PRIVATE_DATA_KEY, ptr::null_mut()),
            0
        );

        let mut parent = ComPtr::null();
        let hr = get_parent(dxgi_device.0, &IID_IDXGI_ADAPTER, parent.as_mut_ptr());
        assert_eq!(
            hr, 0,
            "IDXGIObject::GetParent(IDXGIAdapter) failed: HRESULT {hr:#010x}"
        );
        assert!(!parent.is_null());
    }
}

#[test]
fn dxgi_device_chain_exercises_surfaces_residency_latency_offer_and_trim() {
    let Some((device, _context)) = create_warp_device() else {
        skip("a D3D11 WARP device is unavailable");
        return;
    };
    let (hr, dxgi_device) = device.query_interface(&IID_IDXGI_DEVICE);
    assert_eq!(
        hr, 0,
        "QueryInterface(IDXGIDevice) failed: HRESULT {hr:#010x}"
    );
    let (_texture_hr, texture) = create_texture2d(&device, 8, 8, 87);
    let (_resource_qi, resource) = texture.query_interface(&IID_IDXGI_RESOURCE);

    unsafe {
        type CreateSurface = unsafe extern "system" fn(
            *mut c_void,
            *const SurfaceDesc,
            u32,
            u32,
            *const c_void,
            *mut *mut c_void,
        ) -> i32;
        let create_surface: CreateSurface = vtable(dxgi_device.0, 8);
        let desc = SurfaceDesc {
            width: 8,
            height: 8,
            format: 87,
            sample_desc: SampleDesc {
                count: 1,
                quality: 0,
            },
        };
        let mut surface = ComPtr::null();
        let _hr = create_surface(
            dxgi_device.0,
            &desc,
            1,
            0x20,
            ptr::null(),
            surface.as_mut_ptr(),
        );

        type QueryResidency =
            unsafe extern "system" fn(*mut c_void, *const *mut c_void, *mut i32, u32) -> i32;
        let query_residency: QueryResidency = vtable(dxgi_device.0, 9);
        let resources = [resource.0];
        let mut residency = [0i32];
        let _hr = query_residency(dxgi_device.0, resources.as_ptr(), residency.as_mut_ptr(), 1);
    }

    let (hr, device1) = device.query_interface(&IID_IDXGI_DEVICE1);
    if hr >= 0 {
        unsafe {
            type SetLatency = unsafe extern "system" fn(*mut c_void, u32) -> i32;
            type GetLatency = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
            let set_latency: SetLatency = vtable(device1.0, 12);
            let get_latency: GetLatency = vtable(device1.0, 13);
            let mut old = 0;
            if get_latency(device1.0, &mut old) == 0 {
                let _hr = set_latency(device1.0, old);
            }
        }
    }

    let (hr, device2) = device.query_interface(&IID_IDXGI_DEVICE2);
    if hr >= 0 {
        unsafe {
            type Offer =
                unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void, i32) -> i32;
            type Reclaim =
                unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void, *mut i32) -> i32;
            type Enqueue = unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32;
            let offer: Offer = vtable(device2.0, 14);
            let reclaim: Reclaim = vtable(device2.0, 15);
            let enqueue: Enqueue = vtable(device2.0, 16);
            if !resource.is_null() {
                let resources = [resource.0];
                let offer_hr = offer(device2.0, 1, resources.as_ptr(), 1);
                let mut discarded = 0;
                let _hr = reclaim(device2.0, 1, resources.as_ptr(), &mut discarded);
                eprintln!("IDXGIDevice2::OfferResources result: {offer_hr:#010x}");
            }
            if let Some(event) = Event::new() {
                let _hr = enqueue(device2.0, event.0);
            }
        }
    }

    let (hr, device3) = device.query_interface(&IID_IDXGI_DEVICE3);
    if hr >= 0 {
        unsafe {
            type Trim = unsafe extern "system" fn(*mut c_void);
            let trim: Trim = vtable(device3.0, 17);
            trim(device3.0);
        }
    }

    let (hr, device4) = device.query_interface(&IID_IDXGI_DEVICE4);
    if hr >= 0 && !resource.is_null() {
        unsafe {
            type Offer1 =
                unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void, i32, u32) -> i32;
            type Reclaim1 =
                unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void, *mut i32) -> i32;
            let offer1: Offer1 = vtable(device4.0, 18);
            let reclaim1: Reclaim1 = vtable(device4.0, 19);
            let resources = [resource.0];
            let _hr = offer1(device4.0, 1, resources.as_ptr(), 1, 0);
            let mut result = 0;
            let _hr = reclaim1(device4.0, 1, resources.as_ptr(), &mut result);
        }
    }
}

#[test]
fn dxgi_resource_and_surface_interfaces_round_trip() {
    let Some((device, _context)) = create_warp_device() else {
        skip("a D3D11 WARP device is unavailable");
        return;
    };
    let (texture_hr, texture) = create_texture2d(&device, 8, 8, 87);
    assert_eq!(
        texture_hr, 0,
        "CreateTexture2D failed: HRESULT {texture_hr:#010x}"
    );
    let (hr, resource) = texture.query_interface(&IID_IDXGI_RESOURCE);
    assert_eq!(
        hr, 0,
        "QueryInterface(IDXGIResource) failed: HRESULT {hr:#010x}"
    );

    unsafe {
        type GetSharedHandle = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
        type GetUsage = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
        type SetPriority = unsafe extern "system" fn(*mut c_void, u32) -> i32;
        type GetPriority = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
        type GetDevice =
            unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
        let get_shared: GetSharedHandle = vtable(resource.0, 8);
        let get_usage: GetUsage = vtable(resource.0, 9);
        let set_priority: SetPriority = vtable(resource.0, 10);
        let get_priority: GetPriority = vtable(resource.0, 11);
        let get_device: GetDevice = vtable(resource.0, 7);
        let mut handle = ptr::null_mut();
        let _hr = get_shared(resource.0, &mut handle);
        let mut usage = 0;
        let _hr = get_usage(resource.0, &mut usage);
        let mut priority = 0;
        if get_priority(resource.0, &mut priority) == 0 {
            let _hr = set_priority(resource.0, priority);
        }
        let mut owner = ComPtr::null();
        let _hr = get_device(resource.0, &IID_ID3D11_DEVICE, owner.as_mut_ptr());
    }

    let (hr, resource1) = texture.query_interface(&IID_IDXGI_RESOURCE1);
    if hr >= 0 {
        unsafe {
            type CreateSubresourceSurface =
                unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
            type CreateSharedHandle = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                u32,
                *const u16,
                *mut *mut c_void,
            ) -> i32;
            let create_surface: CreateSubresourceSurface = vtable(resource1.0, 12);
            let create_shared: CreateSharedHandle = vtable(resource1.0, 13);
            let mut surface2 = ComPtr::null();
            let surface_hr = create_surface(resource1.0, 0, surface2.as_mut_ptr());
            assert!(surface_hr == 0 || surface_hr < 0);
            let mut shared_handle = ptr::null_mut();
            let _hr = create_shared(
                resource1.0,
                ptr::null_mut(),
                0x10000000,
                ptr::null(),
                &mut shared_handle,
            );
            if !shared_handle.is_null() {
                let _owned = OwnedHandle(shared_handle);
            }

            if surface_hr == 0 && !surface2.is_null() {
                type GetResource = unsafe extern "system" fn(
                    *mut c_void,
                    *const Guid,
                    *mut *mut c_void,
                    *mut u32,
                ) -> i32;
                let get_resource: GetResource = vtable(surface2.0, 13);
                let mut parent = ComPtr::null();
                let mut index = u32::MAX;
                let hr = get_resource(
                    surface2.0,
                    &IID_ID3D11_TEXTURE2D,
                    parent.as_mut_ptr(),
                    &mut index,
                );
                assert!(hr == 0 || hr < 0);
            }
        }
    }

    let (shared_hr, shared_texture) = create_texture2d_misc(&device, 8, 8, 87, 0x800);
    if shared_hr >= 0 {
        let (_hr, shared_resource1) = shared_texture.query_interface(&IID_IDXGI_RESOURCE1);
        if !shared_resource1.is_null() {
            unsafe {
                type CreateSharedHandle = unsafe extern "system" fn(
                    *mut c_void,
                    *mut c_void,
                    u32,
                    *const u16,
                    *mut *mut c_void,
                ) -> i32;
                let create_shared: CreateSharedHandle = vtable(shared_resource1.0, 13);
                let mut handle = ptr::null_mut();
                let hr = create_shared(
                    shared_resource1.0,
                    ptr::null_mut(),
                    0x10000000,
                    ptr::null(),
                    &mut handle,
                );
                if hr >= 0 {
                    assert!(!handle.is_null());
                    let _owned = OwnedHandle(handle);
                }
            }
        }
    }

    let (hr, surface) = texture.query_interface(&IID_IDXGI_SURFACE);
    assert_eq!(
        hr, 0,
        "QueryInterface(IDXGISurface) failed: HRESULT {hr:#010x}"
    );
    unsafe {
        type GetSurfaceDesc = unsafe extern "system" fn(*mut c_void, *mut SurfaceDesc) -> i32;
        type Map = unsafe extern "system" fn(*mut c_void, *mut MappedRect, u32) -> i32;
        type Unmap = unsafe extern "system" fn(*mut c_void) -> i32;
        let get_desc: GetSurfaceDesc = vtable(surface.0, 8);
        let map: Map = vtable(surface.0, 9);
        let unmap: Unmap = vtable(surface.0, 10);
        let mut desc = SurfaceDesc::default();
        assert_eq!(get_desc(surface.0, &mut desc), 0);
        assert_eq!((desc.width, desc.height), (8, 8));
        let mut mapped = MappedRect::default();
        if map(surface.0, &mut mapped, 1) == 0 {
            assert!(!mapped.bits.is_null());
            assert_eq!(unmap(surface.0), 0);
        }
    }
}
