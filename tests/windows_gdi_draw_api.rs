#![cfg(windows)]

mod native {
    pub mod gdi;
}

use std::ptr;
use winapi::shared::minwindef::{BOOL, LPARAM};
use winapi::shared::windef::POINT;
use winapi::um::wingdi as wg;

use native::gdi::{MemoryDc, delete_object};

fn assert_bool(value: BOOL, name: &str) {
    assert!(value != 0, "{name} failed");
}

unsafe extern "system" fn line_callback(x: i32, y: i32, data: LPARAM) {
    unsafe {
        let state = &mut *(data as *mut (usize, i32, i32));
        state.0 += 1;
        state.1 = x;
        state.2 = y;
    }
}

#[test]
fn gdi_paths_lines_curves_and_filled_shapes_execute() {
    unsafe {
        let Some(memory) = MemoryDc::new(96, 96) else {
            panic!("memory DC failed")
        };
        let dc = memory.dc;
        assert_bool(wg::MoveToEx(dc, 4, 4, ptr::null_mut()), "MoveToEx");
        assert_bool(wg::LineTo(dc, 20, 20), "LineTo");
        assert_bool(wg::AngleArc(dc, 40, 40, 20, 0.0, 90.0), "AngleArc");
        assert_bool(wg::Arc(dc, 4, 4, 50, 50, 4, 25, 50, 25), "Arc");
        assert_bool(wg::ArcTo(dc, 5, 5, 55, 55, 5, 30, 55, 30), "ArcTo");
        assert_bool(wg::Chord(dc, 6, 6, 60, 60, 6, 30, 60, 30), "Chord");
        assert_bool(wg::Ellipse(dc, 8, 8, 40, 30), "Ellipse");
        assert_bool(wg::Pie(dc, 10, 10, 70, 70, 10, 40, 70, 40), "Pie");
        assert_bool(wg::Rectangle(dc, 12, 12, 34, 34), "Rectangle");
        assert_bool(wg::RoundRect(dc, 14, 14, 44, 44, 8, 8), "RoundRect");

        let line_points = [
            POINT { x: 2, y: 50 },
            POINT { x: 20, y: 52 },
            POINT { x: 35, y: 48 },
        ];
        assert_bool(wg::Polyline(dc, line_points.as_ptr(), 3), "Polyline");
        assert_bool(
            wg::MoveToEx(dc, 2, 54, ptr::null_mut()),
            "MoveToEx before PolylineTo",
        );
        assert_bool(wg::PolylineTo(dc, line_points.as_ptr(), 3), "PolylineTo");
        let triangle = [
            POINT { x: 10, y: 70 },
            POINT { x: 25, y: 82 },
            POINT { x: 4, y: 84 },
        ];
        assert_bool(wg::Polygon(dc, triangle.as_ptr(), 3), "Polygon");
        let poly_counts = [3i32];
        assert_bool(
            wg::PolyPolygon(dc, triangle.as_ptr(), poly_counts.as_ptr(), 1),
            "PolyPolygon",
        );
        let polyline_counts = [3u32];
        assert_bool(
            wg::PolyPolyline(dc, line_points.as_ptr(), polyline_counts.as_ptr(), 1),
            "PolyPolyline",
        );
        let bezier = [
            POINT { x: 4, y: 20 },
            POINT { x: 20, y: 2 },
            POINT { x: 30, y: 35 },
            POINT { x: 45, y: 20 },
        ];
        assert_bool(wg::PolyBezier(dc, bezier.as_ptr(), 4), "PolyBezier");
        assert_bool(
            wg::MoveToEx(dc, 4, 20, ptr::null_mut()),
            "MoveToEx before PolyBezierTo",
        );
        assert_bool(
            wg::PolyBezierTo(dc, bezier[1..].as_ptr(), 3),
            "PolyBezierTo",
        );
        let draw_points = [
            POINT { x: 2, y: 2 },
            POINT { x: 12, y: 2 },
            POINT { x: 12, y: 12 },
            POINT { x: 24, y: 12 },
        ];
        let draw_types = [
            wg::PT_MOVETO as u8,
            wg::PT_LINETO as u8,
            (wg::PT_LINETO | wg::PT_CLOSEFIGURE) as u8,
            wg::PT_MOVETO as u8,
        ];
        assert_bool(
            wg::PolyDraw(dc, draw_points.as_ptr(), draw_types.as_ptr(), 4),
            "PolyDraw",
        );

        let mut line_state = (0usize, 0i32, 0i32);
        wg::LineDDA(
            0,
            0,
            12,
            12,
            Some(line_callback),
            (&raw mut line_state) as LPARAM,
        );
        assert!(line_state.0 > 0);

        let mut brush_org = POINT { x: 0, y: 0 };
        assert_bool(wg::GetBrushOrgEx(dc, &raw mut brush_org), "GetBrushOrgEx");
        assert_bool(
            wg::SetBrushOrgEx(dc, 3, 4, &raw mut brush_org),
            "SetBrushOrgEx",
        );
        let fix_brush_org = wg::FixBrushOrgEx(dc, 0, 0, ptr::null_mut());
        println!("FixBrushOrgEx={fix_brush_org}");

        assert_bool(wg::BeginPath(dc), "BeginPath");
        assert_bool(wg::MoveToEx(dc, 5, 5, ptr::null_mut()), "path MoveToEx");
        assert_bool(wg::LineTo(dc, 30, 5), "path LineTo");
        assert_bool(wg::LineTo(dc, 30, 30), "path LineTo second");
        assert_bool(wg::CloseFigure(dc), "CloseFigure");
        assert_bool(wg::EndPath(dc), "EndPath");
        let flatten = wg::FlattenPath(dc);
        println!("FlattenPath={flatten}");
        let point_count = wg::GetPath(dc, ptr::null_mut(), ptr::null_mut(), 0);
        assert!(point_count > 0, "GetPath count={point_count}");
        let mut path_points = vec![POINT { x: 0, y: 0 }; point_count as usize];
        let mut path_types = vec![0u8; point_count as usize];
        assert_eq!(
            wg::GetPath(
                dc,
                path_points.as_mut_ptr(),
                path_types.as_mut_ptr(),
                point_count
            ),
            point_count
        );
        assert_bool(wg::FillPath(dc), "FillPath");

        assert_bool(wg::BeginPath(dc), "BeginPath stroke");
        assert_bool(wg::Ellipse(dc, 8, 8, 38, 38), "path Ellipse");
        assert_bool(wg::EndPath(dc), "EndPath stroke");
        assert_bool(wg::StrokePath(dc), "StrokePath");

        assert_bool(wg::BeginPath(dc), "BeginPath stroke-fill");
        assert_bool(wg::Rectangle(dc, 10, 10, 42, 42), "path Rectangle");
        assert_bool(wg::EndPath(dc), "EndPath stroke-fill");
        assert_bool(wg::StrokeAndFillPath(dc), "StrokeAndFillPath");

        assert_bool(wg::BeginPath(dc), "BeginPath widen");
        assert_bool(wg::MoveToEx(dc, 5, 50, ptr::null_mut()), "widen MoveToEx");
        assert_bool(wg::LineTo(dc, 50, 50), "widen LineTo");
        assert_bool(wg::EndPath(dc), "EndPath widen");
        let widen = wg::WidenPath(dc);
        println!("WidenPath={widen}");
        let region = wg::PathToRegion(dc);
        println!("PathToRegion={region:?}");
        if !region.is_null() {
            delete_object(region.cast());
        }
        assert_bool(wg::AbortPath(dc), "AbortPath cleanup");
    }
}

