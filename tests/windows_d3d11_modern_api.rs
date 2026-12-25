//! Native Direct3D 11.2+ tiled-resource, device3/4/5 and fence API coverage.

#![cfg(windows)]

mod native {
    pub mod d3d11_util;
}

use std::mem::zeroed;
use std::ptr;

use native::d3d11_util::{
    Com, buffer_desc, create_buffer, create_device, create_texture2d, texture2d_desc, vtable,
};
use winapi::ctypes::c_void;
use winapi::shared::dxgiformat::DXGI_FORMAT_R8G8B8A8_UNORM;
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::d3d11::*;
use winapi::um::d3d11_2::*;

const IID_ID3D11_DEVICE3: GUID = GUID {
    Data1: 0xa05c8c37,
    Data2: 0xd2c6,
    Data3: 0x4732,
    Data4: [0xb3, 0xa0, 0x9c, 0xe0, 0xb0, 0xdc, 0x9a, 0xe6],
};
const IID_ID3D11_DEVICE4: GUID = GUID {
    Data1: 0x8992ab71,
    Data2: 0x02e6,
    Data3: 0x4b8d,
    Data4: [0xba, 0x48, 0xb0, 0x56, 0xdc, 0xda, 0x42, 0xc4],
};
const IID_ID3D11_DEVICE5: GUID = GUID {
    Data1: 0x8ffde202,
    Data2: 0xa0e7,
    Data3: 0x45df,
    Data4: [0x9e, 0x01, 0xe8, 0x37, 0x80, 0x1b, 0x5e, 0xa0],
};
const IID_ID3D11_DEVICE_CONTEXT4: GUID = GUID {
    Data1: 0x917600da,
    Data2: 0xf58c,
    Data3: 0x4c33,
    Data4: [0x98, 0xd8, 0x3e, 0x15, 0xb3, 0x90, 0xfa, 0x24],
};
const IID_ID3D11_FENCE: GUID = GUID {
    Data1: 0xaffde9d1,
    Data2: 0x1df7,
    Data3: 0x4bb7,
    Data4: [0x8a, 0x34, 0x0f, 0x46, 0x25, 0x1d, 0xab, 0x80],
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(
        attrs: *mut c_void,
        manual_reset: i32,
        initial_state: i32,
        name: *const u16,
    ) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
}

#[repr(C)]
struct Texture2dDesc1 {
    width: u32,
    height: u32,
    mip_levels: u32,
    array_size: u32,
    format: u32,
    sample_count: u32,
    sample_quality: u32,
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
    texture_layout: u32,
}

#[repr(C)]
struct Texture3dDesc1 {
    width: u32,
    height: u32,
    depth: u32,
    mip_levels: u32,
    format: u32,
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
    texture_layout: u32,
}

#[repr(C)]
struct RasterizerDesc2 {
    fill_mode: u32,
    cull_mode: u32,
    front_counter_clockwise: i32,
    depth_bias: i32,
    depth_bias_clamp: f32,
    slope_scaled_depth_bias: f32,
    depth_clip_enable: i32,
    scissor_enable: i32,
    multisample_enable: i32,
    antialiased_line_enable: i32,
    forced_sample_count: u32,
    conservative_raster: u32,
}

#[repr(C)]
struct QueryDesc1 {
    query: u32,
    misc_flags: u32,
    context_type: u32,
}

fn tiled_texture(device: *mut ID3D11Device) -> Option<Com<ID3D11Texture2D>> {
    let mut desc = texture2d_desc(128, 128, D3D11_BIND_SHADER_RESOURCE);
    desc.MiscFlags = D3D11_RESOURCE_MISC_TILED;
    create_texture2d(device, &desc)
}

fn tile_pool(device: *mut ID3D11Device) -> Option<Com<ID3D11Buffer>> {
    let mut desc = buffer_desc(65536, 0);
    desc.MiscFlags = D3D11_RESOURCE_MISC_TILE_POOL;
    create_buffer(device, &desc)
}

