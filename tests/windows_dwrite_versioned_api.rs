//! Native DirectWrite coverage for the versioned format, layout and analyzer
//! surfaces introduced after the original Windows 7 interfaces.

#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}
mod pairs;

use std::ptr;

use pairs::zip_eq;

use native::d2d::*;
use native::dxgi_util::wide;
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::dwrite::*;
use winapi::um::unknwnbase::IUnknown;
use winapi::Interface;

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn dwrite_factory() -> Option<Com<IDWriteFactory>> {
    use native::dxgi_util::{resolve, Module};
    let module = Module::load("dwrite.dll")?;
    let address = module.proc(b"DWriteCreateFactory\x00")?;
    type CreateFactory = unsafe extern "system" fn(u32, *const GUID, *mut *mut IUnknown) -> i32;
    let create: CreateFactory = unsafe { resolve(address) };
    let mut factory = ptr::null_mut();
    let hr = unsafe { create(DWRITE_FACTORY_TYPE_SHARED, &IDWriteFactory::uuidof(), &mut factory) };
    (hr == S_OK && !factory.is_null()).then_some(Com(factory.cast::<IDWriteFactory>()))
}

unsafe fn make_layout(factory: *mut IDWriteFactory, width: f32, height: f32) -> Option<Com<IDWriteTextLayout>> {
    let mut format: *mut IDWriteTextFormat = ptr::null_mut();
    let name = wide("Segoe UI");
    let locale = wide("en-us");
    if (*factory).CreateTextFormat(
        name.as_ptr(),
        ptr::null_mut(),
        DWRITE_FONT_WEIGHT_NORMAL,
        DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_STRETCH_NORMAL,
        14.0,
        locale.as_ptr(),
        &mut format,
    ) != S_OK
    {
        return None;
    }
    let text = wide("versioned layout probe text");
    let mut layout = Com::<IDWriteTextLayout>::null();
    let hr = (*factory).CreateTextLayout(text.as_ptr(), 27, format, width, height, layout.as_mut_ptr());
    (*(format.cast::<IUnknown>())).Release();
    (hr == S_OK && !layout.is_null()).then_some(layout)
}

#[test]
fn dwrite_text_format_versioned_surfaces() {
    use winapi::um::dwrite_1::DWRITE_VERTICAL_GLYPH_ORIENTATION_STACKED;
    use winapi::um::dwrite_2::{IDWriteTextFormat1, DWRITE_OPTICAL_ALIGNMENT_NO_SIDE_BEARINGS};
    use winapi::um::dwrite_3::DWRITE_LINE_SPACING;
    use winapi::um::dwrite_3::IDWriteTextFormat2;
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let mut format: *mut IDWriteTextFormat = ptr::null_mut();
        let name = wide("Segoe UI");
        let locale = wide("en-us");
        assert_eq!(
            (*factory.0).CreateTextFormat(
                name.as_ptr(),
                ptr::null_mut(),
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                14.0,
                locale.as_ptr(),
                &mut format,
            ),
            S_OK
        );
        let format_com = Com(format);

        // Format1: wrapping and alignment toggles round trip.
        let Some(f1) = format_com.query::<IDWriteTextFormat1>() else {
            skip("IDWriteTextFormat1 unavailable");
            return;
        };
        assert_eq!((*f1.0).SetLastLineWrapping(0), S_OK);
        assert_eq!((*f1.0).GetLastLineWrapping(), 0);
        assert_eq!((*f1.0).SetLastLineWrapping(1), S_OK);
        assert_eq!((*f1.0).GetLastLineWrapping(), 1);
        assert_eq!((*f1.0).SetOpticalAlignment(DWRITE_OPTICAL_ALIGNMENT_NO_SIDE_BEARINGS), S_OK);
        assert_eq!((*f1.0).GetOpticalAlignment(), DWRITE_OPTICAL_ALIGNMENT_NO_SIDE_BEARINGS);
        assert_eq!((*f1.0).SetVerticalGlyphOrientation(DWRITE_VERTICAL_GLYPH_ORIENTATION_STACKED), S_OK);
        assert_eq!((*f1.0).GetVerticalGlyphOrientation(), DWRITE_VERTICAL_GLYPH_ORIENTATION_STACKED);
        assert_eq!((*f1.0).SetFontFallback(ptr::null_mut()), S_OK);
        let mut fallback: *mut winapi::um::dwrite_2::IDWriteFontFallback = ptr::null_mut();
        assert_eq!((*f1.0).GetFontFallback(&mut fallback), S_OK);
        if !fallback.is_null() {
            (*(fallback.cast::<IUnknown>())).Release();
        }

        // Format2: the uniform line spacing struct round trip.
        let Some(f2) = format_com.query::<IDWriteTextFormat2>() else {
            skip("IDWriteTextFormat2 unavailable");
            return;
        };
        let spacing = DWRITE_LINE_SPACING {
            method: DWRITE_LINE_SPACING_METHOD_UNIFORM,
            height: 30.0,
            baseline: 24.0,
            leadingBefore: 0.0,
            fontLineGapUsage: 0,
        };
        assert_eq!((*f2.0).SetLineSpacing(&spacing), S_OK);
        let mut read_spacing: DWRITE_LINE_SPACING = std::mem::zeroed();
        assert_eq!((*f2.0).GetLineSpacing(&mut read_spacing), S_OK);
        assert_eq!(read_spacing.method, DWRITE_LINE_SPACING_METHOD_UNIFORM);
        assert_eq!(read_spacing.height, 30.0);

    }
}

