//! Native Direct2D command sink coverage: a custom ID2D1CommandSink1-5 implementation
//! receives everything the operating system decodes out of a recorded command list.

#![cfg(windows)]
#![allow(non_snake_case)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}

use std::cell::Cell;
use std::ptr;

use native::d2d::*;
use native::dxgi_util::guid;
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::{E_NOINTERFACE, E_POINTER, HRESULT, S_OK};
use winapi::um::d2d1::*;
use winapi::um::d2d1_1::{ID2D1CommandList, ID2D1CommandSink};
use winapi::um::dwrite::{DWRITE_GLYPH_RUN, DWRITE_GLYPH_RUN_DESCRIPTION};

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

const IID_COMMAND_SINK: native::dxgi_util::Guid =
    guid(0x54d7898a, 0xa061, 0x40a7, [0xbe, 0xc7, 0xe4, 0x65, 0xbc, 0xba, 0x2c, 0x4f]);
const IID_COMMAND_SINK1: native::dxgi_util::Guid =
    guid(0x9eb767fd, 0x4269, 0x4467, [0xb8, 0xc2, 0xeb, 0x30, 0xcb, 0x30, 0x57, 0x43]);
const IID_COMMAND_SINK2: native::dxgi_util::Guid =
    guid(0x3bab440e, 0x417e, 0x47df, [0xa2, 0xe2, 0xbc, 0x0b, 0xe6, 0xa0, 0x09, 0x16]);
const IID_COMMAND_SINK3: native::dxgi_util::Guid =
    guid(0x18079135, 0x4cf3, 0x4868, [0xbc, 0x8e, 0x06, 0x06, 0x7e, 0x6d, 0x24, 0x2d]);
const IID_COMMAND_SINK4: native::dxgi_util::Guid =
    guid(0xc78a6519, 0x40d6, 0x4218, [0xb2, 0xde, 0xbe, 0xee, 0xb7, 0x44, 0xbb, 0x3e]);
const IID_COMMAND_SINK5: native::dxgi_util::Guid =
    guid(0x7047dd26, 0xb1e7, 0x44a7, [0x95, 0x9a, 0x83, 0x49, 0xe2, 0x14, 0x4f, 0xa8]);

type Cvoid = winapi::ctypes::c_void;

// The macro-free explicit implementation: a method index per vtable entry keeps the
// assertions readable. Order must match the vtable layout exactly.
pub mod method {
    pub const BEGIN_DRAW: usize = 0;
    pub const END_DRAW: usize = 1;
    pub const SET_ANTIALIAS_MODE: usize = 2;
    pub const SET_TAGS: usize = 3;
    pub const SET_TEXT_ANTIALIAS_MODE: usize = 4;
    pub const SET_TEXT_RENDERING_PARAMS: usize = 5;
    pub const SET_TRANSFORM: usize = 6;
    pub const SET_PRIMITIVE_BLEND: usize = 7;
    pub const SET_UNIT_MODE: usize = 8;
    pub const CLEAR: usize = 9;
    pub const DRAW_GLYPH_RUN: usize = 10;
    pub const DRAW_LINE: usize = 11;
    pub const DRAW_GEOMETRY: usize = 12;
    pub const DRAW_RECTANGLE: usize = 13;
    pub const DRAW_BITMAP: usize = 14;
    pub const DRAW_IMAGE: usize = 15;
    pub const DRAW_GDI_METAFILE: usize = 16;
    pub const FILL_MESH: usize = 17;
    pub const FILL_OPACITY_MASK: usize = 18;
    pub const FILL_GEOMETRY: usize = 19;
    pub const FILL_RECTANGLE: usize = 20;
    pub const PUSH_AXIS_ALIGNED_CLIP: usize = 21;
    pub const PUSH_LAYER: usize = 22;
    pub const POP_AXIS_ALIGNED_CLIP: usize = 23;
    pub const POP_LAYER: usize = 24;
    pub const SET_PRIMITIVE_BLEND1: usize = 25;
    pub const DRAW_INK: usize = 26;
    pub const DRAW_GRADIENT_MESH: usize = 27;
    pub const DRAW_GDI_METAFILE2: usize = 28;
    pub const DRAW_SPRITE_BATCH: usize = 29;
    pub const SET_PRIMITIVE_BLEND2: usize = 30;
    pub const BLEND_IMAGE: usize = 31;
    pub const COUNT: usize = 32;
}

