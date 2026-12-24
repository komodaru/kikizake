//! Native Direct3D 10 device-object creation and descriptor smoke tests.

#![cfg(windows)]

mod native {
    pub mod d3d10_util;
}

use std::{ffi::c_void, ptr};

use native::d3d10_util::{
    BlendDesc, BufferDesc, ComPtr, DepthStencilDesc, QueryDesc, RasterizerDesc, SamplerDesc,
    Texture1DDesc, Texture3DDesc, blob_pointer, blob_size, compile_shader, create_buffer,
    create_device, create_state, create_texture2d, create_view, guid, texture2d_ds_desc,
    texture2d_rtv_desc, texture2d_srv_desc, vtable,
};

macro_rules! vcall {
    ($object:expr, $slot:expr, () -> $ret:ty, ()) => {{
        type F = unsafe extern "system" fn(*mut c_void) -> $ret;
        let f: F = unsafe { vtable($object, $slot) };
        unsafe { f($object) }
    }};
    ($object:expr, $slot:expr, ($($ty:ty),+) -> $ret:ty, ($($arg:expr),+ $(,)?)) => {{
        type F = unsafe extern "system" fn(*mut c_void, $($ty),+) -> $ret;
        let f: F = unsafe { vtable($object, $slot) };
        unsafe { f($object, $($arg),+) }
    }};
}

const VS_SOURCE: &str = "float4 main(float4 pos : POSITION) : SV_POSITION { return pos; }\n";
const PS_SOURCE: &str = "float4 main() : SV_TARGET { return float4(1, 0, 1, 1); }\n";
const GS_SOURCE: &str = concat!(
    "struct GSIn { float4 pos : SV_POSITION; };\n",
    "struct GSOut { float4 pos : SV_POSITION; };\n",
    "[maxvertexcount(1)] void main(point GSIn input[1], inout PointStream<GSOut> stream) {\n",
    " GSOut output; output.pos = input[0].pos; stream.Append(output); stream.RestartStrip();\n",
    "}\n",
);

#[repr(C)]
struct InputElementDesc {
    semantic_name: *const u8,
    semantic_index: u32,
    format: u32,
    input_slot: u32,
    aligned_byte_offset: u32,
    input_slot_class: u32,
    instance_data_step_rate: u32,
}

#[repr(C)]
struct StreamOutputEntry {
    semantic_name: *const u8,
    semantic_index: u32,
    start_component: u8,
    component_count: u8,
    output_slot: u8,
}

fn compile(entry_source: &str, profile: &'static [u8]) -> Option<ComPtr> {
    let (hr, blob, _errors) = compile_shader(entry_source, b"main\0", profile, 0);
    (hr >= 0 && !blob.is_null()).then_some(blob)
}

fn create_shader(device: &ComPtr, slot: usize, blob: &ComPtr) -> (i32, ComPtr) {
    type Create =
        unsafe extern "system" fn(*mut c_void, *const c_void, usize, *mut *mut c_void) -> i32;
    let create: Create = unsafe { vtable(device.0, slot) };
    let mut shader = ComPtr::null();
    let hr = unsafe {
        create(
            device.0,
            blob_pointer(blob),
            blob_size(blob),
            shader.as_mut_ptr(),
        )
    };
    (hr, shader)
}

fn create_texture1d(device: &ComPtr, desc: &Texture1DDesc) -> (i32, ComPtr) {
    let mut texture = ComPtr::null();
    let hr = vcall!(device.0, 72, (*const Texture1DDesc, *const c_void, *mut *mut c_void) -> i32, (desc, ptr::null(), texture.as_mut_ptr()));
    (hr, texture)
}

fn create_texture3d(device: &ComPtr, desc: &Texture3DDesc) -> (i32, ComPtr) {
    let mut texture = ComPtr::null();
    let hr = vcall!(device.0, 74, (*const Texture3DDesc, *const c_void, *mut *mut c_void) -> i32, (desc, ptr::null(), texture.as_mut_ptr()));
    (hr, texture)
}