#[test]
fn dwrite_text_layout_versioned_surfaces() {
    use winapi::um::dwrite_1::IDWriteTextLayout1;
    use winapi::um::dwrite_2::IDWriteTextLayout2;
    use winapi::um::dwrite_3::IDWriteTextLayout3;
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let Some(layout) = make_layout(factory.0, 300.0, 200.0) else {
            skip("layout creation failed");
            return;
        };
        let range = DWRITE_TEXT_RANGE { startPosition: 0, length: 8 };

        // Layout1: character spacing and pair kerning on ranges.
        let Some(l1) = layout.query::<IDWriteTextLayout1>() else {
            skip("IDWriteTextLayout1 unavailable");
            return;
        };
        assert_eq!((*l1.0).SetCharacterSpacing(1.5, 0.5, 0.0, range), S_OK);
        let mut leading = 0.0f32;
        let mut trailing = 0.0f32;
        let mut minimum = 0.0f32;
        let mut read_range = DWRITE_TEXT_RANGE { startPosition: 99, length: 0 };
        assert_eq!((*l1.0).GetCharacterSpacing(0, &mut leading, &mut trailing, &mut minimum, &mut read_range), S_OK);
        assert_eq!(leading, 1.5);
        assert_eq!(read_range.length, 8, "the spacing range covers the styled span");
        assert_eq!((*l1.0).SetPairKerning(1, range), S_OK);
        let mut kerning = 0i32;
        assert_eq!((*l1.0).GetPairKerning(0, &mut kerning, ptr::null_mut()), S_OK);
        assert_ne!(kerning, 0);

        // Layout2: the format1-style property surface redeclared on the layout.
        let Some(l2) = layout.query::<IDWriteTextLayout2>() else {
            skip("IDWriteTextLayout2 unavailable");
            return;
        };
        assert_eq!((*l2.0).SetLastLineWrapping(0), S_OK);
        assert_eq!((*l2.0).GetLastLineWrapping(), 0);
        assert_eq!(
            (*l2.0).SetOpticalAlignment(winapi::um::dwrite_2::DWRITE_OPTICAL_ALIGNMENT_NO_SIDE_BEARINGS),
            S_OK
        );
        assert_eq!(
            (*l2.0).GetOpticalAlignment(),
            winapi::um::dwrite_2::DWRITE_OPTICAL_ALIGNMENT_NO_SIDE_BEARINGS
        );
        assert_eq!(
            (*l2.0).SetVerticalGlyphOrientation(winapi::um::dwrite_1::DWRITE_VERTICAL_GLYPH_ORIENTATION_STACKED),
            S_OK
        );
        assert_eq!(
            (*l2.0).GetVerticalGlyphOrientation(),
            winapi::um::dwrite_1::DWRITE_VERTICAL_GLYPH_ORIENTATION_STACKED
        );
        assert_eq!((*l2.0).SetFontFallback(ptr::null_mut()), S_OK);
        let mut fallback: *mut winapi::um::dwrite_2::IDWriteFontFallback = ptr::null_mut();
        assert_eq!((*l2.0).GetFontFallback(&mut fallback), S_OK);
        if !fallback.is_null() {
            (*(fallback.cast::<IUnknown>())).Release();
        }
        // The versioned metrics struct carries height depth detail.
        let mut metrics1: winapi::um::dwrite_2::DWRITE_TEXT_METRICS1 = std::mem::zeroed();
        assert_eq!((*l2.0).GetMetrics(&mut metrics1), S_OK);
        assert!(metrics1.height > 0.0);

        // Layout3: uniform line spacing + versioned line metrics + invalidation.
        let Some(l3) = layout.query::<IDWriteTextLayout3>() else {
            skip("IDWriteTextLayout3 unavailable");
            return;
        };
        let spacing = winapi::um::dwrite_3::DWRITE_LINE_SPACING {
            method: DWRITE_LINE_SPACING_METHOD_UNIFORM,
            height: 32.0,
            baseline: 26.0,
            leadingBefore: 0.0,
            fontLineGapUsage: 0,
        };
        assert_eq!((*l3.0).SetLineSpacing(&spacing), S_OK);
        let mut read_spacing: winapi::um::dwrite_3::DWRITE_LINE_SPACING = std::mem::zeroed();
        assert_eq!((*l3.0).GetLineSpacing(&mut read_spacing), S_OK);
        assert_eq!(read_spacing.height, 32.0);
        assert_eq!((*l3.0).InvalidateLayout(), S_OK);
        let mut line_count = 0u32;
        let hr = (*l3.0).GetLineMetrics(ptr::null_mut(), 0, &mut line_count);
        assert!(hr == S_OK || hr == 0x8007007au32 as i32, "line metrics count hr={hr:#x}");
        assert!(line_count >= 1);
        let mut lines = vec![std::mem::zeroed::<winapi::um::dwrite_3::DWRITE_LINE_METRICS1>(); line_count as usize];
        assert_eq!((*l3.0).GetLineMetrics(lines.as_mut_ptr(), line_count, &mut line_count), S_OK);
    }
}