unsafe fn bump(this: *mut Cvoid, index: usize) -> HRESULT {
    let sink = this.cast::<Sink>();
    (*sink).counts[index].set((*sink).counts[index].get() + 1);
    S_OK
}

macro_rules! stubs {
    ($(($name:ident, $index:expr, ($($t:ty),*));)*) => {$(
        unsafe extern "system" fn $name(this: *mut Cvoid, $(_: $t,)*) -> HRESULT {
            bump(this, $index)
        }
    )*};
}

type P2F = D2D1_POINT_2F;
type Mat = D2D1_MATRIX_3X2_F;
type RectF = D2D1_RECT_F;
type ColorF = D2D1_COLOR_F;

stubs! {
    (begin_draw, method::BEGIN_DRAW, ());
    (end_draw, method::END_DRAW, ());
    (set_antialias_mode, method::SET_ANTIALIAS_MODE, (u32));
    (set_tags, method::SET_TAGS, (u64, u64));
    (set_text_antialias_mode, method::SET_TEXT_ANTIALIAS_MODE, (u32));
    (set_text_rendering_params, method::SET_TEXT_RENDERING_PARAMS, (*const Cvoid));
    (set_transform, method::SET_TRANSFORM, (*const Mat));
    (set_primitive_blend, method::SET_PRIMITIVE_BLEND, (u32));
    (set_unit_mode, method::SET_UNIT_MODE, (u32));
    (clear, method::CLEAR, (*const ColorF));
    (draw_glyph_run, method::DRAW_GLYPH_RUN, (P2F, *const DWRITE_GLYPH_RUN, *const DWRITE_GLYPH_RUN_DESCRIPTION, *const Cvoid, u32));
    (draw_line, method::DRAW_LINE, (P2F, P2F, *const Cvoid, f32, *const Cvoid));
    (draw_geometry, method::DRAW_GEOMETRY, (*const Cvoid, *const Cvoid, f32, *const Cvoid));
    (draw_rectangle, method::DRAW_RECTANGLE, (*const RectF, *const Cvoid, f32, *const Cvoid));
    (draw_bitmap, method::DRAW_BITMAP, (*const Cvoid, *const RectF, f32, u32, *const RectF, *const Cvoid));
    (draw_image, method::DRAW_IMAGE, (*const Cvoid, *const P2F, *const RectF, u32, u32));
    (draw_gdi_metafile, method::DRAW_GDI_METAFILE, (*const Cvoid, *const P2F));
    (fill_mesh, method::FILL_MESH, (*const Cvoid, *const Cvoid));
    (fill_opacity_mask, method::FILL_OPACITY_MASK, (*const Cvoid, *const Cvoid, *const RectF, *const RectF));
    (fill_geometry, method::FILL_GEOMETRY, (*const Cvoid, *const Cvoid, *const Cvoid));
    (fill_rectangle, method::FILL_RECTANGLE, (*const RectF, *const Cvoid));
    (push_axis_aligned_clip, method::PUSH_AXIS_ALIGNED_CLIP, (*const RectF, u32));
    (push_layer, method::PUSH_LAYER, (*const Cvoid, *const Cvoid));
    (pop_axis_aligned_clip, method::POP_AXIS_ALIGNED_CLIP, ());
    (pop_layer, method::POP_LAYER, ());
    (set_primitive_blend1, method::SET_PRIMITIVE_BLEND1, (u32));
    (draw_ink, method::DRAW_INK, (*const Cvoid, *const Cvoid, *const Cvoid));
    (draw_gradient_mesh, method::DRAW_GRADIENT_MESH, (*const Cvoid));
    (draw_gdi_metafile2, method::DRAW_GDI_METAFILE2, (*const Cvoid, *const RectF, *const RectF));
    (draw_sprite_batch, method::DRAW_SPRITE_BATCH, (*const Cvoid, u32, u32, *const Cvoid, u32, u32));
    (set_primitive_blend2, method::SET_PRIMITIVE_BLEND2, (u32));
    (blend_image, method::BLEND_IMAGE, (*const Cvoid, u32, *const P2F, *const RectF, u32));
}

