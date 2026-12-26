#![cfg(windows)]

mod native {
    pub mod gdi;
}

use std::ptr;
use winapi::shared::minwindef::{BOOL, DWORD, LPARAM};
use winapi::shared::windef::{RECT, SIZE};
use winapi::um::wingdi as wg;
use winapi::um::winuser as wu;

use native::gdi::{MemoryDc, ansi, delete_object, wide};

fn assert_bool(value: BOOL, name: &str) {
    assert!(value != 0, "{name} failed");
}

#[repr(C, align(4))]
struct AlignedRasterizerStatus(wg::RASTERIZER_STATUS);

unsafe extern "system" fn enum_font_a(
    _font: *const wg::LOGFONTA,
    _metrics: *const wg::TEXTMETRICA,
    _kind: DWORD,
    data: LPARAM,
) -> i32 {
    unsafe { *(data as *mut usize) += 1 };
    1
}

unsafe extern "system" fn enum_font_w(
    _font: *const wg::LOGFONTW,
    _metrics: *const wg::TEXTMETRICW,
    _kind: DWORD,
    data: LPARAM,
) -> i32 {
    unsafe { *(data as *mut usize) += 1 };
    1
}

fn select_test_font(dc: winapi::shared::windef::HDC) -> winapi::shared::windef::HFONT {
    let face = ansi("Arial");
    let font = unsafe {
        wg::CreateFontA(
            18,
            0,
            0,
            0,
            wg::FW_NORMAL as i32,
            0,
            0,
            0,
            wg::DEFAULT_CHARSET as u32,
            wg::OUT_TT_PRECIS as u32,
            wg::CLIP_DEFAULT_PRECIS as u32,
            wg::DEFAULT_QUALITY as u32,
            (wg::VARIABLE_PITCH | wg::FF_DONTCARE) as u32,
            face.as_ptr().cast(),
        )
    };
    assert!(!font.is_null());
    let old = unsafe { wg::SelectObject(dc, font.cast()) };
    assert!(!old.is_null());
    font
}

