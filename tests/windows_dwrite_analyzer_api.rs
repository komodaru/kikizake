//! Native DirectWrite coverage for the text analyzer surface: the operating
//! system's shapers drive the custom analysis source and deliver results into
//! the custom analysis sink.

#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}

use std::cell::Cell;
use std::ptr;
use std::sync::atomic::Ordering;

use native::d2d::*;
use native::dxgi_util::{guid, wide};
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::dwrite::*;
use winapi::um::unknwnbase::IUnknown;
use winapi::Interface;

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

type Cvoid = winapi::ctypes::c_void;
type Hr = i32;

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

// -- analysis source --------------------------------------------------------------
// Serves a fixed probe string. The analyzer queries text chunks by position.

const IID_ANALYSIS_SOURCE: native::dxgi_util::Guid =
    guid(0x688e1a58, 0x5094, 0x47c8, [0xad, 0xc8, 0xfb, 0xea, 0x60, 0xed, 0xae, 0x0f]);
const IID_ANALYSIS_SINK: native::dxgi_util::Guid =
    guid(0x5810cd44, 0x0ca0, 0x4701, [0xb3, 0xae, 0xbe, 0xe5, 0x18, 0x3f, 0x2f, 0x6f]);

struct SourceCounts {
    text_at: std::sync::atomic::AtomicU32,
    text_before: std::sync::atomic::AtomicU32,
    direction: std::sync::atomic::AtomicU32,
    locale: std::sync::atomic::AtomicU32,
    substitution: std::sync::atomic::AtomicU32,
}

static SOURCE_COUNTS: SourceCounts = SourceCounts {
    text_at: std::sync::atomic::AtomicU32::new(0),
    text_before: std::sync::atomic::AtomicU32::new(0),
    direction: std::sync::atomic::AtomicU32::new(0),
    locale: std::sync::atomic::AtomicU32::new(0),
    substitution: std::sync::atomic::AtomicU32::new(0),
};

struct SinkCounts {
    script: std::sync::atomic::AtomicU32,
    breakpoints: std::sync::atomic::AtomicU32,
    bidi: std::sync::atomic::AtomicU32,
    substitution: std::sync::atomic::AtomicU32,
}

static SINK_COUNTS: SinkCounts = SinkCounts {
    script: std::sync::atomic::AtomicU32::new(0),
    breakpoints: std::sync::atomic::AtomicU32::new(0),
    bidi: std::sync::atomic::AtomicU32::new(0),
    substitution: std::sync::atomic::AtomicU32::new(0),
};

#[repr(C)]
struct AnalysisSourceVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    get_text_at_position: unsafe extern "system" fn(*mut Cvoid, u32, *mut *const u16, *mut u32) -> Hr,
    get_text_before_position: unsafe extern "system" fn(*mut Cvoid, u32, *mut *const u16, *mut u32) -> Hr,
    get_paragraph_reading_direction: unsafe extern "system" fn(*mut Cvoid) -> u32,
    get_locale_name: unsafe extern "system" fn(*mut Cvoid, u32, *mut u32, *mut *const u16) -> Hr,
    get_number_substitution: unsafe extern "system" fn(*mut Cvoid, u32, *mut u32, *mut *mut Cvoid) -> Hr,
}

#[repr(C)]
struct ProbeSource {
    vtbl: &'static AnalysisSourceVtbl,
    refcount: Cell<u32>,
    text: Vec<u16>,
    locale: Vec<u16>,
    substitution: *mut Cvoid,
}

