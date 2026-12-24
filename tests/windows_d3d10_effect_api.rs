//! Native Direct3D 10 effect-framework smoke tests.
//!
//! The legacy effect framework is implemented inside `d3d10.dll` itself. These tests compile a
//! deliberately broad `fx_4_0` program at runtime, instantiate it on the WARP device, and walk the
//! lightweight variable/type/technique/pass interfaces through their real vtables.

#![cfg(windows)]

mod native {
    pub mod d3d10_util;
}

use std::{ffi::c_void, ptr};

use native::d3d10_util::{
    BufferDesc, ComPtr, Module, compile_effect, create_buffer, create_device, create_effect,
    create_effect_pool, create_texture2d, create_view, resolve, texture2d_ds_desc,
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

const FX_SOURCE: &str = concat!(
    "struct S { float x; float4 pos : POSITION; float arr[2]; };\n",
    "Texture2D g_tex;\n",
    "Texture2D g_texarr[2];\n",
    "SamplerState g_samp;\n",
    "BlendState g_blend;\n",
    "DepthStencilState g_ds;\n",
    "RasterizerState g_rs;\n",
    "RenderTargetView g_rtv;\n",
    "DepthStencilView g_dsv;\n",
    "string g_string = \"hello\";\n",
    "string g_sarr[2] = { \"a\", \"b\" };\n",
    "tbuffer g_tb { float4 tval; };\n",
    "cbuffer g_cb : register(b0) {\n",
    " float g_float < string note = \"scalar\"; int tag = 7; > = 1.0f;\n",
    " int g_int = 2;\n",
    " bool g_bool = true;\n",
    " float g_farr[2] = {1,2};\n",
    " int g_iarr[2] = {3,4};\n",
    " bool g_barr[2] = {true,false};\n",
    " float4 g_vec = float4(1,2,3,4);\n",
    " int4 g_ivec = int4(1,2,3,4);\n",
    " bool4 g_bvec = bool4(true,false,true,false);\n",
    " float4 g_vecarr[2];\n",
    " int4 g_ivecarr[2];\n",
    " bool4 g_bvecarr[2];\n",
    " float4x4 g_mat;\n",
    " float4x4 g_matarr[2];\n",
    " float4 g_semantic : POSITION;\n",
    " S g_struct;\n",
    " S g_structarr[2];\n",
    "};\n",
    "struct VSOut { float4 pos : SV_POSITION; float4 color : COLOR0; };\n",
    "VSOut VSMain(float4 pos : POSITION) { VSOut o; o.pos = pos + g_vec; o.color = pos; return o; }\n",
    "float4 PSMain(VSOut i) : SV_TARGET { return g_vec + i.color * g_float; }\n",
    "[maxvertexcount(3)] void GSMain(triangle VSOut input[3], inout TriangleStream<VSOut> stream) { stream.Append(input[0]); stream.RestartStrip(); }\n",
    "VertexShader g_vs = CompileShader(vs_4_0, VSMain());\n",
    "GeometryShader g_gs = CompileShader(gs_4_0, GSMain());\n",
    "PixelShader g_ps = CompileShader(ps_4_0, PSMain());\n",
    "technique10 Tech < int note = 1; > {\n",
    " pass P0 < string passnote = \"p\"; > {\n",
    "  SetVertexShader(g_vs);\n",
    "  SetGeometryShader(NULL);\n",
    "  SetPixelShader(g_ps);\n",
    " }\n",
    " pass P1 {\n",
    "  SetVertexShader(CompileShader(vs_4_0, VSMain()));\n",
    "  SetGeometryShader(g_gs);\n",
    "  SetPixelShader(CompileShader(ps_4_0, PSMain()));\n",
    " }\n",
    "}\n",
);

struct EffectFixture {
    device: ComPtr,
    effect: ComPtr,
}

fn fixture() -> Option<EffectFixture> {
    let device = create_device()?;
    let (compile_hr, compiled, _errors) = compile_effect(FX_SOURCE, 0, 0);
    if compile_hr < 0 || compiled.is_null() {
        return None;
    }
    let (effect_hr, effect) = create_effect(&device, &compiled, 0, ptr::null_mut());
    (effect_hr >= 0 && !effect.is_null()).then_some(EffectFixture { device, effect })
}

fn variable(effect: &ComPtr, name: &'static [u8]) -> *mut c_void {
    vcall!(effect.0, 10, (*const u8) -> *mut c_void, (name.as_ptr()))
}

fn cast_variable(variable: *mut c_void, slot: usize) -> *mut c_void {
    vcall!(variable, slot, () -> *mut c_void, ())
}

#[test]
fn d3d10_effect_root_variable_type_technique_and_pass() {
    let Some(fx) = fixture() else { return };
    let effect = fx.effect.0;

    assert_ne!(vcall!(effect, 3, () -> i32, ()), 0);
    assert_eq!(vcall!(effect, 4, () -> i32, ()), 0);
    let mut effect_device = ComPtr::null();
    let hr = vcall!(effect, 5, (*mut *mut c_void) -> i32, (effect_device.as_mut_ptr()));
    assert_eq!(hr, 0);
    assert!(!effect_device.is_null());
    let mut effect_desc = [0u64; 8];
    let hr = vcall!(effect, 6, (*mut u64) -> i32, (effect_desc.as_mut_ptr()));
    assert_eq!(hr, 0);
    let cb0 = vcall!(effect, 7, (u32) -> *mut c_void, (0));
    let cb_name = vcall!(effect, 8, (*const u8) -> *mut c_void, (c"g_cb".as_ptr().cast()));
    let var0 = vcall!(effect, 9, (u32) -> *mut c_void, (0));
    assert!(!cb0.is_null() || !cb_name.is_null());
    assert!(!var0.is_null());
    let _semantic = vcall!(effect, 11, (*const u8) -> *mut c_void, (c"POSITION".as_ptr().cast()));
    let tech = vcall!(effect, 12, (u32) -> *mut c_void, (0));
    let tech_name = vcall!(effect, 13, (*const u8) -> *mut c_void, (c"Tech".as_ptr().cast()));
    assert!(!tech.is_null());
    assert_eq!(tech, tech_name);

    let structure = variable(&fx.effect, b"g_struct\0");
    assert!(!structure.is_null());
    assert_ne!(vcall!(structure, 0, () -> i32, ()), 0);
    let ty = vcall!(structure, 1, () -> *mut c_void, ());
    assert!(!ty.is_null());
    let mut variable_desc = [0u64; 12];
    let hr = vcall!(structure, 2, (*mut u64) -> i32, (variable_desc.as_mut_ptr()));
    assert_eq!(hr, 0);
    let _annotation0 = vcall!(structure, 3, (u32) -> *mut c_void, (0));
    let _annotation_name =
        vcall!(structure, 4, (*const u8) -> *mut c_void, (c"note".as_ptr().cast()));
    let member0 = vcall!(structure, 5, (u32) -> *mut c_void, (0));
    let member_name = vcall!(structure, 6, (*const u8) -> *mut c_void, (c"x".as_ptr().cast()));
    let member_semantic =
        vcall!(structure, 7, (*const u8) -> *mut c_void, (c"POSITION".as_ptr().cast()));
    assert!(!member0.is_null());
    assert_eq!(member0, member_name);
    assert!(!member_semantic.is_null());
    let array = variable(&fx.effect, b"g_structarr\0");
    let element = vcall!(array, 8, (u32) -> *mut c_void, (0));
    assert!(!element.is_null());
    let parent = vcall!(structure, 9, () -> *mut c_void, ());
    assert!(!parent.is_null());
    for slot in 10..=22 {
        let _casted = vcall!(structure, slot, () -> *mut c_void, ());
    }
    let scalar = variable(&fx.effect, b"g_float\0");
    let mut raw = 1.5f32;
    let set_raw = vcall!(scalar, 23, (*mut c_void, u32, u32) -> i32, ((&raw mut raw).cast(), 0, 4));
    let mut raw_out = 0.0f32;
    let get_raw =
        vcall!(scalar, 24, (*mut c_void, u32, u32) -> i32, ((&raw mut raw_out).cast(), 0, 4));
    assert_eq!((set_raw, get_raw), (0, 0));

    assert_ne!(vcall!(ty, 0, () -> i32, ()), 0);
    let mut type_desc = [0u64; 16];
    let hr = vcall!(ty, 1, (*mut u64) -> i32, (type_desc.as_mut_ptr()));
    assert_eq!(hr, 0);
    let member_type0 = vcall!(ty, 2, (u32) -> *mut c_void, (0));
    let member_type_name = vcall!(ty, 3, (*const u8) -> *mut c_void, (c"x".as_ptr().cast()));
    let member_type_semantic =
        vcall!(ty, 4, (*const u8) -> *mut c_void, (c"POSITION".as_ptr().cast()));
    assert!(!member_type0.is_null());
    assert_eq!(member_type0, member_type_name);
    assert!(!member_type_semantic.is_null());
    let member_name_text = vcall!(ty, 5, (u32) -> *const u8, (0));
    let member_semantic_text = vcall!(ty, 6, (u32) -> *const u8, (1));
    assert!(!member_name_text.is_null());
    assert!(!member_semantic_text.is_null());

    assert_ne!(vcall!(tech, 0, () -> i32, ()), 0);
    let mut tech_desc = [0u64; 8];
    let hr = vcall!(tech, 1, (*mut u64) -> i32, (tech_desc.as_mut_ptr()));
    assert_eq!(hr, 0);
    let tech_annotation = vcall!(tech, 2, (u32) -> *mut c_void, (0));
    let tech_annotation_name =
        vcall!(tech, 3, (*const u8) -> *mut c_void, (c"note".as_ptr().cast()));
    assert!(!tech_annotation.is_null() || !tech_annotation_name.is_null());
    let pass = vcall!(tech, 4, (u32) -> *mut c_void, (0));
    let pass_name = vcall!(tech, 5, (*const u8) -> *mut c_void, (c"P0".as_ptr().cast()));
    assert!(!pass.is_null());
    assert_eq!(pass, pass_name);
    let mut mask = [0u64; 32];
    let hr = vcall!(tech, 6, (*mut u64) -> i32, (mask.as_mut_ptr()));
    assert_eq!(hr, 0);

    assert_ne!(vcall!(pass, 0, () -> i32, ()), 0);
    let mut pass_desc = [0u64; 16];
    let hr = vcall!(pass, 1, (*mut u64) -> i32, (pass_desc.as_mut_ptr()));
    assert_eq!(hr, 0);
    for slot in 2..=4 {
        let mut shader_desc = [0u64; 8];
        let _shader_hr = vcall!(pass, slot, (*mut u64) -> i32, (shader_desc.as_mut_ptr()));
    }
    let pass_annotation = vcall!(pass, 5, (u32) -> *mut c_void, (0));
    let pass_annotation_name =
        vcall!(pass, 6, (*const u8) -> *mut c_void, (c"passnote".as_ptr().cast()));
    assert!(!pass_annotation.is_null() || !pass_annotation_name.is_null());
    let apply_hr = vcall!(pass, 7, (u32) -> i32, (0));
    assert_eq!(apply_hr, 0);
    let mut pass_mask = [0u64; 32];
    let hr = vcall!(pass, 8, (*mut u64) -> i32, (pass_mask.as_mut_ptr()));
    assert_eq!(hr, 0);

    let optimize_hr = vcall!(effect, 14, () -> i32, ());
    assert_eq!(optimize_hr, 0);
    let _optimized = vcall!(effect, 15, () -> i32, ());
    drop(fx);
}

#[test]
fn d3d10_effect_scalar_vector_matrix_and_string_variables() {
    let Some(fx) = fixture() else { return };
    let _device = &fx.device;

    let scalar = cast_variable(variable(&fx.effect, b"g_float\0"), 10);
    assert!(!scalar.is_null());
    assert_eq!(vcall!(scalar, 25, (f32) -> i32, (3.25)), 0);
    let mut f = 0.0f32;
    assert_eq!(vcall!(scalar, 26, (*mut f32) -> i32, (&raw mut f)), 0);
    assert_eq!(f, 3.25);

    let farr = cast_variable(variable(&fx.effect, b"g_farr\0"), 10);
    let floats = [5.0f32, 6.0];
    let mut floats_out = [0.0f32; 2];
    assert_eq!(
        vcall!(farr, 27, (*const f32, u32, u32) -> i32, (floats.as_ptr(), 0, 2)),
        0
    );
    assert_eq!(
        vcall!(farr, 28, (*mut f32, u32, u32) -> i32, (floats_out.as_mut_ptr(), 0, 2)),
        0
    );
    assert_eq!(floats_out, floats);

    let iscalar = cast_variable(variable(&fx.effect, b"g_int\0"), 10);
    assert_eq!(vcall!(iscalar, 29, (i32) -> i32, (17)), 0);
    let mut i = 0i32;
    assert_eq!(vcall!(iscalar, 30, (*mut i32) -> i32, (&raw mut i)), 0);
    assert_eq!(i, 17);
    let iarr = cast_variable(variable(&fx.effect, b"g_iarr\0"), 10);
    let ints = [8i32, 9];
    let mut ints_out = [0i32; 2];
    assert_eq!(
        vcall!(iarr, 31, (*const i32, u32, u32) -> i32, (ints.as_ptr(), 0, 2)),
        0
    );
    assert_eq!(
        vcall!(iarr, 32, (*mut i32, u32, u32) -> i32, (ints_out.as_mut_ptr(), 0, 2)),
        0
    );
    assert_eq!(ints_out, ints);

    let bscalar = cast_variable(variable(&fx.effect, b"g_bool\0"), 10);
    assert_eq!(vcall!(bscalar, 33, (i32) -> i32, (1)), 0);
    let mut b = 0i32;
    assert_eq!(vcall!(bscalar, 34, (*mut i32) -> i32, (&raw mut b)), 0);
    assert_eq!(b, 1);
    let barr = cast_variable(variable(&fx.effect, b"g_barr\0"), 10);
    let bools = [0i32, 1];
    let mut bools_out = [0i32; 2];
    assert_eq!(
        vcall!(barr, 35, (*const i32, u32, u32) -> i32, (bools.as_ptr(), 0, 2)),
        0
    );
    assert_eq!(
        vcall!(barr, 36, (*mut i32, u32, u32) -> i32, (bools_out.as_mut_ptr(), 0, 2)),
        0
    );
    assert_eq!(bools_out, bools);

    let bvec = cast_variable(variable(&fx.effect, b"g_bvec\0"), 11);
    let bvalue = [1i32, 0, 1, 0];
    assert_eq!(vcall!(bvec, 25, (*const i32) -> i32, (bvalue.as_ptr())), 0);
    let mut bout = [0i32; 4];
    assert_eq!(vcall!(bvec, 28, (*mut i32) -> i32, (bout.as_mut_ptr())), 0);
    assert_eq!(bout, bvalue);
    let ivec = cast_variable(variable(&fx.effect, b"g_ivec\0"), 11);
    let ivalue = [4i32, 3, 2, 1];
    assert_eq!(vcall!(ivec, 26, (*const i32) -> i32, (ivalue.as_ptr())), 0);
    let mut iout = [0i32; 4];
    assert_eq!(vcall!(ivec, 29, (*mut i32) -> i32, (iout.as_mut_ptr())), 0);
    assert_eq!(iout, ivalue);
    let fvec = cast_variable(variable(&fx.effect, b"g_vec\0"), 11);
    let fvalue = [4.0f32, 3.0, 2.0, 1.0];
    assert_eq!(vcall!(fvec, 27, (*const f32) -> i32, (fvalue.as_ptr())), 0);
    let mut fout = [0.0f32; 4];
    assert_eq!(vcall!(fvec, 30, (*mut f32) -> i32, (fout.as_mut_ptr())), 0);
    assert_eq!(fout, fvalue);

    let bvecarr = cast_variable(variable(&fx.effect, b"g_bvecarr\0"), 11);
    let barrvec = [1i32, 0, 1, 0, 0, 1, 0, 1];
    let mut barrvec_out = [0i32; 8];
    assert_eq!(
        vcall!(bvecarr, 31, (*const i32, u32, u32) -> i32, (barrvec.as_ptr(), 0, 2)),
        0
    );
    assert_eq!(
        vcall!(bvecarr, 34, (*mut i32, u32, u32) -> i32, (barrvec_out.as_mut_ptr(), 0, 2)),
        0
    );
    assert_eq!(barrvec_out, barrvec);
    let ivecarr = cast_variable(variable(&fx.effect, b"g_ivecarr\0"), 11);
    let iarrvec = [1i32, 2, 3, 4, 5, 6, 7, 8];
    let mut iarrvec_out = [0i32; 8];
    assert_eq!(
        vcall!(ivecarr, 32, (*const i32, u32, u32) -> i32, (iarrvec.as_ptr(), 0, 2)),
        0
    );
    assert_eq!(
        vcall!(ivecarr, 35, (*mut i32, u32, u32) -> i32, (iarrvec_out.as_mut_ptr(), 0, 2)),
        0
    );
    assert_eq!(iarrvec_out, iarrvec);
    let fvecarr = cast_variable(variable(&fx.effect, b"g_vecarr\0"), 11);
    let farrvec = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let mut farrvec_out = [0.0f32; 8];
    assert_eq!(
        vcall!(fvecarr, 33, (*const f32, u32, u32) -> i32, (farrvec.as_ptr(), 0, 2)),
        0
    );
    assert_eq!(
        vcall!(fvecarr, 36, (*mut f32, u32, u32) -> i32, (farrvec_out.as_mut_ptr(), 0, 2)),
        0
    );
    assert_eq!(farrvec_out, farrvec);

    let matrix = cast_variable(variable(&fx.effect, b"g_mat\0"), 12);
    let mut m = [0.0f32; 16];
    for (index, value) in m.iter_mut().enumerate() {
        *value = index as f32;
    }
    assert_eq!(vcall!(matrix, 25, (*const f32) -> i32, (m.as_ptr())), 0);
    let mut mout = [0.0f32; 16];
    assert_eq!(
        vcall!(matrix, 26, (*mut f32) -> i32, (mout.as_mut_ptr())),
        0
    );
    assert_eq!(mout, m);
    let matrix_array = cast_variable(variable(&fx.effect, b"g_matarr\0"), 12);
    let mut ma = [0.0f32; 32];
    for (index, value) in ma.iter_mut().enumerate() {
        *value = index as f32;
    }
    assert_eq!(
        vcall!(matrix_array, 27, (*const f32, u32, u32) -> i32, (ma.as_ptr(), 0, 2)),
        0
    );
    let mut maout = [0.0f32; 32];
    assert_eq!(
        vcall!(matrix_array, 28, (*mut f32, u32, u32) -> i32, (maout.as_mut_ptr(), 0, 2)),
        0
    );
    assert_eq!(maout, ma);
    assert_eq!(vcall!(matrix, 29, (*const f32) -> i32, (m.as_ptr())), 0);
    let mut mtout = [0.0f32; 16];
    assert_eq!(
        vcall!(matrix, 30, (*mut f32) -> i32, (mtout.as_mut_ptr())),
        0
    );
    assert_eq!(
        vcall!(matrix_array, 31, (*const f32, u32, u32) -> i32, (ma.as_ptr(), 0, 2)),
        0
    );
    let mut mtaout = [0.0f32; 32];
    assert_eq!(
        vcall!(matrix_array, 32, (*mut f32, u32, u32) -> i32, (mtaout.as_mut_ptr(), 0, 2)),
        0
    );

    let string = cast_variable(variable(&fx.effect, b"g_string\0"), 13);
    let mut text = ptr::null::<u8>();
    assert_eq!(
        vcall!(string, 25, (*mut *const u8) -> i32, (&raw mut text)),
        0
    );
    assert!(!text.is_null());
    let string_array = cast_variable(variable(&fx.effect, b"g_sarr\0"), 13);
    let mut texts = [ptr::null::<u8>(); 2];
    assert_eq!(
        vcall!(string_array, 26, (*mut *const u8, u32, u32) -> i32, (texts.as_mut_ptr(), 0, 2)),
        0
    );
    assert!(!texts[0].is_null());
}

#[test]
fn d3d10_effect_object_variables_constant_buffer_pool_and_flat_calls() {
    let Some(fx) = fixture() else { return };
    let device = &fx.device;

    let buffer_desc = BufferDesc {
        byte_width: 256,
        usage: 0,
        bind_flags: 0x4,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let (buffer_hr, buffer) = create_buffer(device, &buffer_desc);
    assert_eq!(buffer_hr, 0);
    let (texture_hr, texture) = create_texture2d(device, &texture2d_srv_desc(4, 4));
    assert_eq!(texture_hr, 0);
    let (rt_texture_hr, rt_texture) = create_texture2d(device, &texture2d_rtv_desc(4, 4));
    assert_eq!(rt_texture_hr, 0);
    let (ds_texture_hr, ds_texture) = create_texture2d(device, &texture2d_ds_desc(4, 4));
    assert_eq!(ds_texture_hr, 0);
    let (srv_hr, srv) = create_view(device, 75, &texture);
    assert_eq!(srv_hr, 0);
    let (rtv_hr, rtv) = create_view(device, 76, &rt_texture);
    assert_eq!(rtv_hr, 0);
    let (dsv_hr, dsv) = create_view(device, 77, &ds_texture);
    assert_eq!(dsv_hr, 0);

    let cb = vcall!(fx.effect.0, 8, (*const u8) -> *mut c_void, (c"g_cb".as_ptr().cast()));
    assert!(!cb.is_null());
    assert_eq!(vcall!(cb, 25, (*mut c_void) -> i32, (buffer.0)), 0);
    let mut cb_out = ComPtr::null();
    assert_eq!(
        vcall!(cb, 26, (*mut *mut c_void) -> i32, (cb_out.as_mut_ptr())),
        0
    );
    assert!(!cb_out.is_null());
    let tb = vcall!(fx.effect.0, 8, (*const u8) -> *mut c_void, (c"g_tb".as_ptr().cast()));
    assert!(!tb.is_null());
    assert_eq!(vcall!(tb, 27, (*mut c_void) -> i32, (srv.0)), 0);
    let mut texbuf_out = ComPtr::null();
    assert_eq!(
        vcall!(tb, 28, (*mut *mut c_void) -> i32, (texbuf_out.as_mut_ptr())),
        0
    );
    assert!(!texbuf_out.is_null());

    let resource = cast_variable(variable(&fx.effect, b"g_tex\0"), 14);
    assert_eq!(vcall!(resource, 25, (*mut c_void) -> i32, (srv.0)), 0);
    let mut resource_out = ComPtr::null();
    assert_eq!(
        vcall!(resource, 26, (*mut *mut c_void) -> i32, (resource_out.as_mut_ptr())),
        0
    );
    assert!(!resource_out.is_null());
    let resource_array = cast_variable(variable(&fx.effect, b"g_texarr\0"), 14);
    let resources = [srv.0, srv.0];
    let mut resources_out = [ptr::null_mut::<c_void>(); 2];
    assert_eq!(
        vcall!(resource_array, 27, (*const *mut c_void, u32, u32) -> i32, (resources.as_ptr(), 0, 2)),
        0
    );
    assert_eq!(
        vcall!(resource_array, 28, (*mut *mut c_void, u32, u32) -> i32, (resources_out.as_mut_ptr(), 0, 2)),
        0
    );
    assert!(!resources_out[0].is_null());

    let rtvar = cast_variable(variable(&fx.effect, b"g_rtv\0"), 15);
    assert_eq!(vcall!(rtvar, 25, (*mut c_void) -> i32, (rtv.0)), 0);
    let mut rt_out = ComPtr::null();
    assert_eq!(
        vcall!(rtvar, 26, (*mut *mut c_void) -> i32, (rt_out.as_mut_ptr())),
        0
    );
    let rt_array = [rtv.0, rtv.0];
    let mut rt_array_out = [ptr::null_mut::<c_void>(); 2];
    assert_eq!(
        vcall!(rtvar, 27, (*const *mut c_void, u32, u32) -> i32, (rt_array.as_ptr(), 0, 1)),
        0
    );
    assert_eq!(
        vcall!(rtvar, 28, (*mut *mut c_void, u32, u32) -> i32, (rt_array_out.as_mut_ptr(), 0, 1)),
        0
    );

    let dsvar = cast_variable(variable(&fx.effect, b"g_dsv\0"), 16);
    assert_eq!(vcall!(dsvar, 25, (*mut c_void) -> i32, (dsv.0)), 0);
    let mut ds_out = ComPtr::null();
    assert_eq!(
        vcall!(dsvar, 26, (*mut *mut c_void) -> i32, (ds_out.as_mut_ptr())),
        0
    );
    let ds_array = [dsv.0, dsv.0];
    let mut ds_array_out = [ptr::null_mut::<c_void>(); 2];
    assert_eq!(
        vcall!(dsvar, 27, (*const *mut c_void, u32, u32) -> i32, (ds_array.as_ptr(), 0, 1)),
        0
    );
    assert_eq!(
        vcall!(dsvar, 28, (*mut *mut c_void, u32, u32) -> i32, (ds_array_out.as_mut_ptr(), 0, 1)),
        0
    );

    let shader_variable = cast_variable(variable(&fx.effect, b"g_vs\0"), 18);
    let mut effect_shader_desc = [0u64; 12];
    assert_eq!(
        vcall!(shader_variable, 25, (u32, *mut u64) -> i32, (0, effect_shader_desc.as_mut_ptr())),
        0
    );
    let mut vertex_shader = ComPtr::null();
    assert_eq!(
        vcall!(shader_variable, 26, (u32, *mut *mut c_void) -> i32, (0, vertex_shader.as_mut_ptr())),
        0
    );
    assert!(!vertex_shader.is_null());
    let mut geometry_shader = ComPtr::null();
    let _geometry_hr = vcall!(shader_variable, 27, (u32, *mut *mut c_void) -> i32, (0, geometry_shader.as_mut_ptr()));
    let mut pixel_shader = ComPtr::null();
    let _pixel_hr =
        vcall!(shader_variable, 28, (u32, *mut *mut c_void) -> i32, (0, pixel_shader.as_mut_ptr()));
    let mut signature_desc = [0u64; 12];
    assert_eq!(
        vcall!(shader_variable, 29, (u32, u32, *mut u64) -> i32, (0, 0, signature_desc.as_mut_ptr())),
        0
    );
    assert_eq!(
        vcall!(shader_variable, 30, (u32, u32, *mut u64) -> i32, (0, 0, signature_desc.as_mut_ptr())),
        0
    );

    let gs_variable = cast_variable(variable(&fx.effect, b"g_gs\0"), 18);
    let mut gs_out = ComPtr::null();
    assert_eq!(
        vcall!(gs_variable, 27, (u32, *mut *mut c_void) -> i32, (0, gs_out.as_mut_ptr())),
        0
    );
    assert!(!gs_out.is_null());
    let ps_variable = cast_variable(variable(&fx.effect, b"g_ps\0"), 18);
    let mut ps_out = ComPtr::null();
    assert_eq!(
        vcall!(ps_variable, 28, (u32, *mut *mut c_void) -> i32, (0, ps_out.as_mut_ptr())),
        0
    );
    assert!(!ps_out.is_null());

    let blend_variable = cast_variable(variable(&fx.effect, b"g_blend\0"), 19);
    let mut blend_state = ComPtr::null();
    let _blend_state_hr =
        vcall!(blend_variable, 25, (u32, *mut *mut c_void) -> i32, (0, blend_state.as_mut_ptr()));
    let mut blend_backing = [0u64; 16];
    let _blend_backing_hr =
        vcall!(blend_variable, 26, (u32, *mut u64) -> i32, (0, blend_backing.as_mut_ptr()));
    let depth_variable = cast_variable(variable(&fx.effect, b"g_ds\0"), 20);
    let mut depth_state = ComPtr::null();
    let _depth_state_hr =
        vcall!(depth_variable, 25, (u32, *mut *mut c_void) -> i32, (0, depth_state.as_mut_ptr()));
    let mut depth_backing = [0u64; 16];
    let _depth_backing_hr =
        vcall!(depth_variable, 26, (u32, *mut u64) -> i32, (0, depth_backing.as_mut_ptr()));
    let raster_variable = cast_variable(variable(&fx.effect, b"g_rs\0"), 21);
    let mut raster_state = ComPtr::null();
    let _raster_state_hr =
        vcall!(raster_variable, 25, (u32, *mut *mut c_void) -> i32, (0, raster_state.as_mut_ptr()));
    let mut raster_backing = [0u64; 16];
    let _raster_backing_hr =
        vcall!(raster_variable, 26, (u32, *mut u64) -> i32, (0, raster_backing.as_mut_ptr()));
    let sampler_variable = cast_variable(variable(&fx.effect, b"g_samp\0"), 22);
    let mut sampler_state = ComPtr::null();
    let _sampler_state_hr = vcall!(sampler_variable, 25, (u32, *mut *mut c_void) -> i32, (0, sampler_state.as_mut_ptr()));
    let mut sampler_backing = [0u64; 16];
    let _sampler_backing_hr =
        vcall!(sampler_variable, 26, (u32, *mut u64) -> i32, (0, sampler_backing.as_mut_ptr()));

    let (compile_hr, compiled, _errors) = compile_effect(FX_SOURCE, 0, 0);
    assert_eq!(compile_hr, 0);
    let (pool_hr, pool) = create_effect_pool(device, &compiled);
    assert_eq!(pool_hr, 0);
    assert!(!pool.is_null());
    let pooled_effect = vcall!(pool.0, 3, () -> *mut c_void, ());
    assert!(!pooled_effect.is_null());
    assert_ne!(vcall!(pooled_effect, 3, () -> i32, ()), 0);
    assert_ne!(vcall!(pooled_effect, 4, () -> i32, ()), 0);

    if let Some(d3d10) = Module::load("d3d10.dll") {
        if let Some(address) = d3d10.proc(b"D3D10DisassembleEffect\0") {
            type DisassembleEffect =
                unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> i32;
            let disassemble: DisassembleEffect = resolve(address);
            let mut disassembly = ComPtr::null();
            let hr = unsafe { disassemble(fx.effect.0, 0, disassembly.as_mut_ptr()) };
            assert_eq!(hr, 0);
            assert!(!disassembly.is_null());
        }
    }
}
