//! Native DirectWrite coverage for the font surface: collections, families,
//! fonts, faces and their metrics, tables and outlines, plus glyph run analysis.

#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}

use std::cell::Cell;
use std::ptr;

use native::d2d::*;
use native::dxgi_util::{guid, vtable, wide};
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::dcommon::DWRITE_MEASURING_MODE_NATURAL;
use winapi::um::dwrite::*;
use winapi::um::unknwnbase::IUnknown;
use winapi::Interface;

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

type Cvoid = winapi::ctypes::c_void;
type Hr = i32;

use std::sync::atomic::Ordering;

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

// The first matching font of the first family in the system collection — a
// real, fully populated font object to interrogate.
unsafe fn system_font(factory: *mut IDWriteFactory) -> Option<(*mut IDWriteFont, Com<IDWriteFontCollection>)> {
    let mut collection = Com::<IDWriteFontCollection>::null();
    if (*factory).GetSystemFontCollection(collection.as_mut_ptr(), 0) != S_OK {
        return None;
    }
    let mut family: *mut IDWriteFontFamily = ptr::null_mut();
    if (*collection.0).GetFontFamily(0, &mut family) != S_OK || family.is_null() {
        return None;
    }
    let mut font: *mut IDWriteFont = ptr::null_mut();
    let hr = (*family).GetFirstMatchingFont(
        DWRITE_FONT_WEIGHT_NORMAL,
        DWRITE_FONT_STRETCH_NORMAL,
        DWRITE_FONT_STYLE_NORMAL,
        &mut font,
    );
    (*(family.cast::<IUnknown>())).Release();
    if hr != S_OK || font.is_null() {
        return None;
    }
    Some((font, collection))
}

#[test]
fn dwrite_font_collection_family_and_font_surface() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let f = factory.0;
        let mut collection = Com::<IDWriteFontCollection>::null();
        assert_eq!((*f).GetSystemFontCollection(collection.as_mut_ptr(), 0), S_OK);
        let c = collection.0;

        // Collection enumeration and lookup.
        let count = (*c).GetFontFamilyCount();
        assert!(count > 10, "every Windows system ships dozens of families");
        let mut family: *mut IDWriteFontFamily = ptr::null_mut();
        assert_eq!((*c).GetFontFamily(0, &mut family), S_OK);
        assert!(!family.is_null());

        let segoe = wide("Segoe UI");
        let mut index = 0u32;
        let mut exists = 0i32;
        assert_eq!((*c).FindFamilyName(segoe.as_ptr(), &mut index, &mut exists), S_OK);
        assert_ne!(exists, 0, "Segoe UI is the Windows UI font");

        // Family surface.
        let weight = DWRITE_FONT_WEIGHT_NORMAL;
        let stretch = DWRITE_FONT_STRETCH_NORMAL;
        let style = DWRITE_FONT_STYLE_NORMAL;
        let mut matching: *mut IDWriteFontList = ptr::null_mut();
        assert_eq!((*family).GetMatchingFonts(weight, stretch, style, &mut matching), S_OK);
        assert!(!matching.is_null());
        let mut first: *mut IDWriteFont = ptr::null_mut();
        assert_eq!((*family).GetFirstMatchingFont(weight, stretch, style, &mut first), S_OK);
        assert!(!first.is_null());
        let mut names: *mut IDWriteLocalizedStrings = ptr::null_mut();
        assert_eq!((*family).GetFamilyNames(&mut names), S_OK);
        assert!(!names.is_null());
        (*(names.cast::<IUnknown>())).Release();

        // Font list surface.
        let list_count = (*matching).GetFontCount();
        assert!(list_count >= 1);
        let mut listed: *mut IDWriteFont = ptr::null_mut();
        assert_eq!((*matching).GetFont(0, &mut listed), S_OK);
        assert!(!listed.is_null());
        let mut list_collection: *mut IDWriteFontCollection = ptr::null_mut();
        assert_eq!((*matching).GetFontCollection(&mut list_collection), S_OK);
        assert!(!list_collection.is_null());
        (*(list_collection.cast::<IUnknown>())).Release();
        (*(listed.cast::<IUnknown>())).Release();

        // Font surface.
        let font = first;
        assert_eq!((*font).GetWeight(), weight);
        assert_eq!((*font).GetStretch(), stretch);
        let _sim = (*font).GetSimulations();
        let mut face_names: *mut IDWriteLocalizedStrings = ptr::null_mut();
        assert_eq!((*font).GetFaceNames(&mut face_names), S_OK);
        assert!(!face_names.is_null());
        (*(face_names.cast::<IUnknown>())).Release();
        let mut info: *mut IDWriteLocalizedStrings = ptr::null_mut();
        let hr = (*font).GetInformationalStrings(DWRITE_INFORMATIONAL_STRING_FULL_NAME, &mut info, &mut exists);
        assert_eq!(hr, S_OK);
        if !info.is_null() {
            (*(info.cast::<IUnknown>())).Release();
        }
        let mut font_family: *mut IDWriteFontFamily = ptr::null_mut();
        assert_eq!((*font).GetFontFamily(&mut font_family), S_OK);
        assert!(!font_family.is_null());
        (*(font_family.cast::<IUnknown>())).Release();
        let mut metrics: DWRITE_FONT_METRICS = std::mem::zeroed();
        (*font).GetMetrics(&mut metrics);
        assert!(metrics.designUnitsPerEm > 0);
        let mut has_a = 0i32;
        assert_eq!((*font).HasCharacter('A' as u32, &mut has_a), S_OK);
        assert_ne!(has_a, 0, "a UI font covers ASCII");
        assert_eq!((*font).IsSymbolFont(), 0);
        let _style_val = (*font).GetStyle();

        // Font -> face creation and the collection's reverse lookup.
        let mut face: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*font).CreateFontFace(&mut face), S_OK);
        assert!(!face.is_null());
        let mut roundtrip: *mut IDWriteFont = ptr::null_mut();
        assert_eq!((*c).GetFontFromFontFace(face, &mut roundtrip), S_OK);
        assert!(!roundtrip.is_null());
        (*(roundtrip.cast::<IUnknown>())).Release();
        (*(face.cast::<IUnknown>())).Release();
        (*(font.cast::<IUnknown>())).Release();
        (*(family.cast::<IUnknown>())).Release();
        (*(matching.cast::<IUnknown>())).Release();
    }
}