// -- versioned analysis source/sink (vertical glyph orientation) ------------------

const IID_ANALYSIS_SOURCE1: native::dxgi_util::Guid =
    guid(0x639cfad8, 0x0fb4, 0x4b21, [0xa5, 0x8a, 0x06, 0x79, 0x20, 0x12, 0x00, 0x09]);
const IID_ANALYSIS_SINK1: native::dxgi_util::Guid =
    guid(0xb0d941a0, 0x85e7, 0x4d8b, [0x9f, 0xd3, 0x5c, 0xed, 0x99, 0x34, 0x48, 0x2a]);
const IID_ANALYSIS_SOURCE0: native::dxgi_util::Guid =
    guid(0x688e1a58, 0x5094, 0x47c8, [0xad, 0xc8, 0xfb, 0xea, 0x60, 0xed, 0xae, 0x0f]);
const IID_ANALYSIS_SINK0: native::dxgi_util::Guid =
    guid(0x5810cd44, 0x0ca0, 0x4701, [0xb3, 0xae, 0xbe, 0xe5, 0x18, 0x3f, 0x2f, 0x6f]);

use std::cell::Cell;
use std::sync::atomic::Ordering;
use native::dxgi_util::guid;
use winapi::ctypes::c_void as Cvoid2;

static VERT_ORIENTATION_QUERIES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static VERT_ORIENTATION_DELIVERED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

