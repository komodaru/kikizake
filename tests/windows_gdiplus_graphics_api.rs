#![cfg(windows)]

mod native {
    pub mod gdiplus;
}

use std::ptr;

use native::gdiplus::{POINTS_F, POINTS_I, RECTS_F, RECTS_I, fixture, ok, wide};
use windows_sys::Win32::Graphics::Gdi as gdi;
use windows_sys::Win32::Graphics::GdiPlus as gp;
use windows_sys::Win32::UI::WindowsAndMessaging::GetDesktopWindow;

fn invoked(status: gp::Status, what: &str) {
    assert!(
        [
            gp::Ok,
            gp::InvalidParameter,
            gp::WrongState,
            gp::NotImplemented,
            gp::GenericError,
        ]
        .contains(&status),
        "{what} returned unexpected status {status}"
    );
}

#[test]
fn gdiplus_graphics_creation_and_state_surface_executes() {
    let f = fixture();
    unsafe {
        let dc = gdi::CreateCompatibleDC(ptr::null_mut());
        assert!(!dc.is_null());
        let mut hdc_graphics = ptr::null_mut();
        ok(
            gp::GdipCreateFromHDC(dc, &mut hdc_graphics),
            "GdipCreateFromHDC",
        );
        gp::GdipDeleteGraphics(hdc_graphics);
        let mut hdc2_graphics = ptr::null_mut();
        let hdc2_status = gp::GdipCreateFromHDC2(dc, ptr::null_mut(), &mut hdc2_graphics);
        invoked(hdc2_status, "GdipCreateFromHDC2");
        if !hdc2_graphics.is_null() {
            gp::GdipDeleteGraphics(hdc2_graphics);
        }
        gdi::DeleteDC(dc);

        let desktop = GetDesktopWindow();
        assert!(!desktop.is_null());
        let mut hwnd_graphics = ptr::null_mut();
        let hwnd_status = gp::GdipCreateFromHWND(desktop, &mut hwnd_graphics);
        invoked(hwnd_status, "GdipCreateFromHWND");
        if !hwnd_graphics.is_null() {
            gp::GdipDeleteGraphics(hwnd_graphics);
        }
        let mut hwnd_icm_graphics = ptr::null_mut();
        let hwnd_icm_status = gp::GdipCreateFromHWNDICM(desktop, &mut hwnd_icm_graphics);
        invoked(hwnd_icm_status, "GdipCreateFromHWNDICM");
        if !hwnd_icm_graphics.is_null() {
            gp::GdipDeleteGraphics(hwnd_icm_graphics);
        }

        let palette = gp::GdipCreateHalftonePalette();
        assert!(!palette.is_null(), "GdipCreateHalftonePalette");
        gdi::DeleteObject(palette.cast());

        let g = f.graphics.0;
        let mut state = 0;
        ok(gp::GdipSaveGraphics(g, &mut state), "GdipSaveGraphics");
        assert_ne!(state, 0);
        ok(gp::GdipRestoreGraphics(g, state), "GdipRestoreGraphics");

        let mut container = 0;
        ok(
            gp::GdipBeginContainer(g, &RECTS_F[0], &RECTS_F[0], gp::UnitPixel, &mut container),
            "GdipBeginContainer",
        );
        ok(gp::GdipEndContainer(g, container), "GdipEndContainer");
        ok(
            gp::GdipBeginContainer2(g, &mut container),
            "GdipBeginContainer2",
        );
        ok(
            gp::GdipEndContainer(g, container),
            "GdipEndContainer after container2",
        );
        ok(
            gp::GdipBeginContainerI(g, &RECTS_I[0], &RECTS_I[0], gp::UnitPixel, &mut container),
            "GdipBeginContainerI",
        );
        ok(
            gp::GdipEndContainer(g, container),
            "GdipEndContainer after containerI",
        );

        ok(
            gp::GdipSetCompositingMode(g, gp::CompositingModeSourceCopy),
            "GdipSetCompositingMode",
        );
        let mut compositing = 0;
        ok(
            gp::GdipGetCompositingMode(g, &mut compositing),
            "GdipGetCompositingMode",
        );
        assert_eq!(compositing, gp::CompositingModeSourceCopy);
        ok(
            gp::GdipSetCompositingQuality(g, gp::CompositingQualityHighQuality),
            "GdipSetCompositingQuality",
        );
        let mut quality = 0;
        ok(
            gp::GdipGetCompositingQuality(g, &mut quality),
            "GdipGetCompositingQuality",
        );
        assert_eq!(quality, gp::CompositingQualityHighQuality);
        ok(
            gp::GdipSetInterpolationMode(g, gp::InterpolationModeNearestNeighbor),
            "GdipSetInterpolationMode",
        );
        let mut interpolation = 0;
        ok(
            gp::GdipGetInterpolationMode(g, &mut interpolation),
            "GdipGetInterpolationMode",
        );
        assert_eq!(interpolation, gp::InterpolationModeNearestNeighbor);
        ok(
            gp::GdipSetSmoothingMode(g, gp::SmoothingModeAntiAlias),
            "GdipSetSmoothingMode",
        );
        let mut smoothing = 0;
        ok(
            gp::GdipGetSmoothingMode(g, &mut smoothing),
            "GdipGetSmoothingMode",
        );
        assert_eq!(smoothing, gp::SmoothingModeAntiAlias);
        ok(
            gp::GdipSetPixelOffsetMode(g, gp::PixelOffsetModeHalf),
            "GdipSetPixelOffsetMode",
        );
        let mut pixel_offset = 0;
        ok(
            gp::GdipGetPixelOffsetMode(g, &mut pixel_offset),
            "GdipGetPixelOffsetMode",
        );
        assert_eq!(pixel_offset, gp::PixelOffsetModeHalf);
        ok(
            gp::GdipSetRenderingOrigin(g, 3, 4),
            "GdipSetRenderingOrigin",
        );
        let mut ox = 0;
        let mut oy = 0;
        ok(
            gp::GdipGetRenderingOrigin(g, &mut ox, &mut oy),
            "GdipGetRenderingOrigin",
        );
        assert_eq!((ox, oy), (3, 4));
        ok(gp::GdipSetTextContrast(g, 4), "GdipSetTextContrast");
        let mut contrast = 0;
        ok(
            gp::GdipGetTextContrast(g, &mut contrast),
            "GdipGetTextContrast",
        );
        assert_eq!(contrast, 4);
        ok(
            gp::GdipSetTextRenderingHint(g, gp::TextRenderingHintAntiAlias),
            "GdipSetTextRenderingHint",
        );
        let mut hint = 0;
        ok(
            gp::GdipGetTextRenderingHint(g, &mut hint),
            "GdipGetTextRenderingHint",
        );
        assert_eq!(hint, gp::TextRenderingHintAntiAlias);

        ok(gp::GdipSetPageScale(g, 2.0), "GdipSetPageScale");
        let mut scale = 0.0;
        ok(gp::GdipGetPageScale(g, &mut scale), "GdipGetPageScale");
        assert_eq!(scale, 2.0);
        ok(gp::GdipSetPageUnit(g, gp::UnitPixel), "GdipSetPageUnit");
        let mut unit = 0;
        ok(gp::GdipGetPageUnit(g, &mut unit), "GdipGetPageUnit");
        assert_eq!(unit, gp::UnitPixel);
        ok(gp::GdipResetPageTransform(g), "GdipResetPageTransform");

        ok(
            gp::GdipSetWorldTransform(g, f.matrix.0),
            "GdipSetWorldTransform",
        );
        ok(
            gp::GdipGetWorldTransform(g, f.matrix.0),
            "GdipGetWorldTransform",
        );
        ok(
            gp::GdipMultiplyWorldTransform(g, f.matrix.0, gp::MatrixOrderAppend),
            "GdipMultiplyWorldTransform",
        );
        ok(
            gp::GdipScaleWorldTransform(g, 1.5, 1.5, gp::MatrixOrderAppend),
            "GdipScaleWorldTransform",
        );
        ok(
            gp::GdipRotateWorldTransform(g, 5.0, gp::MatrixOrderAppend),
            "GdipRotateWorldTransform",
        );
        ok(
            gp::GdipTranslateWorldTransform(g, 1.0, 2.0, gp::MatrixOrderAppend),
            "GdipTranslateWorldTransform",
        );
        ok(gp::GdipResetWorldTransform(g), "GdipResetWorldTransform");

        let mut dpi_x = 0.0;
        let mut dpi_y = 0.0;
        ok(gp::GdipGetDpiX(g, &mut dpi_x), "GdipGetDpiX");
        ok(gp::GdipGetDpiY(g, &mut dpi_y), "GdipGetDpiY");
        assert!(dpi_x > 0.0 && dpi_y > 0.0);
        let mut nearest = 0xff336699;
        ok(
            gp::GdipGetNearestColor(g, &mut nearest),
            "GdipGetNearestColor",
        );
        let mut hdc = ptr::null_mut();
        let get_dc_status = gp::GdipGetDC(g, &mut hdc);
        invoked(get_dc_status, "GdipGetDC");
        if !hdc.is_null() {
            ok(gp::GdipReleaseDC(g, hdc), "GdipReleaseDC");
        }

        let comment = [1u8, 2, 3, 4];
        invoked(
            gp::GdipComment(g, comment.len() as u32, comment.as_ptr()),
            "GdipComment",
        );
        ok(gp::GdipFlush(g, gp::FlushIntentionSync), "GdipFlush");
        let mut build = 0u32;
        invoked(
            gp::GdipTestControl(
                gp::TestControlGetBuildNumber,
                (&mut build as *mut u32).cast(),
            ),
            "GdipTestControl",
        );
    }
}