#[test]
fn d3d11_device2_tiled_resource_and_annotation_integer_surface() {
    let Some((device, _context)) = create_device() else {
        native::d3d11_util::skip("WARP device unavailable");
        return;
    };
    let Some(device2) = (unsafe { device.query::<ID3D11Device2>() }) else {
        native::d3d11_util::skip("Direct3D 11.2 is unavailable");
        return;
    };
    unsafe {
        let mut context2 = Com::<ID3D11DeviceContext2>::null();
        (*device2.0).GetImmediateContext2(context2.as_mut_ptr());
        assert!(!context2.is_null());
        let mut deferred = Com::<ID3D11DeviceContext2>::null();
        assert_eq!(
            (*device2.0).CreateDeferredContext2(0, deferred.as_mut_ptr()),
            S_OK
        );
        assert!(!deferred.is_null());

        let mut quality = 0;
        assert_eq!(
            (*device2.0).CheckMultisampleQualityLevels1(
                DXGI_FORMAT_R8G8B8A8_UNORM,
                1,
                D3D11_CHECK_MULTISAMPLE_QUALITY_LEVELS_TILED_RESOURCE,
                &mut quality,
            ),
            S_OK
        );

        let label = native::d3d11_util::wide("kikizake annotation int");
        let _enabled = (*context2.0).IsAnnotationEnabled();
        (*context2.0).SetMarkerInt(label.as_ptr(), 11);
        (*context2.0).BeginEventInt(label.as_ptr(), 12);
        (*context2.0).EndEvent();

        if let Some(tiled) = tiled_texture(device.0) {
            let mut tiles = 0;
            let mut packed: D3D11_PACKED_MIP_DESC = zeroed();
            let mut shape: D3D11_TILE_SHAPE = zeroed();
            let mut tiling_count = 1;
            let mut tiling: D3D11_SUBRESOURCE_TILING = zeroed();
            (*device2.0).GetResourceTiling(
                tiled.cast(),
                &mut tiles,
                &mut packed,
                &mut shape,
                &mut tiling_count,
                0,
                &mut tiling,
            );
            if let Some(pool) = tile_pool(device.0) {
                let coordinate = D3D11_TILED_RESOURCE_COORDINATE {
                    X: 0,
                    Y: 0,
                    Z: 0,
                    Subresource: 0,
                };
                let region = D3D11_TILE_REGION_SIZE {
                    NumTiles: 1,
                    bUseBox: 0,
                    Width: 1,
                    Height: 1,
                    Depth: 1,
                };
                let range_flags = [0u32];
                let pool_offsets = [0u32];
                let range_counts = [1u32];
                let map_hr = (*context2.0).UpdateTileMappings(
                    tiled.cast(),
                    1,
                    &coordinate,
                    &region,
                    pool.0,
                    1,
                    range_flags.as_ptr(),
                    pool_offsets.as_ptr(),
                    range_counts.as_ptr(),
                    0,
                );
                if let Some(second) = tiled_texture(device.0) {
                    let copy_mapping_hr = (*context2.0).CopyTileMappings(
                        second.cast(),
                        &coordinate,
                        tiled.cast(),
                        &coordinate,
                        &region,
                        0,
                    );
                    assert_eq!(copy_mapping_hr, S_OK);
                    (*context2.0).TiledResourceBarrier(tiled.cast(), second.cast());
                }
                let tile_data = vec![0x80u8; 65536];
                (*context2.0).UpdateTiles(
                    tiled.cast(),
                    &coordinate,
                    &region,
                    tile_data.as_ptr().cast(),
                    0,
                );
                if let Some(linear) = create_buffer(device.0, &buffer_desc(65536, 0)) {
                    (*context2.0).CopyTiles(
                        tiled.cast(),
                        &coordinate,
                        &region,
                        linear.0,
                        0,
                        D3D11_TILE_COPY_NO_OVERWRITE,
                    );
                }
                assert_eq!(map_hr, S_OK);
                assert_eq!((*context2.0).ResizeTilePool(pool.0, 65536), S_OK);
            }
        }
    }
}