// The Source1 vtable appends GetVerticalGlyphOrientation to the eight base slots.
#[repr(C)]
struct Source1Vtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid2, *const GUID, *mut *mut Cvoid2) -> i32,
    add_ref: unsafe extern "system" fn(*mut Cvoid2) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid2) -> u32,
    get_text_at_position: unsafe extern "system" fn(*mut Cvoid2, u32, *mut *const u16, *mut u32) -> i32,
    get_text_before_position: unsafe extern "system" fn(*mut Cvoid2, u32, *mut *const u16, *mut u32) -> i32,
    get_paragraph_reading_direction: unsafe extern "system" fn(*mut Cvoid2) -> u32,
    get_locale_name: unsafe extern "system" fn(*mut Cvoid2, u32, *mut u32, *mut *const u16) -> i32,
    get_number_substitution: unsafe extern "system" fn(*mut Cvoid2, u32, *mut u32, *mut *mut Cvoid2) -> i32,
    get_vertical_glyph_orientation: unsafe extern "system" fn(*mut Cvoid2, u32, *mut u32, *mut u32, *mut u8) -> i32,
}

#[repr(C)]
struct VertSource {
    vtbl: &'static Source1Vtbl,
    refcount: Cell<u32>,
    text: Vec<u16>,
    locale: Vec<u16>,
}

unsafe extern "system" fn vsource_qi(this: *mut Cvoid2, iid: *const GUID, out: *mut *mut Cvoid2) -> i32 {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_ANALYSIS_SOURCE1 || *iid == IID_ANALYSIS_SOURCE0 {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn vsource_text_at(this: *mut Cvoid2, position: u32, text: *mut *const u16, len: *mut u32) -> i32 {
    let source = this.cast::<VertSource>();
    let stored = &(*source).text;
    if position as usize >= stored.len() {
        *text = ptr::null();
        *len = 0;
    } else {
        *text = stored.as_ptr().add(position as usize);
        *len = stored.len() as u32 - position;
    }
    S_OK
}

unsafe extern "system" fn vsource_text_before(this: *mut Cvoid2, position: u32, text: *mut *const u16, len: *mut u32) -> i32 {
    let source = this.cast::<VertSource>();
    let stored = &(*source).text;
    if position == 0 || position as usize > stored.len() {
        *text = ptr::null();
        *len = 0;
    } else {
        *text = stored.as_ptr();
        *len = position;
    }
    S_OK
}

unsafe extern "system" fn vsource_direction(_this: *mut Cvoid2) -> u32 {
    DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
}

unsafe extern "system" fn vsource_locale(this: *mut Cvoid2, position: u32, text_len: *mut u32, locale: *mut *const u16) -> i32 {
    let source = this.cast::<VertSource>();
    *text_len = ((*source).text.len() as u32).saturating_sub(position);
    *locale = (*source).locale.as_ptr();
    S_OK
}

unsafe extern "system" fn vsource_substitution(this: *mut Cvoid2, position: u32, text_len: *mut u32, substitution: *mut *mut Cvoid2) -> i32 {
    let source = this.cast::<VertSource>();
    *text_len = ((*source).text.len() as u32).saturating_sub(position);
    *substitution = ptr::null_mut();
    S_OK
}

unsafe extern "system" fn vsource_vertical_orientation(this: *mut Cvoid2, position: u32, length: *mut u32, orientation: *mut u32, bidi_level: *mut u8) -> i32 {
    VERT_ORIENTATION_QUERIES.fetch_add(1, Ordering::Relaxed);
    let source = this.cast::<VertSource>();
    *length = ((*source).text.len() as u32).saturating_sub(position);
    // DWRITE_VERTICAL_GLYPH_ORIENTATION_DEFAULT = 0 — natural orientation.
    *orientation = 0;
    *bidi_level = 0;
    S_OK
}

unsafe extern "system" fn vshared_add_ref(this: *mut Cvoid2) -> u32 {
    object_add_ref(this)
}

unsafe extern "system" fn vshared_release(this: *mut Cvoid2) -> u32 {
    object_release(this)
}

static VSOURCE_VTBL: Source1Vtbl = Source1Vtbl {
    query_interface: vsource_qi,
    add_ref: vshared_add_ref,
    release: vshared_release,
    get_text_at_position: vsource_text_at,
    get_text_before_position: vsource_text_before,
    get_paragraph_reading_direction: vsource_direction,
    get_locale_name: vsource_locale,
    get_number_substitution: vsource_substitution,
    get_vertical_glyph_orientation: vsource_vertical_orientation,
};

fn vert_source(text: &[u16]) -> *mut VertSource {
    new_object(VertSource {
        vtbl: &VSOURCE_VTBL,
        refcount: Cell::new(1),
        text: text.to_vec(),
        locale: wide("en-us"),
    })
}

// Sink1 appends SetGlyphOrientation to the seven base slots.
#[repr(C)]
struct Sink1Vtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid2, *const GUID, *mut *mut Cvoid2) -> i32,
    add_ref: unsafe extern "system" fn(*mut Cvoid2) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid2) -> u32,
    set_script_analysis: unsafe extern "system" fn(*mut Cvoid2, u32, u32, *const u8) -> i32,
    set_line_breakpoints: unsafe extern "system" fn(*mut Cvoid2, u32, u32, *const u8) -> i32,
    set_bidi_level: unsafe extern "system" fn(*mut Cvoid2, u32, u32, u8, u8) -> i32,
    set_number_substitution: unsafe extern "system" fn(*mut Cvoid2, u32, u32, *mut Cvoid2) -> i32,
    set_glyph_orientation: unsafe extern "system" fn(*mut Cvoid2, u32, u32, u32, u8, i32, i32) -> i32,
}