unsafe extern "system" fn source_qi(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_ANALYSIS_SOURCE {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn source_text_at(this: *mut Cvoid, position: u32, text: *mut *const u16, len: *mut u32) -> Hr {
    SOURCE_COUNTS.text_at.fetch_add(1, Ordering::Relaxed);
    let source = this.cast::<ProbeSource>();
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

unsafe extern "system" fn source_text_before(this: *mut Cvoid, position: u32, text: *mut *const u16, len: *mut u32) -> Hr {
    SOURCE_COUNTS.text_before.fetch_add(1, Ordering::Relaxed);
    let source = this.cast::<ProbeSource>();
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

unsafe extern "system" fn source_direction(_this: *mut Cvoid) -> u32 {
    SOURCE_COUNTS.direction.fetch_add(1, Ordering::Relaxed);
    DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
}

unsafe extern "system" fn source_locale(this: *mut Cvoid, position: u32, text_len: *mut u32, locale: *mut *const u16) -> Hr {
    SOURCE_COUNTS.locale.fetch_add(1, Ordering::Relaxed);
    let source = this.cast::<ProbeSource>();
    let total = (*source).text.len() as u32;
    *text_len = total.saturating_sub(position);
    *locale = (*source).locale.as_ptr();
    S_OK
}

unsafe extern "system" fn source_number_substitution(this: *mut Cvoid, position: u32, text_len: *mut u32, substitution: *mut *mut Cvoid) -> Hr {
    SOURCE_COUNTS.substitution.fetch_add(1, Ordering::Relaxed);
    let source = this.cast::<ProbeSource>();
    *text_len = ((*source).text.len() as u32).saturating_sub(position);
    let stored = (*source).substitution;
    if !stored.is_null() {
        object_add_ref(stored);
    }
    *substitution = stored;
    S_OK
}

static SOURCE_VTBL: AnalysisSourceVtbl = AnalysisSourceVtbl {
    query_interface: source_qi,
    add_ref: shared_add_ref3,
    release: shared_release3,
    get_text_at_position: source_text_at,
    get_text_before_position: source_text_before,
    get_paragraph_reading_direction: source_direction,
    get_locale_name: source_locale,
    get_number_substitution: source_number_substitution,
};

unsafe extern "system" fn shared_add_ref3(this: *mut Cvoid) -> u32 {
    object_add_ref(this)
}

unsafe extern "system" fn shared_release3(this: *mut Cvoid) -> u32 {
    object_release(this)
}

fn probe_source(text: &[u16]) -> *mut ProbeSource {
    probe_source_with_substitution(text, ptr::null_mut())
}

fn probe_source_with_substitution(text: &[u16], substitution: *mut Cvoid) -> *mut ProbeSource {
    new_object(ProbeSource {
        vtbl: &SOURCE_VTBL,
        refcount: Cell::new(1),
        text: text.to_vec(),
        locale: wide("en-us"),
        substitution,
    })
}

// -- analysis sink -----------------------------------------------------------------

#[repr(C)]
struct AnalysisSinkVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    set_script_analysis: unsafe extern "system" fn(*mut Cvoid, u32, u32, *const u8) -> Hr,
    set_line_breakpoints: unsafe extern "system" fn(*mut Cvoid, u32, u32, *const u8) -> Hr,
    set_bidi_level: unsafe extern "system" fn(*mut Cvoid, u32, u32, u8, u8) -> Hr,
    set_number_substitution: unsafe extern "system" fn(*mut Cvoid, u32, u32, *mut Cvoid) -> Hr,
}

#[repr(C)]
struct ProbeSink {
    vtbl: &'static AnalysisSinkVtbl,
    refcount: Cell<u32>,
}

unsafe extern "system" fn sink2_qi(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_ANALYSIS_SINK {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn sink_set_script(_this: *mut Cvoid, _pos: u32, len: u32, _analysis: *const u8) -> Hr {
    assert!(len > 0, "script analysis ranges are nonempty");
    SINK_COUNTS.script.fetch_add(1, Ordering::Relaxed);
    S_OK
}

unsafe extern "system" fn sink_set_breakpoints(_this: *mut Cvoid, _pos: u32, len: u32, breakpoints: *const u8) -> Hr {
    assert!(len > 0);
    // Each breakpoint is a byte of bit flags — the buffer must be readable.
    if !breakpoints.is_null() {
        let first = *breakpoints;
        let _ = first;
    }
    SINK_COUNTS.breakpoints.fetch_add(1, Ordering::Relaxed);
    S_OK
}

unsafe extern "system" fn sink_set_bidi(_this: *mut Cvoid, _pos: u32, len: u32, explicit: u8, resolved: u8) -> Hr {
    assert!(len > 0);
    let _ = (explicit, resolved);
    SINK_COUNTS.bidi.fetch_add(1, Ordering::Relaxed);
    S_OK
}

unsafe extern "system" fn sink_set_substitution(_this: *mut Cvoid, _pos: u32, len: u32, _sub: *mut Cvoid) -> Hr {
    assert!(len > 0);
    SINK_COUNTS.substitution.fetch_add(1, Ordering::Relaxed);
    S_OK
}

static SINK_VTBL: AnalysisSinkVtbl = AnalysisSinkVtbl {
    query_interface: sink2_qi,
    add_ref: shared_add_ref3,
    release: shared_release3,
    set_script_analysis: sink_set_script,
    set_line_breakpoints: sink_set_breakpoints,
    set_bidi_level: sink_set_bidi,
    set_number_substitution: sink_set_substitution,
};

fn probe_sink() -> *mut ProbeSink {
    new_object(ProbeSink {
        vtbl: &SINK_VTBL,
        refcount: Cell::new(1),
    })
}

#[test]
fn dwrite_text_analyzer_script_bidi_breakpoints_and_substitution() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let mut analyzer = Com::<IDWriteTextAnalyzer>::null();
        assert_eq!((*factory.0).CreateTextAnalyzer(analyzer.as_mut_ptr()), S_OK);
        assert!(!analyzer.is_null());
        let a = analyzer.0;
        let text = wide("kiki zake 123 probe");
        let len = 19u32;

        // Script analysis: the shaper queries the probe source and reports
        // script runs into the probe sink.
        let source = probe_source(&text);
        let sink = probe_sink();
        let before = SOURCE_COUNTS.text_at.load(Ordering::Relaxed);
        assert_eq!((*a).AnalyzeScript(source.cast(), 0, len, sink.cast()), S_OK);
        assert!(
            SOURCE_COUNTS.text_at.load(Ordering::Relaxed) > before,
            "the analyzer pulled text from the probe source"
        );
        assert!(SINK_COUNTS.script.load(Ordering::Relaxed) >= 1, "script runs were delivered");

        // Bidi analysis consults the reading direction and the locale.
        let sink2 = probe_sink();
        assert_eq!((*a).AnalyzeBidi(source.cast(), 0, len, sink2.cast()), S_OK);
        assert!(SINK_COUNTS.bidi.load(Ordering::Relaxed) >= 1, "bidi levels were delivered");
        assert!(SOURCE_COUNTS.direction.load(Ordering::Relaxed) >= 1, "the reading direction was consulted");
        assert!(SOURCE_COUNTS.locale.load(Ordering::Relaxed) >= 1, "the locale was consulted");

        // Line breakpoint analysis.
        let sink3 = probe_sink();
        assert_eq!((*a).AnalyzeLineBreakpoints(source.cast(), 0, len, sink3.cast()), S_OK);
        assert!(SINK_COUNTS.breakpoints.load(Ordering::Relaxed) >= 1, "line breakpoints were delivered");

        // A real substitution object created by the factory, handed back through
        // the probe source — the sink must receive it. The operating system only
        // forwards substitutions that actually change the digits: the national
        // method in an Arabic locale qualifies, none/contextual in English do not.
        let mut substitution: *mut IDWriteNumberSubstitution = ptr::null_mut();
        assert_eq!(
            (*factory.0).CreateNumberSubstitution(
                DWRITE_NUMBER_SUBSTITUTION_METHOD_NATIONAL,
                wide("ar-sa").as_ptr(),
                0,
                &mut substitution,
            ),
            S_OK
        );
        assert!(!substitution.is_null());
        let source_subbed = probe_source_with_substitution(&text, substitution.cast());
        let sink4 = probe_sink();
        assert_eq!((*a).AnalyzeNumberSubstitution(source_subbed.cast(), 0, len, sink4.cast()), S_OK);
        assert!(SOURCE_COUNTS.substitution.load(Ordering::Relaxed) >= 1, "number substitution was consulted");
        assert!(SINK_COUNTS.substitution.load(Ordering::Relaxed) >= 1, "the substitution object reached the sink");
        (*(substitution.cast::<IUnknown>())).Release();

        // Analyzing a mid-string subrange needs backward context for the break
        // analysis — the only path that pulls GetTextBeforePosition.
        let before_prior = SOURCE_COUNTS.text_before.load(Ordering::Relaxed);
        let sink5 = probe_sink();
        assert_eq!((*a).AnalyzeLineBreakpoints(source.cast(), 5, 10, sink5.cast()), S_OK);
        let backward_queries = SOURCE_COUNTS.text_before.load(Ordering::Relaxed) - before_prior;
        assert!(backward_queries >= 1, "mid-string analysis pulls backward context");

        object_release(source.cast());
        object_release(source_subbed.cast());
        object_release(sink.cast());
        object_release(sink2.cast());
        object_release(sink3.cast());
        object_release(sink4.cast());
        object_release(sink5.cast());
    }
}

#[test]
fn dwrite_text_analyzer_glyph_shaping() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let mut analyzer = Com::<IDWriteTextAnalyzer>::null();
        assert_eq!((*factory.0).CreateTextAnalyzer(analyzer.as_mut_ptr()), S_OK);
        let a = analyzer.0;

        // A real font face to shape against.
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

        let text = wide("shaping");
        let len = 7u32;
        let script = DWRITE_SCRIPT_ANALYSIS {
            script: 0,
            shapes: DWRITE_SCRIPT_SHAPES_DEFAULT,
        };
        let locale = wide("en-us");

        // GetGlyphs: Unicode in, glyph indices + cluster map + shaping props out.
        let max_glyphs = 16u32;
        let mut cluster_map = vec![0u16; len as usize];
        // shaping properties are emitted per character — a single struct overflows.
        let mut text_props = vec![std::mem::zeroed::<DWRITE_SHAPING_TEXT_PROPERTIES>(); len as usize];
        let text_props_out = text_props.as_mut_ptr();
        let mut glyph_indices = vec![0u16; max_glyphs as usize];
        let mut glyph_props = vec![std::mem::zeroed::<DWRITE_SHAPING_GLYPH_PROPERTIES>(); max_glyphs as usize];
        let mut actual_glyphs = 0u32;
        assert_eq!(
            (*a).GetGlyphs(
                text.as_ptr(),
                len,
                face,
                0,
                0,
                &script,
                locale.as_ptr(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null(),
                0,
                max_glyphs,
                cluster_map.as_mut_ptr(),
                text_props_out,
                glyph_indices.as_mut_ptr(),
                glyph_props.as_mut_ptr(),
                &mut actual_glyphs,
            ),
            S_OK
        );
        assert!(actual_glyphs >= len / 2, "a latin word shapes to at least half a glyph per char");
        assert!(glyph_indices[..actual_glyphs as usize].iter().all(|g| *g != 0), "no missing glyphs in a UI font");

        // GetGlyphPlacements: advances and offsets for the shaped run.
        let mut advances = vec![0.0f32; actual_glyphs as usize];
        let mut offsets = vec![std::mem::zeroed::<DWRITE_GLYPH_OFFSET>(); actual_glyphs as usize];
        assert_eq!(
            (*a).GetGlyphPlacements(
                text.as_ptr(),
                cluster_map.as_ptr(),
                text_props_out,
                len,
                glyph_indices.as_ptr(),
                glyph_props.as_ptr(),
                actual_glyphs,
                face,
                16.0,
                0,
                0,
                &script,
                locale.as_ptr(),
                ptr::null_mut(),
                ptr::null(),
                0,
                advances.as_mut_ptr(),
                offsets.as_mut_ptr(),
            ),
            S_OK
        );
        assert!(advances.iter().all(|adv| *adv > 0.0), "every glyph advances the pen");

        // GDI-compatible placements.
        let identity = DWRITE_MATRIX { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 };
        let mut gdi_advances = vec![0.0f32; actual_glyphs as usize];
        let mut gdi_offsets = vec![std::mem::zeroed::<DWRITE_GLYPH_OFFSET>(); actual_glyphs as usize];
        let hr = (*a).GetGdiCompatibleGlyphPlacements(
            text.as_ptr(),
            cluster_map.as_ptr(),
            text_props_out,
            len,
            glyph_indices.as_ptr(),
            glyph_props.as_ptr(),
            actual_glyphs,
            face,
            16.0,
            1.0,
            &identity,
            1,
            0,
            0,
            &script,
            locale.as_ptr(),
            ptr::null_mut(),
            ptr::null(),
            0,
            gdi_advances.as_mut_ptr(),
            gdi_offsets.as_mut_ptr(),
        );
        assert_eq!(hr, S_OK, "gdi placements hr={hr:#x}");
        assert!(gdi_advances.iter().all(|adv| *adv > 0.0));

        (*(face.cast::<IUnknown>())).Release();
    }
}

#[test]
fn dwrite_font_fallback1_map_characters_genuine() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        // GetSystemFontFallback — factory2 chain slot 26 — the object implements the v1 extension.
        type GetFallback = unsafe extern "system" fn(*mut Cvoid, *mut *mut Cvoid) -> Hr;
        let get_fallback: GetFallback =
            std::mem::transmute(*(*(factory.0 as *mut IUnknown as *mut *const usize)).add(26));
        let mut fallback: *mut Cvoid = ptr::null_mut();
        let hr = get_fallback(factory.0 as *mut Cvoid, &mut fallback);
        assert_eq!(hr, S_OK, "system fallback");
        assert!(!fallback.is_null());

        // Map over a real analysis source — U+20E3 COMBINING ENCLOSING KEYCAP has no glyph in Arial.
        let text: Vec<u16> = "a\u{20e3}b".encode_utf16().collect();
        let source = probe_source(&text);
        type MapCharacters1 = unsafe extern "system" fn(
            *mut Cvoid,
            *mut Cvoid,
            u32,
            u32,
            *mut Cvoid,
            *const u16,
            u32,
            u32,
            u32,
            *mut u32,
            *mut *mut Cvoid,
            *mut f32,
        ) -> Hr;
        let map1: MapCharacters1 = std::mem::transmute(*(*(fallback as *mut *const usize)).add(3));
        let arial = wide("Arial");
        let mut mapped_length = 0u32;
        let mut mapped_font: *mut Cvoid = ptr::null_mut();
        let mut scale = 0.0f32;
        let hr = map1(
            fallback,
            source.cast::<Cvoid>(),
            0,
            3,
            ptr::null_mut(),
            arial.as_ptr(),
            400,
            0,
            5,
            &mut mapped_length,
            &mut mapped_font,
            &mut scale,
        );
        assert_eq!(hr, S_OK, "fallback1 MapCharacters hr={hr:#x}");
        assert!(mapped_length >= 1, "some characters map");
        if !mapped_font.is_null() {
            (*(mapped_font as *mut IUnknown)).Release();
        }
        (*(fallback as *mut IUnknown)).Release();
        let _ = source;
    }
}
