#![cfg(windows)]

mod native {
    pub mod gdi;
}

use std::ptr;
use winapi::ctypes::c_void;
use winapi::shared::minwindef::{BOOL, LPARAM, LPVOID};
use winapi::shared::windef::{POINT, RECT, SIZE};
use winapi::um::wingdi as wg;
use winapi::um::winuser as wu;

use native::gdi::{MemoryDc, TestWindow, delete_object};

fn assert_bool(value: BOOL, name: &str) {
    assert!(value != 0, "{name} failed");
}

unsafe extern "system" fn count_gdi_object(_object: LPVOID, count: LPARAM) -> i32 {
    unsafe { *(count as *mut usize) += 1 };
    1
}

#[test]
fn gdi_dc_state_objects_coordinates_and_transforms_execute() {
    unsafe {
        let Some(memory) = MemoryDc::new(64, 64) else {
            panic!("CreateCompatibleDC/CreateCompatibleBitmap failed");
        };
        let dc = memory.dc;
        assert!(wg::GetDeviceCaps(dc, wg::HORZRES) > 0);
        assert!(wg::GetDeviceCaps(dc, wg::TECHNOLOGY) != 0);

        let stock = wg::GetStockObject(wg::WHITE_BRUSH as i32);
        assert!(!stock.is_null());
        assert_ne!(wg::GetObjectType(stock), 0);
        let mut brush_info = wg::LOGBRUSH {
            lbStyle: 0,
            lbColor: 0,
            lbHatch: 0,
        };
        assert!(
            wg::GetObjectW(
                stock.cast(),
                std::mem::size_of::<wg::LOGBRUSH>() as i32,
                (&raw mut brush_info).cast()
            ) != 0
        );
        assert!(
            wg::GetObjectA(
                stock.cast(),
                std::mem::size_of::<wg::LOGBRUSH>() as i32,
                (&raw mut brush_info).cast()
            ) != 0
        );
        assert!(!wg::GetCurrentObject(dc, wg::OBJ_BITMAP).is_null());
        assert!(!wg::SelectObject(dc, stock).is_null());

        let pen = wg::CreatePen(wg::PS_SOLID as i32, 2, 0x00aa55);
        assert!(!pen.is_null());
        let logpen = wg::LOGPEN {
            lopnStyle: wg::PS_GEOMETRIC,
            lopnWidth: POINT { x: 1, y: 0 },
            lopnColor: 0x112233,
        };
        let indirect_pen = wg::CreatePenIndirect(&raw const logpen);
        assert!(!indirect_pen.is_null());
        let brush = wg::LOGBRUSH {
            lbStyle: wg::BS_SOLID,
            lbColor: 0x334455,
            lbHatch: 0,
        };
        let ext_pen = wg::ExtCreatePen(wg::PS_GEOMETRIC, 1, &raw const brush, 0, ptr::null());
        assert!(!ext_pen.is_null());
        delete_object(pen.cast());
        delete_object(indirect_pen.cast());
        delete_object(ext_pen.cast());

        let solid = wg::CreateSolidBrush(0x102030);
        let hatch = wg::CreateHatchBrush(wg::HS_CROSS as i32, 0x203040);
        let indirect_brush = wg::CreateBrushIndirect(&raw const brush);
        assert!(!solid.is_null() && !hatch.is_null() && !indirect_brush.is_null());
        assert!(wg::UnrealizeObject(solid.cast()) != 0);
        delete_object(solid.cast());
        delete_object(hatch.cast());
        delete_object(indirect_brush.cast());

        let save = wg::SaveDC(dc);
        assert_ne!(save, 0);
        let old_bk = wg::SetBkColor(dc, 0x004080);
        assert_ne!(old_bk, 0xffff_ffff);
        assert_eq!(wg::GetBkColor(dc), 0x004080);
        let old_mode = wg::SetBkMode(dc, wg::TRANSPARENT as i32);
        assert_ne!(old_mode, 0);
        assert_eq!(wg::GetBkMode(dc), wg::TRANSPARENT as i32);
        let old_text = wg::SetTextColor(dc, 0x806040);
        assert_ne!(old_text, 0xffff_ffff);
        assert_eq!(wg::GetTextColor(dc), 0x806040);
        let old_align = wg::SetTextAlign(dc, wg::TA_LEFT | wg::TA_TOP);
        assert_ne!(old_align, 0xffff_ffff);
        assert_eq!(
            wg::GetTextAlign(dc) & (wg::TA_LEFT | wg::TA_TOP),
            (wg::TA_LEFT | wg::TA_TOP) as u32
        );
        assert_ne!(wg::SetTextCharacterExtra(dc, 2), 0x8000_0000u32 as i32);
        assert_eq!(wg::GetTextCharacterExtra(dc), 2);
        assert_bool(wg::SetTextJustification(dc, 0, 0), "SetTextJustification");
        assert_ne!(wg::SetROP2(dc, wg::R2_COPYPEN), 0);
        assert_eq!(wg::GetROP2(dc), wg::R2_COPYPEN);
        assert_ne!(wg::SetPolyFillMode(dc, wg::ALTERNATE), 0);
        assert_eq!(wg::GetPolyFillMode(dc), wg::ALTERNATE);
        assert_ne!(wg::SetStretchBltMode(dc, wg::STRETCH_HALFTONE), 0);
        assert_eq!(wg::GetStretchBltMode(dc), wg::STRETCH_HALFTONE as i32);
        assert_ne!(wg::SetArcDirection(dc, wg::AD_COUNTERCLOCKWISE as i32), 0);
        assert_eq!(wg::GetArcDirection(dc), wg::AD_COUNTERCLOCKWISE as i32);
        let old_layout = wg::SetLayout(dc, wg::LAYOUT_RTL);
        assert_ne!(old_layout, 0xffff_ffff);
        assert_eq!(wg::GetLayout(dc) & wg::LAYOUT_RTL, wg::LAYOUT_RTL);
        wg::SetLayout(dc, old_layout);
        let old_mapper = wg::SetMapperFlags(dc, 0);
        assert_ne!(old_mapper, 0xffff_ffff);
        let mut miter_old = 0.0f32;
        assert_bool(
            wg::SetMiterLimit(dc, 12.0, &raw mut miter_old),
            "SetMiterLimit",
        );
        let mut miter = 0.0f32;
        assert_bool(wg::GetMiterLimit(dc, &raw mut miter), "GetMiterLimit");
        assert_eq!(miter, 12.0);

        let old_brush_color = wg::SetDCBrushColor(dc, 0x445566);
        assert_ne!(old_brush_color, 0xffff_ffff);
        assert_eq!(wg::GetDCBrushColor(dc), 0x445566);
        let old_pen_color = wg::SetDCPenColor(dc, 0x556677);
        assert_ne!(old_pen_color, 0xffff_ffff);
        assert_eq!(wg::GetDCPenColor(dc), 0x556677);

        let mut color_adjustment = wg::COLORADJUSTMENT {
            caSize: std::mem::size_of::<wg::COLORADJUSTMENT>() as u16,
            caFlags: 0,
            caIlluminantIndex: 0,
            caRedGamma: 10_000,
            caGreenGamma: 10_000,
            caBlueGamma: 10_000,
            caReferenceBlack: 0,
            caReferenceWhite: 10_000,
            caContrast: 0,
            caBrightness: 0,
            caColorfulness: 0,
            caRedGreenTint: 0,
        };
        let color_adjustment_set = wg::SetColorAdjustment(dc, &raw const color_adjustment);
        println!("SetColorAdjustment={color_adjustment_set}");
        if color_adjustment_set != 0 {
            assert_bool(
                wg::GetColorAdjustment(dc, &raw mut color_adjustment),
                "GetColorAdjustment",
            );
        } else {
            let _ = wg::GetColorAdjustment(dc, &raw mut color_adjustment);
        }

        assert_ne!(wg::SetMapMode(dc, wg::MM_ANISOTROPIC as i32), 0);
        assert_eq!(wg::GetMapMode(dc), wg::MM_ANISOTROPIC as i32);
        let mut size = SIZE { cx: 0, cy: 0 };
        assert_bool(
            wg::SetWindowExtEx(dc, 200, 200, &raw mut size),
            "SetWindowExtEx",
        );
        assert_bool(wg::GetWindowExtEx(dc, &raw mut size), "GetWindowExtEx");
        assert_eq!((size.cx, size.cy), (200, 200));
        assert_bool(
            wg::SetViewportExtEx(dc, 100, 100, &raw mut size),
            "SetViewportExtEx",
        );
        assert_bool(wg::GetViewportExtEx(dc, &raw mut size), "GetViewportExtEx");
        assert_eq!((size.cx, size.cy), (100, 100));
        let mut point = POINT { x: 0, y: 0 };
        assert_bool(
            wg::SetWindowOrgEx(dc, 5, 6, &raw mut point),
            "SetWindowOrgEx",
        );
        assert_bool(wg::GetWindowOrgEx(dc, &raw mut point), "GetWindowOrgEx");
        assert_eq!((point.x, point.y), (5, 6));
        assert_bool(
            wg::SetViewportOrgEx(dc, 7, 8, &raw mut point),
            "SetViewportOrgEx",
        );
        assert_bool(wg::GetViewportOrgEx(dc, &raw mut point), "GetViewportOrgEx");
        assert_eq!((point.x, point.y), (7, 8));
        assert_bool(
            wg::OffsetWindowOrgEx(dc, 1, 2, &raw mut point),
            "OffsetWindowOrgEx",
        );
        assert_bool(
            wg::OffsetViewportOrgEx(dc, 3, 4, &raw mut point),
            "OffsetViewportOrgEx",
        );
        assert_bool(
            wg::ScaleWindowExtEx(dc, 2, 1, 4, 1, &raw mut size),
            "ScaleWindowExtEx",
        );
        assert_bool(
            wg::ScaleViewportExtEx(dc, 2, 1, 4, 1, &raw mut size),
            "ScaleViewportExtEx",
        );
        let mut mapped = [POINT { x: 10, y: 10 }, POINT { x: 20, y: 20 }];
        assert_bool(wg::DPtoLP(dc, mapped.as_mut_ptr(), 2), "DPtoLP");
        assert_bool(wg::LPtoDP(dc, mapped.as_mut_ptr(), 2), "LPtoDP");
        let mut aspect = SIZE { cx: 0, cy: 0 };
        assert_bool(
            wg::GetAspectRatioFilterEx(dc, &raw mut aspect),
            "GetAspectRatioFilterEx",
        );
        let mut dc_org = POINT { x: 0, y: 0 };
        assert_bool(wg::GetDCOrgEx(dc, &raw mut dc_org), "GetDCOrgEx");

        assert_ne!(wg::SetGraphicsMode(dc, wg::GM_ADVANCED as i32), 0);
        assert_eq!(wg::GetGraphicsMode(dc), wg::GM_ADVANCED as i32);
        let identity = wg::XFORM {
            eM11: 1.0,
            eM12: 0.0,
            eM21: 0.0,
            eM22: 1.0,
            eDx: 0.0,
            eDy: 0.0,
        };
        let translate = wg::XFORM {
            eM11: 1.0,
            eM12: 0.0,
            eM21: 0.0,
            eM22: 1.0,
            eDx: 3.0,
            eDy: 4.0,
        };
        let mut combined = wg::XFORM {
            eM11: 0.0,
            eM12: 0.0,
            eM21: 0.0,
            eM22: 0.0,
            eDx: 0.0,
            eDy: 0.0,
        };
        assert_bool(
            wg::CombineTransform(&raw mut combined, &raw const identity, &raw const translate),
            "CombineTransform",
        );
        assert_eq!((combined.eDx, combined.eDy), (3.0, 4.0));
        assert_bool(
            wg::SetWorldTransform(dc, &raw const identity),
            "SetWorldTransform",
        );
        let mut world = identity;
        assert_bool(
            wg::GetWorldTransform(dc, &raw mut world),
            "GetWorldTransform",
        );
        assert_bool(
            wg::ModifyWorldTransform(dc, &raw const translate, wg::MWT_LEFTMULTIPLY as u32),
            "ModifyWorldTransform",
        );
        assert_bool(
            wg::SetWorldTransform(dc, &raw const identity),
            "restore world transform",
        );

        let mut position = POINT { x: 0, y: 0 };
        assert_bool(wg::MoveToEx(dc, 11, 12, &raw mut position), "MoveToEx");
        assert_bool(
            wg::GetCurrentPositionEx(dc, &raw mut position),
            "GetCurrentPositionEx",
        );
        assert_eq!((position.x, position.y), (11, 12));

        let bounds = RECT {
            left: 0,
            top: 0,
            right: 16,
            bottom: 16,
        };
        let old_bounds_flags = wg::SetBoundsRect(dc, &raw const bounds, wg::DCB_ACCUMULATE);
        println!("SetBoundsRect previous flags={old_bounds_flags:#x}");
        let mut bounds_out = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let _ = wg::GetBoundsRect(dc, &raw mut bounds_out, 0);
        let _ = wg::SetBoundsRect(dc, ptr::null(), wg::DCB_RESET);

        assert!(wg::SetPixel(dc, 1, 1, 0x00ff00) != 0xffff_ffff);
        assert_bool(wg::SetPixelV(dc, 2, 2, 0x0000ff), "SetPixelV");
        assert_ne!(wg::GetPixel(dc, 1, 1), 0xffff_ffff);
        let nearest = wg::GetNearestColor(dc, 0x123456);
        assert_ne!(nearest, 0xffff_ffff);

        let previous_batch = wg::GdiSetBatchLimit(2);
        assert_ne!(previous_batch, 0);
        assert!(wg::GdiGetBatchLimit() >= 1);
        assert_bool(wg::GdiFlush(), "GdiFlush");
        wg::GdiSetBatchLimit(previous_batch);

        let mut enum_count = 0usize;
        let enum_result = wg::EnumObjects(
            dc,
            wg::OBJ_BITMAP as i32,
            Some(count_gdi_object),
            (&raw mut enum_count) as LPARAM,
        );
        println!("EnumObjects result={enum_result} count={enum_count}");

        assert_bool(wg::RestoreDC(dc, save), "RestoreDC");

        let Some(window) = TestWindow::create(160, 120) else {
            panic!("test window creation failed");
        };
        let window_dc = wu::GetDC(window.hwnd());
        assert!(!window_dc.is_null());
        assert_eq!(wu::WindowFromDC(window_dc), window.hwnd());
        assert!(wu::ReleaseDC(window.hwnd(), window_dc) != 0);
        let nonclient_dc = wu::GetWindowDC(window.hwnd());
        assert!(!nonclient_dc.is_null());
        assert!(wu::ReleaseDC(window.hwnd(), nonclient_dc) != 0);
        let region = wg::CreateRectRgn(0, 0, 8, 8);
        let ex_dc = wu::GetDCEx(
            window.hwnd(),
            ptr::null_mut(),
            wu::DCX_WINDOW | wu::DCX_CACHE,
        );
        assert!(!ex_dc.is_null());
        assert!(wu::ReleaseDC(window.hwnd(), ex_dc) != 0);
        delete_object(region.cast());
        let cancel_result = wg::CancelDC(dc);
        println!("CancelDC memory-dc result={cancel_result}");
    }
}

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn gdi_rectangles_regions_and_clipping_execute() {
    unsafe {
        let mut a = rect(1, 2, 10, 20);
        let mut b = rect(1, 2, 10, 20);
        assert_bool(wu::CopyRect(&raw mut b, &raw const a), "CopyRect");
        assert_bool(wu::EqualRect(&raw const a, &raw const b), "EqualRect");
        wu::InflateRect(&raw mut b, 2, 3);
        assert!(wu::EqualRect(&raw const a, &raw const b) == 0);
        let mut intersection = rect(0, 0, 0, 0);
        assert_bool(
            wu::IntersectRect(&raw mut intersection, &raw const a, &raw const b),
            "IntersectRect",
        );
        assert!(wu::IsRectEmpty(&raw const intersection) == 0);
        assert_bool(wu::OffsetRect(&raw mut b, 4, 5), "OffsetRect");
        assert!(wu::PtInRect(&raw const b, POINT { x: 2, y: 3 }) == 0);
        assert!(wu::PtInRect(&raw const b, POINT { x: 6, y: 8 }) != 0);
        assert_bool(wu::SetRect(&raw mut a, 0, 0, 12, 12), "SetRect");
        assert_bool(wu::SetRectEmpty(&raw mut a), "SetRectEmpty");
        assert!(wu::IsRectEmpty(&raw const a) != 0);
        assert!(wu::IntersectRect(&raw mut intersection, &raw const a, &raw const b) == 0);
        let r1 = rect(0, 0, 10, 10);
        let r2 = rect(5, 5, 12, 12);
        let mut out = rect(0, 0, 0, 0);
        assert_ne!(
            wu::SubtractRect(&raw mut out, &raw const r1, &raw const r2),
            0
        );
        assert_bool(
            wu::UnionRect(&raw mut out, &raw const r1, &raw const r2),
            "UnionRect",
        );
        assert_eq!((out.left, out.top, out.right, out.bottom), (0, 0, 12, 12));

        let elliptic = wg::CreateEllipticRgn(0, 0, 20, 15);
        let elliptic_indirect = wg::CreateEllipticRgnIndirect(&raw const r1);
        let polygon_points = [
            POINT { x: 0, y: 0 },
            POINT { x: 10, y: 0 },
            POINT { x: 5, y: 9 },
        ];
        let polygon = wg::CreatePolygonRgn(polygon_points.as_ptr(), 3, wg::ALTERNATE as i32);
        let poly_counts = [3i32];
        let poly_polygon = wg::CreatePolyPolygonRgn(
            polygon_points.as_ptr(),
            poly_counts.as_ptr(),
            1,
            wg::WINDING as i32,
        );
        let rect_rgn = wg::CreateRectRgn(0, 0, 10, 10);
        let rect_indirect = wg::CreateRectRgnIndirect(&raw const r2);
        let round = wg::CreateRoundRectRgn(0, 0, 20, 20, 5, 5);
        assert!(
            !elliptic.is_null()
                && !elliptic_indirect.is_null()
                && !polygon.is_null()
                && !poly_polygon.is_null()
        );
        assert!(!rect_rgn.is_null() && !rect_indirect.is_null() && !round.is_null());

        let combined = wg::CreateRectRgn(0, 0, 0, 0);
        assert_ne!(
            wg::CombineRgn(combined, rect_rgn, rect_indirect, wg::RGN_OR),
            wg::RGN_ERROR
        );
        assert_ne!(wg::GetRgnBox(combined, &raw mut out), wg::RGN_ERROR);
        assert!(wg::EqualRgn(combined, combined) != 0);
        assert!(wg::OffsetRgn(combined, 1, 1) != wg::RGN_ERROR);
        assert!(wg::PtInRegion(combined, 6, 6) != 0);
        assert!(wg::RectInRegion(combined, &raw const r1) != 0);
        assert!(wg::SetRectRgn(combined, 2, 2, 9, 9) != 0);
        let data_size = wg::GetRegionData(combined, 0, ptr::null_mut());
        assert_ne!(data_size, 0);
        let mut data = vec![0u8; data_size as usize];
        assert_eq!(
            wg::GetRegionData(combined, data_size, data.as_mut_ptr().cast()),
            data_size
        );
        let extended = wg::ExtCreateRegion(ptr::null(), data_size, data.as_mut_ptr().cast());
        assert!(!extended.is_null());

        let Some(memory) = MemoryDc::new(64, 64) else {
            panic!("memory DC failed")
        };
        let dc = memory.dc;
        let brush = wg::CreateSolidBrush(0x336699);
        assert!(wg::FillRgn(dc, combined, brush) != 0);
        assert!(wg::FrameRgn(dc, combined, brush, 1, 1) != 0);
        assert!(wg::InvertRgn(dc, combined) != 0);
        assert!(wg::PaintRgn(dc, combined) != 0);
        let client_rect = rect(1, 1, 20, 20);
        assert!(wu::FillRect(dc, &raw const client_rect, brush) != 0);
        assert!(wu::FrameRect(dc, &raw const client_rect, brush) != 0);
        assert!(wu::InvertRect(dc, &raw const client_rect) != 0);
        delete_object(brush.cast());

        let clip = wg::CreateRectRgn(2, 2, 30, 30);
        assert_ne!(wg::SelectClipRgn(dc, clip), wg::RGN_ERROR);
        assert_ne!(wg::ExtSelectClipRgn(dc, clip, wg::RGN_OR), wg::RGN_ERROR);
        assert_ne!(wg::ExcludeClipRect(dc, 5, 5, 8, 8), wg::RGN_ERROR);
        assert_ne!(wg::IntersectClipRect(dc, 0, 0, 25, 25), wg::RGN_ERROR);
        assert_ne!(wg::OffsetClipRgn(dc, 1, 1), wg::RGN_ERROR);
        let mut clip_box = rect(0, 0, 0, 0);
        assert_ne!(wg::GetClipBox(dc, &raw mut clip_box), wg::RGN_ERROR);
        let clip_copy = wg::CreateRectRgn(0, 0, 0, 0);
        assert!(wg::GetClipRgn(dc, clip_copy) >= 0);
        assert!(wg::PtVisible(dc, 3, 3) != 0 || wg::PtVisible(dc, 10, 10) != 0);
        assert!(wg::RectVisible(dc, &raw const client_rect) != 0);

        assert_bool(wg::BeginPath(dc), "BeginPath");
        assert!(wg::Rectangle(dc, 4, 4, 18, 18) != 0);
        assert_bool(wg::EndPath(dc), "EndPath");
        let clip_path_result = wg::SelectClipPath(dc, wg::RGN_AND);
        println!("SelectClipPath={clip_path_result}");
        assert!(clip_path_result != 0);
        assert_bool(wg::AbortPath(dc), "AbortPath");

        let meta_copy = wg::CreateRectRgn(0, 0, 0, 0);
        let get_meta = wg::GetMetaRgn(dc, meta_copy);
        let set_meta = wg::SetMetaRgn(dc);
        println!("meta-region get={get_meta} set={set_meta}");
        let random_copy = wg::CreateRectRgn(0, 0, 0, 0);
        let random_result = wg::GetRandomRgn(dc, random_copy, wg::SYSRGN);
        println!("GetRandomRgn={random_result}");

        let Some(window) = TestWindow::create(150, 110) else {
            panic!("window failed")
        };
        let window_region = wg::CreateRectRgn(0, 0, 100, 80);
        let set_window_region = wu::SetWindowRgn(window.hwnd(), window_region, 1);
        println!("SetWindowRgn={set_window_region}");
        if set_window_region == 0 {
            delete_object(window_region.cast());
        }
        let copied_window_region = wg::CreateRectRgn(0, 0, 0, 0);
        let window_region_result = wu::GetWindowRgn(window.hwnd(), copied_window_region);
        println!("GetWindowRgn={window_region_result}");
        let mut window_region_box = rect(0, 0, 0, 0);
        let window_box_result = wu::GetWindowRgnBox(window.hwnd(), &raw mut window_region_box);
        println!("GetWindowRgnBox={window_box_result}");

        for object in [
            elliptic.cast(),
            elliptic_indirect.cast(),
            polygon.cast(),
            poly_polygon.cast(),
            rect_rgn.cast(),
            rect_indirect.cast(),
            round.cast(),
            combined.cast(),
            extended.cast(),
            clip.cast(),
            clip_copy.cast(),
            meta_copy.cast(),
            random_copy.cast(),
            copied_window_region.cast(),
        ] {
            delete_object(object);
        }
    }
}