#[repr(C)]
pub struct SinkVtbl {
    pub query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> HRESULT,
    pub add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    pub release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    pub begin_draw: unsafe extern "system" fn(*mut Cvoid) -> HRESULT,
    pub end_draw: unsafe extern "system" fn(*mut Cvoid) -> HRESULT,
    pub set_antialias_mode: unsafe extern "system" fn(*mut Cvoid, u32) -> HRESULT,
    pub set_tags: unsafe extern "system" fn(*mut Cvoid, u64, u64) -> HRESULT,
    pub set_text_antialias_mode: unsafe extern "system" fn(*mut Cvoid, u32) -> HRESULT,
    pub set_text_rendering_params: unsafe extern "system" fn(*mut Cvoid, *const Cvoid) -> HRESULT,
    pub set_transform: unsafe extern "system" fn(*mut Cvoid, *const Mat) -> HRESULT,
    pub set_primitive_blend: unsafe extern "system" fn(*mut Cvoid, u32) -> HRESULT,
    pub set_unit_mode: unsafe extern "system" fn(*mut Cvoid, u32) -> HRESULT,
    pub clear: unsafe extern "system" fn(*mut Cvoid, *const ColorF) -> HRESULT,
    pub draw_glyph_run: unsafe extern "system" fn(*mut Cvoid, P2F, *const DWRITE_GLYPH_RUN, *const DWRITE_GLYPH_RUN_DESCRIPTION, *const Cvoid, u32) -> HRESULT,
    pub draw_line: unsafe extern "system" fn(*mut Cvoid, P2F, P2F, *const Cvoid, f32, *const Cvoid) -> HRESULT,
    pub draw_geometry: unsafe extern "system" fn(*mut Cvoid, *const Cvoid, *const Cvoid, f32, *const Cvoid) -> HRESULT,
    pub draw_rectangle: unsafe extern "system" fn(*mut Cvoid, *const RectF, *const Cvoid, f32, *const Cvoid) -> HRESULT,
    pub draw_bitmap: unsafe extern "system" fn(*mut Cvoid, *const Cvoid, *const RectF, f32, u32, *const RectF, *const Cvoid) -> HRESULT,
    pub draw_image: unsafe extern "system" fn(*mut Cvoid, *const Cvoid, *const P2F, *const RectF, u32, u32) -> HRESULT,
    pub draw_gdi_metafile: unsafe extern "system" fn(*mut Cvoid, *const Cvoid, *const P2F) -> HRESULT,
    pub fill_mesh: unsafe extern "system" fn(*mut Cvoid, *const Cvoid, *const Cvoid) -> HRESULT,
    pub fill_opacity_mask: unsafe extern "system" fn(*mut Cvoid, *const Cvoid, *const Cvoid, *const RectF, *const RectF) -> HRESULT,
    pub fill_geometry: unsafe extern "system" fn(*mut Cvoid, *const Cvoid, *const Cvoid, *const Cvoid) -> HRESULT,
    pub fill_rectangle: unsafe extern "system" fn(*mut Cvoid, *const RectF, *const Cvoid) -> HRESULT,
    pub push_axis_aligned_clip: unsafe extern "system" fn(*mut Cvoid, *const RectF, u32) -> HRESULT,
    pub push_layer: unsafe extern "system" fn(*mut Cvoid, *const Cvoid, *const Cvoid) -> HRESULT,
    pub pop_axis_aligned_clip: unsafe extern "system" fn(*mut Cvoid) -> HRESULT,
    pub pop_layer: unsafe extern "system" fn(*mut Cvoid) -> HRESULT,
    pub set_primitive_blend1: unsafe extern "system" fn(*mut Cvoid, u32) -> HRESULT,
    pub draw_ink: unsafe extern "system" fn(*mut Cvoid, *const Cvoid, *const Cvoid, *const Cvoid) -> HRESULT,
    pub draw_gradient_mesh: unsafe extern "system" fn(*mut Cvoid, *const Cvoid) -> HRESULT,
    pub draw_gdi_metafile2: unsafe extern "system" fn(*mut Cvoid, *const Cvoid, *const RectF, *const RectF) -> HRESULT,
    pub draw_sprite_batch: unsafe extern "system" fn(*mut Cvoid, *const Cvoid, u32, u32, *const Cvoid, u32, u32) -> HRESULT,
    pub set_primitive_blend2: unsafe extern "system" fn(*mut Cvoid, u32) -> HRESULT,
    pub blend_image: unsafe extern "system" fn(*mut Cvoid, *const Cvoid, u32, *const P2F, *const RectF, u32) -> HRESULT,
}