#[repr(C)]
struct VertSink {
    vtbl: &'static Sink1Vtbl,
    refcount: Cell<u32>,
}

unsafe extern "system" fn vsink_qi(this: *mut Cvoid2, iid: *const GUID, out: *mut *mut Cvoid2) -> i32 {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_ANALYSIS_SINK1 || *iid == IID_ANALYSIS_SINK0 {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn vsink_nop_script(_this: *mut Cvoid2, _p: u32, _l: u32, _a: *const u8) -> i32 { S_OK }
unsafe extern "system" fn vsink_nop_breaks(_this: *mut Cvoid2, _p: u32, _l: u32, _b: *const u8) -> i32 { S_OK }
unsafe extern "system" fn vsink_nop_bidi(_this: *mut Cvoid2, _p: u32, _l: u32, _e: u8, _r: u8) -> i32 { S_OK }
unsafe extern "system" fn vsink_nop_sub(_this: *mut Cvoid2, _p: u32, _l: u32, _s: *mut Cvoid2) -> i32 { S_OK }

unsafe extern "system" fn vsink_set_orientation(_this: *mut Cvoid2, _pos: u32, length: u32, _angle: u32, _bidi: u8, _sideways: i32, _rtl: i32) -> i32 {
    assert!(length > 0, "orientation ranges are nonempty");
    VERT_ORIENTATION_DELIVERED.fetch_add(1, Ordering::Relaxed);
    S_OK
}

static VSINK_VTBL: Sink1Vtbl = Sink1Vtbl {
    query_interface: vsink_qi,
    add_ref: vshared_add_ref,
    release: vshared_release,
    set_script_analysis: vsink_nop_script,
    set_line_breakpoints: vsink_nop_breaks,
    set_bidi_level: vsink_nop_bidi,
    set_number_substitution: vsink_nop_sub,
    set_glyph_orientation: vsink_set_orientation,
};

fn vert_sink() -> *mut VertSink {
    new_object(VertSink {
        vtbl: &VSINK_VTBL,
        refcount: Cell::new(1),
    })
}

#[test]
fn dwrite_text_analyzer_versioned_surfaces() {
    use winapi::um::dwrite_1::{IDWriteTextAnalyzer1, DWRITE_BASELINE_DEFAULT};
    use winapi::um::dwrite_2::IDWriteTextAnalyzer2;
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let mut analyzer: *mut IDWriteTextAnalyzer = ptr::null_mut();
        assert_eq!((*factory.0).CreateTextAnalyzer(&mut analyzer), S_OK);
        let analyzer_com = Com(analyzer);

        // A real font face for the shaping-based queries.
        let mut collection = Com::<IDWriteFontCollection>::null();
        assert_eq!((*factory.0).GetSystemFontCollection(collection.as_mut_ptr(), 0), S_OK);
        let mut family: *mut IDWriteFontFamily = ptr::null_mut();
        assert_eq!((*collection.0).GetFontFamily(0, &mut family), S_OK);
        let mut font: *mut IDWriteFont = ptr::null_mut();
        assert_eq!(
            (*family).GetFirstMatchingFont(DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, &mut font),
            S_OK
        );
        let mut face: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*font).CreateFontFace(&mut face), S_OK);
        (*(font.cast::<IUnknown>())).Release();
        (*(family.cast::<IUnknown>())).Release();

        let script = DWRITE_SCRIPT_ANALYSIS { script: 0, shapes: DWRITE_SCRIPT_SHAPES_DEFAULT };
        let locale = wide("en-us");

        let Some(a1) = analyzer_com.query::<IDWriteTextAnalyzer1>() else {
            skip("IDWriteTextAnalyzer1 unavailable");
            return;
        };

        // Script properties for the latin script.
        let mut props: winapi::um::dwrite_1::DWRITE_SCRIPT_PROPERTIES = std::mem::zeroed();
        assert_eq!((*a1.0).GetScriptProperties(script, &mut props), S_OK);
        assert_ne!(props.isoScriptNumber + props.isoScriptCode, 0, "script properties carry the script identity");

        // Text complexity analysis over a simple ASCII run.
        let text = wide("simple");
        let mut is_simple = 0i32;
        let mut length_read = 0u32;
        let mut indices = [0u16; 6];
        assert_eq!(
            (*a1.0).GetTextComplexity(text.as_ptr(), 6, face, &mut is_simple, &mut length_read, indices.as_mut_ptr()),
            S_OK
        );
        assert_ne!(is_simple, 0, "ascii text is simple");
        assert!(length_read >= 1, "the complexity scan consumed text");

        // Baseline coordinates.
        let mut baseline_coord = 0i32;
        let mut baseline_exists = 0i32;
        assert_eq!(
            (*a1.0).GetBaseline(face, DWRITE_BASELINE_DEFAULT, 0, 1, script, locale.as_ptr(), &mut baseline_coord, &mut baseline_exists),
            S_OK
        );

        // Orientation transform + the versioned one with an origin.
        let mut orientation_transform = DWRITE_MATRIX { m11: 0.0, m12: 0.0, m21: 0.0, m22: 0.0, dx: 0.0, dy: 0.0 };
        assert_eq!(
            (*a1.0).GetGlyphOrientationTransform(winapi::um::dwrite_1::DWRITE_GLYPH_ORIENTATION_ANGLE_270_DEGREES, 0, &mut orientation_transform),
            S_OK
        );
        assert!(orientation_transform.m12.abs() + orientation_transform.m21.abs() >= 1.0, "the orientation transform rotates");

        // Vertical glyph orientation analysis — the OS drives the probe source1
        // and delivers into the probe sink1.
        let vtext = wide("vertical");
        let vsource = vert_source(&vtext);
        let vsink = vert_sink();
        assert_eq!((*a1.0).AnalyzeVerticalGlyphOrientation(vsource.cast(), 0, 8, vsink.cast()), S_OK);
        assert!(VERT_ORIENTATION_QUERIES.load(Ordering::Relaxed) >= 1, "the analyzer queried vertical orientations");
        assert!(VERT_ORIENTATION_DELIVERED.load(Ordering::Relaxed) >= 1, "orientations were delivered to the sink");
        object_release(vsource.cast());
        object_release(vsink.cast());
    }
}