#[repr(C)]
struct BitmapInfo256 {
    header: wg::BITMAPINFOHEADER,
    colors: [wg::RGBQUAD; 256],
}

#[repr(C)]
struct LogPalette4 {
    version: u16,
    entries: u16,
    colors: [wg::PALETTEENTRY; 4],
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GlobalAlloc(flags: u32, bytes: usize) -> *mut c_void;
    fn GlobalLock(memory: *mut c_void) -> *mut c_void;
    fn GlobalUnlock(memory: *mut c_void) -> i32;
    fn GlobalFree(memory: *mut c_void) -> *mut c_void;
}

fn dib8_info() -> BitmapInfo256 {
    let mut info = BitmapInfo256 {
        header: wg::BITMAPINFOHEADER {
            biSize: std::mem::size_of::<wg::BITMAPINFOHEADER>() as u32,
            biWidth: 16,
            biHeight: 16,
            biPlanes: 1,
            biBitCount: 8,
            biCompression: wg::BI_RGB,
            biSizeImage: 16 * 16,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 4,
            biClrImportant: 0,
        },
        colors: [wg::RGBQUAD {
            rgbBlue: 0,
            rgbGreen: 0,
            rgbRed: 0,
            rgbReserved: 0,
        }; 256],
    };
    for (index, color) in info.colors.iter_mut().take(4).enumerate() {
        color.rgbRed = (index * 80) as u8;
        color.rgbGreen = (255 - index * 60) as u8;
        color.rgbBlue = (index * 40) as u8;
    }
    info
}

