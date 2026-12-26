#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}

use std::ptr;

use native::d2d::*;
use native::dxgi_util::{Module, guid, resolve, wide};
use winapi::Interface;
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::dcommon::DWRITE_MEASURING_MODE_NATURAL;
use winapi::um::dwrite::*;
use winapi::um::unknwnbase::IUnknown;

const DWRITE_GLYPH_IMAGE_FORMATS_COLR_PAINT_TREE: u32 = 0x100;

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

fn dwritecore_candidates() -> Vec<String> {
    let mut candidates = vec!["DWriteCore.dll".to_string()];
    if let Ok(entries) = std::fs::read_dir(r"C:\Windows\SystemApps") {
        let mut runtime_paths = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("Microsoft.WindowsAppRuntime."))
                    && path.join("DWriteCore.dll").is_file()
            })
            .map(|path| path.join("DWriteCore.dll").to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        runtime_paths.sort();
        candidates.extend(runtime_paths);
    }
    candidates
}

fn dwritecore_factory() -> Option<Com<IDWriteFactory>> {
    for candidate in dwritecore_candidates() {
        let Some(module) = Module::load(&candidate) else {
            continue;
        };
        let Some(address) = module.proc(b"DWriteCoreCreateFactory\x00") else {
            continue;
        };
        type CreateFactory = unsafe extern "system" fn(u32, *const GUID, *mut *mut IUnknown) -> i32;
        let create: CreateFactory = resolve(address);
        let mut factory = ptr::null_mut();
        let hr = unsafe {
            create(
                DWRITE_FACTORY_TYPE_SHARED,
                &IDWriteFactory::uuidof(),
                &mut factory,
            )
        };
        if hr == S_OK && !factory.is_null() {
            return Some(Com(factory.cast::<IDWriteFactory>()));
        }
    }
    None
}

unsafe fn system_font(factory: *mut IDWriteFactory) -> Option<*mut IDWriteFont> {
    unsafe {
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
}

#[test]
fn dwritecore_bitmap_render_target3_color_methods_execute() {
    let Some(factory) = dwritecore_factory() else {
        skip("DWriteCore is not installed");
        return;
    };
    type Cvoid = std::ffi::c_void;
    type Hr = i32;
    unsafe {
        let mut gdi_interop: *mut IDWriteGdiInterop = ptr::null_mut();
        assert_eq!((*factory.0).GetGdiInterop(&mut gdi_interop), S_OK);
        assert!(!gdi_interop.is_null());

        let mut target: *mut IDWriteBitmapRenderTarget = ptr::null_mut();
        assert_eq!(
            (*gdi_interop).CreateBitmapRenderTarget(ptr::null_mut(), 96, 48, &mut target),
            S_OK
        );
        assert!(!target.is_null());

        type QIFn = unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr;
        let qi: QIFn = manual_vtable(target.cast(), 0);
        let mut target3: *mut Cvoid = ptr::null_mut();
        let iid_brt3 = guid(
            0xaeec37db,
            0xc337,
            0x40f1,
            [0x8e, 0x2a, 0x9a, 0x41, 0xb1, 0x67, 0xb2, 0x38],
        );
        let brt3_hr = qi(
            target.cast(),
            &raw const iid_brt3 as *const GUID,
            &mut target3,
        );
        if brt3_hr != S_OK || target3.is_null() {
            com_release(target.cast());
            com_release(gdi_interop.cast());
            skip("DWriteCore bitmap target does not expose BitmapRenderTarget3");
            return;
        }

        type GetPaintFeatureLevelFn = unsafe extern "system" fn(*mut Cvoid) -> u32;
        let paint_level: GetPaintFeatureLevelFn = manual_vtable(target3.cast(), 14);
        let level = paint_level(target3);
        assert!(level <= 2, "a valid paint feature level {level}");

        let Some(font) = system_font(factory.0) else {
            com_release(target3);
            com_release(target.cast());
            com_release(gdi_interop.cast());
            skip("no system font");
            return;
        };
        let mut face: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*font).CreateFontFace(&mut face), S_OK);
        let codepoints = [0x6bu32, 0x69];
        let mut indices = [0u16; 2];
        assert_eq!(
            (*face).GetGlyphIndices(codepoints.as_ptr(), 2, indices.as_mut_ptr()),
            S_OK
        );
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
        assert_eq!(
            (*factory.0).CreateRenderingParams(render_params.as_mut_ptr()),
            S_OK
        );

        type DrawGlyphRunWithColorSupportFn = unsafe extern "system" fn(
            *mut Cvoid,
            f32,
            f32,
            u32,
            *const DWRITE_GLYPH_RUN,
            *mut Cvoid,
            u32,
            u32,
            *mut Cvoid,
        ) -> Hr;
        let draw_color: DrawGlyphRunWithColorSupportFn = manual_vtable(target3.cast(), 16);
        let hr = draw_color(
            target3,
            4.0,
            40.0,
            DWRITE_MEASURING_MODE_NATURAL,
            &run,
            render_params.0.cast(),
            black,
            0,
            ptr::null_mut(),
        );
        assert_eq!(hr, S_OK, "draw with color support hr={hr:#x}");

        let emoji = wide("Segoe UI Emoji");
        let mut collection = Com::<IDWriteFontCollection>::null();
        assert_eq!(
            (*factory.0).GetSystemFontCollection(collection.as_mut_ptr(), 0),
            S_OK
        );
        let mut findex = 0u32;
        let mut exists = 0i32;
        assert_eq!(
            (*collection.0).FindFamilyName(emoji.as_ptr(), &mut findex, &mut exists),
            S_OK
        );
        assert_ne!(
            exists, 0,
            "Segoe UI Emoji is required for the color glyph probe"
        );
        let mut efamily: *mut IDWriteFontFamily = ptr::null_mut();
        assert_eq!((*collection.0).GetFontFamily(findex, &mut efamily), S_OK);
        let mut efont: *mut IDWriteFont = ptr::null_mut();
        assert_eq!(
            (*efamily).GetFirstMatchingFont(
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                &mut efont,
            ),
            S_OK
        );
        let mut eface: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*efont).CreateFontFace(&mut eface), S_OK);
        let emoji_cp = [0x1F600u32];
        let mut eidx = [0u16; 1];
        assert_eq!(
            (*eface).GetGlyphIndices(emoji_cp.as_ptr(), 1, eidx.as_mut_ptr()),
            S_OK
        );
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
        type DrawPaintGlyphRunFn = unsafe extern "system" fn(
            *mut Cvoid,
            f32,
            f32,
            u32,
            *const DWRITE_GLYPH_RUN,
            u32,
            u32,
            u32,
            *mut Cvoid,
        ) -> Hr;
        let draw_paint: DrawPaintGlyphRunFn = manual_vtable(target3.cast(), 15);
        let hr = draw_paint(
            target3,
            30.0,
            40.0,
            DWRITE_MEASURING_MODE_NATURAL,
            &erun,
            DWRITE_GLYPH_IMAGE_FORMATS_COLR_PAINT_TREE,
            black,
            0,
            ptr::null_mut(),
        );
        assert_eq!(hr, S_OK, "paint glyph run hr={hr:#x}");
        (*(eface.cast::<IUnknown>())).Release();
        (*(efont.cast::<IUnknown>())).Release();
        (*(efamily.cast::<IUnknown>())).Release();

        (*(face.cast::<IUnknown>())).Release();
        (*(font.cast::<IUnknown>())).Release();
        com_release(target3);
        com_release(target.cast());
        com_release(gdi_interop.cast());
    }
}