#[repr(C)]
pub struct Sink {
    pub vtbl: &'static SinkVtbl,
    pub refcount: Cell<u32>,
    pub counts: [Cell<u32>; method::COUNT],
    pub max_version: Cell<u32>,
}

unsafe extern "system" fn sink_query_interface(
    this: *mut Cvoid,
    iid: *const GUID,
    out: *mut *mut Cvoid,
) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    let versioned = [
        IID_COMMAND_SINK,
        IID_COMMAND_SINK1,
        IID_COMMAND_SINK2,
        IID_COMMAND_SINK3,
        IID_COMMAND_SINK4,
        IID_COMMAND_SINK5,
    ];
    let cap = (*this.cast::<Sink>()).max_version.get();
    if *iid == unknown || versioned.iter().enumerate().any(|(v, g)| g == &*iid && v as u32 <= cap) {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    E_NOINTERFACE
}

unsafe extern "system" fn add_ref_fn(this: *mut Cvoid) -> u32 {
    object_add_ref(this)
}

unsafe extern "system" fn release_fn(this: *mut Cvoid) -> u32 {
    object_release(this)
}

static SINK_VTBL: SinkVtbl = SinkVtbl {
    query_interface: sink_query_interface,
    add_ref: add_ref_fn,
    release: release_fn,
    begin_draw,
    end_draw,
    set_antialias_mode,
    set_tags,
    set_text_antialias_mode,
    set_text_rendering_params,
    set_transform,
    set_primitive_blend,
    set_unit_mode,
    clear,
    draw_glyph_run,
    draw_line,
    draw_geometry,
    draw_rectangle,
    draw_bitmap,
    draw_image,
    draw_gdi_metafile,
    fill_mesh,
    fill_opacity_mask,
    fill_geometry,
    fill_rectangle,
    push_axis_aligned_clip,
    push_layer,
    pop_axis_aligned_clip,
    pop_layer,
    set_primitive_blend1,
    draw_ink,
    draw_gradient_mesh,
    draw_gdi_metafile2,
    draw_sprite_batch,
    set_primitive_blend2,
    blend_image,
};

fn sink_capped(max_version: u32) -> *mut Sink {
    const Z: Cell<u32> = Cell::new(0);
    new_object(Sink {
        vtbl: &SINK_VTBL,
        refcount: Cell::new(1),
        counts: [Z; method::COUNT],
        max_version: Cell::new(max_version),
    })
}

fn sink() -> *mut Sink {
    sink_capped(5)
}

use winapi::um::d2d1_2::ID2D1DeviceContext1;
use winapi::um::d2d1_3::{ID2D1DeviceContext2, ID2D1SpriteBatch};
use winapi::um::d2d1_3::{ID2D1DeviceContext3, ID2D1DeviceContext6};
use winapi::um::d2d1_1::D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR;
use winapi::um::dcommon::DWRITE_MEASURING_MODE_NATURAL;
use winapi::um::d2d1effects::D2D1_BLEND_MODE_MULTIPLY;