#[test]
fn gdi_bitmaps_dibs_and_palettes_execute() {
    unsafe {
        let Some(memory) = MemoryDc::new(64, 64) else {
            panic!("memory DC failed")
        };
        let dc = memory.dc;
        let pixels32 = vec![0x7fu8; 16 * 16 * 4];
        let bitmap = wg::CreateBitmap(16, 16, 1, 32, pixels32.as_ptr().cast());
        assert!(!bitmap.is_null());
        let bitmap_desc = wg::BITMAP {
            bmType: 0,
            bmWidth: 8,
            bmHeight: 8,
            bmWidthBytes: 32,
            bmPlanes: 1,
            bmBitsPixel: 32,
            bmBits: pixels32.as_ptr() as LPVOID,
        };
        let indirect = wg::CreateBitmapIndirect(&raw const bitmap_desc);
        assert!(!indirect.is_null());
        let compatible = wg::CreateCompatibleBitmap(dc, 12, 12);
        let discardable = wg::CreateDiscardableBitmap(dc, 10, 10);
        assert!(!compatible.is_null() && !discardable.is_null());

        let mut bits = [0u8; 16];
        assert!(wg::GetBitmapBits(bitmap, bits.len() as i32, bits.as_mut_ptr().cast()) >= 0);
        assert!(wg::SetBitmapBits(bitmap, bits.len() as u32, bits.as_ptr().cast()) >= 0);
        let mut old_dimension = SIZE { cx: 0, cy: 0 };
        assert_bool(
            wg::SetBitmapDimensionEx(bitmap, 160, 150, &raw mut old_dimension),
            "SetBitmapDimensionEx",
        );
        let mut dimension = SIZE { cx: 0, cy: 0 };
        assert_bool(
            wg::GetBitmapDimensionEx(bitmap, &raw mut dimension),
            "GetBitmapDimensionEx",
        );
        assert_eq!((dimension.cx, dimension.cy), (160, 150));

        let mut info8 = dib8_info();
        let info8_ptr = (&raw const info8).cast::<wg::BITMAPINFO>();
        let info8_mut_ptr = (&raw mut info8).cast::<wg::BITMAPINFO>();
        let mut dib_bits: *mut c_void = ptr::null_mut();
        let dib = wg::CreateDIBSection(
            dc,
            info8_ptr,
            wg::DIB_RGB_COLORS,
            &raw mut dib_bits,
            ptr::null_mut(),
            0,
        );
        assert!(!dib.is_null());
        assert!(!dib_bits.is_null());
        for byte in std::slice::from_raw_parts_mut(dib_bits.cast::<u8>(), 16 * 16) {
            *byte = 2;
        }
        let created_dib = wg::CreateDIBitmap(
            dc,
            &raw const info8.header,
            wg::CBM_INIT,
            dib_bits,
            info8_ptr,
            wg::DIB_RGB_COLORS,
        );
        assert!(!created_dib.is_null());

        let mut out_bits = vec![0u8; 16 * 16];
        assert_ne!(
            wg::GetDIBits(
                dc,
                dib,
                0,
                16,
                out_bits.as_mut_ptr().cast(),
                info8_mut_ptr,
                wg::DIB_RGB_COLORS
            ),
            0
        );
        assert_ne!(
            wg::SetDIBits(
                dc,
                dib,
                0,
                16,
                out_bits.as_ptr().cast(),
                info8_ptr,
                wg::DIB_RGB_COLORS
            ),
            0
        );
        assert_ne!(
            wg::StretchDIBits(
                dc,
                0,
                0,
                12,
                12,
                0,
                0,
                12,
                12,
                out_bits.as_ptr().cast(),
                info8_ptr,
                wg::DIB_RGB_COLORS,
                wg::SRCCOPY
            ),
            0
        );
        assert_ne!(
            wg::SetDIBitsToDevice(
                dc,
                1,
                1,
                8,
                8,
                0,
                0,
                0,
                8,
                out_bits.as_ptr().cast(),
                info8_ptr,
                wg::DIB_RGB_COLORS
            ),
            0
        );

        let old_dib = wg::SelectObject(dc, dib.cast());
        assert!(!old_dib.is_null());
        let mut table = [wg::RGBQUAD {
            rgbBlue: 0,
            rgbGreen: 0,
            rgbRed: 0,
            rgbReserved: 0,
        }; 4];
        assert_ne!(wg::GetDIBColorTable(dc, 0, 4, table.as_mut_ptr()), 0);
        table[0].rgbRed = 200;
        assert_ne!(wg::SetDIBColorTable(dc, 0, 4, table.as_ptr()), 0);
        wg::SelectObject(dc, old_dib);

        let packed_size = std::mem::size_of::<wg::BITMAPINFOHEADER>()
            + 4 * std::mem::size_of::<wg::RGBQUAD>()
            + 16 * 16;
        let memory_handle = GlobalAlloc(0x0002, packed_size);
        assert!(!memory_handle.is_null());
        let packed = GlobalLock(memory_handle);
        assert!(!packed.is_null());
        std::ptr::copy_nonoverlapping(
            (&raw const info8.header).cast::<u8>(),
            packed.cast(),
            std::mem::size_of::<wg::BITMAPINFOHEADER>(),
        );
        let color_dst = packed
            .cast::<u8>()
            .add(std::mem::size_of::<wg::BITMAPINFOHEADER>());
        std::ptr::copy_nonoverlapping(
            info8.colors.as_ptr().cast(),
            color_dst,
            4 * std::mem::size_of::<wg::RGBQUAD>(),
        );
        let dib_brush = wg::CreateDIBPatternBrush(memory_handle, wg::DIB_RGB_COLORS);
        let dib_brush_pt = wg::CreateDIBPatternBrushPt(packed, wg::DIB_RGB_COLORS);
        println!("CreateDIBPatternBrush={dib_brush:?} pt={dib_brush_pt:?}");
        if !dib_brush.is_null() {
            delete_object(dib_brush.cast());
        }
        if !dib_brush_pt.is_null() {
            delete_object(dib_brush_pt.cast());
        }
        GlobalUnlock(memory_handle);
        GlobalFree(memory_handle);

        let log_palette = LogPalette4 {
            version: 0x0300,
            entries: 4,
            colors: [
                wg::PALETTEENTRY {
                    peRed: 255,
                    peGreen: 0,
                    peBlue: 0,
                    peFlags: wg::PC_RESERVED as u8,
                },
                wg::PALETTEENTRY {
                    peRed: 0,
                    peGreen: 255,
                    peBlue: 0,
                    peFlags: 0,
                },
                wg::PALETTEENTRY {
                    peRed: 0,
                    peGreen: 0,
                    peBlue: 255,
                    peFlags: 0,
                },
                wg::PALETTEENTRY {
                    peRed: 255,
                    peGreen: 255,
                    peBlue: 255,
                    peFlags: 0,
                },
            ],
        };
        let palette = wg::CreatePalette((&raw const log_palette).cast());
        assert!(!palette.is_null());
        let halftone = wg::CreateHalftonePalette(dc);
        println!("CreateHalftonePalette={halftone:?}");
        let old_palette = wg::SelectPalette(dc, palette, 0);
        assert!(wg::RealizePalette(dc) != 0xffff_ffff);
        let mut entries = [wg::PALETTEENTRY {
            peRed: 0,
            peGreen: 0,
            peBlue: 0,
            peFlags: 0,
        }; 4];
        assert_eq!(
            wg::GetPaletteEntries(palette, 0, 4, entries.as_mut_ptr()),
            4
        );
        entries[0].peRed = 128;
        entries[0].peFlags = wg::PC_RESERVED as u8;
        assert_eq!(wg::SetPaletteEntries(palette, 0, 4, entries.as_ptr()), 4);
        assert!(wg::AnimatePalette(palette, 0, 1, entries.as_ptr()) != 0);
        assert_ne!(wg::GetNearestPaletteIndex(palette, 0x00000080), u32::MAX);
        assert!(wg::ResizePalette(palette, 8) != 0);
        let update_colors = wg::UpdateColors(dc);
        println!("UpdateColors={update_colors}");
        if !old_palette.is_null() {
            wg::SelectPalette(dc, old_palette, 0);
        }

        let screen_dc = wu::GetDC(ptr::null_mut());
        assert!(!screen_dc.is_null());
        let mut system_entries = [wg::PALETTEENTRY {
            peRed: 0,
            peGreen: 0,
            peBlue: 0,
            peFlags: 0,
        }; 4];
        let system_count =
            wg::GetSystemPaletteEntries(screen_dc, 0, 4, system_entries.as_mut_ptr());
        let old_use = wg::SetSystemPaletteUse(screen_dc, wg::SYSPAL_STATIC);
        println!(
            "GetSystemPaletteEntries={system_count} SetSystemPaletteUse old={old_use} current={}",
            wg::GetSystemPaletteUse(screen_dc)
        );
        wg::SetSystemPaletteUse(screen_dc, old_use);
        wu::ReleaseDC(ptr::null_mut(), screen_dc);

        delete_object(palette.cast());
        if !halftone.is_null() {
            delete_object(halftone.cast());
        }
        for object in [
            bitmap.cast(),
            indirect.cast(),
            compatible.cast(),
            discardable.cast(),
            created_dib.cast(),
            dib.cast(),
        ] {
            delete_object(object);
        }
    }
}