#[test]
fn gdi_font_creation_text_output_and_metrics_execute() {
    unsafe {
        let Some(memory) = MemoryDc::new(160, 120) else {
            panic!("memory DC failed")
        };
        let dc = memory.dc;

        let face_a = ansi("Arial");
        let face_w = wide("Arial");
        let font_a = wg::CreateFontA(
            16,
            0,
            0,
            0,
            wg::FW_NORMAL as i32,
            0,
            0,
            0,
            wg::DEFAULT_CHARSET as u32,
            wg::OUT_TT_PRECIS as u32,
            wg::CLIP_DEFAULT_PRECIS as u32,
            wg::DEFAULT_QUALITY as u32,
            wg::VARIABLE_PITCH as u32,
            face_a.as_ptr().cast(),
        );
        let font_w = wg::CreateFontW(
            16,
            0,
            0,
            0,
            wg::FW_NORMAL as i32,
            0,
            0,
            0,
            wg::DEFAULT_CHARSET as u32,
            wg::OUT_TT_PRECIS as u32,
            wg::CLIP_DEFAULT_PRECIS as u32,
            wg::DEFAULT_QUALITY as u32,
            wg::VARIABLE_PITCH as u32,
            face_w.as_ptr(),
        );
        assert!(!font_a.is_null() && !font_w.is_null());
        let mut logfont_a: wg::LOGFONTA = std::mem::zeroed();
        logfont_a.lfHeight = 18;
        logfont_a.lfCharSet = wg::DEFAULT_CHARSET as u8;
        let indirect_a = wg::CreateFontIndirectA(&raw const logfont_a);
        let mut logfont_w: wg::LOGFONTW = std::mem::zeroed();
        logfont_w.lfHeight = 18;
        logfont_w.lfCharSet = wg::DEFAULT_CHARSET as u8;
        let indirect_w = wg::CreateFontIndirectW(&raw const logfont_w);
        assert!(!indirect_a.is_null() && !indirect_w.is_null());
        let mut enum_dv_a: wg::ENUMLOGFONTEXDVA = std::mem::zeroed();
        enum_dv_a.elfEnumLogfontEx.elfLogFont = logfont_a;
        let indirect_ex_a = wg::CreateFontIndirectExA(&raw const enum_dv_a);
        let mut enum_dv_w: wg::ENUMLOGFONTEXDVW = std::mem::zeroed();
        enum_dv_w.elfEnumLogfontEx.elfLogFont = logfont_w;
        let indirect_ex_w = wg::CreateFontIndirectExW(&raw const enum_dv_w);
        println!("CreateFontIndirectExA={indirect_ex_a:?} W={indirect_ex_w:?}");

        let font = select_test_font(dc);
        assert!(wg::TextOutA(dc, 2, 2, face_a.as_ptr().cast(), 5) != 0);
        assert!(wg::TextOutW(dc, 2, 16, face_w.as_ptr(), 5) != 0);
        assert!(
            wg::ExtTextOutA(
                dc,
                2,
                30,
                0,
                ptr::null(),
                face_a.as_ptr().cast(),
                5,
                ptr::null()
            ) != 0
        );
        assert!(wg::ExtTextOutW(dc, 2, 44, 0, ptr::null(), face_w.as_ptr(), 5, ptr::null()) != 0);
        let tabs = [12i32, 24i32];
        let tabbed = wu::TabbedTextOutA(dc, 2, 58, face_a.as_ptr().cast(), 5, 2, tabs.as_ptr(), 2);
        let tabbed_w = wu::TabbedTextOutW(dc, 2, 72, face_w.as_ptr(), 5, 2, tabs.as_ptr(), 2);
        println!("TabbedTextOutA={tabbed:#x} W={tabbed_w:#x}");
        let empty_rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let poly_a = wg::POLYTEXTA {
            x: 60,
            y: 2,
            n: 5,
            lpstr: face_a.as_ptr().cast(),
            uiFlags: 0,
            rcl: empty_rect,
            pdx: ptr::null_mut(),
        };
        let poly_w = wg::POLYTEXTW {
            x: 60,
            y: 16,
            n: 5,
            lpstr: face_w.as_ptr(),
            uiFlags: 0,
            rcl: empty_rect,
            pdx: ptr::null_mut(),
        };
        assert!(wg::PolyTextOutA(dc, &raw const poly_a, 1) != 0);
        assert!(wg::PolyTextOutW(dc, &raw const poly_w, 1) != 0);

        let mut draw_rect = RECT {
            left: 2,
            top: 86,
            right: 100,
            bottom: 112,
        };
        assert!(
            wu::DrawTextA(
                dc,
                face_a.as_ptr().cast(),
                5,
                &raw mut draw_rect,
                wu::DT_LEFT
            ) != 0
        );
        assert!(wu::DrawTextW(dc, face_w.as_ptr(), 5, &raw mut draw_rect, wu::DT_LEFT) != 0);
        let mut draw_params = wu::DRAWTEXTPARAMS {
            cbSize: std::mem::size_of::<wu::DRAWTEXTPARAMS>() as u32,
            iTabLength: 4,
            iLeftMargin: 1,
            iRightMargin: 1,
            uiLengthDrawn: 0,
        };
        assert!(
            wu::DrawTextExA(
                dc,
                face_a.as_ptr().cast(),
                5,
                &raw mut draw_rect,
                wu::DT_LEFT,
                &raw mut draw_params
            ) != 0
        );
        assert!(
            wu::DrawTextExW(
                dc,
                face_w.as_ptr(),
                5,
                &raw mut draw_rect,
                wu::DT_LEFT,
                &raw mut draw_params
            ) != 0
        );

        let mut tm_a: wg::TEXTMETRICA = std::mem::zeroed();
        let mut tm_w: wg::TEXTMETRICW = std::mem::zeroed();
        assert_bool(wg::GetTextMetricsA(dc, &raw mut tm_a), "GetTextMetricsA");
        assert_bool(wg::GetTextMetricsW(dc, &raw mut tm_w), "GetTextMetricsW");
        let outline_size_a = wg::GetOutlineTextMetricsA(dc, 0, ptr::null_mut());
        assert_ne!(outline_size_a, 0);
        let mut outline_a = vec![0u8; outline_size_a as usize];
        assert_ne!(
            wg::GetOutlineTextMetricsA(dc, outline_size_a, outline_a.as_mut_ptr().cast()),
            0
        );
        let outline_size_w = wg::GetOutlineTextMetricsW(dc, 0, ptr::null_mut());
        assert_ne!(outline_size_w, 0);
        let mut outline_w = vec![0u8; outline_size_w as usize];
        assert_ne!(
            wg::GetOutlineTextMetricsW(dc, outline_size_w, outline_w.as_mut_ptr().cast()),
            0
        );

        let mut abc = [wg::ABC {
            abcA: 0,
            abcB: 0,
            abcC: 0,
        }; 2];
        assert_bool(
            wg::GetCharABCWidthsA(dc, 65, 66, abc.as_mut_ptr()),
            "GetCharABCWidthsA",
        );
        assert_bool(
            wg::GetCharABCWidthsW(dc, 65, 66, abc.as_mut_ptr()),
            "GetCharABCWidthsW",
        );
        let mut glyph_index = [41u16];
        assert_bool(
            wg::GetCharABCWidthsI(dc, 41, 1, glyph_index.as_mut_ptr(), abc.as_mut_ptr()),
            "GetCharABCWidthsI",
        );
        let mut abc_float = [wg::ABCFLOAT {
            abcfA: 0.0,
            abcfB: 0.0,
            abcfC: 0.0,
        }; 2];
        assert_bool(
            wg::GetCharABCWidthsFloatA(dc, 65, 66, abc_float.as_mut_ptr()),
            "GetCharABCWidthsFloatA",
        );
        assert_bool(
            wg::GetCharABCWidthsFloatW(dc, 65, 66, abc_float.as_mut_ptr()),
            "GetCharABCWidthsFloatW",
        );

        let mut widths = [0i32; 2];
        assert_bool(
            wg::GetCharWidthA(dc, 65, 66, widths.as_mut_ptr()),
            "GetCharWidthA",
        );
        assert_bool(
            wg::GetCharWidthW(dc, 65, 66, widths.as_mut_ptr()),
            "GetCharWidthW",
        );
        assert_bool(
            wg::GetCharWidth32A(dc, 65, 66, widths.as_mut_ptr()),
            "GetCharWidth32A",
        );
        assert_bool(
            wg::GetCharWidth32W(dc, 65, 66, widths.as_mut_ptr()),
            "GetCharWidth32W",
        );
        assert_bool(
            wg::GetCharWidthI(dc, 41, 1, glyph_index.as_mut_ptr(), widths.as_mut_ptr()),
            "GetCharWidthI",
        );
        let mut float_widths = [0.0f32; 2];
        assert_bool(
            wg::GetCharWidthFloatA(dc, 65, 66, float_widths.as_mut_ptr()),
            "GetCharWidthFloatA",
        );
        assert_bool(
            wg::GetCharWidthFloatW(dc, 65, 66, float_widths.as_mut_ptr()),
            "GetCharWidthFloatW",
        );

        let mut size = SIZE { cx: 0, cy: 0 };
        assert_bool(
            wg::GetTextExtentPointA(dc, face_a.as_ptr().cast(), 5, &raw mut size),
            "GetTextExtentPointA",
        );
        assert_bool(
            wg::GetTextExtentPointW(dc, face_w.as_ptr(), 5, &raw mut size),
            "GetTextExtentPointW",
        );
        assert_bool(
            wg::GetTextExtentPoint32A(dc, face_a.as_ptr().cast(), 5, &raw mut size),
            "GetTextExtentPoint32A",
        );
        assert_bool(
            wg::GetTextExtentPoint32W(dc, face_w.as_ptr(), 5, &raw mut size),
            "GetTextExtentPoint32W",
        );
        assert_bool(
            wg::GetTextExtentPointI(dc, glyph_index.as_mut_ptr(), 1, &raw mut size),
            "GetTextExtentPointI",
        );
        let mut fit = 0i32;
        let mut dx = [0i32; 5];
        assert_bool(
            wg::GetTextExtentExPointA(
                dc,
                face_a.as_ptr().cast(),
                5,
                80,
                &raw mut fit,
                dx.as_mut_ptr(),
                &raw mut size,
            ),
            "GetTextExtentExPointA",
        );
        assert_bool(
            wg::GetTextExtentExPointW(
                dc,
                face_w.as_ptr(),
                5,
                80,
                &raw mut fit,
                dx.as_mut_ptr(),
                &raw mut size,
            ),
            "GetTextExtentExPointW",
        );
        assert_bool(
            wg::GetTextExtentExPointI(
                dc,
                glyph_index.as_mut_ptr(),
                1,
                80,
                &raw mut fit,
                dx.as_mut_ptr(),
                &raw mut size,
            ),
            "GetTextExtentExPointI",
        );
        assert_ne!(
            wu::GetTabbedTextExtentA(dc, face_a.as_ptr().cast(), 5, 2, tabs.as_ptr()),
            0
        );
        assert_ne!(
            wu::GetTabbedTextExtentW(dc, face_w.as_ptr(), 5, 2, tabs.as_ptr()),
            0
        );

        let mut out_a = [0i8; 32];
        assert!(wg::GetTextFaceA(dc, 32, out_a.as_mut_ptr()) > 0);
        let mut out_w = [0u16; 32];
        assert!(wg::GetTextFaceW(dc, 32, out_w.as_mut_ptr()) > 0);

        let sample_a = ansi("AA");
        let sample_w = wide("AA");
        let mut glyphs = [0u16; 2];
        assert_ne!(
            wg::GetGlyphIndicesA(dc, sample_a.as_ptr().cast(), 2, glyphs.as_mut_ptr(), 0),
            0xffff_ffff
        );
        assert_ne!(
            wg::GetGlyphIndicesW(dc, sample_w.as_ptr(), 2, glyphs.as_mut_ptr(), 0),
            0xffff_ffff
        );
        let fixed_one = wg::FIXED { fract: 0, value: 1 };
        let fixed_zero = wg::FIXED { fract: 0, value: 0 };
        let matrix = wg::MAT2 {
            eM11: fixed_one,
            eM12: fixed_zero,
            eM21: fixed_zero,
            eM22: fixed_one,
        };
        let mut glyph_metrics: wg::GLYPHMETRICS = std::mem::zeroed();
        assert_ne!(
            wg::GetGlyphOutlineA(
                dc,
                65,
                wg::GGO_METRICS,
                &raw mut glyph_metrics,
                0,
                ptr::null_mut(),
                &raw const matrix
            ),
            0xffff_ffff
        );
        assert_ne!(
            wg::GetGlyphOutlineW(
                dc,
                65,
                wg::GGO_METRICS,
                &raw mut glyph_metrics,
                0,
                ptr::null_mut(),
                &raw const matrix
            ),
            0xffff_ffff
        );

        let kern_count = wg::GetKerningPairsA(dc, 0, ptr::null_mut());
        println!("GetKerningPairs count={kern_count}");
        let mut kern = [wg::KERNINGPAIR {
            wFirst: 0,
            wSecond: 0,
            iKernAmount: 0,
        }; 4];
        let _ = wg::GetKerningPairsA(dc, 4, kern.as_mut_ptr());
        let _ = wg::GetKerningPairsW(dc, 4, kern.as_mut_ptr());

        let font_data_size = wg::GetFontData(dc, 0, 0, ptr::null_mut(), 0);
        println!("GetFontData size={font_data_size:#x}");
        if font_data_size != 0xffff_ffff && font_data_size > 0 {
            let mut font_data = vec![0u8; font_data_size.min(4096) as usize];
            let _ = wg::GetFontData(
                dc,
                0,
                0,
                font_data.as_mut_ptr().cast(),
                font_data.len() as u32,
            );
        }
        println!("GetFontLanguageInfo={:#x}", wg::GetFontLanguageInfo(dc));
        let glyphset_size = wg::GetFontUnicodeRanges(dc, ptr::null_mut());
        println!("GetFontUnicodeRanges size={glyphset_size}");
        if glyphset_size > 0 {
            let mut glyphset = vec![0u8; glyphset_size as usize];
            assert_ne!(
                wg::GetFontUnicodeRanges(dc, glyphset.as_mut_ptr().cast()),
                0
            );
        }
        let mut rasterizer = AlignedRasterizerStatus(std::mem::zeroed());
        rasterizer.0.nSize = std::mem::size_of::<wg::RASTERIZER_STATUS>() as i16;
        let rasterizer_caps = wg::GetRasterizerCaps(
            (&raw mut rasterizer).cast(),
            std::mem::size_of::<wg::RASTERIZER_STATUS>() as u32,
        );
        assert_bool(rasterizer_caps, "GetRasterizerCaps");
        assert_ne!(rasterizer.0.wFlags & wg::TT_AVAILABLE as i16, 0);

        let mut gcp_a: wg::GCP_RESULTSA = std::mem::zeroed();
        gcp_a.lStructSize = std::mem::size_of::<wg::GCP_RESULTSA>() as u32;
        gcp_a.nGlyphs = 2;
        let placement_a =
            wg::GetCharacterPlacementA(dc, sample_a.as_ptr().cast(), 2, 100, &raw mut gcp_a, 0);
        let mut gcp_w: wg::GCP_RESULTSW = std::mem::zeroed();
        gcp_w.lStructSize = std::mem::size_of::<wg::GCP_RESULTSW>() as u32;
        gcp_w.nGlyphs = 2;
        let placement_w =
            wg::GetCharacterPlacementW(dc, sample_w.as_ptr(), 2, 100, &raw mut gcp_w, 0);
        println!("GetCharacterPlacementA={placement_a:#x} W={placement_w:#x}");
        assert_ne!(placement_a, 0);
        assert_ne!(placement_w, 0);

        let mut enum_count = 0usize;
        wg::EnumFontsA(
            dc,
            ptr::null(),
            Some(enum_font_a),
            (&raw mut enum_count) as LPARAM,
        );
        assert!(enum_count > 0);
        enum_count = 0;
        wg::EnumFontsW(
            dc,
            ptr::null(),
            Some(enum_font_w),
            (&raw mut enum_count) as LPARAM,
        );
        assert!(enum_count > 0);
        enum_count = 0;
        wg::EnumFontFamiliesA(
            dc,
            ptr::null(),
            Some(enum_font_a),
            (&raw mut enum_count) as LPARAM,
        );
        assert!(enum_count > 0);
        enum_count = 0;
        wg::EnumFontFamiliesW(
            dc,
            ptr::null(),
            Some(enum_font_w),
            (&raw mut enum_count) as LPARAM,
        );
        assert!(enum_count > 0);
        enum_count = 0;
        let mut enum_logfont_a: wg::LOGFONTA = std::mem::zeroed();
        enum_logfont_a.lfCharSet = wg::DEFAULT_CHARSET as u8;
        wg::EnumFontFamiliesExA(
            dc,
            &raw mut enum_logfont_a,
            Some(enum_font_a),
            (&raw mut enum_count) as LPARAM,
            0,
        );
        assert!(enum_count > 0);
        enum_count = 0;
        let mut enum_logfont_w: wg::LOGFONTW = std::mem::zeroed();
        enum_logfont_w.lfCharSet = wg::DEFAULT_CHARSET as u8;
        wg::EnumFontFamiliesExW(
            dc,
            &raw mut enum_logfont_w,
            Some(enum_font_w),
            (&raw mut enum_count) as LPARAM,
            0,
        );
        assert!(enum_count > 0);

        wg::SelectObject(dc, wg::GetStockObject(wg::SYSTEM_FONT as i32));
        for object in [
            font_a.cast(),
            font_w.cast(),
            indirect_a.cast(),
            indirect_w.cast(),
            font.cast(),
        ] {
            wg::DeleteObject(object);
        }
        if !indirect_ex_a.is_null() {
            delete_object(indirect_ex_a.cast());
        }
        if !indirect_ex_w.is_null() {
            delete_object(indirect_ex_w.cast());
        }
    }
}
