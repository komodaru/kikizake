//! Native DirectWrite coverage for the GDI interop and bitmap render target
//! surfaces, plus the color glyph run enumerator.

#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}

use std::ptr;

use native::d2d::*;
use native::dxgi_util::{guid, wide};
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::dcommon::DWRITE_MEASURING_MODE_NATURAL;
use winapi::um::dwrite::*;
use winapi::um::unknwnbase::IUnknown;
use winapi::Interface;

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn manual_vtable<T>(object: *mut std::ffi::c_void, slot: usize) -> T {
    unsafe {
        let vtbl = *(object as *const *const usize);
        std::mem::transmute_copy(&*vtbl.add(slot))
    }
}

fn com_release(object: *mut std::ffi::c_void) {
    if !object.is_null() {
        unsafe {
            (*(object as *mut IUnknown)).Release();
        }
    }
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

unsafe fn system_font(factory: *mut IDWriteFactory) -> Option<*mut IDWriteFont> {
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
    Some(font)
}

#[test]
fn dwrite_gdi_interop_conversions() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let mut gdi_interop: *mut IDWriteGdiInterop = ptr::null_mut();
        assert_eq!((*factory.0).GetGdiInterop(&mut gdi_interop), S_OK);
        assert!(!gdi_interop.is_null());
        let g = gdi_interop;

        let Some(font) = system_font(factory.0) else {
            skip("no system font");
            return;
        };

        // Font -> LOGFONT conversion and back.
        let mut logfont: winapi::um::wingdi::LOGFONTW = std::mem::zeroed();
        let mut is_system = 0i32;
        assert_eq!((*g).ConvertFontToLOGFONT(font, &mut logfont, &mut is_system), S_OK);
        assert_ne!(logfont.lfWeight, 0, "the logfont carries the font weight");
        assert!(logfont.lfFaceName[0] != 0, "the logfont carries a family name");
        let mut roundtrip: *mut IDWriteFont = ptr::null_mut();
        assert_eq!((*g).CreateFontFromLOGFONT(&logfont, &mut roundtrip), S_OK);
        assert!(!roundtrip.is_null());
        (*(roundtrip.cast::<IUnknown>())).Release();

        // FontFace -> LOGFONT.
        let mut face: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*font).CreateFontFace(&mut face), S_OK);
        let mut face_logfont: winapi::um::wingdi::LOGFONTW = std::mem::zeroed();
        assert_eq!((*g).ConvertFontFaceToLOGFONT(face, &mut face_logfont), S_OK);
        assert!(face_logfont.lfFaceName[0] != 0, "the face logfont carries a family name");

        // HDC -> font face: select a real GDI font into a memory DC first — a DC
        // with no selected font yields DWRITE_ERR_NOFONT.
        use winapi::um::wingdi::{CreateCompatibleDC, CreateFontIndirectW, SelectObject, DeleteObject, DeleteDC};
        let screen = winapi::um::winuser::GetDC(ptr::null_mut());
        assert!(!screen.is_null());
        let memdc = CreateCompatibleDC(screen);
        assert!(!memdc.is_null());
        let gdi_font = CreateFontIndirectW(&logfont);
        assert!(!gdi_font.is_null());
        SelectObject(memdc, gdi_font.cast());
        let mut hdc_face: *mut IDWriteFontFace = ptr::null_mut();
        let hr = (*g).CreateFontFaceFromHdc(memdc, &mut hdc_face);
        assert_eq!(hr, S_OK, "font face from hdc hr={hr:#x}");
        assert!(!hdc_face.is_null());
        (*(hdc_face.cast::<IUnknown>())).Release();
        DeleteObject(gdi_font.cast());
        DeleteDC(memdc);
        winapi::um::winuser::ReleaseDC(ptr::null_mut(), screen);

        (*(face.cast::<IUnknown>())).Release();
        (*(font.cast::<IUnknown>())).Release();
        (*(gdi_interop.cast::<IUnknown>())).Release();
    }
}