#[cfg(target_arch = "x86")]
#[test]
fn ext_create_region_rounds_translation_and_rebuilds_bands() {
    // Integer multiples of 2^-24 cover both the coarse grid and values beside half pixels.
    let unit = 1 << 24;
    let round = |v: i32| v.signum() * ((v.abs() + unit / 2) / unit);
    let grid = (-129..=129).map(|i| i * (unit / 64));
    let near = (-8_i32..=8).map(|i| (if i < 0 { -unit / 2 } else { unit / 2 }) + i.abs() - 4);
    for step in 0..=1 {
        for tail in 0..=2 {
            for x in [-3, 0, 3] {
                let right = x + 2 + step;
                let points = [
                    (x, -2), (x + 2, -2), (x + 2, -1), (right, -1),
                    (right, 2), (x, 2), (x, -2), (x, 2 + tail),
                ].map(|(x, y)| POINT { x, y });
                unsafe {
                    let src = wg::CreatePolygonRgn(points.as_ptr(), 8, wg::ALTERNATE as i32);
                    assert!(!src.is_null());
                    let size = wg::GetRegionData(src, 0, std::ptr::null_mut());
                    assert_ne!(size, 0);
                    let mut data = vec![0u32; (size as usize).div_ceil(4)];
                    let raw = data.as_mut_ptr().cast();
                    assert_eq!(wg::GetRegionData(src, size, raw), size);
                    assert_ne!(wg::DeleteObject(src.cast()), 0);
                    let top = wg::CreateRectRgn(x, -2, x + 2, -1);
                    let bottom = wg::CreateRectRgn(x, -1, right, 2);
                    assert!(!top.is_null() && !bottom.is_null());
                    assert_eq!(wg::CombineRgn(top, top, bottom, wg::RGN_OR), 2 + step);
                    assert_ne!(wg::DeleteObject(bottom.cast()), 0);
                    for i in grid.clone().chain(near.clone()) {
                        for (a, b) in [(i, 0), (0, -i), (i, -i)] {
                            let m = wg::XFORM {
                                eM11: 1.0, eM12: 0.0, eM21: 0.0, eM22: 1.0,
                                eDx: a as f32 / unit as f32, eDy: b as f32 / unit as f32,
                            };
                            let dst = wg::ExtCreateRegion(&raw const m, size, raw);
                            assert!(!dst.is_null());
                            let mut bounds = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                            assert_eq!(wg::GetRgnBox(dst, &raw mut bounds), 2 + step);
                            let (dx, dy) = (round(a), round(b));
                            assert_eq!(
                                (bounds.left, bounds.top, bounds.right, bounds.bottom),
                                (x + dx, -2 + dy, right + dx, 2 + dy),
                                "step={step} tail={tail} x={x} a={a} b={b}"
                            );
                            assert_eq!(wg::OffsetRgn(dst, -dx, -dy), 2 + step);
                            assert_ne!(wg::EqualRgn(dst, top), 0);
                            assert_ne!(wg::DeleteObject(dst.cast()), 0);
                        }
                    }
                    assert_ne!(wg::DeleteObject(top.cast()), 0);
                }
            }
        }
    }
}

