#![cfg(windows)]

mod native {
    pub mod gdiplus;
}

use std::ptr;

use native::gdiplus::{RECTS_F, fixture, ok, wide};
use windows_sys::Win32::Graphics::Gdi as gdi;
use windows_sys::Win32::Graphics::GdiPlus as gp;

#[test]
fn gdiplus_font_family_and_collection_surface_executes() {
    let f = fixture();
    unsafe {
        let family = f.family.0;
        let mut ascent = 0;
        let mut descent = 0;
        let mut em = 0;
        let mut spacing = 0;
        ok(
            gp::GdipGetCellAscent(family, 0, &mut ascent),
            "GdipGetCellAscent",
        );
        ok(
            gp::GdipGetCellDescent(family, 0, &mut descent),
            "GdipGetCellDescent",
        );
        ok(gp::GdipGetEmHeight(family, 0, &mut em), "GdipGetEmHeight");
        ok(
            gp::GdipGetLineSpacing(family, 0, &mut spacing),
            "GdipGetLineSpacing",
        );
        assert!(ascent > 0 && descent > 0 && em > 0 && spacing > 0);
        let mut available = 0;
        ok(
            gp::GdipIsStyleAvailable(family, 0, &mut available),
            "GdipIsStyleAvailable",
        );
        assert_ne!(available, 0);
        let mut name = [0u16; 32];
        ok(
            gp::GdipGetFamilyName(family, name.as_mut_ptr(), 0),
            "GdipGetFamilyName",
        );
        assert_ne!(name[0], 0);
        let mut cloned_family = ptr::null_mut();
        ok(
            gp::GdipCloneFontFamily(family, &mut cloned_family),
            "GdipCloneFontFamily",
        );
        gp::GdipDeleteFontFamily(cloned_family);

        let mut generic = ptr::null_mut();
        ok(
            gp::GdipGetGenericFontFamilyMonospace(&mut generic),
            "GdipGetGenericFontFamilyMonospace",
        );
        gp::GdipDeleteFontFamily(generic);
        generic = ptr::null_mut();
        ok(
            gp::GdipGetGenericFontFamilySansSerif(&mut generic),
            "GdipGetGenericFontFamilySansSerif",
        );
        gp::GdipDeleteFontFamily(generic);
        generic = ptr::null_mut();
        ok(
            gp::GdipGetGenericFontFamilySerif(&mut generic),
            "GdipGetGenericFontFamilySerif",
        );
        gp::GdipDeleteFontFamily(generic);

        let font = f.font.0;
        let mut clone_font = ptr::null_mut();
        ok(gp::GdipCloneFont(font, &mut clone_font), "GdipCloneFont");
        let mut font_family = ptr::null_mut();
        ok(gp::GdipGetFamily(font, &mut font_family), "GdipGetFamily");
        gp::GdipDeleteFontFamily(font_family);
        let mut height = 0.0;
        ok(
            gp::GdipGetFontHeight(font, f.graphics.0, &mut height),
            "GdipGetFontHeight",
        );
        assert!(height > 0.0);
        ok(
            gp::GdipGetFontHeightGivenDPI(font, 96.0, &mut height),
            "GdipGetFontHeightGivenDPI",
        );
        let mut size = 0.0;
        ok(gp::GdipGetFontSize(font, &mut size), "GdipGetFontSize");
        assert_eq!(size, 12.0);
        let mut style = -1;
        ok(gp::GdipGetFontStyle(font, &mut style), "GdipGetFontStyle");
        assert_eq!(style, 0);
        let mut unit = -1;
        ok(gp::GdipGetFontUnit(font, &mut unit), "GdipGetFontUnit");
        assert_eq!(unit, gp::UnitPixel);
        gp::GdipDeleteFont(clone_font);

        let dc = gdi::CreateCompatibleDC(ptr::null_mut());
        assert!(!dc.is_null());
        let font_face = wide("Segoe UI");
        let hfont = gdi::CreateFontW(
            -12,
            0,
            0,
            0,
            gdi::FW_NORMAL as i32,
            0,
            0,
            0,
            gdi::DEFAULT_CHARSET as u32,
            gdi::OUT_DEFAULT_PRECIS as u32,
            gdi::CLIP_DEFAULT_PRECIS as u32,
            gdi::DEFAULT_QUALITY as u32,
            (gdi::VARIABLE_PITCH | gdi::FF_SWISS) as u32,
            font_face.as_ptr(),
        );
        assert!(!hfont.is_null());
        let old_font = gdi::SelectObject(dc, hfont);
        let mut dc_font = ptr::null_mut();
        let dc_status = gp::GdipCreateFontFromDC(dc, &mut dc_font);
        assert_eq!(dc_status, gp::Ok, "GdipCreateFontFromDC");
        gdi::SelectObject(dc, old_font);
        gdi::DeleteObject(hfont);
        if !dc_font.is_null() {
            gp::GdipDeleteFont(dc_font);
        }
        let mut logfontw = gdi::LOGFONTW {
            lfHeight: -12,
            lfWeight: 400,
            lfCharSet: gdi::DEFAULT_CHARSET,
            ..Default::default()
        };
        for (i, c) in "Segoe UI".encode_utf16().enumerate() {
            logfontw.lfFaceName[i] = c;
        }
        let mut lf_font = ptr::null_mut();
        ok(
            gp::GdipCreateFontFromLogfontW(dc, &logfontw, &mut lf_font),
            "GdipCreateFontFromLogfontW",
        );
        gp::GdipDeleteFont(lf_font);
        let mut logfonta = gdi::LOGFONTA {
            lfHeight: -12,
            lfWeight: 400,
            lfCharSet: gdi::DEFAULT_CHARSET,
            ..Default::default()
        };
        for (i, c) in b"Segoe UI".iter().enumerate() {
            logfonta.lfFaceName[i] = *c as i8;
        }
        lf_font = ptr::null_mut();
        ok(
            gp::GdipCreateFontFromLogfontA(dc, &logfonta, &mut lf_font),
            "GdipCreateFontFromLogfontA",
        );
        let mut out_w = gdi::LOGFONTW::default();
        ok(
            gp::GdipGetLogFontW(lf_font, f.graphics.0, &mut out_w),
            "GdipGetLogFontW",
        );
        let mut out_a = gdi::LOGFONTA::default();
        ok(
            gp::GdipGetLogFontA(lf_font, f.graphics.0, &mut out_a),
            "GdipGetLogFontA",
        );
        gp::GdipDeleteFont(lf_font);
        gdi::DeleteDC(dc);

        let mut installed = ptr::null_mut();
        ok(
            gp::GdipNewInstalledFontCollection(&mut installed),
            "GdipNewInstalledFontCollection",
        );
        let mut count = 0;
        ok(
            gp::GdipGetFontCollectionFamilyCount(installed, &mut count),
            "GdipGetFontCollectionFamilyCount",
        );
        assert!(count > 0);
        let sought = count.min(4);
        let mut families = vec![ptr::null_mut(); sought as usize];
        let mut found = 0;
        ok(
            gp::GdipGetFontCollectionFamilyList(
                installed,
                sought,
                families.as_mut_ptr(),
                &mut found,
            ),
            "GdipGetFontCollectionFamilyList",
        );
        assert!(found > 0);
        for family in families.into_iter().take(found as usize) {
            gp::GdipDeleteFontFamily(family);
        }

        let mut private = ptr::null_mut();
        ok(
            gp::GdipNewPrivateFontCollection(&mut private),
            "GdipNewPrivateFontCollection",
        );
        let font_path = wide(r"C:\Windows\Fonts\segoeui.ttf");
        let memory_font_bytes = if std::path::Path::new(r"C:\Windows\Fonts\segoeui.ttf").exists() {
            ok(
                gp::GdipPrivateAddFontFile(private, font_path.as_ptr()),
                "GdipPrivateAddFontFile",
            );
            std::fs::read(r"C:\Windows\Fonts\segoeui.ttf").ok()
        } else {
            None
        };
        if let Some(bytes) = &memory_font_bytes {
            ok(
                gp::GdipPrivateAddMemoryFont(private, bytes.as_ptr().cast(), bytes.len() as i32),
                "GdipPrivateAddMemoryFont",
            );
        }
        ok(
            gp::GdipDeletePrivateFontCollection(&mut private),
            "GdipDeletePrivateFontCollection",
        );
        assert!(private.is_null());
    }
}

