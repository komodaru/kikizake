//! Native Direct3D 10 pipeline setter/getter smoke tests.

#![cfg(windows)]

mod native {
    pub mod d3d10_util;
}

use std::{ffi::c_void, ptr};

use native::d3d10_util::{
    BlendDesc, BufferDesc, ComPtr, DepthStencilDesc, QueryDesc, RasterizerDesc, SamplerDesc,
    blob_pointer, blob_size, compile_shader, create_buffer, create_device, create_state,
    create_texture2d, create_view, texture2d_ds_desc, texture2d_rtv_desc, texture2d_srv_desc,
    vtable,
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
#[derive(Default)]
struct Viewport {
    top_left_x: i32,
    top_left_y: i32,
    width: u32,
    height: u32,
    min_depth: f32,
    max_depth: f32,
}

#[repr(C)]
#[derive(Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

struct PipelineFixture {
    constant_buffer: ComPtr,
    vertex_buffer: ComPtr,
    index_buffer: ComPtr,
    so_buffer: ComPtr,
    srv: ComPtr,
    sampler: ComPtr,
    blend: ComPtr,
    depth: ComPtr,
    raster: ComPtr,
    rtv: ComPtr,
    dsv: ComPtr,
    input_layout: ComPtr,
    vertex_shader: ComPtr,
    geometry_shader: ComPtr,
    pixel_shader: ComPtr,
    predicate: ComPtr,
    // Keep the device last: every child object is released before the device that owns it.
    device: ComPtr,
}

fn compile(source: &str, profile: &'static [u8]) -> Option<ComPtr> {
    let (hr, blob, _errors) = compile_shader(source, b"main\0", profile, 0);
    (hr >= 0 && !blob.is_null()).then_some(blob)
}

fn create_shader(device: &ComPtr, slot: usize, blob: &ComPtr) -> Option<ComPtr> {
    let mut shader = ComPtr::null();
    let hr = vcall!(
        device.0,
        slot,
        (*const c_void, usize, *mut *mut c_void) -> i32,
        (blob_pointer(blob), blob_size(blob), shader.as_mut_ptr())
    );
    (hr >= 0 && !shader.is_null()).then_some(shader)
}

fn fixture() -> Option<PipelineFixture> {
    let device = create_device()?;
    let buffer_desc = BufferDesc {
        byte_width: 256,
        usage: 0,
        bind_flags: 0x4,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let (hr, constant_buffer) = create_buffer(&device, &buffer_desc);
    if hr < 0 {
        return None;
    }
    let vertex_desc = BufferDesc {
        byte_width: 256,
        usage: 0,
        bind_flags: 0x1,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let (hr, vertex_buffer) = create_buffer(&device, &vertex_desc);
    if hr < 0 {
        return None;
    }
    let index_desc = BufferDesc {
        byte_width: 256,
        usage: 0,
        bind_flags: 0x2,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let (hr, index_buffer) = create_buffer(&device, &index_desc);
    if hr < 0 {
        return None;
    }
    let so_desc = BufferDesc {
        byte_width: 256,
        usage: 0,
        bind_flags: 0x10,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let (hr, so_buffer) = create_buffer(&device, &so_desc);
    if hr < 0 {
        return None;
    }

    let (hr, srv_texture) = create_texture2d(&device, &texture2d_srv_desc(8, 8));
    if hr < 0 {
        return None;
    }
    let (hr, srv) = create_view(&device, 75, &srv_texture);
    if hr < 0 {
        return None;
    }
    let (hr, rt_texture) = create_texture2d(&device, &texture2d_rtv_desc(8, 8));
    if hr < 0 {
        return None;
    }
    let (hr, rtv) = create_view(&device, 76, &rt_texture);
    if hr < 0 {
        return None;
    }
    let (hr, ds_texture) = create_texture2d(&device, &texture2d_ds_desc(8, 8));
    if hr < 0 {
        return None;
    }
    let (hr, dsv) = create_view(&device, 77, &ds_texture);
    if hr < 0 {
        return None;
    }

    let blend_desc = BlendDesc::default();
    let (hr, blend) = create_state(&device, 83, (&raw const blend_desc).cast());
    if hr < 0 {
        return None;
    }
    let depth_desc = DepthStencilDesc::default();
    let (hr, depth) = create_state(&device, 84, (&raw const depth_desc).cast());
    if hr < 0 {
        return None;
    }
    let raster_desc = RasterizerDesc::default();
    let (hr, raster) = create_state(&device, 85, (&raw const raster_desc).cast());
    if hr < 0 {
        return None;
    }
    let sampler_desc = SamplerDesc::default();
    let (hr, sampler) = create_state(&device, 86, (&raw const sampler_desc).cast());
    if hr < 0 {
        return None;
    }

    let vs_blob = compile(VS_SOURCE, b"vs_4_0\0")?;
    let gs_blob = compile(GS_SOURCE, b"gs_4_0\0")?;
    let ps_blob = compile(PS_SOURCE, b"ps_4_0\0")?;
    let vertex_shader = create_shader(&device, 79, &vs_blob)?;
    let geometry_shader = create_shader(&device, 80, &gs_blob)?;
    let pixel_shader = create_shader(&device, 82, &ps_blob)?;
    let element = InputElementDesc {
        semantic_name: c"POSITION".as_ptr().cast(),
        semantic_index: 0,
        format: 2,
        input_slot: 0,
        aligned_byte_offset: 0,
        input_slot_class: 0,
        instance_data_step_rate: 0,
    };
    let mut input_layout = ComPtr::null();
    let hr = vcall!(
        device.0,
        78,
        (*const InputElementDesc, u32, *const c_void, usize, *mut *mut c_void) -> i32,
        (&element, 1, blob_pointer(&vs_blob), blob_size(&vs_blob), input_layout.as_mut_ptr())
    );
    if hr < 0 {
        return None;
    }
    let predicate_desc = QueryDesc {
        query: 5,
        misc_flags: 0,
    };
    let mut predicate = ComPtr::null();
    let hr = vcall!(device.0, 88, (*const QueryDesc, *mut *mut c_void) -> i32, (&predicate_desc, predicate.as_mut_ptr()));
    if hr < 0 {
        return None;
    }

    Some(PipelineFixture {
        device,
        constant_buffer,
        vertex_buffer,
        index_buffer,
        so_buffer,
        srv,
        sampler,
        blend,
        depth,
        raster,
        rtv,
        dsv,
        input_layout,
        vertex_shader,
        geometry_shader,
        pixel_shader,
        predicate,
    })
}

#[test]
fn d3d10_pipeline_setters_and_draw_entry_points() {
    let Some(fx) = fixture() else { return };
    let d = fx.device.0;
    let constant_buffers = [fx.constant_buffer.0];
    let shader_resources = [fx.srv.0];
    let samplers = [fx.sampler.0];
    let vertex_buffers = [fx.vertex_buffer.0];
    let strides = [16u32];
    let offsets = [0u32];
    let render_targets = [fx.rtv.0];
    let so_buffers = [fx.so_buffer.0];
    let blend_factor = [1.0f32; 4];
    let viewport = Viewport {
        top_left_x: 0,
        top_left_y: 0,
        width: 8,
        height: 8,
        min_depth: 0.0,
        max_depth: 1.0,
    };
    let rect = Rect {
        left: 0,
        top: 0,
        right: 8,
        bottom: 8,
    };

    vcall!(d, 3, (u32, u32, *const *mut c_void) -> (), (0, 1, constant_buffers.as_ptr()));
    vcall!(d, 4, (u32, u32, *const *mut c_void) -> (), (0, 1, shader_resources.as_ptr()));
    vcall!(d, 5, (*mut c_void) -> (), (fx.pixel_shader.0));
    vcall!(d, 6, (u32, u32, *const *mut c_void) -> (), (0, 1, samplers.as_ptr()));
    vcall!(d, 7, (*mut c_void) -> (), (fx.vertex_shader.0));
    vcall!(d, 8, (u32, u32, i32) -> (), (0, 0, 0));
    vcall!(d, 9, (u32, u32) -> (), (0, 0));
    vcall!(d, 10, (u32, u32, *const *mut c_void) -> (), (0, 1, constant_buffers.as_ptr()));
    vcall!(d, 11, (*mut c_void) -> (), (fx.input_layout.0));
    vcall!(d, 12, (u32, u32, *const *mut c_void, *const u32, *const u32) -> (), (0, 1, vertex_buffers.as_ptr(), strides.as_ptr(), offsets.as_ptr()));
    vcall!(d, 13, (*mut c_void, u32, u32) -> (), (fx.index_buffer.0, 57, 0));
    vcall!(d, 14, (u32, u32, u32, i32, u32) -> (), (0, 0, 0, 0, 0));
    vcall!(d, 15, (u32, u32, u32, u32) -> (), (0, 0, 0, 0));
    vcall!(d, 16, (u32, u32, *const *mut c_void) -> (), (0, 1, constant_buffers.as_ptr()));
    vcall!(d, 17, (*mut c_void) -> (), (fx.geometry_shader.0));
    vcall!(d, 18, (u32) -> (), (4));
    vcall!(d, 19, (u32, u32, *const *mut c_void) -> (), (0, 1, shader_resources.as_ptr()));
    vcall!(d, 20, (u32, u32, *const *mut c_void) -> (), (0, 1, samplers.as_ptr()));
    vcall!(d, 21, (*mut c_void, i32) -> (), (fx.predicate.0, 0));
    vcall!(d, 22, (u32, u32, *const *mut c_void) -> (), (0, 1, shader_resources.as_ptr()));
    vcall!(d, 23, (u32, u32, *const *mut c_void) -> (), (0, 1, samplers.as_ptr()));
    vcall!(d, 24, (u32, *const *mut c_void, *mut c_void) -> (), (1, render_targets.as_ptr(), fx.dsv.0));
    vcall!(d, 25, (*mut c_void, *const f32, u32) -> (), (fx.blend.0, blend_factor.as_ptr(), 0xffff_ffff));
    vcall!(d, 26, (*mut c_void, u32) -> (), (fx.depth.0, 0));
    vcall!(d, 27, (u32, *const *mut c_void, *const u32) -> (), (1, so_buffers.as_ptr(), offsets.as_ptr()));
    vcall!(d, 28, () -> (), ());
    vcall!(d, 29, (*mut c_void) -> (), (fx.raster.0));
    vcall!(d, 30, (u32, *const Viewport) -> (), (1, &viewport));
    vcall!(d, 31, (u32, *const Rect) -> (), (1, &rect));
}

#[test]
fn d3d10_pipeline_getters_and_device_control_methods() {
    let Some(fx) = fixture() else { return };
    let d = fx.device.0;
    let constant_buffers = [fx.constant_buffer.0];
    let shader_resources = [fx.srv.0];
    let samplers = [fx.sampler.0];
    let vertex_buffers = [fx.vertex_buffer.0];
    let strides = [16u32];
    let offsets = [0u32];
    let render_targets = [fx.rtv.0];
    let so_buffers = [fx.so_buffer.0];
    let blend_factor = [0.5f32; 4];
    let viewport = Viewport {
        top_left_x: 0,
        top_left_y: 0,
        width: 8,
        height: 8,
        min_depth: 0.0,
        max_depth: 1.0,
    };
    let rect = Rect {
        left: 0,
        top: 0,
        right: 8,
        bottom: 8,
    };

    // Establish one object in every getter-visible slot first.
    vcall!(d, 3, (u32, u32, *const *mut c_void) -> (), (0, 1, constant_buffers.as_ptr()));
    vcall!(d, 4, (u32, u32, *const *mut c_void) -> (), (0, 1, shader_resources.as_ptr()));
    vcall!(d, 5, (*mut c_void) -> (), (fx.pixel_shader.0));
    vcall!(d, 6, (u32, u32, *const *mut c_void) -> (), (0, 1, samplers.as_ptr()));
    vcall!(d, 7, (*mut c_void) -> (), (fx.vertex_shader.0));
    vcall!(d, 10, (u32, u32, *const *mut c_void) -> (), (0, 1, constant_buffers.as_ptr()));
    vcall!(d, 11, (*mut c_void) -> (), (fx.input_layout.0));
    vcall!(d, 12, (u32, u32, *const *mut c_void, *const u32, *const u32) -> (), (0, 1, vertex_buffers.as_ptr(), strides.as_ptr(), offsets.as_ptr()));
    vcall!(d, 13, (*mut c_void, u32, u32) -> (), (fx.index_buffer.0, 57, 0));
    vcall!(d, 16, (u32, u32, *const *mut c_void) -> (), (0, 1, constant_buffers.as_ptr()));
    vcall!(d, 17, (*mut c_void) -> (), (fx.geometry_shader.0));
    vcall!(d, 18, (u32) -> (), (4));
    vcall!(d, 19, (u32, u32, *const *mut c_void) -> (), (0, 1, shader_resources.as_ptr()));
    vcall!(d, 20, (u32, u32, *const *mut c_void) -> (), (0, 1, samplers.as_ptr()));
    vcall!(d, 21, (*mut c_void, i32) -> (), (fx.predicate.0, 0));
    vcall!(d, 22, (u32, u32, *const *mut c_void) -> (), (0, 1, shader_resources.as_ptr()));
    vcall!(d, 23, (u32, u32, *const *mut c_void) -> (), (0, 1, samplers.as_ptr()));
    vcall!(d, 24, (u32, *const *mut c_void, *mut c_void) -> (), (1, render_targets.as_ptr(), fx.dsv.0));
    vcall!(d, 25, (*mut c_void, *const f32, u32) -> (), (fx.blend.0, blend_factor.as_ptr(), 0xffff_ffff));
    vcall!(d, 26, (*mut c_void, u32) -> (), (fx.depth.0, 0));
    vcall!(d, 27, (u32, *const *mut c_void, *const u32) -> (), (1, so_buffers.as_ptr(), offsets.as_ptr()));
    vcall!(d, 29, (*mut c_void) -> (), (fx.raster.0));
    vcall!(d, 30, (u32, *const Viewport) -> (), (1, &viewport));
    vcall!(d, 31, (u32, *const Rect) -> (), (1, &rect));

    let mut out_buffers = [ptr::null_mut::<c_void>(); 1];
    vcall!(d, 39, (u32, u32, *mut *mut c_void) -> (), (0, 1, out_buffers.as_mut_ptr()));
    assert_eq!(out_buffers[0], fx.constant_buffer.0);
    let mut out_resources = [ptr::null_mut::<c_void>(); 1];
    vcall!(d, 40, (u32, u32, *mut *mut c_void) -> (), (0, 1, out_resources.as_mut_ptr()));
    assert_eq!(out_resources[0], fx.srv.0);
    let mut out_shader = ComPtr::null();
    vcall!(d, 41, (*mut *mut c_void) -> (), (out_shader.as_mut_ptr()));
    assert_eq!(out_shader.0, fx.pixel_shader.0);
    let mut out_samplers = [ptr::null_mut::<c_void>(); 1];
    vcall!(d, 42, (u32, u32, *mut *mut c_void) -> (), (0, 1, out_samplers.as_mut_ptr()));
    assert_eq!(out_samplers[0], fx.sampler.0);
    let mut out_vs = ComPtr::null();
    vcall!(d, 43, (*mut *mut c_void) -> (), (out_vs.as_mut_ptr()));
    assert_eq!(out_vs.0, fx.vertex_shader.0);
    let mut out_ps_buffers = [ptr::null_mut::<c_void>(); 1];
    vcall!(d, 44, (u32, u32, *mut *mut c_void) -> (), (0, 1, out_ps_buffers.as_mut_ptr()));
    assert_eq!(out_ps_buffers[0], fx.constant_buffer.0);
    let mut out_layout = ComPtr::null();
    vcall!(d, 45, (*mut *mut c_void) -> (), (out_layout.as_mut_ptr()));
    assert_eq!(out_layout.0, fx.input_layout.0);
    let mut out_vertex_buffers = [ptr::null_mut::<c_void>(); 1];
    let mut out_strides = [0u32; 1];
    let mut out_offsets = [0u32; 1];
    vcall!(d, 46, (u32, u32, *mut *mut c_void, *mut u32, *mut u32) -> (), (0, 1, out_vertex_buffers.as_mut_ptr(), out_strides.as_mut_ptr(), out_offsets.as_mut_ptr()));
    assert_eq!(
        (out_vertex_buffers[0], out_strides[0], out_offsets[0]),
        (fx.vertex_buffer.0, 16, 0)
    );
    let mut out_index_buffer = ComPtr::null();
    let mut out_index_format = 0u32;
    let mut out_index_offset = 0u32;
    vcall!(d, 47, (*mut *mut c_void, *mut u32, *mut u32) -> (), (out_index_buffer.as_mut_ptr(), &raw mut out_index_format, &raw mut out_index_offset));
    assert_eq!(
        (out_index_buffer.0, out_index_format, out_index_offset),
        (fx.index_buffer.0, 57, 0)
    );
    let mut out_gs_buffers = [ptr::null_mut::<c_void>(); 1];
    vcall!(d, 48, (u32, u32, *mut *mut c_void) -> (), (0, 1, out_gs_buffers.as_mut_ptr()));
    assert_eq!(out_gs_buffers[0], fx.constant_buffer.0);
    let mut out_gs = ComPtr::null();
    vcall!(d, 49, (*mut *mut c_void) -> (), (out_gs.as_mut_ptr()));
    assert_eq!(out_gs.0, fx.geometry_shader.0);
    let mut topology = 0u32;
    vcall!(d, 50, (*mut u32) -> (), (&raw mut topology));
    assert_eq!(topology, 4);
    let mut out_vs_resources = [ptr::null_mut::<c_void>(); 1];
    vcall!(d, 51, (u32, u32, *mut *mut c_void) -> (), (0, 1, out_vs_resources.as_mut_ptr()));
    assert_eq!(out_vs_resources[0], fx.srv.0);
    let mut out_vs_samplers = [ptr::null_mut::<c_void>(); 1];
    vcall!(d, 52, (u32, u32, *mut *mut c_void) -> (), (0, 1, out_vs_samplers.as_mut_ptr()));
    assert_eq!(out_vs_samplers[0], fx.sampler.0);
    let mut out_predicate = ComPtr::null();
    let mut predicate_value = u32::MAX;
    vcall!(d, 53, (*mut *mut c_void, *mut i32) -> (), (out_predicate.as_mut_ptr(), (&raw mut predicate_value).cast()));
    assert_eq!(out_predicate.0, fx.predicate.0);
    assert_eq!(predicate_value, 0);
    let mut out_gs_resources = [ptr::null_mut::<c_void>(); 1];
    vcall!(d, 54, (u32, u32, *mut *mut c_void) -> (), (0, 1, out_gs_resources.as_mut_ptr()));
    assert_eq!(out_gs_resources[0], fx.srv.0);
    let mut out_gs_samplers = [ptr::null_mut::<c_void>(); 1];
    vcall!(d, 55, (u32, u32, *mut *mut c_void) -> (), (0, 1, out_gs_samplers.as_mut_ptr()));
    assert_eq!(out_gs_samplers[0], fx.sampler.0);
    let mut out_rtvs = [ptr::null_mut::<c_void>(); 1];
    let mut out_dsv = ComPtr::null();
    vcall!(d, 56, (u32, *mut *mut c_void, *mut *mut c_void) -> (), (1, out_rtvs.as_mut_ptr(), out_dsv.as_mut_ptr()));
    assert_eq!((out_rtvs[0], out_dsv.0), (fx.rtv.0, fx.dsv.0));
    let mut out_blend = ComPtr::null();
    let mut out_factor = [0.0f32; 4];
    let mut out_mask = 0u32;
    vcall!(d, 57, (*mut *mut c_void, *mut f32, *mut u32) -> (), (out_blend.as_mut_ptr(), out_factor.as_mut_ptr(), &raw mut out_mask));
    assert_eq!(out_blend.0, fx.blend.0);
    assert_eq!(out_factor, blend_factor);
    assert_eq!(out_mask, 0xffff_ffff);
    let mut out_depth = ComPtr::null();
    let mut stencil_ref = u32::MAX;
    vcall!(d, 58, (*mut *mut c_void, *mut u32) -> (), (out_depth.as_mut_ptr(), &raw mut stencil_ref));
    assert_eq!((out_depth.0, stencil_ref), (fx.depth.0, 0));
    let mut out_so = [ptr::null_mut::<c_void>(); 1];
    let mut out_so_offsets = [u32::MAX; 1];
    vcall!(d, 59, (u32, *mut *mut c_void, *mut u32) -> (), (1, out_so.as_mut_ptr(), out_so_offsets.as_mut_ptr()));
    assert_eq!(out_so[0], fx.so_buffer.0);
    let _ = out_so_offsets;
    let mut out_raster = ComPtr::null();
    vcall!(d, 60, (*mut *mut c_void) -> (), (out_raster.as_mut_ptr()));
    assert_eq!(out_raster.0, fx.raster.0);
    let mut viewport_count = 1u32;
    let mut out_viewport = Viewport::default();
    vcall!(d, 61, (*mut u32, *mut Viewport) -> (), (&raw mut viewport_count, &raw mut out_viewport));
    assert_eq!(
        (viewport_count, out_viewport.width, out_viewport.height),
        (1, 8, 8)
    );
    let mut rect_count = 1u32;
    let mut out_rect = Rect::default();
    vcall!(d, 62, (*mut u32, *mut Rect) -> (), (&raw mut rect_count, &raw mut out_rect));
    assert_eq!((rect_count, out_rect.right, out_rect.bottom), (1, 8, 8));

    assert_eq!(vcall!(d, 63, () -> i32, ()), 0);
    vcall!(d, 64, (u32) -> (), (0));
    let exception_mode = vcall!(d, 65, () -> u32, ());
    assert_eq!(exception_mode, 0);
    vcall!(d, 69, () -> (), ());
    vcall!(d, 70, () -> (), ());
}