#[cfg(target_arch = "x86")]
#[test]
fn ext_create_region_scales_edges_before_adding_integer_translation() {
    for left in -5..=5 {
        for width in 1..=4 {
            for asymmetric in [false, true] {
                let right = left + width;
                let (top, bottom) = if asymmetric { (-left - 1, 4 - left - width) } else { (left, right) };
                unsafe {
                    let src = wg::CreateRectRgn(left, top, right, bottom);
                    assert!(!src.is_null());
                    let mut data = [0u32; 12];
                    let raw = data.as_mut_ptr().cast();
                    let size = std::mem::size_of_val(&data) as u32;
                    assert_eq!(wg::GetRegionData(src, size, raw), size);
                    assert_ne!(wg::DeleteObject(src.cast()), 0);
                    for sx in (-64_i32..=64).filter(|&s| s != 0) {
                        let sy = if asymmetric { sx - sx.signum() * 131 } else { sx };
                        let delta = if asymmetric { 3 } else { 2 };
                        for i in [-delta, 0, delta] {
                            let m = wg::XFORM {
                                eM11: sx as f32 / 64.0, eM12: 0.0, eM21: 0.0,
                                eM22: sy as f32 / 64.0, eDx: i as f32 / 4.0, eDy: -i as f32 / 4.0,
                            };
                            let dst = wg::ExtCreateRegion(&raw const m, size, raw);
                            assert!(!dst.is_null());
                            let expected = wg::CreateRectRgn(
                                region_edge(left * sx, i), region_edge(top * sy, -i),
                                region_edge(right * sx, i), region_edge(bottom * sy, -i),
                            );
                            assert!(!expected.is_null());
                            assert_ne!(wg::EqualRgn(dst, expected), 0, "{left} {width} {sx} {sy} {i}");
                            assert_ne!(wg::DeleteObject(expected.cast()), 0);
                            assert_ne!(wg::DeleteObject(dst.cast()), 0);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(target_arch = "x86")]
fn region_edge(v: i32, shift: i32) -> i32 {
    // The linear part is in 64ths and the translation in quarters.
    // Round to sixteenths away from zero at ties, then half pixels upward.
    let fixed = v.signum() * ((v.abs() + 2) / 4);
    (fixed + 8).div_euclid(16) + shift.signum() * ((shift.abs() + 2) / 4)
}

#[cfg(target_arch = "x86")]
#[test]
fn ext_create_region_transforms_all_four_corners() {
    for left in -2..=2 {
        for width in 1..=4 {
            let right = left + width;
            let corners = [(left, -1), (right, -1), (right, 3), (left, 3)];
            unsafe {
                let src = wg::CreateRectRgn(left, -1, right, 3);
                assert!(!src.is_null());
                let mut data = [0u32; 12];
                let size = std::mem::size_of_val(&data) as u32;
                let raw = data.as_mut_ptr().cast();
                assert_eq!(wg::GetRegionData(src, size, raw), size);
                assert_ne!(wg::DeleteObject(src.cast()), 0);
                for s in (-64..=64).filter(|&v| v != 0) {
                    for (a, b, c) in [(64, 0, -s), (64, s, 0), (0, s, -s), (64, s, -s)] {
                        for i in [-2, 0, 2] {
                            if i != 0 && s % 16 != 0 {
                                continue;
                            }
                            let m = wg::XFORM {
                                eM11: a as f32 / 64.0, eM12: b as f32 / 64.0,
                                eM21: c as f32 / 64.0, eM22: a as f32 / 64.0,
                                eDx: i as f32 / 4.0, eDy: -i as f32 / 4.0,
                            };
                            let points = corners.map(|(x, y)| POINT {
                                x: region_edge(a * x + c * y, i),
                                y: region_edge(b * x + a * y, -i),
                            });
                            let dst = wg::ExtCreateRegion(&raw const m, size, raw);
                            let expected = wg::CreatePolygonRgn(points.as_ptr(), 4, wg::ALTERNATE as i32);
                            assert!(!dst.is_null() && !expected.is_null());
                            assert_ne!(wg::EqualRgn(dst, expected), 0, "{left} {width} {a} {b} {c} {i}");
                            assert_ne!(wg::DeleteObject(expected.cast()), 0);
                            assert_ne!(wg::DeleteObject(dst.cast()), 0);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(target_arch = "x86")]
#[test]
fn ext_create_region_transforms_the_outline_of_adjacent_bands() {
    for x in -2..=2 {
        for width in 1..=4 {
            for dx in -1..=1 {
                let r = x + width;
                let outline = [
                    (x, -2), (r, -2), (r, 1), (r + 1, 1), (r + 1, 3), (x + dx, 3),
                    (x + dx, 1), (x, 1),
                ];
                // A straight left edge has no corner where the two bands meet.
                let count = if dx == 0 { 6 } else { 8 };
                unsafe {
                    let top = wg::CreateRectRgn(x, -2, r, 1);
                    let bottom = wg::CreateRectRgn(x + dx, 1, r + 1, 3);
                    assert!(!top.is_null() && !bottom.is_null());
                    assert_eq!(wg::CombineRgn(top, top, bottom, wg::RGN_OR), 3);
                    assert_ne!(wg::DeleteObject(bottom.cast()), 0);
                    let mut data = [0u32; 16];
                    let size = std::mem::size_of_val(&data) as u32;
                    let raw = data.as_mut_ptr().cast();
                    assert_eq!(wg::GetRegionData(top, size, raw), size);
                    assert_ne!(wg::DeleteObject(top.cast()), 0);
                    for s in (-8..=8).filter(|&s| s != 0) {
                        for (a, b, c) in [(8, 0, -s), (8, s, 0), (0, s, -s), (8, s, -s)] {
                            let m = wg::XFORM {
                                eM11: a as f32 / 8.0, eM12: b as f32 / 8.0,
                                eM21: c as f32 / 8.0, eM22: a as f32 / 8.0,
                                eDx: 0.0, eDy: 0.0,
                            };
                            let points = outline.map(|(u, v)| POINT {
                                x: region_edge(8 * (a * u + c * v), 0),
                                y: region_edge(8 * (b * u + a * v), 0),
                            });
                            let dst = wg::ExtCreateRegion(&raw const m, size, raw);
                            let expected = wg::CreatePolygonRgn(points.as_ptr(), count, wg::ALTERNATE as i32);
                            assert!(!dst.is_null() && !expected.is_null());
                            assert_ne!(wg::EqualRgn(dst, expected), 0, "{x} {width} {dx} {a} {b} {c}");
                            assert_ne!(wg::DeleteObject(expected.cast()), 0);
                            assert_ne!(wg::DeleteObject(dst.cast()), 0);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(target_arch = "x86")]
#[test]
fn ext_create_region_combines_separate_contours_by_parity() {
    use winapi::shared::minwindef::HRGN;

    fn transform(src: HRGN, matrix: &wg::XFORM) -> HRGN {
        unsafe {
            // A rectangular hole splits its surrounding rectangle into at most four rectangles.
            let mut data = [0u32; 24];
            let raw = data.as_mut_ptr().cast();
            let size = wg::GetRegionData(src, std::mem::size_of_val(&data) as u32, raw);
            assert_ne!(size, 0);
            let result = wg::ExtCreateRegion(matrix, size, raw);
            assert!(!result.is_null());
            result
        }
    }

    let mut overlaps = 0;
    for x in -2..=2 {
        for width in 1..=4 {
            for dx in -1..=1 {
                let r = x + width;
                for hole in [false, true] {
                    if hole && x + dx == r {
                        continue;
                    }
                    unsafe {
                        let (a, b, op) = if hole {
                            (wg::CreateRectRgn(x - 2, -3, r + 2, 4), wg::CreateRectRgn(x + dx, -1, r, 2), wg::RGN_DIFF)
                        } else {
                            (wg::CreateRectRgn(x, -3, r, 0), wg::CreateRectRgn(x + dx, 1, r + 1, 4), wg::RGN_OR)
                        };
                        let src = wg::CreateRectRgn(0, 0, 0, 0);
                        let check = wg::CreateRectRgn(0, 0, 0, 0);
                        assert!(!a.is_null() && !b.is_null() && !src.is_null() && !check.is_null());
                        assert_ne!(wg::CombineRgn(src, a, b, op), wg::RGN_ERROR);
                        for s in (-8..=8).filter(|&s| s != 0) {
                            for k in 1..=4 {
                                let (xx, xy, yx, yy) = match (hole, k) {
                                    (false, _) => (8, s, 0, k),
                                    (true, 1) => (8, 0, -s, 8),
                                    (true, 2) => (8, s, 0, 8),
                                    (true, 3) => (0, s, -s, 0),
                                    (true, _) => (8, s, -s, 8),
                                };
                                let m = wg::XFORM {
                                    eM11: xx as f32 / 8.0, eM12: xy as f32 / 8.0,
                                    eM21: yx as f32 / 8.0, eM22: yy as f32 / 8.0,
                                    eDx: 0.0, eDy: 0.0,
                                };
                                let u = transform(a, &m);
                                let v = transform(b, &m);
                                let dst = transform(src, &m);
                                if !hole {
                                    let kind = wg::CombineRgn(check, u, v, wg::RGN_AND);
                                    assert_ne!(kind, wg::RGN_ERROR);
                                    overlaps += usize::from(kind != 1);
                                }
                                let combine = if hole { wg::RGN_DIFF } else { wg::RGN_XOR };
                                assert_ne!(wg::CombineRgn(check, u, v, combine), wg::RGN_ERROR);
                                assert_eq!(wg::CombineRgn(check, check, dst, wg::RGN_XOR), 1,
                                    "hole={hole} x={x} width={width} dx={dx} s={s} k={k}");
                                for region in [u, v, dst] {
                                    assert_ne!(wg::DeleteObject(region.cast()), 0);
                                }
                            }
                        }
                        for region in [a, b, src, check] {
                            assert_ne!(wg::DeleteObject(region.cast()), 0);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(overlaps, 198);
}