// -- simplified geometry sink for glyph outlines ---------------------------------
// GetGlyphRunOutline decomposes the glyph through this interface. Minimal shape:
// count the segments so the test proves real outline data arrived.

struct SinkCounts {
    lines: std::sync::atomic::AtomicU32,
    beziers: std::sync::atomic::AtomicU32,
    begin: std::sync::atomic::AtomicU32,
    end: std::sync::atomic::AtomicU32,
}

static SINK_COUNTS: SinkCounts = SinkCounts {
    lines: std::sync::atomic::AtomicU32::new(0),
    beziers: std::sync::atomic::AtomicU32::new(0),
    begin: std::sync::atomic::AtomicU32::new(0),
    end: std::sync::atomic::AtomicU32::new(0),
};

#[repr(C)]
struct OutlineSinkVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    set_fill_mode: unsafe extern "system" fn(*mut Cvoid, u32),
    set_segment_flags: unsafe extern "system" fn(*mut Cvoid, u32),
    begin_figure: unsafe extern "system" fn(*mut Cvoid, u64, u32),
    add_lines: unsafe extern "system" fn(*mut Cvoid, *const f32, u32),
    add_beziers: unsafe extern "system" fn(*mut Cvoid, *const f32, u32),
    end_figure: unsafe extern "system" fn(*mut Cvoid, u32),
    close: unsafe extern "system" fn(*mut Cvoid) -> Hr,
}

const IID_SIMPLIFIED_GEOMETRY_SINK: native::dxgi_util::Guid =
    guid(0x2cd906a9, 0x12e2, 0x11dc, [0x9f, 0xed, 0x00, 0x11, 0x43, 0xa0, 0x55, 0xf9]);