fn texture1d_staging() -> Texture1DDesc {
    Texture1DDesc {
        width: 8,
        mip_levels: 1,
        array_size: 1,
        format: 28,
        usage: 3,
        bind_flags: 0,
        cpu_access_flags: 0x30000,
        misc_flags: 0,
    }
}

fn texture2d_staging() -> native::d3d10_util::Texture2DDesc {
    let mut desc = texture2d_rtv_desc(8, 8);
    desc.usage = 3;
    desc.bind_flags = 0;
    desc.cpu_access_flags = 0x30000;
    desc
}

fn texture3d_staging() -> Texture3DDesc {
    Texture3DDesc {
        width: 8,
        height: 8,
        depth: 4,
        mip_levels: 1,
        format: 28,
        usage: 3,
        bind_flags: 0,
        cpu_access_flags: 0x30000,
        misc_flags: 0,
    }
}

#[test]
fn d3d10_device_creates_shaders_input_layout_states_queries_and_checks_caps() {
    let Some(device) = create_device() else {
        return;
    };
    let device_ptr = device.0;

    let vs_blob = compile(VS_SOURCE, b"vs_4_0\0");
    let ps_blob = compile(PS_SOURCE, b"ps_4_0\0");
    let gs_blob = compile(GS_SOURCE, b"gs_4_0\0");
    let (Some(vs_blob), Some(ps_blob), Some(gs_blob)) = (vs_blob, ps_blob, gs_blob) else {
        return;
    };

    let (hr, vertex_shader) = create_shader(&device, 79, &vs_blob);
    assert_eq!(hr, 0);
    assert!(!vertex_shader.is_null());
    let (hr, geometry_shader) = create_shader(&device, 80, &gs_blob);
    assert_eq!(hr, 0);
    assert!(!geometry_shader.is_null());
    let (hr, pixel_shader) = create_shader(&device, 82, &ps_blob);
    assert_eq!(hr, 0);
    assert!(!pixel_shader.is_null());

    let so_entry = StreamOutputEntry {
        semantic_name: c"SV_POSITION".as_ptr().cast(),
        semantic_index: 0,
        start_component: 0,
        component_count: 4,
        output_slot: 0,
    };
    let mut so_shader = ComPtr::null();
    let _so_hr = vcall!(
        device_ptr,
        81,
        (*const c_void, usize, *const StreamOutputEntry, u32, u32, *mut *mut c_void) -> i32,
        (blob_pointer(&gs_blob), blob_size(&gs_blob), &so_entry, 1, 16, so_shader.as_mut_ptr())
    );

    let element = InputElementDesc {
        semantic_name: c"POSITION".as_ptr().cast(),
        semantic_index: 0,
        format: 2, // DXGI_FORMAT_R32G32B32A32_FLOAT
        input_slot: 0,
        aligned_byte_offset: 0,
        input_slot_class: 0,
        instance_data_step_rate: 0,
    };
    let mut input_layout = ComPtr::null();
    let hr = vcall!(
        device_ptr,
        78,
        (*const InputElementDesc, u32, *const c_void, usize, *mut *mut c_void) -> i32,
        (&element, 1, blob_pointer(&vs_blob), blob_size(&vs_blob), input_layout.as_mut_ptr())
    );
    assert_eq!(hr, 0);
    assert!(!input_layout.is_null());

    let blend_desc = BlendDesc::default();
    let (blend_hr, blend) = create_state(&device, 83, (&raw const blend_desc).cast());
    assert_eq!(blend_hr, 0);
    let depth_desc = DepthStencilDesc::default();
    let (depth_hr, depth) = create_state(&device, 84, (&raw const depth_desc).cast());
    assert_eq!(depth_hr, 0);
    let raster_desc = RasterizerDesc::default();
    let (raster_hr, raster) = create_state(&device, 85, (&raw const raster_desc).cast());
    assert_eq!(raster_hr, 0);
    let sampler_desc = SamplerDesc::default();
    let (sampler_hr, sampler) = create_state(&device, 86, (&raw const sampler_desc).cast());
    assert_eq!(sampler_hr, 0);
    for object in [blend.0, depth.0, raster.0, sampler.0] {
        assert!(!object.is_null());
        let mut desc_bytes = [0u64; 48];
        vcall!(object, 7, (*mut u64) -> (), (desc_bytes.as_mut_ptr()));
    }

    let query_desc = QueryDesc {
        query: 0,
        misc_flags: 0,
    };
    let mut query = ComPtr::null();
    let hr = vcall!(device_ptr, 87, (*const QueryDesc, *mut *mut c_void) -> i32, (&query_desc, query.as_mut_ptr()));
    assert_eq!(hr, 0);
    assert!(!query.is_null());
    let predicate_desc = QueryDesc {
        query: 5,
        misc_flags: 0,
    };
    let mut predicate = ComPtr::null();
    let hr = vcall!(device_ptr, 88, (*const QueryDesc, *mut *mut c_void) -> i32, (&predicate_desc, predicate.as_mut_ptr()));
    assert_eq!(hr, 0);
    assert!(!predicate.is_null());
    let counter_desc = QueryDesc {
        query: 0,
        misc_flags: 0,
    };
    let mut counter = ComPtr::null();
    let _counter_hr = vcall!(device_ptr, 89, (*const QueryDesc, *mut *mut c_void) -> i32, (&counter_desc, counter.as_mut_ptr()));
    if !counter.is_null() {
        // Current WARP refuses every device-independent counter. On a driver that creates one,
        // inspect it through ID3D10Counter::GetDesc (the desc layout is the same two words).
        let mut counter_desc_out = QueryDesc::default();
        vcall!(counter.0, 11, (*mut QueryDesc) -> (), (&raw mut counter_desc_out));
    }

    let mut format_support = 0u32;
    let hr = vcall!(device_ptr, 90, (u32, *mut u32) -> i32, (28, &raw mut format_support));
    assert_eq!(hr, 0);
    assert_ne!(format_support, 0);
    let mut quality_levels = u32::MAX;
    let hr = vcall!(device_ptr, 91, (u32, u32, *mut u32) -> i32, (28, 1, &raw mut quality_levels));
    assert_eq!(hr, 0);
    assert_ne!(quality_levels, u32::MAX);
    let mut counter_info = [0u32; 3];
    let hr = vcall!(device_ptr, 92, (*mut u32) -> i32, (counter_info.as_mut_ptr()));
    assert!(hr >= 0);

    let mut counter_type = u32::MAX;
    let mut active_counters = u32::MAX;
    let mut name = [0u8; 256];
    let mut units = [0u8; 256];
    let mut description = [0u8; 256];
    let (mut name_len, mut units_len, mut description_len) = (256u32, 256u32, 256u32);
    let hr = vcall!(
        device_ptr,
        93,
        (*const QueryDesc, *mut u32, *mut u32, *mut u8, *mut u32, *mut u8, *mut u32, *mut u8, *mut u32) -> i32,
        (
            &counter_desc,
            &raw mut counter_type,
            &raw mut active_counters,
            name.as_mut_ptr(),
            &raw mut name_len,
            units.as_mut_ptr(),
            &raw mut units_len,
            description.as_mut_ptr(),
            &raw mut description_len,
        )
    );
    assert!(hr >= 0);

    let creation_flags = vcall!(device_ptr, 94, () -> u32, ());
    assert_eq!(creation_flags, 0);
    let iid_resource = guid(
        0x9b7e4c01,
        0x342c,
        0x4106,
        [0xa1, 0x9f, 0x4f, 0x27, 0x04, 0xf6, 0x89, 0xf0],
    );
    let mut shared = ComPtr::null();
    let _open_hr = vcall!(
        device_ptr,
        95,
        (*mut c_void, *const native::d3d10_util::Guid, *mut *mut c_void) -> i32,
        (ptr::null_mut(), &iid_resource, shared.as_mut_ptr())
    );
    vcall!(device_ptr, 96, (u32, u32) -> (), (2, 2));
    let (mut filter_width, mut filter_height) = (0u32, 0u32);
    vcall!(device_ptr, 97, (*mut u32, *mut u32) -> (), (&raw mut filter_width, &raw mut filter_height));
    let _ = (filter_width, filter_height);
}