#[test]
fn dwrite_text_analyzer_spacing_and_justification() {
    use winapi::um::dwrite_1::IDWriteTextAnalyzer1;
    use winapi::um::dwrite_2::IDWriteTextAnalyzer2;
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let mut analyzer: *mut IDWriteTextAnalyzer = ptr::null_mut();
        assert_eq!((*factory.0).CreateTextAnalyzer(&mut analyzer), S_OK);
        let analyzer_com = Com(analyzer);
        let a = analyzer_com.0;

        let mut collection = Com::<IDWriteFontCollection>::null();
        assert_eq!((*factory.0).GetSystemFontCollection(collection.as_mut_ptr(), 0), S_OK);
        let mut family: *mut IDWriteFontFamily = ptr::null_mut();
        assert_eq!((*collection.0).GetFontFamily(0, &mut family), S_OK);
        let mut font: *mut IDWriteFont = ptr::null_mut();
        assert_eq!(
            (*family).GetFirstMatchingFont(DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, &mut font),
            S_OK
        );
        let mut face: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*font).CreateFontFace(&mut face), S_OK);
        (*(font.cast::<IUnknown>())).Release();
        (*(family.cast::<IUnknown>())).Release();

        // Shape a short string first — the spacing/justification queries consume
        // the shaping output.
        let text = wide("justify probe");
        let len = 13u32;
        let script = DWRITE_SCRIPT_ANALYSIS { script: 0, shapes: DWRITE_SCRIPT_SHAPES_DEFAULT };
        let locale = wide("en-us");
        let max_glyphs = 26u32;
        let mut cluster_map = vec![0u16; len as usize];
        let mut text_props = vec![std::mem::zeroed::<DWRITE_SHAPING_TEXT_PROPERTIES>(); len as usize];
        let mut glyph_indices = vec![0u16; max_glyphs as usize];
        let mut glyph_props = vec![std::mem::zeroed::<DWRITE_SHAPING_GLYPH_PROPERTIES>(); max_glyphs as usize];
        let mut actual_glyphs = 0u32;
        assert_eq!(
            (*a).GetGlyphs(
                text.as_ptr(), len, face, 0, 0, &script, locale.as_ptr(),
                ptr::null_mut(), ptr::null_mut(), ptr::null(), 0, max_glyphs,
                cluster_map.as_mut_ptr(), text_props.as_mut_ptr(),
                glyph_indices.as_mut_ptr(), glyph_props.as_mut_ptr(), &mut actual_glyphs,
            ),
            S_OK
        );
        assert!(actual_glyphs >= 8);
        let mut advances = vec![0.0f32; actual_glyphs as usize];
        let mut offsets = vec![std::mem::zeroed::<DWRITE_GLYPH_OFFSET>(); actual_glyphs as usize];
        assert_eq!(
            (*a).GetGlyphPlacements(
                text.as_ptr(), cluster_map.as_ptr(), text_props.as_mut_ptr(), len,
                glyph_indices.as_ptr(), glyph_props.as_ptr(), actual_glyphs,
                face, 16.0, 0, 0, &script, locale.as_ptr(),
                ptr::null_mut(), ptr::null(), 0,
                advances.as_mut_ptr(), offsets.as_mut_ptr(),
            ),
            S_OK
        );

        let Some(a1) = analyzer_com.query::<IDWriteTextAnalyzer1>() else {
            skip("IDWriteTextAnalyzer1 unavailable");
            return;
        };

        // Character spacing applied to the shaped run.
        let mut spaced_advances = vec![0.0f32; actual_glyphs as usize];
        let mut spaced_offsets = vec![std::mem::zeroed::<DWRITE_GLYPH_OFFSET>(); actual_glyphs as usize];
        assert_eq!(
            (*a1.0).ApplyCharacterSpacing(
                1.0, 0.5, 0.0, len, actual_glyphs,
                cluster_map.as_ptr(), advances.as_ptr(), offsets.as_ptr(), glyph_props.as_ptr(),
                spaced_advances.as_mut_ptr(), spaced_offsets.as_mut_ptr(),
            ),
            S_OK
        );
        assert!(zip_eq(spaced_advances.iter(), &advances).any(|(s, base)| s > base), "spacing widens at least one advance");

        // Justification opportunities then justified advances.
        let mut opportunities = vec![std::mem::zeroed::<winapi::um::dwrite_1::DWRITE_JUSTIFICATION_OPPORTUNITY>(); actual_glyphs as usize];
        assert_eq!(
            (*a1.0).GetJustificationOpportunities(
                face, 16.0, script, len, actual_glyphs,
                text.as_ptr(), cluster_map.as_ptr(), glyph_props.as_ptr(),
                opportunities.as_mut_ptr(),
            ),
            S_OK
        );
        let natural_width: f32 = advances.iter().sum();
        let mut justified_advances = vec![0.0f32; actual_glyphs as usize];
        let mut justified_offsets = vec![std::mem::zeroed::<DWRITE_GLYPH_OFFSET>(); actual_glyphs as usize];
        assert_eq!(
            (*a1.0).JustifyGlyphAdvances(
                natural_width + 40.0, actual_glyphs,
                opportunities.as_ptr(), advances.as_ptr(), offsets.as_ptr(),
                justified_advances.as_mut_ptr(), justified_offsets.as_mut_ptr(),
            ),
            S_OK
        );
        let justified_width: f32 = justified_advances.iter().sum();
        assert!(justified_width > natural_width, "justification expands the line toward the target width");

        // GetJustifiedGlyphs — the final glyph-level justification pass, which may
        // rewrite cluster assignments or substitute compressed forms. The output
        // buffers take the justified positions as input.
        let max_out = actual_glyphs + 8;
        let mut modified_clusters = vec![0u16; len as usize];
        let mut modified_indices = vec![0u16; max_out as usize];
        let mut modified_advances = vec![0.0f32; max_out as usize];
        let mut modified_offsets = vec![std::mem::zeroed::<DWRITE_GLYPH_OFFSET>(); max_out as usize];
        let mut modified_count = 0u32;
        let hr = (*a1.0).GetJustifiedGlyphs(
            face, 16.0, script, len, actual_glyphs, max_out,
            cluster_map.as_ptr(), glyph_indices.as_ptr(), advances.as_ptr(),
            justified_advances.as_ptr(), justified_offsets.as_ptr(), glyph_props.as_ptr(),
            &mut modified_count,
            modified_clusters.as_mut_ptr(), modified_indices.as_mut_ptr(),
            modified_advances.as_mut_ptr(), modified_offsets.as_mut_ptr(),
        );
        assert_eq!(hr, S_OK, "justified glyphs hr={hr:#x}");
        assert!(modified_count >= 1, "the justification pass emits glyphs");
        assert!(modified_count <= max_out, "within the output capacity");

        // Analyzer2: typographic feature enumeration and checking.
        let Some(a2) = analyzer_com.query::<IDWriteTextAnalyzer2>() else {
            skip("IDWriteTextAnalyzer2 unavailable");
            return;
        };
        let mut tag_count = 0u32;
        let hr = (*a2.0).GetTypographicFeatures(face, script, locale.as_ptr(), 0, &mut tag_count, ptr::null_mut());
        assert!(hr == S_OK || hr == 0x8007007au32 as i32, "feature count query hr={hr:#x}");
        assert!(tag_count >= 1, "a UI font has typographic features");
        let mut tags = vec![0u32; tag_count.min(32) as usize];
        let mut actual_tags = 0u32;
        assert_eq!(
            (*a2.0).GetTypographicFeatures(face, script, locale.as_ptr(), tags.len() as u32, &mut actual_tags, tags.as_mut_ptr()),
            S_OK
        );
        assert!(actual_tags >= 1);
        // Check whether kerning applies to the shaped glyphs.
        let kern_tag = u32::from_le_bytes(*b"kern");
        let mut applies = vec![0u8; actual_glyphs as usize];
        assert_eq!(
            (*a2.0).CheckTypographicFeature(face, script, locale.as_ptr(), kern_tag, actual_glyphs, glyph_indices.as_ptr(), applies.as_mut_ptr()),
            S_OK
        );
        // The versioned orientation transform takes an explicit origin.
        let mut t2 = DWRITE_MATRIX { m11: 0.0, m12: 0.0, m21: 0.0, m22: 0.0, dx: 0.0, dy: 0.0 };
        assert_eq!(
            (*a2.0).GetGlyphOrientationTransform(winapi::um::dwrite_1::DWRITE_GLYPH_ORIENTATION_ANGLE_90_DEGREES, 0, 10.0, 20.0, &mut t2),
            S_OK
        );
        assert!(t2.m12.abs() + t2.m21.abs() >= 1.0);

        (*(face.cast::<IUnknown>())).Release();
    }
}