#[repr(C)]
struct OutlineSink {
    vtbl: &'static OutlineSinkVtbl,
    refcount: Cell<u32>,
}

unsafe extern "system" fn sink_qi(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_SIMPLIFIED_GEOMETRY_SINK {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn shared_add_ref2(this: *mut Cvoid) -> u32 {
    object_add_ref(this)
}

unsafe extern "system" fn shared_release2(this: *mut Cvoid) -> u32 {
    object_release(this)
}

unsafe extern "system" fn sink_nop_fill(_this: *mut Cvoid, _mode: u32) {}
unsafe extern "system" fn sink_nop_flags(_this: *mut Cvoid, _flags: u32) {}
unsafe extern "system" fn sink_begin_figure(_this: *mut Cvoid, _point: u64, _fill: u32) {
    SINK_COUNTS.begin.fetch_add(1, Ordering::Relaxed);
}
unsafe extern "system" fn sink_add_lines(_this: *mut Cvoid, points: *const f32, count: u32) {
    if !points.is_null() && count > 0 {
        SINK_COUNTS.lines.fetch_add(count, Ordering::Relaxed);
    }
}
unsafe extern "system" fn sink_add_beziers(_this: *mut Cvoid, points: *const f32, count: u32) {
    if !points.is_null() && count > 0 {
        SINK_COUNTS.beziers.fetch_add(count, Ordering::Relaxed);
    }
}
unsafe extern "system" fn sink_end_figure(_this: *mut Cvoid, _close: u32) {
    SINK_COUNTS.end.fetch_add(1, Ordering::Relaxed);
}
unsafe extern "system" fn sink_close(_this: *mut Cvoid) -> Hr {
    S_OK
}

static OUTLINE_SINK_VTBL: OutlineSinkVtbl = OutlineSinkVtbl {
    query_interface: sink_qi,
    add_ref: shared_add_ref2,
    release: shared_release2,
    set_fill_mode: sink_nop_fill,
    set_segment_flags: sink_nop_flags,
    begin_figure: sink_begin_figure,
    add_lines: sink_add_lines,
    add_beziers: sink_add_beziers,
    end_figure: sink_end_figure,
    close: sink_close,
};

fn outline_sink() -> *mut OutlineSink {
    new_object(OutlineSink {
        vtbl: &OUTLINE_SINK_VTBL,
        refcount: Cell::new(1),
    })
}

#[test]
fn dwrite_font_face_metrics_tables_and_outlines() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let Some((font, _collection)) = system_font(factory.0) else {
            skip("no system font");
            return;
        };
        let mut face: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*font).CreateFontFace(&mut face), S_OK);
        assert!(!face.is_null());
        let f = face;

        // Identity surface.
        let _t = (*f).GetType();
        let idx = (*f).GetIndex();
        let _sim = (*f).GetSimulations();
        let _sym = (*f).IsSymbolFont();
        let count = (*f).GetGlyphCount();
        assert!(count > 100, "a UI font has hundreds of glyphs");
        let _ = idx;

        // Metrics (void return — reads into the out struct).
        let mut metrics: DWRITE_FONT_METRICS1 = std::mem::zeroed();
        (*f).GetMetrics(&mut metrics as *mut DWRITE_FONT_METRICS1 as *mut DWRITE_FONT_METRICS);
        assert!(metrics.designUnitsPerEm > 0);

        // The backing files.
        let mut file_count = 0u32;
        assert_eq!((*f).GetFiles(&mut file_count, ptr::null_mut()), S_OK);
        assert!(file_count >= 1);
        let mut files = vec![ptr::null_mut::<IDWriteFontFile>(); file_count as usize];
        assert_eq!((*f).GetFiles(&mut file_count, files.as_mut_ptr()), S_OK);
        for file in &files {
            if !file.is_null() {
                (*(*file as *mut IUnknown)).Release();
            }
        }

        // Glyph indices for a short ASCII string.
        let codepoints = [0x41u32, 0x42, 0x43];
        let mut indices = [0u16; 3];
        assert_eq!((*f).GetGlyphIndices(codepoints.as_ptr(), 3, indices.as_mut_ptr()), S_OK);
        assert!(indices[0] != 0, "ASCII letters have real glyphs");

        // Design glyph metrics for those glyphs.
        let mut glyph_metrics = vec![std::mem::zeroed::<DWRITE_GLYPH_METRICS>(); 3];
        assert_eq!(
            (*f).GetDesignGlyphMetrics(indices.as_ptr(), 3, glyph_metrics.as_mut_ptr(), 0),
            S_OK
        );
        assert!(glyph_metrics[0].advanceWidth > 0);

        // GDI-compatible metrics: identity transform at the design em size.
        let em = metrics.designUnitsPerEm as f32;
        let identity = DWRITE_MATRIX { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 };
        let mut gdi_metrics: DWRITE_FONT_METRICS = std::mem::zeroed();
        assert_eq!(
            (*f).GetGdiCompatibleMetrics(em, 1.0, &identity, &mut gdi_metrics),
            S_OK
        );
        assert!(gdi_metrics.designUnitsPerEm > 0);
        let mut gdi_glyph = vec![std::mem::zeroed::<DWRITE_GLYPH_METRICS>(); 3];
        let hr = (*f).GetGdiCompatibleGlyphMetrics(
            em, 1.0, &identity, 1,
            indices.as_ptr(), 3,
            gdi_glyph.as_mut_ptr(),
            0,
        );
        assert_eq!(hr, S_OK, "gdi glyph metrics hr={hr:#x}");

        // Font table access: the cmap table must exist in any usable font.
        let cmap_tag = u32::from_le_bytes(*b"cmap");
        let mut table_data: *const u8 = ptr::null();
        let mut table_size = 0u32;
        let mut context: *mut Cvoid = ptr::null_mut();
        let mut exists = 0i32;
        let hr = (*f).TryGetFontTable(cmap_tag, &mut table_data.cast(), &mut table_size, &mut context, &mut exists);
        assert_eq!(hr, S_OK);
        assert_ne!(exists, 0, "every usable font has a cmap");
        assert!(table_size > 0);
        (*f).ReleaseFontTable(context);

        // Rendering mode recommendation — the rendering params object is required.
        let mut render_params = Com::<IDWriteRenderingParams>::null();
        assert_eq!((*factory.0).CreateRenderingParams(render_params.as_mut_ptr()), S_OK);
        let mut mode = 0u32;
        assert_eq!(
            (*f).GetRecommendedRenderingMode(em, 1.0, 0, render_params.0, &mut mode as *mut u32 as *mut _),
            S_OK
        );

        // Glyph outline: the operating system walks the glyph contour through
        // the probe sink — real Bézier data arrives.
        let sink = outline_sink();
        let hr = (*f).GetGlyphRunOutline(
            em,
            indices.as_ptr(),
            ptr::null(),
            ptr::null(),
            1,
            0,
            0,
            sink.cast(),
        );
        assert_eq!(hr, S_OK, "glyph run outline hr={hr:#x}");
        assert!(
            SINK_COUNTS.lines.load(Ordering::Relaxed) + SINK_COUNTS.beziers.load(Ordering::Relaxed) >= 1,
            "the glyph contour produced segments"
        );
        assert!(SINK_COUNTS.begin.load(Ordering::Relaxed) >= 1, "figures were begun");

        (*(face.cast::<IUnknown>())).Release();
        (*(font.cast::<IUnknown>())).Release();
    }
}