#[test]
fn dwrite_bitmap_render_target_draws_real_ink() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let mut gdi_interop: *mut IDWriteGdiInterop = ptr::null_mut();
        assert_eq!((*factory.0).GetGdiInterop(&mut gdi_interop), S_OK);
        let g = gdi_interop;

        // Null hdc targets the display device context.
        let mut target: *mut IDWriteBitmapRenderTarget = ptr::null_mut();
        assert_eq!((*g).CreateBitmapRenderTarget(ptr::null_mut(), 64, 64, &mut target), S_OK);
        assert!(!target.is_null());
        let t = target;

        // Size and resize round trips.
        let mut size: winapi::shared::windef::SIZE = std::mem::zeroed();
        assert_eq!((*t).GetSize(&mut size), S_OK);
        assert_eq!((size.cx, size.cy), (64, 64));
        assert_eq!((*t).Resize(96, 48), S_OK);
        assert_eq!((*t).GetSize(&mut size), S_OK);
        assert_eq!((size.cx, size.cy), (96, 48));

        // Transform and pixels-per-dip round trips.
        let identity = DWRITE_MATRIX { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 };
        assert_eq!((*t).SetCurrentTransform(&identity), S_OK);
        let mut readback = DWRITE_MATRIX { m11: 0.0, m12: 0.0, m21: 0.0, m22: 0.0, dx: 0.0, dy: 0.0 };
        assert_eq!((*t).GetCurrentTransform(&mut readback), S_OK);
        assert_eq!((readback.m11, readback.m22), (1.0, 1.0));
        assert_eq!((*t).SetPixelsPerDip(2.0), S_OK);
        assert_eq!((*t).GetPixelsPerDip(), 2.0);
        assert_eq!((*t).SetPixelsPerDip(1.0), S_OK);

        // A real glyph run drawn into the target.
        let Some(font) = system_font(factory.0) else {
            skip("no system font");
            return;
        };
        let mut face: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*font).CreateFontFace(&mut face), S_OK);
        let codepoints = [0x6bu32, 0x69];
        let mut indices = [0u16; 2];
        assert_eq!((*face).GetGlyphIndices(codepoints.as_ptr(), 2, indices.as_mut_ptr()), S_OK);
        let advances = [10.0f32, 6.0];
        let run = DWRITE_GLYPH_RUN {
            fontFace: face,
            fontEmSize: 28.0,
            glyphCount: 2,
            glyphIndices: indices.as_ptr(),
            glyphAdvances: advances.as_ptr(),
            glyphOffsets: ptr::null(),
            isSideways: 0,
            bidiLevel: 0,
        };
        let black = winapi::um::wingdi::RGB(0, 0, 0);
        let mut render_params = Com::<IDWriteRenderingParams>::null();
        assert_eq!((*factory.0).CreateRenderingParams(render_params.as_mut_ptr()), S_OK);
        assert_eq!(
            (*t).DrawGlyphRun(4.0, 32.0, DWRITE_MEASURING_MODE_NATURAL, &run, render_params.0, black, ptr::null_mut()),
            S_OK
        );

        // The memory DC must now contain darkened pixels — proof the rendering
        // pipeline genuinely rasterized.
        let memdc = (*t).GetMemoryDC();
        assert!(!memdc.is_null());
        let mut dark = 0u32;
        for y in 0..48i32 {
            for x in 0..96i32 {
                let px = winapi::um::wingdi::GetPixel(memdc, x, y);
                if px != 0xffffffff && px != 0xffffff && (px & 0xff) < 200 {
                    dark += 1;
                }
            }
        }
        assert!(dark > 20, "the glyph run left ink in the bitmap ({dark} dark pixels)");

        // BitmapRenderTarget1 — the text antialias mode round trip.
        let target_com = Com(target);
        if let Some(target1) = target_com.query::<winapi::um::dwrite_1::IDWriteBitmapRenderTarget1>() {
            let before = (*target1.0).GetTextAntialiasMode();
            assert_eq!((*target1.0).SetTextAntialiasMode(winapi::um::dwrite_1::DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE), S_OK);
            assert_eq!((*target1.0).GetTextAntialiasMode(), winapi::um::dwrite_1::DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let _ = before;
        }
        std::mem::forget(target_com);
        // ownership note: target_com wraps the same pointer released below — leak the wrapper
        // deliberately so the single real release stays balanced.

        // BitmapRenderTarget2 — direct bitmap memory access through the data struct.
        type QIFn = unsafe extern "system" fn(*mut CvoidM2, *const GUID, *mut *mut CvoidM2) -> HrM2;
        type HrM2 = i32;
        type CvoidM2 = std::ffi::c_void;
        let mut target2: *mut CvoidM2 = ptr::null_mut();
        let qi: QIFn = manual_vtable(target.cast(), 0);
        let iid_brt2 = guid(0xc553a742, 0xfc01, 0x44da, [0xa6, 0x6e, 0xb8, 0xb9, 0xed, 0x6c, 0x39, 0x95]);
        let brt2_hr = qi(target.cast(), &iid_brt2 as *const _ as *const GUID, &mut target2);
        assert_eq!(brt2_hr, S_OK, "the target must expose BitmapRenderTarget2");
        if !target2.is_null() {
            type GetBitmapData = unsafe extern "system" fn(*mut CvoidM2, *mut u8) -> HrM2;
            let get_data: GetBitmapData = manual_vtable(target2.cast(), 13);
            // DWRITE_BITMAP_DATA_BGRA32 {u32 width, u32 height, pad, UINT32 *pixels}.
            let mut data = [0u8; 32];
            assert_eq!(get_data(target2, data.as_mut_ptr()), 0, "bitmap data");
            let w = u32::from_le_bytes(data[0..4].try_into().unwrap());
            let h = u32::from_le_bytes(data[4..8].try_into().unwrap());
            let pointer_bytes = std::mem::size_of::<usize>();
            let pixels = usize::from_le_bytes(data[8..8 + pointer_bytes].try_into().unwrap());
            assert_eq!((w, h), (96, 48), "the resized dimensions");
            assert_ne!(pixels, 0, "a real pixel buffer");
            // The ink drawn earlier is visible through the direct memory view.
            let mut dark = 0u32;
            for i in 0..(w as usize * h as usize) {
                let px = *((pixels as *const u32).add(i));
                if px & 0xff < 200 {
                    dark += 1;
                }
            }
            assert!(dark > 20, "ink is visible in the direct bitmap memory ({dark} dark pixels)");
            com_release(target2);
        }

        // BitmapRenderTarget3 — the color-aware drawing surface.
        let mut target3: *mut CvoidM2 = ptr::null_mut();
        let iid_brt3 = guid(0xaeec37db, 0xc337, 0x40f1, [0x8e, 0x2a, 0x9a, 0x41, 0xb1, 0x67, 0xb2, 0x38]);
        let brt3_hr = qi(target.cast(), &iid_brt3 as *const _ as *const GUID, &mut target3);
        // BitmapRenderTarget3 is absent on some Windows builds — the color-support
        // coverage is conditional on availability.
        if brt3_hr == S_OK && !target3.is_null() {
            type PaintLevel = unsafe extern "system" fn(*mut CvoidM2) -> u32;
            let paint_level: PaintLevel = manual_vtable(target3.cast(), 14);
            let level = paint_level(target3);
            assert!(level <= 2, "a valid paint feature level {level}");

            // DrawGlyphRunWithColorSupport — the same run through the color-aware path.
            type DrawColor = unsafe extern "system" fn(*mut CvoidM2, f32, f32, u32, *const DWRITE_GLYPH_RUN, *mut CvoidM2, u32, u32, *mut CvoidM2) -> HrM2;
            let draw_color: DrawColor = manual_vtable(target3.cast(), 16);
            let hr = draw_color(target3, 4.0, 40.0, DWRITE_MEASURING_MODE_NATURAL, &run, render_params.0.cast(), black, 0, ptr::null_mut());
            assert_eq!(hr, S_OK, "draw with color support hr={hr:#x}");

            // DrawPaintGlyphRun — needs a COLR-paint font; Segoe UI Emoji is one.
            let emoji = wide("Segoe UI Emoji");
            let mut collection = Com::<IDWriteFontCollection>::null();
            assert_eq!((*factory.0).GetSystemFontCollection(collection.as_mut_ptr(), 0), S_OK);
            let mut findex = 0u32;
            let mut exists = 0i32;
            assert_eq!((*collection.0).FindFamilyName(emoji.as_ptr(), &mut findex, &mut exists), S_OK);
            if exists != 0 {
                let mut efamily: *mut IDWriteFontFamily = ptr::null_mut();
                assert_eq!((*collection.0).GetFontFamily(findex, &mut efamily), S_OK);
                let mut efont: *mut IDWriteFont = ptr::null_mut();
                assert_eq!((*efamily).GetFirstMatchingFont(DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, &mut efont), S_OK);
                let mut eface: *mut IDWriteFontFace = ptr::null_mut();
                assert_eq!((*efont).CreateFontFace(&mut eface), S_OK);
                let emoji_cp = [0x1F600u32];
                let mut eidx = [0u16; 1];
                assert_eq!((*eface).GetGlyphIndices(emoji_cp.as_ptr(), 1, eidx.as_mut_ptr()), S_OK);
                let eadv = [32.0f32];
                let erun = DWRITE_GLYPH_RUN {
                    fontFace: eface,
                    fontEmSize: 28.0,
                    glyphCount: 1,
                    glyphIndices: eidx.as_ptr(),
                    glyphAdvances: eadv.as_ptr(),
                    glyphOffsets: ptr::null(),
                    isSideways: 0,
                    bidiLevel: 0,
                };
                type DrawPaint = unsafe extern "system" fn(*mut CvoidM2, f32, f32, u32, *const DWRITE_GLYPH_RUN, u32, u32, u32, *mut CvoidM2) -> HrM2;
                let draw_paint: DrawPaint = manual_vtable(target3.cast(), 15);
                // COLR_PAINT_TREE format bit 0x100.
                let hr = draw_paint(target3, 30.0, 40.0, DWRITE_MEASURING_MODE_NATURAL, &erun, 0x100, black, 0, ptr::null_mut());
                assert_eq!(hr, S_OK, "paint glyph run hr={hr:#x}");
                (*(eface.cast::<IUnknown>())).Release();
                (*(efont.cast::<IUnknown>())).Release();
                (*(efamily.cast::<IUnknown>())).Release();
            }
            com_release(target3);
        }

        // GdiInterop1 — font signatures and LOGFONT matching.
        let interop_com = Com(gdi_interop);
        if let Some(interop1) = interop_com.query::<winapi::um::dwrite_3::IDWriteGdiInterop1>() {
            // FONTSIGNATURE is 24 bytes (fsUsb[4] + fsCsb[2]) — winapi keeps it private.
            let mut signature = [0u32; 6];
            assert_eq!((*interop1.0).GetFontSignature_1(font, signature.as_mut_ptr() as *mut _), S_OK);
            let mut face_for_sig: *mut IDWriteFontFace = ptr::null_mut();
            assert_eq!((*font).CreateFontFace(&mut face_for_sig), S_OK);
            assert_eq!((*interop1.0).GetFontSignature_2(face_for_sig, signature.as_mut_ptr() as *mut _), S_OK);
            (*(face_for_sig.cast::<IUnknown>())).Release();
            let mut logfont2: winapi::um::wingdi::LOGFONTW = std::mem::zeroed();
            logfont2.lfHeight = -20;
            // The input set is mandatory — filter the genuine system set.
            let factory3_com = Com(factory.0 as *mut winapi::um::dwrite_3::IDWriteFactory3);
            let mut factory3_ptr: *mut winapi::um::dwrite_3::IDWriteFactory3 = ptr::null_mut();
            assert_eq!(
                (*(factory.0.cast::<IUnknown>())).QueryInterface(
                    &winapi::um::dwrite_3::IDWriteFactory3::uuidof() as *const _ as *const GUID,
                    &mut factory3_ptr as *mut _ as *mut _,
                ),
                S_OK
            );
            std::mem::forget(factory3_com);
            let mut system_set: *mut winapi::um::dwrite_3::IDWriteFontSet = ptr::null_mut();
            let hr_set = if factory3_ptr.is_null() { -1 } else { (*factory3_ptr).GetSystemFontSet(&mut system_set) };
            let mut filtered: *mut winapi::um::dwrite_3::IDWriteFontSet = ptr::null_mut();
            if hr_set == S_OK && !system_set.is_null() {
                assert_eq!((*interop1.0).GetMatchingFontsByLOGFONT(&logfont2, system_set, &mut filtered), S_OK);
                (*(system_set.cast::<IUnknown>())).Release();
            }
            if !factory3_ptr.is_null() {
                (*(factory3_ptr.cast::<IUnknown>())).Release();
            }
            if !filtered.is_null() {
                (*(filtered.cast::<IUnknown>())).Release();
            }
        }
        std::mem::forget(interop_com);

        (*(target.cast::<IUnknown>())).Release();
        (*(face.cast::<IUnknown>())).Release();
        (*(font.cast::<IUnknown>())).Release();
        (*(gdi_interop.cast::<IUnknown>())).Release();
    }
}