#[test]
fn d3d10_resources_views_device_child_private_data_and_asynchronous_methods() {
    let Some(device) = create_device() else {
        return;
    };
    let device_ptr = device.0;

    let dynamic_buffer_desc = BufferDesc {
        byte_width: 64,
        usage: 2,
        bind_flags: 0x4,
        cpu_access_flags: 0x10000,
        misc_flags: 0,
    };
    let (hr, buffer) = create_buffer(&device, &dynamic_buffer_desc);
    assert_eq!(hr, 0);
    assert!(!buffer.is_null());

    let (hr, texture1) = create_texture1d(&device, &texture1d_staging());
    assert_eq!(hr, 0);
    let (hr, texture2) = create_texture2d(&device, &texture2d_staging());
    assert_eq!(hr, 0);
    let (hr, texture3) = create_texture3d(&device, &texture3d_staging());
    assert_eq!(hr, 0);
    assert!(!texture1.is_null() && !texture2.is_null() && !texture3.is_null());

    // ID3D10DeviceChild on a buffer: ownership, private scalars and private interfaces.
    let mut child_device = ComPtr::null();
    vcall!(buffer.0, 3, (*mut *mut c_void) -> (), (child_device.as_mut_ptr()));
    assert!(!child_device.is_null());
    let key = guid(
        0x63833c8e,
        0x2d27,
        0x4e55,
        [0x91, 0x42, 0x24, 0x5c, 0x3d, 0x90, 0xbb, 0x11],
    );
    let stored = 0x11223344u32;
    let hr = vcall!(buffer.0, 5, (*const native::d3d10_util::Guid, u32, *const c_void) -> i32, (&key, 4, (&raw const stored).cast()));
    assert_eq!(hr, 0);
    let mut out = 0u32;
    let mut out_size = 4u32;
    let hr = vcall!(buffer.0, 4, (*const native::d3d10_util::Guid, *mut u32, *mut c_void) -> i32, (&key, &raw mut out_size, (&raw mut out).cast()));
    assert_eq!(hr, 0);
    assert_eq!(out, stored);
    let hr = vcall!(buffer.0, 6, (*const native::d3d10_util::Guid, *mut c_void) -> i32, (&key, buffer.0));
    assert!(hr >= 0);

    // The device exposes the same three private-data methods through ID3D10Device slots 66..68.
    let mut device_data_size = 0u32;
    let _device_get_hr = vcall!(device_ptr, 66, (*const native::d3d10_util::Guid, *mut u32, *mut c_void) -> i32, (&key, &raw mut device_data_size, ptr::null_mut()));
    let device_value = 7u32;
    let _device_set_hr = vcall!(device_ptr, 67, (*const native::d3d10_util::Guid, u32, *const c_void) -> i32, (&key, 4, (&raw const device_value).cast()));
    let _device_interface_hr = vcall!(device_ptr, 68, (*const native::d3d10_util::Guid, *mut c_void) -> i32, (&key, buffer.0));

    let mut dimension = 0u32;
    vcall!(buffer.0, 7, (*mut u32) -> (), (&raw mut dimension));
    assert_eq!(dimension, 1); // D3D10_RESOURCE_DIMENSION_BUFFER
    vcall!(buffer.0, 8, (u32) -> (), (1));
    assert_eq!(vcall!(buffer.0, 9, () -> u32, ()), 1);

    let mut mapped = ptr::null_mut::<c_void>();
    let hr = vcall!(buffer.0, 10, (u32, u32, *mut *mut c_void) -> i32, (4, 0, &raw mut mapped)); // WRITE_DISCARD
    assert_eq!(hr, 0);
    assert!(!mapped.is_null());
    vcall!(buffer.0, 11, () -> (), ());
    let mut buffer_desc_out = BufferDesc::default();
    vcall!(buffer.0, 12, (*mut BufferDesc) -> (), (&raw mut buffer_desc_out));
    assert_eq!(buffer_desc_out.byte_width, 64);

    // Texture Map/Unmap/GetDesc use dimension-specific mapped-layout outputs.
    let mut mapped1 = ptr::null_mut::<c_void>();
    let hr = vcall!(texture1.0, 10, (u32, u32, u32, *mut *mut c_void) -> i32, (0, 3, 0, &raw mut mapped1)); // READ_WRITE
    assert_eq!(hr, 0);
    vcall!(texture1.0, 11, (u32) -> (), (0));
    let mut desc1 = Texture1DDesc::default();
    vcall!(texture1.0, 12, (*mut Texture1DDesc) -> (), (&raw mut desc1));
    assert_eq!(desc1.width, 8);

    #[repr(C)]
    struct MappedTexture2D {
        data: *mut c_void,
        row_pitch: u32,
    }
    let mut mapped2 = MappedTexture2D {
        data: ptr::null_mut(),
        row_pitch: 0,
    };
    let hr = vcall!(texture2.0, 10, (u32, u32, u32, *mut MappedTexture2D) -> i32, (0, 3, 0, &raw mut mapped2));
    assert_eq!(hr, 0);
    assert!(!mapped2.data.is_null());
    vcall!(texture2.0, 11, (u32) -> (), (0));
    let mut desc2 = texture2d_staging();
    vcall!(texture2.0, 12, (*mut native::d3d10_util::Texture2DDesc) -> (), (&raw mut desc2));
    assert_eq!(desc2.width, 8);

    #[repr(C)]
    struct MappedTexture3D {
        data: *mut c_void,
        row_pitch: u32,
        depth_pitch: u32,
    }
    let mut mapped3 = MappedTexture3D {
        data: ptr::null_mut(),
        row_pitch: 0,
        depth_pitch: 0,
    };
    let hr = vcall!(texture3.0, 10, (u32, u32, u32, *mut MappedTexture3D) -> i32, (0, 3, 0, &raw mut mapped3));
    assert_eq!(hr, 0);
    assert!(!mapped3.data.is_null());
    vcall!(texture3.0, 11, (u32) -> (), (0));
    let mut desc3 = texture3d_staging();
    vcall!(texture3.0, 12, (*mut Texture3DDesc) -> (), (&raw mut desc3));
    assert_eq!(desc3.depth, 4);

    let (srv_texture_hr, srv_texture) = create_texture2d(&device, &texture2d_srv_desc(8, 8));
    assert_eq!(srv_texture_hr, 0);
    let (rt_texture_hr, rt_texture) = create_texture2d(&device, &texture2d_rtv_desc(8, 8));
    assert_eq!(rt_texture_hr, 0);
    let (ds_texture_hr, ds_texture) = create_texture2d(&device, &texture2d_ds_desc(8, 8));
    assert_eq!(ds_texture_hr, 0);
    let (srv_hr, srv) = create_view(&device, 75, &srv_texture);
    assert_eq!(srv_hr, 0);
    let (rtv_hr, rtv) = create_view(&device, 76, &rt_texture);
    assert_eq!(rtv_hr, 0);
    let (dsv_hr, dsv) = create_view(&device, 77, &ds_texture);
    assert_eq!(dsv_hr, 0);
    for view in [srv.0, rtv.0, dsv.0] {
        assert!(!view.is_null());
        let mut resource = ComPtr::null();
        vcall!(view, 7, (*mut *mut c_void) -> (), (resource.as_mut_ptr()));
        assert!(!resource.is_null());
        let mut view_desc = [0u64; 16];
        vcall!(view, 8, (*mut u64) -> (), (view_desc.as_mut_ptr()));
    }

    let query_desc = QueryDesc {
        query: 0,
        misc_flags: 0,
    };
    let mut query = ComPtr::null();
    let hr = vcall!(device_ptr, 87, (*const QueryDesc, *mut *mut c_void) -> i32, (&query_desc, query.as_mut_ptr()));
    assert_eq!(hr, 0);
    vcall!(query.0, 7, () -> (), ());
    vcall!(query.0, 8, () -> (), ());
    let mut event = 0u32;
    let data_hr =
        vcall!(query.0, 9, (*mut c_void, u32, u32) -> i32, ((&raw mut event).cast(), 4, 0));
    assert!(data_hr >= 0);
    assert_ne!(vcall!(query.0, 10, () -> u32, ()), 0);
    let mut query_desc_out = QueryDesc::default();
    vcall!(query.0, 11, (*mut QueryDesc) -> (), (&raw mut query_desc_out));
    assert_eq!(query_desc_out.query, 0);

    // The legacy counter interface cannot be instantiated by current WARP/hardware drivers
    // (CreateCounter returns DXGI_ERROR_UNSUPPORTED for every device-independent counter). Its
    // ABI layout is nevertheless identical to ID3D10Query through the GetDesc slot, including the
    // two-u32 desc layout, so this call also pins down the vtable shape used by ID3D10Counter_GetDesc.
    let mut counter_desc_out = QueryDesc::default();
    vcall!(query.0, 11, (*mut QueryDesc) -> (), (&raw mut counter_desc_out));

    let color = [0.25f32, 0.5, 0.75, 1.0];
    vcall!(device_ptr, 35, (*mut c_void, *const f32) -> (), (rtv.0, color.as_ptr()));
    vcall!(device_ptr, 36, (*mut c_void, u32, f32, u32) -> (), (dsv.0, 3, 0.5, 1));

    let mut mip_desc = texture2d_rtv_desc(8, 8);
    mip_desc.mip_levels = 0;
    mip_desc.bind_flags = 0x28;
    mip_desc.misc_flags = 1;
    let (mip_texture_hr, mip_texture) = create_texture2d(&device, &mip_desc);
    assert_eq!(mip_texture_hr, 0);
    let (mip_srv_hr, mip_srv) = create_view(&device, 75, &mip_texture);
    assert_eq!(mip_srv_hr, 0);
    vcall!(device_ptr, 37, (*mut c_void) -> (), (mip_srv.0));

    let copy_desc = texture2d_rtv_desc(8, 8);
    let (copy_src_hr, copy_src) = create_texture2d(&device, &copy_desc);
    assert_eq!(copy_src_hr, 0);
    let (copy_dst_hr, copy_dst) = create_texture2d(&device, &copy_desc);
    assert_eq!(copy_dst_hr, 0);
    let pixels = [0x11223344u32; 64];
    #[repr(C)]
    struct D3DBox {
        left: u32,
        top: u32,
        front: u32,
        right: u32,
        bottom: u32,
        back: u32,
    }
    let whole = D3DBox {
        left: 0,
        top: 0,
        front: 0,
        right: 8,
        bottom: 8,
        back: 1,
    };
    vcall!(
        device_ptr,
        34,
        (*mut c_void, u32, *const D3DBox, *const c_void, u32, u32) -> (),
        (copy_src.0, 0, &whole, pixels.as_ptr().cast(), 32, 32 * 8)
    );
    vcall!(device_ptr, 33, (*mut c_void, *mut c_void) -> (), (copy_dst.0, copy_src.0));
    vcall!(
        device_ptr,
        32,
        (*mut c_void, u32, u32, u32, u32, *mut c_void, u32, *const D3DBox) -> (),
        (copy_dst.0, 0, 0, 0, 0, copy_src.0, 0, &whole)
    );

    let mut ms_desc = texture2d_rtv_desc(8, 8);
    ms_desc.sample_desc.count = 4;
    let (ms_hr, ms_texture) = create_texture2d(&device, &ms_desc);
    if ms_hr >= 0 && !ms_texture.is_null() {
        vcall!(device_ptr, 38, (*mut c_void, u32, *mut c_void, u32, u32) -> (), (copy_dst.0, 0, ms_texture.0, 0, 28));
    }
}