#[test]
fn dwrite_font_face_versioned_surfaces() {
    use winapi::um::dwrite_1::*;
    use winapi::um::dwrite_2::*;
    use winapi::um::dwrite_3::*;
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let Some((font, _collection)) = system_font(factory.0) else {
            skip("no system font");
            return;
        };
        let mut face: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*font).CreateFontFace(&mut face), S_OK);
        let face_com = Com(face);

        // -- FontFace1: metrics detail -----------------------------------------
        let Some(face1) = face_com.query::<IDWriteFontFace1>() else {
            skip("IDWriteFontFace1 unavailable");
            return;
        };
        let f1 = face1.0;
        let mut caret: DWRITE_CARET_METRICS = std::mem::zeroed();
        (*f1).GetCaretMetrics(&mut caret);
        let codepoints = [0x41u32, 0x42, 0x6b];
        let mut indices = [0u16; 3];
        assert_eq!((*face).GetGlyphIndices(codepoints.as_ptr(), 3, indices.as_mut_ptr()), S_OK);
        let mut advances = [0i32; 3];
        assert_eq!((*f1).GetDesignGlyphAdvances(3, indices.as_ptr(), advances.as_mut_ptr(), 0), S_OK);
        assert!(advances[0] > 0, "A has positive advance");
        let identity = DWRITE_MATRIX { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 };
        let mut metrics1: DWRITE_FONT_METRICS1 = std::mem::zeroed();
        (*f1).GetMetrics(&mut metrics1);
        let em = metrics1.designUnitsPerEm as f32;
        let mut gdi_advances = [0i32; 3];
        assert_eq!(
            (*f1).GetGdiCompatibleGlyphAdvances(em, 1.0, &identity, 1, 0, 3, indices.as_ptr(), gdi_advances.as_mut_ptr()),
            S_OK
        );
        let mut gdi_metrics1: DWRITE_FONT_METRICS1 = std::mem::zeroed();
        assert_eq!((*f1).GetGdiCompatibleMetrics(em, 1.0, &identity, &mut gdi_metrics1), S_OK);
        let mut kern = [0i32; 3];
        assert_eq!((*f1).GetKerningPairAdjustments(3, indices.as_ptr(), kern.as_mut_ptr()), S_OK);
        let _has_kern = (*f1).HasKerningPairs();
        let mut range_count = 0u32;
        let hr = (*f1).GetUnicodeRanges(0, ptr::null_mut(), &mut range_count);
        assert!(hr == S_OK || hr == 0x8007007au32 as i32, "range count query hr={hr:#x}");
        assert!(range_count >= 1);
        let mut ranges = vec![DWRITE_UNICODE_RANGE { first: 0, last: 0 }; range_count as usize];
        assert_eq!((*f1).GetUnicodeRanges(range_count, ranges.as_mut_ptr(), &mut range_count), S_OK);
        let mut vertical = [0u16; 3];
        assert_eq!((*f1).GetVerticalGlyphVariants(3, indices.as_ptr(), vertical.as_mut_ptr()), S_OK);
        let _has_vert = (*f1).HasVerticalGlyphVariants();
        let _mono = (*f1).IsMonospacedFont();
        let mut params = Com::<IDWriteRenderingParams>::null();
        assert_eq!((*factory.0).CreateRenderingParams(params.as_mut_ptr()), S_OK);
        let mut mode1 = 0;
        assert_eq!(
            (*f1).GetRecommendedRenderingMode(em, 96.0, 96.0, &identity, 0, DWRITE_OUTLINE_THRESHOLD_ANTIALIASED, DWRITE_MEASURING_MODE_NATURAL, &mut mode1),
            S_OK
        );

        // -- FontFace2: color font surface --------------------------------------
        let Some(face2) = face_com.query::<IDWriteFontFace2>() else {
            skip("IDWriteFontFace2 unavailable");
            return;
        };
        let f2 = face2.0;
        let _is_color = (*f2).IsColorFont();
        let palette_count = (*f2).GetColorPaletteCount();
        let entry_count = (*f2).GetPaletteEntryCount();
        // Non-color fonts report no palettes at all; either way the entries read succeeds.
        let count = entry_count.min(8).max(1);
        let mut entries = vec![DWRITE_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }; count as usize];
        let hr = (*f2).GetPaletteEntries(0, 0, count, entries.as_mut_ptr());
        assert!(hr == S_OK || palette_count == 0, "palette entries hr={hr:#x}");
        let mut mode2 = 0;
        let mut gridfit2 = DWRITE_GRID_FIT_MODE_DEFAULT;
        assert_eq!(
            (*f2).GetRecommendedRenderingMode(em, 96.0, 96.0, &identity, 0, DWRITE_OUTLINE_THRESHOLD_ANTIALIASED, DWRITE_MEASURING_MODE_NATURAL, params.0, &mut mode2, &mut gridfit2),
            S_OK
        );

        // -- FontFace3: names and locality --------------------------------------
        let Some(face3) = face_com.query::<IDWriteFontFace3>() else {
            skip("IDWriteFontFace3 unavailable");
            return;
        };
        let f3 = face3.0;
        let mut is_local = 0i32;
        assert_eq!((*f3).AreCharactersLocal(wide("ABC").as_ptr(), 3, 0, &mut is_local), S_OK);
        assert_ne!(is_local, 0, "system fonts are local");
        assert_eq!((*f3).AreGlyphsLocal(indices.as_ptr(), 3, 0, &mut is_local), S_OK);
        assert_eq!((*f3).IsCharacterLocal('A' as u32), 1);
        assert_eq!((*f3).IsGlyphLocal(indices[0]), 1);
        let mut face_names: *mut IDWriteLocalizedStrings = ptr::null_mut();
        assert_eq!((*f3).GetFaceNames(&mut face_names), S_OK);
        assert!(!face_names.is_null());
        (*(face_names.cast::<IUnknown>())).Release();
        let mut family_names: *mut IDWriteLocalizedStrings = ptr::null_mut();
        assert_eq!((*f3).GetFamilyNames(&mut family_names), S_OK);
        assert!(!family_names.is_null());
        (*(family_names.cast::<IUnknown>())).Release();
        let mut exists = 0i32;
        let mut info: *mut IDWriteLocalizedStrings = ptr::null_mut();
        assert_eq!((*f3).GetInformationalStrings(DWRITE_INFORMATIONAL_STRING_FULL_NAME, &mut info, &mut exists), S_OK);
        if !info.is_null() {
            (*(info.cast::<IUnknown>())).Release();
        }
        let mut panose: DWRITE_PANOSE = std::mem::zeroed();
        (*f3).GetPanose(&mut panose);
        let _w = (*f3).GetWeight();
        let _st = (*f3).GetStretch();
        let _sy = (*f3).GetStyle();
        assert_eq!((*f3).HasCharacter('A' as u32), 1);
        let mut mode3 = DWRITE_RENDERING_MODE1_NATURAL_SYMMETRIC;
        let mut gridfit = DWRITE_GRID_FIT_MODE_DEFAULT;
        assert_eq!(
            (*f3).GetRecommendedRenderingMode(em, 96.0, 96.0, &identity, 0, DWRITE_OUTLINE_THRESHOLD_ANTIALIASED, DWRITE_MEASURING_MODE_NATURAL, params.0, &mut mode3, &mut gridfit),
            S_OK
        );

        // Font face reference round trip + Equals.
        let mut reference: *mut IDWriteFontFaceReference = ptr::null_mut();
        assert_eq!((*f3).GetFontFaceReference(&mut reference), S_OK);
        assert!(!reference.is_null());

        // -- FontFace5: variations surface --------------------------------------
        if let Some(face5) = face_com.query::<IDWriteFontFace5>() {
            let f5 = face5.0;
            let _has_var = (*f5).HasVariations();
            let axis_count = (*f5).GetFontAxisValueCount();
            if axis_count > 0 {
                let mut values = vec![std::mem::zeroed::<DWRITE_FONT_AXIS_VALUE>(); axis_count as usize];
                assert_eq!((*f5).GetFontAxisValues(values.as_mut_ptr(), axis_count), S_OK);
            }
            let mut resource: *mut IDWriteFontResource = ptr::null_mut();
            assert_eq!((*f5).GetFontResource(&mut resource), S_OK);
            assert!(!resource.is_null());
            (*(resource.cast::<IUnknown>())).Release();
            // Equals against the face's own reference.
            assert_eq!((*f5).Equals(face), 1, "a face equals itself");
        }

        // -- Font1 / Font3 on the font object ------------------------------------
        let font_com = Com(font);
        let Some(font1) = font_com.query::<IDWriteFont1>() else {
            skip("IDWriteFont1 unavailable");
            return;
        };
        let mut fm1: DWRITE_FONT_METRICS1 = std::mem::zeroed();
        (*font1.0).GetMetrics(&mut fm1);
        let mut panose1: DWRITE_PANOSE = std::mem::zeroed();
        (*font1.0).GetPanose(&mut panose1);
        let mut ur_count = 0u32;
        let hr = (*font1.0).GetUnicodeRanges(0, ptr::null_mut(), &mut ur_count);
        assert!(hr == S_OK || hr == 0x8007007au32 as i32, "font range count query hr={hr:#x}");
        let _mono1 = (*font1.0).IsMonospacedFont();

        let Some(font3) = font_com.query::<IDWriteFont3>() else {
            skip("IDWriteFont3 unavailable");
            return;
        };
        let mut face3_out: *mut IDWriteFontFace3 = ptr::null_mut();
        assert_eq!((*font3.0).CreateFontFace(&mut face3_out), S_OK);
        assert!(!face3_out.is_null());
        (*(face3_out.cast::<IUnknown>())).Release();
        let mut font3_ref: *mut IDWriteFontFaceReference = ptr::null_mut();
        assert_eq!((*font3.0).GetFontFaceReference(&mut font3_ref), S_OK);
        assert!(!font3_ref.is_null());
        let locality = (*font3.0).GetLocality();
        assert_eq!(locality, DWRITE_LOCALITY_LOCAL, "system fonts are local");
        assert_eq!((*font3.0).HasCharacter('z' as u32), 1);
        assert_eq!((*font3.0).Equals(font), 1, "a font equals itself");

        // FontFaceReference size/time getters — real values for a system font.
        let file_size = (*reference).GetFileSize();
        assert!(file_size > 1000, "the reference reports a real file size");
        let mut file_time: winapi::shared::minwindef::FILETIME = std::mem::zeroed();
        assert_eq!((*reference).GetFileTime(&mut file_time), S_OK);
        let local_size = (*reference).GetLocalFileSize();
        assert_eq!(local_size, file_size, "a local font is fully local");

        // FontFamily1 / FontList1 — the versioned collection accessors.
        let mut family: *mut IDWriteFontFamily = ptr::null_mut();
        assert_eq!((*_collection.0).GetFontFamily(0, &mut family), S_OK);
        let family_com = Com(family);
        if let Some(family1) = family_com.query::<winapi::um::dwrite_3::IDWriteFontFamily1>() {
            let mut font_out: *mut winapi::um::dwrite_3::IDWriteFont3 = ptr::null_mut();
            assert_eq!((*family1.0).GetFont(0, &mut font_out), S_OK);
            assert!(!font_out.is_null());
            (*(font_out.cast::<IUnknown>())).Release();
            let loc = (*family1.0).GetFontLocality(0);
            assert_eq!(loc, DWRITE_LOCALITY_LOCAL);
        }
        let mut mlist: *mut IDWriteFontList = ptr::null_mut();
        assert_eq!(
            (*family).GetMatchingFonts(DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, &mut mlist),
            S_OK
        );
        let mlist_com = Com(mlist);
        if let Some(list1) = mlist_com.query::<winapi::um::dwrite_3::IDWriteFontList1>() {
            let mut lfont: *mut winapi::um::dwrite_3::IDWriteFont3 = ptr::null_mut();
            assert_eq!((*list1.0).GetFont(0, &mut lfont), S_OK);
            assert!(!lfont.is_null());
            (*(lfont.cast::<IUnknown>())).Release();
            let _lloc = (*list1.0).GetFontLocality(0);
        }

        (*(font3_ref.cast::<IUnknown>())).Release();
        (*(reference.cast::<IUnknown>())).Release();
    }
}