use winapi::shared::windef::RECT;
use winapi::um::winuser as wu;

unsafe extern "system" fn gray_output(
    dc: winapi::shared::windef::HDC,
    data: LPARAM,
    count: i32,
) -> BOOL {
    let text = b"gray\0";
    let _ = (data, count);
    unsafe { wg::TextOutA(dc, 0, 0, text.as_ptr().cast(), 4) }
}

unsafe extern "system" fn draw_state_output(
    dc: winapi::shared::windef::HDC,
    _ldata: LPARAM,
    _wdata: winapi::shared::minwindef::WPARAM,
    cx: i32,
    cy: i32,
) -> BOOL {
    unsafe { wg::Rectangle(dc, 0, 0, cx.max(1), cy.max(1)) }
}

#[test]
fn gdi_bit_block_transfers_gradients_and_special_drawing_execute() {
    unsafe {
        let Some(destination) = MemoryDc::new(96, 96) else {
            panic!("destination DC failed")
        };
        let Some(source) = MemoryDc::new(96, 96) else {
            panic!("source DC failed")
        };
        let dest = destination.dc;
        let src = source.dc;
        assert_bool(wg::SetPixelV(src, 2, 2, 0x0000ff), "source pixel");
        assert_bool(
            wg::BitBlt(dest, 0, 0, 24, 24, src, 0, 0, wg::SRCCOPY),
            "BitBlt",
        );
        assert_bool(
            wg::StretchBlt(dest, 24, 0, 24, 24, src, 0, 0, 12, 12, wg::SRCCOPY),
            "StretchBlt",
        );
        assert_bool(wg::PatBlt(dest, 48, 0, 16, 16, wg::PATCOPY), "PatBlt");
        let mask_bits = [0xaa_u8; 32];
        let mask = wg::CreateBitmap(16, 16, 1, 1, mask_bits.as_ptr().cast());
        assert!(!mask.is_null());
        assert_bool(
            wg::MaskBlt(dest, 0, 24, 16, 16, src, 0, 0, mask, 0, 0, wg::SRCCOPY),
            "MaskBlt",
        );
        let parallel = [
            POINT { x: 20, y: 28 },
            POINT { x: 36, y: 28 },
            POINT { x: 20, y: 44 },
        ];
        assert_bool(
            wg::PlgBlt(dest, parallel.as_ptr(), src, 0, 0, 16, 16, mask, 0, 0),
            "PlgBlt",
        );
        let transparent = wg::TransparentBlt(dest, 40, 24, 16, 16, src, 0, 0, 16, 16, 0x0000ff);
        let gdi_transparent =
            wg::GdiTransparentBlt(dest, 56, 24, 16, 16, src, 0, 0, 16, 16, 0x0000ff);
        println!("TransparentBlt={transparent} GdiTransparentBlt={gdi_transparent}");
        let blend = wg::BLENDFUNCTION {
            BlendOp: wg::AC_SRC_OVER,
            BlendFlags: 0,
            SourceConstantAlpha: 160,
            AlphaFormat: 0,
        };
        assert_bool(
            wg::AlphaBlend(dest, 0, 48, 16, 16, src, 0, 0, 16, 16, blend),
            "AlphaBlend",
        );
        assert_bool(
            wg::GdiAlphaBlend(dest, 16, 48, 16, 16, src, 0, 0, 16, 16, blend),
            "GdiAlphaBlend",
        );
        delete_object(mask.cast());

        let mut vertices = [
            wg::TRIVERTEX {
                x: 40,
                y: 48,
                Red: 0xffff,
                Green: 0,
                Blue: 0,
                Alpha: 0,
            },
            wg::TRIVERTEX {
                x: 88,
                y: 88,
                Red: 0,
                Green: 0,
                Blue: 0xffff,
                Alpha: 0,
            },
        ];
        let mut gradient_rect = wg::GRADIENT_RECT {
            UpperLeft: 0,
            LowerRight: 1,
        };
        assert_bool(
            wg::GradientFill(
                dest,
                vertices.as_mut_ptr(),
                2,
                (&raw mut gradient_rect).cast(),
                1,
                wg::GRADIENT_FILL_RECT_H,
            ),
            "GradientFill",
        );
        assert_bool(
            wg::GdiGradientFill(
                dest,
                vertices.as_mut_ptr(),
                2,
                (&raw mut gradient_rect).cast(),
                1,
                wg::GRADIENT_FILL_RECT_V,
            ),
            "GdiGradientFill",
        );

        wg::SetPixel(dest, 70, 4, 0xffffff);
        let flood_border = wg::ExtFloodFill(dest, 72, 4, 0xffffff, wg::FLOODFILLBORDER);
        let flood_surface = wg::FloodFill(dest, 72, 6, 0);
        println!("ExtFloodFill={flood_border} FloodFill={flood_surface}");

        let pattern_bits = [0xaa_u8; 8 * 8 * 4];
        let pattern_bitmap = wg::CreateBitmap(8, 8, 1, 32, pattern_bits.as_ptr().cast());
        let pattern_brush = wg::CreatePatternBrush(pattern_bitmap);
        println!("CreatePatternBrush={pattern_brush:?}");
        if !pattern_brush.is_null() {
            delete_object(pattern_brush.cast());
        }
        delete_object(pattern_bitmap.cast());

        let mut edge_rect = RECT {
            left: 4,
            top: 68,
            right: 28,
            bottom: 88,
        };
        assert_bool(
            wu::DrawEdge(dest, &raw mut edge_rect, wu::EDGE_RAISED, wu::BF_RECT),
            "DrawEdge",
        );
        assert_bool(
            wu::DrawFocusRect(dest, &raw const edge_rect),
            "DrawFocusRect",
        );
        assert_bool(
            wu::DrawFrameControl(
                dest,
                &raw mut edge_rect,
                wu::DFC_BUTTON,
                wu::DFCS_BUTTONPUSH,
            ),
            "DrawFrameControl",
        );
        let escape_result = wg::DrawEscape(dest, 1, 0, ptr::null());
        println!("DrawEscape={escape_result}");

        let gray_a = wu::GrayStringA(
            dest,
            ptr::null_mut(),
            Some(gray_output),
            0,
            4,
            2,
            72,
            40,
            10,
        );
        let gray_w = wu::GrayStringW(
            dest,
            ptr::null_mut(),
            Some(gray_output),
            0,
            4,
            20,
            72,
            40,
            10,
        );
        println!("GrayStringA={gray_a} GrayStringW={gray_w}");
        let brush = wg::CreateSolidBrush(0x808080);
        let state_a = wu::DrawStateA(
            dest,
            brush,
            Some(draw_state_output),
            0,
            0,
            2,
            88,
            12,
            8,
            wu::DST_COMPLEX | wu::DSS_NORMAL,
        );
        let text_w = native::gdi::wide("state");
        let state_w = wu::DrawStateW(
            dest,
            brush,
            None,
            text_w.as_ptr() as LPARAM,
            5,
            20,
            88,
            30,
            8,
            wu::DST_TEXT | wu::DSS_NORMAL,
        );
        println!("DrawStateA={state_a} DrawStateW={state_w}");
        delete_object(brush.cast());

        let paint_desktop = wu::PaintDesktop(dest);
        println!("PaintDesktop={paint_desktop}");
        let oem_a = wu::LoadBitmapA(ptr::null_mut(), 32753usize as _);
        let oem_w = wu::LoadBitmapW(ptr::null_mut(), 32753usize as _);
        println!("LoadBitmapA={oem_a:?} LoadBitmapW={oem_w:?}");
        if !oem_a.is_null() {
            delete_object(oem_a.cast());
        }
        if !oem_w.is_null() {
            delete_object(oem_w.cast());
        }
    }
}