#[test]
fn gdiplus_string_format_and_measurement_surface_executes() {
    let f = fixture();
    unsafe {
        let format = f.format.0;
        let mut cloned = ptr::null_mut();
        ok(
            gp::GdipCloneStringFormat(format, &mut cloned),
            "GdipCloneStringFormat",
        );
        gp::GdipDeleteStringFormat(cloned);

        ok(
            gp::GdipSetStringFormatAlign(format, gp::StringAlignmentCenter),
            "GdipSetStringFormatAlign",
        );
        let mut align = 0;
        ok(
            gp::GdipGetStringFormatAlign(format, &mut align),
            "GdipGetStringFormatAlign",
        );
        assert_eq!(align, gp::StringAlignmentCenter);
        ok(
            gp::GdipSetStringFormatLineAlign(format, gp::StringAlignmentFar),
            "GdipSetStringFormatLineAlign",
        );
        ok(
            gp::GdipGetStringFormatLineAlign(format, &mut align),
            "GdipGetStringFormatLineAlign",
        );
        assert_eq!(align, gp::StringAlignmentFar);
        ok(
            gp::GdipSetStringFormatTrimming(format, gp::StringTrimmingEllipsisWord),
            "GdipSetStringFormatTrimming",
        );
        let mut trimming = 0;
        ok(
            gp::GdipGetStringFormatTrimming(format, &mut trimming),
            "GdipGetStringFormatTrimming",
        );
        assert_eq!(trimming, gp::StringTrimmingEllipsisWord);
        ok(
            gp::GdipSetStringFormatFlags(format, gp::StringFormatFlagsNoClip),
            "GdipSetStringFormatFlags",
        );
        let mut flags = 0;
        ok(
            gp::GdipGetStringFormatFlags(format, &mut flags),
            "GdipGetStringFormatFlags",
        );
        assert_eq!(flags, gp::StringFormatFlagsNoClip);
        ok(
            gp::GdipSetStringFormatHotkeyPrefix(format, 2),
            "GdipSetStringFormatHotkeyPrefix",
        );
        let mut hotkey = 0;
        ok(
            gp::GdipGetStringFormatHotkeyPrefix(format, &mut hotkey),
            "GdipGetStringFormatHotkeyPrefix",
        );
        assert_eq!(hotkey, 2);
        ok(
            gp::GdipSetStringFormatDigitSubstitution(format, 0x0409, gp::StringDigitSubstituteNone),
            "GdipSetStringFormatDigitSubstitution",
        );
        let mut language = 0;
        let mut substitute = 0;
        ok(
            gp::GdipGetStringFormatDigitSubstitution(format, &mut language, &mut substitute),
            "GdipGetStringFormatDigitSubstitution",
        );
        assert_eq!(
            (language, substitute),
            (0x0409, gp::StringDigitSubstituteNone)
        );
        let tabs = [20.0f32, 20.0, 40.0];
        ok(
            gp::GdipSetStringFormatTabStops(format, 3.0, tabs.len() as i32, tabs.as_ptr()),
            "GdipSetStringFormatTabStops",
        );
        let mut tab_count = 0;
        ok(
            gp::GdipGetStringFormatTabStopCount(format, &mut tab_count),
            "GdipGetStringFormatTabStopCount",
        );
        assert_eq!(tab_count, tabs.len() as i32);
        let mut first = 0.0;
        let mut got_tabs = [0.0f32; 3];
        ok(
            gp::GdipGetStringFormatTabStops(format, 3, &mut first, got_tabs.as_mut_ptr()),
            "GdipGetStringFormatTabStops",
        );
        assert_eq!(first, 3.0);

        let ranges = [gp::CharacterRange {
            First: 0,
            Length: 1,
        }];
        ok(
            gp::GdipSetStringFormatMeasurableCharacterRanges(
                format,
                ranges.len() as i32,
                ranges.as_ptr(),
            ),
            "GdipSetStringFormatMeasurableCharacterRanges",
        );
        let mut range_count = 0;
        ok(
            gp::GdipGetStringFormatMeasurableCharacterRangeCount(format, &mut range_count),
            "GdipGetStringFormatMeasurableCharacterRangeCount",
        );
        assert_eq!(range_count, 1);

        let mut generic = ptr::null_mut();
        ok(
            gp::GdipStringFormatGetGenericDefault(&mut generic),
            "GdipStringFormatGetGenericDefault",
        );
        gp::GdipDeleteStringFormat(generic);
        generic = ptr::null_mut();
        ok(
            gp::GdipStringFormatGetGenericTypographic(&mut generic),
            "GdipStringFormatGetGenericTypographic",
        );
        gp::GdipDeleteStringFormat(generic);

        let text = wide("measure");
        let mut bounds = gp::RectF::default();
        let mut fitted = 0;
        let mut lines = 0;
        ok(
            gp::GdipMeasureString(
                f.graphics.0,
                text.as_ptr(),
                7,
                f.font.0,
                &RECTS_F[0],
                format,
                &mut bounds,
                &mut fitted,
                &mut lines,
            ),
            "GdipMeasureString",
        );
        let mut range = ptr::null_mut();
        ok(gp::GdipCreateRegion(&mut range), "GdipCreateRegion");
        let mut region_array = [range];
        ok(
            gp::GdipMeasureCharacterRanges(
                f.graphics.0,
                text.as_ptr(),
                7,
                f.font.0,
                &RECTS_F[0],
                format,
                1,
                region_array.as_mut_ptr(),
            ),
            "GdipMeasureCharacterRanges",
        );
        gp::GdipDeleteRegion(range);

        let positions = [
            gp::PointF { X: 0.0, Y: 0.0 },
            gp::PointF { X: 10.0, Y: 0.0 },
            gp::PointF { X: 20.0, Y: 0.0 },
            gp::PointF { X: 30.0, Y: 0.0 },
            gp::PointF { X: 40.0, Y: 0.0 },
            gp::PointF { X: 50.0, Y: 0.0 },
            gp::PointF { X: 60.0, Y: 0.0 },
        ];
        ok(
            gp::GdipMeasureDriverString(
                f.graphics.0,
                text.as_ptr(),
                7,
                f.font.0,
                positions.as_ptr(),
                gp::DriverStringOptionsCmapLookup,
                f.matrix.0,
                &mut bounds,
            ),
            "GdipMeasureDriverString",
        );
    }
}