#[test]
fn gdiplus_clipping_surface_executes() {
    let f = fixture();
    unsafe {
        let g = f.graphics.0;
        ok(
            gp::GdipSetClipRect(g, 1.0, 1.0, 20.0, 20.0, gp::CombineModeReplace),
            "GdipSetClipRect",
        );
        ok(
            gp::GdipSetClipRectI(g, 2, 2, 18, 18, gp::CombineModeIntersect),
            "GdipSetClipRectI",
        );
        gp::GdipAddPathRectangle(f.path.0, 0.0, 0.0, 25.0, 25.0);
        ok(
            gp::GdipSetClipPath(g, f.path.0, gp::CombineModeIntersect),
            "GdipSetClipPath",
        );
        let mut region = ptr::null_mut();
        ok(
            gp::GdipCreateRegionRect(&RECTS_F[0], &mut region),
            "GdipCreateRegionRect",
        );
        ok(
            gp::GdipSetClipRegion(g, region, gp::CombineModeUnion),
            "GdipSetClipRegion",
        );
        let hrgn = gdi::CreateRectRgn(0, 0, 30, 30);
        assert!(!hrgn.is_null());
        ok(
            gp::GdipSetClipHrgn(g, hrgn, gp::CombineModeIntersect),
            "GdipSetClipHrgn",
        );
        gdi::DeleteObject(hrgn.cast());
        let other_bitmap = native::gdiplus::bitmap(8, 8);
        let other_graphics = native::gdiplus::graphics(other_bitmap);
        ok(
            gp::GdipSetClipGraphics(g, other_graphics, gp::CombineModeReplace),
            "GdipSetClipGraphics",
        );
        gp::GdipDeleteGraphics(other_graphics);
        gp::GdipDisposeImage(other_bitmap.cast());
        ok(gp::GdipTranslateClip(g, 1.0, 2.0), "GdipTranslateClip");
        ok(gp::GdipTranslateClipI(g, 1, 2), "GdipTranslateClipI");

        let mut clip = ptr::null_mut();
        ok(gp::GdipCreateRegion(&mut clip), "GdipCreateRegion");
        ok(gp::GdipGetClip(g, clip), "GdipGetClip");
        let mut bounds = gp::RectF::default();
        ok(gp::GdipGetClipBounds(g, &mut bounds), "GdipGetClipBounds");
        let mut bounds_i = gp::Rect::default();
        ok(
            gp::GdipGetClipBoundsI(g, &mut bounds_i),
            "GdipGetClipBoundsI",
        );
        let mut visible_bounds = gp::RectF::default();
        ok(
            gp::GdipGetVisibleClipBounds(g, &mut visible_bounds),
            "GdipGetVisibleClipBounds",
        );
        let mut visible_bounds_i = gp::Rect::default();
        ok(
            gp::GdipGetVisibleClipBoundsI(g, &mut visible_bounds_i),
            "GdipGetVisibleClipBoundsI",
        );
        let mut flag = 0;
        ok(gp::GdipIsClipEmpty(g, &mut flag), "GdipIsClipEmpty");
        ok(
            gp::GdipIsVisibleClipEmpty(g, &mut flag),
            "GdipIsVisibleClipEmpty",
        );
        ok(
            gp::GdipIsVisiblePoint(g, 1.0, 1.0, &mut flag),
            "GdipIsVisiblePoint",
        );
        ok(
            gp::GdipIsVisiblePointI(g, 1, 1, &mut flag),
            "GdipIsVisiblePointI",
        );
        ok(
            gp::GdipIsVisibleRect(g, 1.0, 1.0, 2.0, 2.0, &mut flag),
            "GdipIsVisibleRect",
        );
        ok(
            gp::GdipIsVisibleRectI(g, 1, 1, 2, 2, &mut flag),
            "GdipIsVisibleRectI",
        );
        gp::GdipDeleteRegion(clip);
        gp::GdipDeleteRegion(region);
        ok(gp::GdipResetClip(g), "GdipResetClip");
    }
}