use native::gdi::TestWindow;
use native::gdi::{ansi, wide};

unsafe extern "system" fn monitor_callback(
    monitor: winapi::shared::windef::HMONITOR,
    _dc: winapi::shared::windef::HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> i32 {
    unsafe {
        let state = &mut *(data as *mut (usize, winapi::shared::windef::HMONITOR));
        state.0 += 1;
        if state.1.is_null() {
            state.1 = monitor;
        }
    }
    1
}

#[test]
fn gdi_display_window_coordinate_and_paint_management_execute() {
    unsafe {
        let mut display_a: wg::DISPLAY_DEVICEA = std::mem::zeroed();
        display_a.cb = std::mem::size_of::<wg::DISPLAY_DEVICEA>() as u32;
        let enum_device_a = wu::EnumDisplayDevicesA(ptr::null(), 0, &raw mut display_a, 0);
        let mut display_w: wg::DISPLAY_DEVICEW = std::mem::zeroed();
        display_w.cb = std::mem::size_of::<wg::DISPLAY_DEVICEW>() as u32;
        let enum_device_w = wu::EnumDisplayDevicesW(ptr::null(), 0, &raw mut display_w, 0);
        println!("EnumDisplayDevicesA={enum_device_a} W={enum_device_w}");

        let mut mode_a: wg::DEVMODEA = std::mem::zeroed();
        mode_a.dmSize = std::mem::size_of::<wg::DEVMODEA>() as u16;
        assert_bool(
            wu::EnumDisplaySettingsA(ptr::null(), wu::ENUM_CURRENT_SETTINGS, &raw mut mode_a),
            "EnumDisplaySettingsA",
        );
        assert_bool(
            wu::EnumDisplaySettingsExA(ptr::null(), wu::ENUM_CURRENT_SETTINGS, &raw mut mode_a, 0),
            "EnumDisplaySettingsExA",
        );
        let mut mode_w: wg::DEVMODEW = std::mem::zeroed();
        mode_w.dmSize = std::mem::size_of::<wg::DEVMODEW>() as u16;
        assert_bool(
            wu::EnumDisplaySettingsW(ptr::null(), wu::ENUM_CURRENT_SETTINGS, &raw mut mode_w),
            "EnumDisplaySettingsW",
        );
        assert_bool(
            wu::EnumDisplaySettingsExW(ptr::null(), wu::ENUM_CURRENT_SETTINGS, &raw mut mode_w, 0),
            "EnumDisplaySettingsExW",
        );
        let change_a = wu::ChangeDisplaySettingsA(&raw mut mode_a, wu::CDS_TEST);
        let change_w = wu::ChangeDisplaySettingsW(&raw mut mode_w, wu::CDS_TEST);
        let change_ex_a = wu::ChangeDisplaySettingsExA(
            ptr::null(),
            &raw mut mode_a,
            ptr::null_mut(),
            wu::CDS_TEST,
            ptr::null_mut(),
        );
        let change_ex_w = wu::ChangeDisplaySettingsExW(
            ptr::null(),
            &raw mut mode_w,
            ptr::null_mut(),
            wu::CDS_TEST,
            ptr::null_mut(),
        );
        println!(
            "ChangeDisplaySettings test-only A/W/ExA/ExW={change_a}/{change_w}/{change_ex_a}/{change_ex_w}"
        );

        let mut monitor_state: (usize, winapi::shared::windef::HMONITOR) =
            (0usize, ptr::null_mut());
        assert_bool(
            wu::EnumDisplayMonitors(
                ptr::null_mut(),
                ptr::null(),
                Some(monitor_callback),
                (&raw mut monitor_state) as LPARAM,
            ),
            "EnumDisplayMonitors",
        );
        assert!(monitor_state.0 > 0);
        let monitor = monitor_state.1;
        assert!(!monitor.is_null());
        let mut info_a: wu::MONITORINFOEXA = std::mem::zeroed();
        info_a.cbSize = std::mem::size_of::<wu::MONITORINFOEXA>() as u32;
        assert_bool(
            wu::GetMonitorInfoA(monitor, (&raw mut info_a).cast()),
            "GetMonitorInfoA",
        );
        let mut info_w: wu::MONITORINFOEXW = std::mem::zeroed();
        info_w.cbSize = std::mem::size_of::<wu::MONITORINFOEXW>() as u32;
        assert_bool(
            wu::GetMonitorInfoW(monitor, (&raw mut info_w).cast()),
            "GetMonitorInfoW",
        );
        assert!(
            !wu::MonitorFromPoint(POINT { x: 1, y: 1 }, wu::MONITOR_DEFAULTTONEAREST).is_null()
        );
        let monitor_rect = RECT {
            left: 0,
            top: 0,
            right: 10,
            bottom: 10,
        };
        assert!(
            !wu::MonitorFromRect(&raw const monitor_rect, wu::MONITOR_DEFAULTTONEAREST).is_null()
        );

        let Some(window) = TestWindow::create(180, 130) else {
            panic!("window failed")
        };
        assert!(!wu::MonitorFromWindow(window.hwnd(), wu::MONITOR_DEFAULTTONEAREST).is_null());
        let mut client_point = POINT { x: 10, y: 10 };
        assert_bool(
            wu::ClientToScreen(window.hwnd(), &raw mut client_point),
            "ClientToScreen",
        );
        assert_bool(
            wu::ScreenToClient(window.hwnd(), &raw mut client_point),
            "ScreenToClient",
        );
        let mapped = wu::MapWindowPoints(window.hwnd(), ptr::null_mut(), &raw mut client_point, 1);
        println!("MapWindowPoints={mapped}");

        let driver_a = ansi("DISPLAY");
        let driver_w = wide("DISPLAY");
        let dc_a = wg::CreateDCA(
            driver_a.as_ptr().cast(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
        );
        assert!(!dc_a.is_null());
        let reset_a = wg::ResetDCA(dc_a, &raw mut mode_a);
        println!("ResetDCA={reset_a:?}");
        assert_bool(wg::DeleteDC(dc_a), "DeleteDC display A");
        let dc_w = wg::CreateDCW(driver_w.as_ptr(), ptr::null(), ptr::null(), ptr::null());
        assert!(!dc_w.is_null());
        let reset_w = wg::ResetDCW(dc_w, &raw mut mode_w);
        println!("ResetDCW={reset_w:?}");
        assert_bool(wg::DeleteDC(dc_w), "DeleteDC display W");
        let ic_a = wg::CreateICA(
            driver_a.as_ptr().cast(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
        );
        let ic_w = wg::CreateICW(driver_w.as_ptr(), ptr::null(), ptr::null(), ptr::null());
        assert!(!ic_a.is_null() && !ic_w.is_null());
        assert_bool(wg::DeleteDC(ic_a), "DeleteDC IC A");
        assert_bool(wg::DeleteDC(ic_w), "DeleteDC IC W");

        let Some(memory) = MemoryDc::new(32, 32) else {
            panic!("memory DC failed")
        };
        let caption_rect = RECT {
            left: 0,
            top: 0,
            right: 80,
            bottom: 20,
        };
        let caption = wu::DrawCaption(window.hwnd(), memory.dc, &raw const caption_rect, 0);
        let animated_from = RECT {
            left: 0,
            top: 0,
            right: 10,
            bottom: 10,
        };
        let animated_to = RECT {
            left: 20,
            top: 20,
            right: 30,
            bottom: 30,
        };
        let animated = wu::DrawAnimatedRects(
            window.hwnd(),
            wu::IDANI_OPEN,
            &raw const animated_from,
            &raw const animated_to,
        );
        println!("DrawCaption={caption} DrawAnimatedRects={animated}");

        assert_bool(
            wu::InvalidateRect(window.hwnd(), ptr::null(), 1),
            "InvalidateRect",
        );
        let mut update_rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let has_update_rect = wu::GetUpdateRect(window.hwnd(), &raw mut update_rect, 0);
        println!("GetUpdateRect={has_update_rect}");
        let update_region = wg::CreateRectRgn(0, 0, 0, 0);
        let update_region_result = wu::GetUpdateRgn(window.hwnd(), update_region, 0);
        println!("GetUpdateRgn={update_region_result}");
        let window_dc = wu::GetDC(window.hwnd());
        assert!(!window_dc.is_null());
        let exclude_update = wu::ExcludeUpdateRgn(window_dc, window.hwnd());
        println!("ExcludeUpdateRgn={exclude_update}");
        wu::ReleaseDC(window.hwnd(), window_dc);
        assert_bool(wu::ValidateRect(window.hwnd(), ptr::null()), "ValidateRect");
        assert_bool(
            wu::InvalidateRgn(window.hwnd(), update_region, 1),
            "InvalidateRgn",
        );
        assert_bool(wu::ValidateRgn(window.hwnd(), update_region), "ValidateRgn");
        assert_bool(
            wu::RedrawWindow(
                window.hwnd(),
                ptr::null(),
                ptr::null_mut(),
                wu::RDW_INVALIDATE | wu::RDW_UPDATENOW,
            ),
            "RedrawWindow",
        );
        let update_window = wu::UpdateWindow(window.hwnd());
        println!("UpdateWindow={update_window}");
        assert_bool(
            wu::InvalidateRect(window.hwnd(), ptr::null(), 1),
            "InvalidateRect before paint",
        );
        let mut paint: wu::PAINTSTRUCT = std::mem::zeroed();
        let paint_dc = wu::BeginPaint(window.hwnd(), &raw mut paint);
        assert!(!paint_dc.is_null());
        assert_bool(wu::EndPaint(window.hwnd(), &raw const paint), "EndPaint");
        delete_object(update_region.cast());

        assert_bool(wu::LockWindowUpdate(window.hwnd()), "LockWindowUpdate lock");
        assert_bool(
            wu::LockWindowUpdate(ptr::null_mut()),
            "LockWindowUpdate unlock",
        );

        let color = wu::GetSysColor(wu::COLOR_WINDOW);
        let color_brush = wu::GetSysColorBrush(wu::COLOR_WINDOW);
        assert!(!color_brush.is_null());
        println!("GetSysColor={color:#x}");
        let set_sys_colors = wu::SetSysColors(0, ptr::null(), ptr::null());
        println!("SetSysColors zero-element no-op={set_sys_colors}");

        let swap_multiple = wg::wglSwapMultipleBuffers(0, ptr::null());
        println!("wglSwapMultipleBuffers empty={swap_multiple}");
    }
}