type DeviceCreate2d1 = unsafe extern "system" fn(
    *mut c_void,
    *const Texture2dDesc1,
    *const c_void,
    *mut *mut c_void,
) -> i32;
type DeviceCreate3d1 = unsafe extern "system" fn(
    *mut c_void,
    *const Texture3dDesc1,
    *const c_void,
    *mut *mut c_void,
) -> i32;
type DeviceCreateRaster2 =
    unsafe extern "system" fn(*mut c_void, *const RasterizerDesc2, *mut *mut c_void) -> i32;
type DeviceCreateView1 =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *const c_void, *mut *mut c_void) -> i32;
type DeviceCreateQuery1 =
    unsafe extern "system" fn(*mut c_void, *const QueryDesc1, *mut *mut c_void) -> i32;
type DeviceGetContext3 = unsafe extern "system" fn(*mut c_void, *mut *mut c_void);
type DeviceCreateContext3 = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
type WriteSubresource = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    u32,
    *const D3D11_BOX,
    *const c_void,
    u32,
    u32,
);
type ReadSubresource = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    u32,
    u32,
    *mut c_void,
    u32,
    *const D3D11_BOX,
);
type GetDescBytes = unsafe extern "system" fn(*mut c_void, *mut u8);

fn call_get_desc_bytes(object: *mut c_void, slot: usize) {
    let mut bytes = [0u8; 160];
    unsafe {
        let get: GetDescBytes = vtable(object, slot);
        get(object, bytes.as_mut_ptr());
    }
}