#[test]
fn gdiplus_shape_and_image_drawing_surface_executes() {
    let f = fixture();
    unsafe {
        let g = f.graphics.0;
        let pen = f.pen.0;
        let brush = f.brush.0;
        gp::GdipGraphicsClear(g, 0xff000000);

        ok(
            gp::GdipDrawArcI(g, pen, 1, 1, 20, 12, 0.0, 180.0),
            "GdipDrawArcI",
        );
        ok(
            gp::GdipDrawArc(g, pen, 1.0, 1.0, 20.0, 12.0, 0.0, 180.0),
            "GdipDrawArc",
        );
        ok(
            gp::GdipDrawBezierI(g, pen, 1, 1, 5, 8, 10, 2, 16, 9),
            "GdipDrawBezierI",
        );
        ok(
            gp::GdipDrawBezier(g, pen, 1.0, 1.0, 5.0, 8.0, 10.0, 2.0, 16.0, 9.0),
            "GdipDrawBezier",
        );
        ok(
            gp::GdipDrawBeziers(g, pen, POINTS_F.as_ptr(), 4),
            "GdipDrawBeziers",
        );
        ok(
            gp::GdipDrawBeziersI(g, pen, POINTS_I.as_ptr(), 4),
            "GdipDrawBeziersI",
        );
        ok(
            gp::GdipDrawClosedCurve(g, pen, POINTS_F.as_ptr(), 4),
            "GdipDrawClosedCurve",
        );
        ok(
            gp::GdipDrawClosedCurve2(g, pen, POINTS_F.as_ptr(), 4, 0.5),
            "GdipDrawClosedCurve2",
        );
        ok(
            gp::GdipDrawClosedCurve2I(g, pen, POINTS_I.as_ptr(), 4, 0.5),
            "GdipDrawClosedCurve2I",
        );
        ok(
            gp::GdipDrawClosedCurveI(g, pen, POINTS_I.as_ptr(), 4),
            "GdipDrawClosedCurveI",
        );
        ok(
            gp::GdipDrawCurve(g, pen, POINTS_F.as_ptr(), 4),
            "GdipDrawCurve",
        );
        ok(
            gp::GdipDrawCurve2(g, pen, POINTS_F.as_ptr(), 4, 0.5),
            "GdipDrawCurve2",
        );
        ok(
            gp::GdipDrawCurve2I(g, pen, POINTS_I.as_ptr(), 4, 0.5),
            "GdipDrawCurve2I",
        );
        ok(
            gp::GdipDrawCurve3(g, pen, POINTS_F.as_ptr(), 6, 0, 2, 0.5),
            "GdipDrawCurve3",
        );
        ok(
            gp::GdipDrawCurve3I(g, pen, POINTS_I.as_ptr(), 6, 0, 2, 0.5),
            "GdipDrawCurve3I",
        );
        ok(
            gp::GdipDrawCurveI(g, pen, POINTS_I.as_ptr(), 4),
            "GdipDrawCurveI",
        );
        ok(
            gp::GdipDrawEllipseI(g, pen, 1, 1, 20, 12),
            "GdipDrawEllipseI",
        );
        ok(
            gp::GdipDrawEllipse(g, pen, 1.0, 1.0, 20.0, 12.0),
            "GdipDrawEllipse",
        );
        ok(gp::GdipDrawLineI(g, pen, 1, 1, 25, 15), "GdipDrawLineI");
        ok(
            gp::GdipDrawLine(g, pen, 1.0, 1.0, 25.0, 15.0),
            "GdipDrawLine",
        );
        ok(
            gp::GdipDrawLinesI(g, pen, POINTS_I.as_ptr(), 4),
            "GdipDrawLinesI",
        );
        ok(
            gp::GdipDrawLines(g, pen, POINTS_F.as_ptr(), 4),
            "GdipDrawLines",
        );
        gp::GdipAddPathEllipse(f.path.0, 1.0, 1.0, 20.0, 12.0);
        ok(gp::GdipDrawPath(g, pen, f.path.0), "GdipDrawPath");
        ok(gp::GdipFillPath(g, brush, f.path.0), "GdipFillPath");
        ok(
            gp::GdipDrawPieI(g, pen, 1, 1, 20, 12, 0.0, 90.0),
            "GdipDrawPieI",
        );
        ok(
            gp::GdipDrawPie(g, pen, 1.0, 1.0, 20.0, 12.0, 0.0, 90.0),
            "GdipDrawPie",
        );
        ok(
            gp::GdipDrawPolygonI(g, pen, POINTS_I.as_ptr(), 4),
            "GdipDrawPolygonI",
        );
        ok(
            gp::GdipDrawPolygon(g, pen, POINTS_F.as_ptr(), 4),
            "GdipDrawPolygon",
        );
        ok(
            gp::GdipDrawRectangleI(g, pen, 1, 1, 20, 12),
            "GdipDrawRectangleI",
        );
        ok(
            gp::GdipDrawRectangle(g, pen, 1.0, 1.0, 20.0, 12.0),
            "GdipDrawRectangle",
        );
        ok(
            gp::GdipDrawRectangles(g, pen, RECTS_F.as_ptr(), RECTS_F.len() as i32),
            "GdipDrawRectangles",
        );
        ok(
            gp::GdipDrawRectanglesI(g, pen, RECTS_I.as_ptr(), RECTS_I.len() as i32),
            "GdipDrawRectanglesI",
        );

        ok(
            gp::GdipFillClosedCurve(g, brush, POINTS_F.as_ptr(), 4),
            "GdipFillClosedCurve",
        );
        ok(
            gp::GdipFillClosedCurve2(g, brush, POINTS_F.as_ptr(), 4, 0.5, gp::FillModeAlternate),
            "GdipFillClosedCurve2",
        );
        ok(
            gp::GdipFillClosedCurve2I(g, brush, POINTS_I.as_ptr(), 4, 0.5, gp::FillModeAlternate),
            "GdipFillClosedCurve2I",
        );
        ok(
            gp::GdipFillClosedCurveI(g, brush, POINTS_I.as_ptr(), 4),
            "GdipFillClosedCurveI",
        );
        ok(
            gp::GdipFillEllipseI(g, brush, 1, 1, 20, 12),
            "GdipFillEllipseI",
        );
        ok(
            gp::GdipFillEllipse(g, brush, 1.0, 1.0, 20.0, 12.0),
            "GdipFillEllipse",
        );
        ok(
            gp::GdipFillPieI(g, brush, 1, 1, 20, 12, 0.0, 90.0),
            "GdipFillPieI",
        );
        ok(
            gp::GdipFillPie(g, brush, 1.0, 1.0, 20.0, 12.0, 0.0, 90.0),
            "GdipFillPie",
        );
        ok(
            gp::GdipFillPolygon2(g, brush, POINTS_F.as_ptr(), 4),
            "GdipFillPolygon2",
        );
        ok(
            gp::GdipFillPolygon(g, brush, POINTS_F.as_ptr(), 4, gp::FillModeAlternate),
            "GdipFillPolygon",
        );
        ok(
            gp::GdipFillPolygon2I(g, brush, POINTS_I.as_ptr(), 4),
            "GdipFillPolygon2I",
        );
        ok(
            gp::GdipFillPolygonI(g, brush, POINTS_I.as_ptr(), 4, gp::FillModeAlternate),
            "GdipFillPolygonI",
        );
        ok(
            gp::GdipFillRectangles(g, brush, RECTS_F.as_ptr(), RECTS_F.len() as i32),
            "GdipFillRectangles",
        );
        ok(
            gp::GdipFillRectangle(g, brush, 1.0, 1.0, 12.0, 8.0),
            "GdipFillRectangle",
        );
        ok(
            gp::GdipFillRectangleI(g, brush, 1, 1, 12, 8),
            "GdipFillRectangleI",
        );
        ok(
            gp::GdipFillRectanglesI(g, brush, RECTS_I.as_ptr(), RECTS_I.len() as i32),
            "GdipFillRectanglesI",
        );
        let mut region = ptr::null_mut();
        ok(
            gp::GdipCreateRegionRect(&RECTS_F[0], &mut region),
            "GdipCreateRegionRect",
        );
        ok(gp::GdipFillRegion(g, brush, region), "GdipFillRegion");
        gp::GdipDeleteRegion(region);

        let image = f.bitmap.0.cast();
        ok(gp::GdipDrawImage(g, image, 0.0, 0.0), "GdipDrawImage");
        ok(gp::GdipDrawImageI(g, image, 0, 0), "GdipDrawImageI");
        ok(
            gp::GdipDrawImageRect(g, image, 0.0, 0.0, 10.0, 10.0),
            "GdipDrawImageRect",
        );
        ok(
            gp::GdipDrawImageRectI(g, image, 0, 0, 10, 10),
            "GdipDrawImageRectI",
        );
        ok(
            gp::GdipDrawImagePointRect(g, image, 0.0, 0.0, 0.0, 0.0, 10.0, 10.0, gp::UnitPixel),
            "GdipDrawImagePointRect",
        );
        ok(
            gp::GdipDrawImagePointRectI(g, image, 0, 0, 0, 0, 10, 10, gp::UnitPixel),
            "GdipDrawImagePointRectI",
        );
        ok(
            gp::GdipDrawImagePoints(g, image, POINTS_F.as_ptr(), 3),
            "GdipDrawImagePoints",
        );
        ok(
            gp::GdipDrawImagePointsI(g, image, POINTS_I.as_ptr(), 3),
            "GdipDrawImagePointsI",
        );
        ok(
            gp::GdipDrawImagePointsRect(
                g,
                image,
                POINTS_F.as_ptr(),
                3,
                0.0,
                0.0,
                10.0,
                10.0,
                gp::UnitPixel,
                ptr::null_mut(),
                0,
                ptr::null_mut(),
            ),
            "GdipDrawImagePointsRect",
        );
        ok(
            gp::GdipDrawImagePointsRectI(
                g,
                image,
                POINTS_I.as_ptr(),
                3,
                0,
                0,
                10,
                10,
                gp::UnitPixel,
                ptr::null_mut(),
                0,
                ptr::null_mut(),
            ),
            "GdipDrawImagePointsRectI",
        );
        ok(
            gp::GdipDrawImageRectRect(
                g,
                image,
                0.0,
                0.0,
                10.0,
                10.0,
                0.0,
                0.0,
                10.0,
                10.0,
                gp::UnitPixel,
                ptr::null_mut(),
                0,
                ptr::null_mut(),
            ),
            "GdipDrawImageRectRect",
        );
        ok(
            gp::GdipDrawImageRectRectI(
                g,
                image,
                0,
                0,
                10,
                10,
                0,
                0,
                10,
                10,
                gp::UnitPixel,
                ptr::null_mut(),
                0,
                ptr::null_mut(),
            ),
            "GdipDrawImageRectRectI",
        );

        let mut effect = ptr::null_mut();
        ok(
            gp::GdipCreateEffect(gp::BlurEffectGuid, &mut effect),
            "GdipCreateEffect",
        );
        let mut source = RECTS_F[0];
        let fx_status = gp::GdipDrawImageFX(
            g,
            image,
            &mut source,
            f.matrix.0,
            effect,
            ptr::null_mut(),
            gp::UnitPixel,
        );
        invoked(fx_status, "GdipDrawImageFX");
        gp::GdipDeleteEffect(effect);

        let text = wide("Hi");
        ok(
            gp::GdipDrawString(
                g,
                text.as_ptr(),
                2,
                f.font.0,
                &RECTS_F[0],
                f.format.0,
                brush,
            ),
            "GdipDrawString",
        );
        let positions = [
            gp::PointF { X: 1.0, Y: 1.0 },
            gp::PointF { X: 12.0, Y: 1.0 },
        ];
        ok(
            gp::GdipDrawDriverString(
                g,
                text.as_ptr(),
                2,
                f.font.0,
                brush,
                positions.as_ptr(),
                gp::DriverStringOptionsCmapLookup,
                f.matrix.0,
            ),
            "GdipDrawDriverString",
        );
    }
}