#[test]
fn dwrite_glyph_run_analysis_surface() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let Some((font, _collection)) = system_font(factory.0) else {
            skip("no system font");
            return;
        };
        let mut face: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*font).CreateFontFace(&mut face), S_OK);
        let face_com = Com(face);

        // Real glyph indices for "kiki".
        let codepoints = [0x6bu32, 0x69, 0x6b, 0x69];
        let mut indices = [0u16; 4];
        assert_eq!((*face).GetGlyphIndices(codepoints.as_ptr(), 4, indices.as_mut_ptr()), S_OK);
        let advances = [8.0f32, 4.0, 8.0, 4.0];
        let run = DWRITE_GLYPH_RUN {
            fontFace: face,
            fontEmSize: 24.0,
            glyphCount: 4,
            glyphIndices: indices.as_ptr(),
            glyphAdvances: advances.as_ptr(),
            glyphOffsets: ptr::null(),
            isSideways: 0,
            bidiLevel: 0,
        };
        let identity = DWRITE_MATRIX { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 };
        let mut analysis: *mut IDWriteGlyphRunAnalysis = ptr::null_mut();
        assert_eq!(
            (*factory.0).CreateGlyphRunAnalysis(
                &run,
                1.0,
                &identity,
                DWRITE_RENDERING_MODE_NATURAL,
                DWRITE_MEASURING_MODE_NATURAL,
                0.0,
                0.0,
                &mut analysis,
            ),
            S_OK
        );
        assert!(!analysis.is_null());
        let a = analysis;

        // Texture bounds precede texture creation. The texture type must fit the
        // rendering mode — a natural-mode analysis has no aliased texture, so the
        // aliased probe uses its own aliased-mode analysis.
        let mut analysis_aliased: *mut IDWriteGlyphRunAnalysis = ptr::null_mut();
        assert_eq!(
            (*factory.0).CreateGlyphRunAnalysis(
                &run,
                1.0,
                &identity,
                DWRITE_RENDERING_MODE_ALIASED,
                DWRITE_MEASURING_MODE_NATURAL,
                0.0,
                0.0,
                &mut analysis_aliased,
            ),
            S_OK
        );
        let mut bounds = winapi::shared::windef::RECT { left: 0, top: 0, right: 0, bottom: 0 };
        assert_eq!((*analysis_aliased).GetAlphaTextureBounds(DWRITE_TEXTURE_ALIASED_1x1, &mut bounds), S_OK);
        assert!(bounds.right > bounds.left && bounds.bottom > bounds.top, "glyph ink occupies a nonempty rect");
        let width = (bounds.right - bounds.left) as usize;
        let height = (bounds.bottom - bounds.top) as usize;

        // Alpha texture creation: aliased 1bpp and clear-type 3x1.
        let mut alpha = vec![0u8; width * height];
        assert_eq!((*analysis_aliased).CreateAlphaTexture(DWRITE_TEXTURE_ALIASED_1x1, &bounds, alpha.as_mut_ptr(), alpha.len() as u32), S_OK);
        assert!(alpha.iter().any(|v| *v != 0), "the rasterized glyph coverage is nonzero");

        let mut ct_bounds = winapi::shared::windef::RECT { left: 0, top: 0, right: 0, bottom: 0 };
        assert_eq!((*a).GetAlphaTextureBounds(DWRITE_TEXTURE_CLEARTYPE_3x1, &mut ct_bounds), S_OK);
        let cw = (ct_bounds.right - ct_bounds.left) as usize;
        let ch = (ct_bounds.bottom - ct_bounds.top) as usize;
        let mut ct = vec![0u8; cw * ch * 3];
        let hr = (*a).CreateAlphaTexture(DWRITE_TEXTURE_CLEARTYPE_3x1, &ct_bounds, ct.as_mut_ptr(), ct.len() as u32);
        assert_eq!(hr, S_OK, "cleartype texture hr={hr:#x}");

        // Blend parameters come from the rendering params.
        let mut params = Com::<IDWriteRenderingParams>::null();
        assert_eq!((*factory.0).CreateRenderingParams(params.as_mut_ptr()), S_OK);
        let mut gamma = 0.0f32;
        let mut contrast = 0.0f32;
        let mut level = 0.0f32;
        assert_eq!((*a).GetAlphaBlendParams(params.0, &mut gamma, &mut contrast, &mut level), S_OK);
        assert!(gamma > 0.0, "blend gamma is positive");

        (*(a.cast::<IUnknown>())).Release();
        (*(analysis_aliased.cast::<IUnknown>())).Release();
    }
}