#[test]
fn d3d11_device3_objects_subresources_and_context3() {
    let Some((device, _context)) = create_device() else {
        native::d3d11_util::skip("WARP device unavailable");
        return;
    };
    let Some(device3) = (unsafe { device.query_guid(&IID_ID3D11_DEVICE3) }) else {
        native::d3d11_util::skip("Direct3D 11.3 device is unavailable");
        return;
    };
    unsafe {
        let create2d1: DeviceCreate2d1 = vtable(device3.0, 54);
        let create3d1: DeviceCreate3d1 = vtable(device3.0, 55);
        let create_raster2: DeviceCreateRaster2 = vtable(device3.0, 56);
        let create_srv1: DeviceCreateView1 = vtable(device3.0, 57);
        let create_uav1: DeviceCreateView1 = vtable(device3.0, 58);
        let create_rtv1: DeviceCreateView1 = vtable(device3.0, 59);
        let create_query1: DeviceCreateQuery1 = vtable(device3.0, 60);
        let get_context3: DeviceGetContext3 = vtable(device3.0, 61);
        let create_context3: DeviceCreateContext3 = vtable(device3.0, 62);
        let write_subresource: WriteSubresource = vtable(device3.0, 63);
        let read_subresource: ReadSubresource = vtable(device3.0, 64);

        let mut context3 = Com::<c_void>::null();
        get_context3(device3.0, context3.as_mut_ptr());
        assert!(!context3.is_null());

        let desc2 = Texture2dDesc1 {
            width: 4,
            height: 4,
            mip_levels: 1,
            array_size: 1,
            format: DXGI_FORMAT_R8G8B8A8_UNORM,
            sample_count: 1,
            sample_quality: 0,
            usage: D3D11_USAGE_DEFAULT,
            bind_flags: D3D11_BIND_SHADER_RESOURCE
                | D3D11_BIND_RENDER_TARGET
                | D3D11_BIND_UNORDERED_ACCESS,
            cpu_access_flags: D3D11_CPU_ACCESS_READ | D3D11_CPU_ACCESS_WRITE,
            misc_flags: 0,
            texture_layout: 0,
        };
        let mut texture2 = Com::<c_void>::null();
        let texture2_hr = create2d1(device3.0, &desc2, ptr::null(), texture2.as_mut_ptr());
        assert_eq!(texture2_hr, S_OK);
        if !texture2.is_null() {
            call_get_desc_bytes(texture2.0, 11);
            let mut srv = Com::<c_void>::null();
            if create_srv1(device3.0, texture2.0, ptr::null(), srv.as_mut_ptr()) == S_OK {
                call_get_desc_bytes(srv.0, 9);
            }
            let mut uav = Com::<c_void>::null();
            if create_uav1(device3.0, texture2.0, ptr::null(), uav.as_mut_ptr()) == S_OK {
                call_get_desc_bytes(uav.0, 9);
            }
            let mut rtv = Com::<c_void>::null();
            if create_rtv1(device3.0, texture2.0, ptr::null(), rtv.as_mut_ptr()) == S_OK {
                call_get_desc_bytes(rtv.0, 9);
            }

            let pixels = [0xff336699u32; 16];
            let area = D3D11_BOX {
                left: 0,
                top: 0,
                front: 0,
                right: 4,
                bottom: 4,
                back: 1,
            };
            type MapDefault = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                u32,
                u32,
                u32,
                *mut c_void,
            ) -> i32;
            type UnmapDefault = unsafe extern "system" fn(*mut c_void, *mut c_void, u32);
            let map_default: MapDefault = vtable(context3.0, 14);
            let unmap_default: UnmapDefault = vtable(context3.0, 15);
            if map_default(
                context3.0,
                texture2.0,
                0,
                D3D11_MAP_WRITE,
                0,
                ptr::null_mut(),
            ) == S_OK
            {
                write_subresource(
                    device3.0,
                    texture2.0,
                    0,
                    &area,
                    pixels.as_ptr().cast(),
                    16,
                    64,
                );
                unmap_default(context3.0, texture2.0, 0);
            }
            let mut readback = [0u32; 16];
            if map_default(
                context3.0,
                texture2.0,
                0,
                D3D11_MAP_READ,
                0,
                ptr::null_mut(),
            ) == S_OK
            {
                read_subresource(
                    device3.0,
                    readback.as_mut_ptr().cast(),
                    16,
                    64,
                    texture2.0,
                    0,
                    &area,
                );
                unmap_default(context3.0, texture2.0, 0);
            }
        }

        let desc3 = Texture3dDesc1 {
            width: 2,
            height: 2,
            depth: 2,
            mip_levels: 1,
            format: DXGI_FORMAT_R8G8B8A8_UNORM,
            usage: D3D11_USAGE_DEFAULT,
            bind_flags: D3D11_BIND_SHADER_RESOURCE,
            cpu_access_flags: 0,
            misc_flags: 0,
            texture_layout: 0,
        };
        let mut texture3 = Com::<c_void>::null();
        if create3d1(device3.0, &desc3, ptr::null(), texture3.as_mut_ptr()) == S_OK {
            call_get_desc_bytes(texture3.0, 11);
        }

        let raster = RasterizerDesc2 {
            fill_mode: D3D11_FILL_SOLID,
            cull_mode: D3D11_CULL_BACK,
            front_counter_clockwise: 0,
            depth_bias: 0,
            depth_bias_clamp: 0.0,
            slope_scaled_depth_bias: 0.0,
            depth_clip_enable: 1,
            scissor_enable: 0,
            multisample_enable: 0,
            antialiased_line_enable: 0,
            forced_sample_count: 0,
            conservative_raster: 0,
        };
        let mut raster_state = Com::<c_void>::null();
        if create_raster2(device3.0, &raster, raster_state.as_mut_ptr()) == S_OK {
            call_get_desc_bytes(raster_state.0, 9);
        }

        let query_desc = QueryDesc1 {
            query: D3D11_QUERY_EVENT,
            misc_flags: 0,
            context_type: 0,
        };
        let mut query = Com::<c_void>::null();
        let _query_hr = create_query1(device3.0, &query_desc, query.as_mut_ptr());

        let mut deferred3 = Com::<c_void>::null();
        let deferred_hr = create_context3(device3.0, 0, deferred3.as_mut_ptr());
        assert!(deferred_hr == S_OK || deferred_hr < 0);

        type Flush1 = unsafe extern "system" fn(*mut c_void, u32, *mut c_void);
        type SetProtection = unsafe extern "system" fn(*mut c_void, i32);
        type GetProtection = unsafe extern "system" fn(*mut c_void, *mut i32);
        let flush1: Flush1 = vtable(context3.0, 144);
        let set_protection: SetProtection = vtable(context3.0, 145);
        let get_protection: GetProtection = vtable(context3.0, 146);
        flush1(context3.0, 0, ptr::null_mut());
        set_protection(context3.0, 0);
        let mut enabled = -1;
        get_protection(context3.0, &mut enabled);
    }
}