#[test]
fn d2d_command_list_streams_recorded_commands_into_sink() {
    let Some(dev) = device() else {
        skip("device creation failed");
        return;
    };
    unsafe {
        let context = dev.context.0;
        let mut list = Com::<ID2D1CommandList>::null();
        assert_eq!((*context).CreateCommandList(list.as_mut_ptr()), S_OK);

        let red = D2D1_COLOR_F { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
        let mut brush = Com::<ID2D1SolidColorBrush>::null();
        assert_eq!((*context).CreateSolidColorBrush(&red, ptr::null(), brush.as_mut_ptr()), S_OK);
        let mut geometry = Com::<ID2D1RectangleGeometry>::null();
        assert_eq!(
            (*dev.factory.0).CreateRectangleGeometry(&rect(0.0, 0.0, 10.0, 10.0), geometry.as_mut_ptr()),
            S_OK
        );
        let bitmap_props = bitmap_properties1(0);
        let mut bitmap = Com::<winapi::um::d2d1_1::ID2D1Bitmap1>::null();
        assert_eq!(
            (*context).CreateBitmap(
                D2D1_SIZE_U { width: 4, height: 4 },
                ptr::null(),
                0,
                &bitmap_props,
                bitmap.as_mut_ptr(),
            ),
            S_OK
        );
        let mut mesh = Com::<ID2D1Mesh>::null();
        assert_eq!((*context).CreateMesh(mesh.as_mut_ptr()), S_OK);
        // FillMesh and FillOpacityMask only record in aliased mode, and the mesh must
        // be closed: write one triangle through the tessellation sink.
        let mut mesh_sink: *mut ID2D1TessellationSink = ptr::null_mut();
        assert_eq!((*mesh.0).Open(&mut mesh_sink), S_OK);
        let triangle = [D2D1_TRIANGLE { point1: point(0.0, 0.0), point2: point(4.0, 0.0), point3: point(0.0, 4.0) }];
        (*mesh_sink).AddTriangles(triangle.as_ptr(), 1);
        assert_eq!((*mesh_sink).Close(), S_OK);
        (*(mesh_sink as *mut winapi::um::unknwnbase::IUnknown)).Release();
        let mut layer = Com::<ID2D1Layer>::null();
        assert_eq!((*context).CreateLayer(ptr::null(), layer.as_mut_ptr()), S_OK);

        (*context).SetTarget(list.0.cast());
        (*context).BeginDraw();
        (*context).SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
        (*context).SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        (*context).SetTags(1, 2);
        let matrix = identity();
        (*context).SetTransform(&matrix);
        (*context).SetPrimitiveBlend(winapi::um::d2d1_1::D2D1_PRIMITIVE_BLEND_COPY);
        (*context).SetUnitMode(winapi::um::d2d1_1::D2D1_UNIT_MODE_PIXELS);
        (*context).SetTextRenderingParams(ptr::null_mut());
        (*context).Clear(&red);
        (*context).DrawLine(
            point(0.0, 0.0),
            point(4.0, 4.0),
            brush.0.cast(),
            1.0,
            ptr::null_mut(),
        );
        (*context).DrawGeometry(geometry.0.cast(), brush.0.cast(), 1.0, ptr::null_mut());
        (*context).FillGeometry(geometry.0.cast(), brush.0.cast(), ptr::null_mut());
        let bounds = rect(0.0, 0.0, 4.0, 4.0);
        (*context).DrawRectangle(&bounds, brush.0.cast(), 1.0, ptr::null_mut());
        (*context).FillRectangle(&bounds, brush.0.cast());
        (*context).DrawBitmap(
            bitmap.0.cast(),
            &bounds,
            1.0,
            D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
            ptr::null(),
            ptr::null(),
        );
        (*context).DrawImage(
            bitmap.0.cast(),
            ptr::null(),
            ptr::null(),
            D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
            winapi::um::d2d1_1::D2D1_COMPOSITE_MODE_SOURCE_OVER,
        );
        (*context).FillMesh(mesh.0, brush.0.cast());
        (*context).FillOpacityMask(bitmap.0.cast(), brush.0.cast(), &bounds, &bounds);
        (*context).PushAxisAlignedClip(&bounds, D2D1_ANTIALIAS_MODE_ALIASED);
        (*context).PopAxisAlignedClip();
        let layer_params: winapi::um::d2d1_1::D2D1_LAYER_PARAMETERS1 = std::mem::zeroed();
        (*context).PushLayer(&layer_params, layer.0);
        (*context).PopLayer();

        // Glyph run recording with the shared DirectWrite font helper.
        if let Some(text) = dwrite() {
            if let Some(face) = font_face(text.factory.0) {
                let glyph_index = 0u16;
                let glyph_advance = 8.0f32;
                let glyph_offset = winapi::um::dwrite::DWRITE_GLYPH_OFFSET {
                    advanceOffset: 0.0,
                    ascenderOffset: 0.0,
                };
                let glyph_run = winapi::um::dwrite::DWRITE_GLYPH_RUN {
                    fontFace: face.face.0,
                    fontEmSize: 12.0,
                    glyphCount: 1,
                    glyphIndices: &glyph_index,
                    glyphAdvances: &glyph_advance,
                    glyphOffsets: &glyph_offset,
                    isSideways: 0,
                    bidiLevel: 0,
                };
                (*context).DrawGlyphRun(
                    point(0.0, 0.0),
                    &glyph_run,
                    ptr::null(),
                    brush.0.cast(),
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
        }

        // DeviceContext1/2/3/6-only commands.
        let context1 = dev.context.query::<ID2D1DeviceContext1>();
        if let Some(c1) = context1.as_ref() {
            if let Some((metafile, _stream)) = gdi_metafile(dev.factory.0) {
                (*c1.0).DrawGdiMetafile(metafile.0, ptr::null());
            }
        }
        let context2 = dev.context.query::<ID2D1DeviceContext2>();
        if let Some(c2) = context2.as_ref() {
            let mut ink = Com::<winapi::um::d2d1_3::ID2D1Ink>::null();
            let ink_point = winapi::um::d2d1_3::D2D1_INK_POINT { x: 0.0, y: 0.0, radius: 1.0 };
            if (*c2.0).CreateInk(&ink_point, ink.as_mut_ptr()) == S_OK {
                (*c2.0).DrawInk(ink.0, brush.0.cast(), ptr::null_mut());
            }
            let patch: winapi::um::d2d1_3::D2D1_GRADIENT_MESH_PATCH = std::mem::zeroed();
            let mut mesh_gradient = Com::<winapi::um::d2d1_3::ID2D1GradientMesh>::null();
            if (*c2.0).CreateGradientMesh(&patch, 1, mesh_gradient.as_mut_ptr()) == S_OK {
                (*c2.0).DrawGradientMesh(mesh_gradient.0);
            }
            if let Some((metafile, _stream)) = gdi_metafile(dev.factory.0) {
                let source = rect(0.0, 0.0, 8.0, 8.0);
                (*c2.0).DrawGdiMetafile(metafile.0, &source, ptr::null());
            }
        }
        // Sprite batches record fine into a command list in aliased mode; the batch
        // itself is filled through its own vtable (AddSprites is slot 4 — winapi
        // mislabels the method order) and then drawn as one recorded command.
        if let Some(c3) = dev.context.query::<ID2D1DeviceContext3>().as_ref() {
            let mut sprites = Com::<ID2D1SpriteBatch>::null();
            if (*c3.0).CreateSpriteBatch(sprites.as_mut_ptr()) == S_OK {
                let dest = rect(0.0, 0.0, 4.0, 4.0);
                let src = D2D1_RECT_U { left: 0, top: 0, right: 4, bottom: 4 };
                let tint = D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
                type AddSprites = unsafe extern "system" fn(
                    *mut winapi::ctypes::c_void, u32, *const D2D1_RECT_F, *const D2D1_RECT_U,
                    *const D2D1_COLOR_F, *const D2D1_MATRIX_3X2_F, u32, u32, u32, u32,
                ) -> i32;
                let add: AddSprites = native::dxgi_util::vtable(sprites.0.cast(), 4);
                assert_eq!(add(sprites.0.cast(), 1, &dest, &src, &tint, &matrix, 0, 0, 0, 0), S_OK);
                (*c3.0).DrawSpriteBatch(
                    sprites.0, 0, 1, bitmap.0.cast(),
                    D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, 0,
                );
            }
        }
        let context6 = dev.context.query::<ID2D1DeviceContext6>();
        if let Some(c6) = context6.as_ref() {
            (*c6.0).BlendImage(
                bitmap.0.cast(),
                D2D1_BLEND_MODE_MULTIPLY,
                ptr::null(),
                ptr::null(),
                D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
            );
        }

        assert_eq!((*context).EndDraw(ptr::null_mut(), ptr::null_mut()), S_OK);
        assert_eq!((*list.0).Close(), S_OK);

        // Stream into the full-version sink: the operating system decodes every
        // recorded command and dispatches it through the sink vtables.
        let s = sink();
        assert_eq!((*list.0).Stream(s as *const ID2D1CommandSink), S_OK);
        let count = |index: usize| (*s).counts[index].get();
        // State-setting commands are dispatched once for the captured state bundle
        // and once for the explicit call; drawing commands dispatch exactly once.
        assert!(count(method::DRAW_SPRITE_BATCH) >= 1);
        assert_eq!(count(method::BEGIN_DRAW), 1);
        assert_eq!(count(method::END_DRAW), 1);
        assert!(count(method::SET_ANTIALIAS_MODE) >= 1);
        assert!(count(method::SET_TEXT_ANTIALIAS_MODE) >= 1);
        assert!(count(method::SET_TAGS) >= 1);
        assert!(count(method::SET_TRANSFORM) >= 1);
        assert!(count(method::SET_PRIMITIVE_BLEND2) >= 1 || count(method::SET_PRIMITIVE_BLEND1) >= 1 || count(method::SET_PRIMITIVE_BLEND) >= 1);
        assert!(count(method::SET_UNIT_MODE) >= 1);
        assert!(count(method::SET_TEXT_RENDERING_PARAMS) >= 1);
        assert_eq!(count(method::CLEAR), 1);
        assert_eq!(count(method::DRAW_LINE), 1);
                assert_eq!(count(method::DRAW_GEOMETRY), 1);
        assert_eq!(count(method::FILL_GEOMETRY), 1);
        assert_eq!(count(method::DRAW_RECTANGLE), 1);
        assert_eq!(count(method::FILL_RECTANGLE), 1);
        assert_eq!(count(method::DRAW_BITMAP), 1);
        assert_eq!(count(method::DRAW_IMAGE), 1);
        assert_eq!(count(method::FILL_MESH), 1);
        assert_eq!(count(method::FILL_OPACITY_MASK), 1);
        assert_eq!(count(method::PUSH_AXIS_ALIGNED_CLIP), 1);
        assert_eq!(count(method::POP_AXIS_ALIGNED_CLIP), 1);
        assert_eq!(count(method::PUSH_LAYER), 1);
        assert_eq!(count(method::POP_LAYER), 1);
        assert_eq!(count(method::DRAW_GLYPH_RUN), 1);
        if context1.is_some() {
            assert_eq!(count(method::DRAW_GDI_METAFILE), 1);
        }
        if context2.is_some() {
            assert_eq!(count(method::DRAW_INK), 1);
            assert_eq!(count(method::DRAW_GRADIENT_MESH), 1);
            assert!(count(method::DRAW_GDI_METAFILE2) >= 1);
        }
        if context6.is_some() {
            assert_eq!(count(method::BLEND_IMAGE), 1);
        }
    }
}

#[test]
fn d2d_command_sink_version_fallbacks_for_primitive_blend() {
    let Some(dev) = device() else {
        skip("device creation failed");
        return;
    };
    unsafe {
        // A command list holding only a primitive-blend command streams into
        // version-limited sinks without error. The blend itself arrives in the base
        // form because PRIMITIVE_BLEND_COPY is expressible in the oldest variant.
        let context = dev.context.0;
        let make_list = |list: &mut Com<ID2D1CommandList>| {
            assert_eq!((*context).CreateCommandList(list.as_mut_ptr()), S_OK);
            (*context).SetTarget(list.0.cast());
            (*context).BeginDraw();
            (*context).SetPrimitiveBlend(winapi::um::d2d1_1::D2D1_PRIMITIVE_BLEND_COPY);
            assert_eq!((*context).EndDraw(ptr::null_mut(), ptr::null_mut()), S_OK);
            assert_eq!((*list.0).Close(), S_OK);
        };

        for (version, expect) in [
            (0u32, method::SET_PRIMITIVE_BLEND),
            (1, method::SET_PRIMITIVE_BLEND),
            (4, method::SET_PRIMITIVE_BLEND),
        ] {
            let mut list = Com::<ID2D1CommandList>::null();
            make_list(&mut list);
            let s = sink_capped(version);
            assert_eq!((*list.0).Stream(s as *const ID2D1CommandSink), S_OK);
            assert!((*s).counts[expect].get() >= 1, "version {version}");
        }
        (*context).SetTarget(ptr::null_mut());
    }
}