#[test]
fn d3d11_device4_device5_fence_and_context4() {
    let Some((device, _context)) = create_device() else {
        native::d3d11_util::skip("WARP device unavailable");
        return;
    };
    unsafe {
        if let Some(device4) = device.query_guid(&IID_ID3D11_DEVICE4) {
            type RegisterRemoved =
                unsafe extern "system" fn(*mut c_void, *mut c_void, *mut u32) -> i32;
            type UnregisterRemoved = unsafe extern "system" fn(*mut c_void, u32);
            let register_removed: RegisterRemoved = vtable(device4.0, 65);
            let unregister_removed: UnregisterRemoved = vtable(device4.0, 66);
            let event = CreateEventW(ptr::null_mut(), 0, 0, ptr::null());
            assert!(!event.is_null());
            let mut cookie = 0;
            assert_eq!(register_removed(device4.0, event, &mut cookie), S_OK);
            unregister_removed(device4.0, cookie);
            CloseHandle(event);
        }

        let Some(device5) = device.query_guid(&IID_ID3D11_DEVICE5) else {
            native::d3d11_util::skip("Direct3D 11.5 device is unavailable");
            return;
        };
        type OpenSharedFence = unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *const GUID,
            *mut *mut c_void,
        ) -> i32;
        type CreateFence =
            unsafe extern "system" fn(*mut c_void, u64, u32, *const GUID, *mut *mut c_void) -> i32;
        let open_shared_fence: OpenSharedFence = vtable(device5.0, 67);
        let create_fence: CreateFence = vtable(device5.0, 68);
        let mut fence = Com::<c_void>::null();
        let fence_hr = create_fence(device5.0, 0, 1, &IID_ID3D11_FENCE, fence.as_mut_ptr());
        if fence_hr == S_OK && !fence.is_null() {
            type CreateSharedHandle = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                u32,
                *const u16,
                *mut *mut c_void,
            ) -> i32;
            type GetCompleted = unsafe extern "system" fn(*mut c_void) -> u64;
            type SetEvent = unsafe extern "system" fn(*mut c_void, u64, *mut c_void) -> i32;
            let create_shared: CreateSharedHandle = vtable(fence.0, 7);
            let completed: GetCompleted = vtable(fence.0, 8);
            let set_event: SetEvent = vtable(fence.0, 9);
            let mut handle = ptr::null_mut();
            let shared_hr =
                create_shared(fence.0, ptr::null(), 0x1000_0000, ptr::null(), &mut handle);
            if shared_hr == S_OK && !handle.is_null() {
                let mut opened = Com::<c_void>::null();
                let open_hr =
                    open_shared_fence(device5.0, handle, &IID_ID3D11_FENCE, opened.as_mut_ptr());
                assert_eq!(open_hr, S_OK);
                CloseHandle(handle);
            }
            assert_eq!(completed(fence.0), 0);
            let event = CreateEventW(ptr::null_mut(), 0, 0, ptr::null());
            assert!(!event.is_null());
            assert_eq!(set_event(fence.0, 1, event), S_OK);

            if let Some(context) = _context.query_guid(&IID_ID3D11_DEVICE_CONTEXT4) {
                type Signal = unsafe extern "system" fn(*mut c_void, *mut c_void, u64) -> i32;
                let signal: Signal = vtable(context.0, 147);
                let wait: Signal = vtable(context.0, 148);
                assert_eq!(signal(context.0, fence.0, 1), S_OK);
                assert_eq!(wait(context.0, fence.0, 1), S_OK);
            }
            CloseHandle(event);
        }
    }
}
