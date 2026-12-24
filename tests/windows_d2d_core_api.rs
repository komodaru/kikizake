//! Native Direct2D 1.0 core-object API coverage.
//!
//! These tests use the operating system's Direct2D objects. A few creation calls whose
//! permissibility depends on the windowing or graphics device state are exercised for their
//! HRESULT contract without requiring success.

#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}

use std::mem::zeroed;
use std::ptr;

use native::d2d::*;
use native::dxgi_util::Window;
use winapi::shared::minwindef::{BOOL, FLOAT};
use winapi::shared::windef::{HWND, RECT};
use winapi::shared::winerror::S_OK;
use winapi::um::d2d1::*;
use winapi::um::d2d1_1::{
    D2D1_DRAWING_STATE_DESCRIPTION1, ID2D1DrawingStateBlock1, ID2D1PathGeometry1,
};
use winapi::um::dcommon::DWRITE_MEASURING_MODE_NATURAL;
use winapi::um::dwrite::{
    DWRITE_GLYPH_OFFSET, DWRITE_GLYPH_RUN, IDWriteFontFace, IDWriteRenderingParams,
};
use winapi::um::winuser::{GetDC, ReleaseDC};
use winapi::Interface;

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn color(r: FLOAT, g: FLOAT, b: FLOAT, a: FLOAT) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r, g, b, a }
}

#[test]
fn d2d_factory_geometry_group_transformed_and_path_methods() {
    let Some(setup) = wic_target(8, 8) else {
        skip("Direct2D 1.1 or WIC is unavailable");
        return;
    };
    let factory = setup.factory.0;
    unsafe {
        assert_eq!((*factory).ReloadSystemMetrics(), S_OK);
        let mut dpi_x = 0.0;
        let mut dpi_y = 0.0;
        (*factory).GetDesktopDpi(&mut dpi_x, &mut dpi_y);
        assert!(dpi_x > 0.0 && dpi_y > 0.0);

        let rectangle = rect(1.0, 2.0, 9.0, 8.0);
        let mut rectangle_geometry = Com::<ID2D1RectangleGeometry>::null();
        assert_eq!(
            (*factory).CreateRectangleGeometry(&rectangle, rectangle_geometry.as_mut_ptr()),
            S_OK
        );
        let rounded = D2D1_ROUNDED_RECT {
            rect: rectangle,
            radiusX: 1.5,
            radiusY: 2.5,
        };
        let mut rounded_geometry = Com::<ID2D1RoundedRectangleGeometry>::null();
        assert_eq!(
            (*factory).CreateRoundedRectangleGeometry(&rounded, rounded_geometry.as_mut_ptr()),
            S_OK
        );
        let ellipse = D2D1_ELLIPSE {
            point: point(5.0, 5.0),
            radiusX: 3.0,
            radiusY: 2.0,
        };
        let mut ellipse_geometry = Com::<ID2D1EllipseGeometry>::null();
        assert_eq!(
            (*factory).CreateEllipseGeometry(&ellipse, ellipse_geometry.as_mut_ptr()),
            S_OK
        );

        let mut got_rect = zeroed();
        (*rectangle_geometry.0).GetRect(&mut got_rect);
        assert_eq!(got_rect.right, 9.0);
        let mut got_rounded = zeroed();
        (*rounded_geometry.0).GetRoundedRect(&mut got_rounded);
        assert_eq!(got_rounded.radiusX, 1.5);
        let mut got_ellipse = zeroed();
        (*ellipse_geometry.0).GetEllipse(&mut got_ellipse);
        assert_eq!(got_ellipse.radiusY, 2.0);

        let mut inputs = [
            rectangle_geometry.0 as *mut ID2D1Geometry,
            ellipse_geometry.0 as *mut ID2D1Geometry,
        ];
        let mut group = Com::<ID2D1GeometryGroup>::null();
        assert_eq!(
            (*factory).CreateGeometryGroup(
                D2D1_FILL_MODE_ALTERNATE,
                inputs.as_mut_ptr(),
                inputs.len() as u32,
                group.as_mut_ptr(),
            ),
            S_OK
        );
        assert_eq!((*group.0).GetFillMode(), D2D1_FILL_MODE_ALTERNATE);
        assert_eq!((*group.0).GetSourceGeometryCount(), 2);
        let mut sources = [ptr::null_mut::<ID2D1Geometry>(), ptr::null_mut::<ID2D1Geometry>()];
        (*group.0).GetSourceGeometries(sources.as_mut_ptr(), sources.len() as u32);
        assert!(!sources[0].is_null() && !sources[1].is_null());

        let matrix = identity();
        let mut transformed = Com::<ID2D1TransformedGeometry>::null();
        assert_eq!(
            (*factory).CreateTransformedGeometry(
                rectangle_geometry.0.cast(),
                &matrix,
                transformed.as_mut_ptr(),
            ),
            S_OK
        );
        let mut source = ptr::null_mut();
        (*transformed.0).GetSourceGeometry(&mut source);
        assert_eq!(source, rectangle_geometry.0 as *mut ID2D1Geometry);
        let mut got_transform = zeroed();
        (*transformed.0).GetTransform(&mut got_transform);
        assert_eq!(got_transform.matrix[0][0], 1.0);

        let mut bounds = zeroed();
        assert_eq!(
            (*rectangle_geometry.0).GetWidenedBounds(2.0, ptr::null_mut(), &matrix, 0.25, &mut bounds),
            S_OK
        );
        let mut contains: BOOL = 0;
        assert_eq!(
            (*rectangle_geometry.0).StrokeContainsPoint(
                point(1.0, 5.0),
                2.0,
                ptr::null_mut(),
                &matrix,
                0.25,
                &mut contains,
            ),
            S_OK
        );
        let mut at = point(0.0, 0.0);
        let mut tangent = point(0.0, 0.0);
        assert_eq!(
            (*rectangle_geometry.0).ComputePointAtLength(
                2.0,
                &matrix,
                0.25,
                &mut at,
                &mut tangent,
            ),
            S_OK
        );
        let mut owner_factory = ptr::null_mut();
        (*rectangle_geometry.0).GetFactory(&mut owner_factory);
        assert!(!owner_factory.is_null());

        let mut path = Com::<ID2D1PathGeometry1>::null();
        assert_eq!((*factory).CreatePathGeometry(path.as_mut_ptr()), S_OK);
        let mut sink = Com::<ID2D1GeometrySink>::null();
        assert_eq!((*path.0).Open(sink.as_mut_ptr()), S_OK);
        (*sink.0).SetFillMode(D2D1_FILL_MODE_WINDING);
        (*sink.0).SetSegmentFlags(D2D1_PATH_SEGMENT_FORCE_ROUND_LINE_JOIN);
        (*sink.0).BeginFigure(point(0.0, 0.0), D2D1_FIGURE_BEGIN_FILLED);
        let lines = [point(4.0, 0.0), point(4.0, 4.0)];
        (*sink.0).AddLines(lines.as_ptr(), lines.len() as u32);
        let cubic = D2D1_BEZIER_SEGMENT {
            point1: point(3.0, 5.0),
            point2: point(2.0, 5.0),
            point3: point(1.0, 4.0),
        };
        (*sink.0).AddBeziers(&cubic, 1);
        let quadratic = D2D1_QUADRATIC_BEZIER_SEGMENT {
            point1: point(0.5, 3.0),
            point2: point(0.0, 2.0),
        };
        (*sink.0).AddQuadraticBezier(&quadratic);
        (*sink.0).AddQuadraticBeziers(&quadratic, 1);
        let arc = D2D1_ARC_SEGMENT {
            point: point(0.0, 0.0),
            size: D2D1_SIZE_F {
                width: 2.0,
                height: 2.0,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        };
        (*sink.0).AddArc(&arc);
        (*sink.0).EndFigure(D2D1_FIGURE_END_CLOSED);
        assert_eq!((*sink.0).Close(), S_OK);

        let mut streamed = Com::<ID2D1PathGeometry1>::null();
        assert_eq!((*factory).CreatePathGeometry(streamed.as_mut_ptr()), S_OK);
        let mut stream_sink = Com::<ID2D1GeometrySink>::null();
        assert_eq!((*streamed.0).Open(stream_sink.as_mut_ptr()), S_OK);
        assert_eq!((*path.0).Stream(stream_sink.0), S_OK);
        assert_eq!((*stream_sink.0).Close(), S_OK);
        let mut figures = 0;
        assert_eq!((*streamed.0).GetFigureCount(&mut figures), S_OK);
        assert_eq!(figures, 1);
    }
}

#[test]
fn d2d_factory_creates_hwnd_dxgi_and_dc_targets() {
    let Some(setup) = wic_target(8, 8) else {
        skip("Direct2D 1.1 or WIC is unavailable");
        return;
    };
    let Some(window) = Window::new() else {
        skip("a hidden test window could not be created");
        return;
    };
    let factory = setup.factory.0;
    let props = render_target_properties();
    unsafe {
        let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
            hwnd: window.0 as HWND,
            pixelSize: D2D1_SIZE_U {
                width: 32,
                height: 32,
            },
            presentOptions: D2D1_PRESENT_OPTIONS_NONE,
        };
        let mut hwnd_target = Com::<ID2D1HwndRenderTarget>::null();
        assert_eq!(
            (*factory).CreateHwndRenderTarget(&props, &hwnd_props, hwnd_target.as_mut_ptr()),
            S_OK
        );
        let _state = (*hwnd_target.0).CheckWindowState();
        let smaller = D2D1_SIZE_U {
            width: 16,
            height: 16,
        };
        assert_eq!((*hwnd_target.0).Resize(&smaller), S_OK);
        assert_eq!((*hwnd_target.0).GetHwnd(), window.0 as HWND);

        if let Some(surface) = dxgi_surface(16, 16) {
            let mut dxgi_target = Com::<ID2D1RenderTarget>::null();
            let hr = (*factory).CreateDxgiSurfaceRenderTarget(
                surface.surface.0,
                &props,
                dxgi_target.as_mut_ptr(),
            );
            assert!(hr == S_OK || hr < 0, "not an HRESULT: {hr:#x}");
            drop(dxgi_target);
            drop(surface);
        }

        let mut dc_target = Com::<ID2D1DCRenderTarget>::null();
        assert_eq!(
            (*factory).CreateDCRenderTarget(&props, dc_target.as_mut_ptr()),
            S_OK
        );
        let hdc = GetDC(window.0 as HWND);
        assert!(!hdc.is_null());
        let area = RECT {
            left: 0,
            top: 0,
            right: 16,
            bottom: 16,
        };
        assert_eq!((*dc_target.0).BindDC(hdc, &area), S_OK);
        if let Some(interop) = dc_target.query::<ID2D1GdiInteropRenderTarget>() {
            let mut interop_dc = ptr::null_mut();
            let hr = (*interop.0).GetDC(D2D1_DC_INITIALIZE_MODE_CLEAR, &mut interop_dc);
            assert!(hr == S_OK || hr < 0, "not an HRESULT: {hr:#x}");
            if hr == S_OK {
                assert_eq!((*interop.0).ReleaseDC(&area), S_OK);
            }
        }
        ReleaseDC(window.0 as HWND, hdc);
    }
}

#[test]
fn d2d_render_target_text_brushes_state_and_shared_bitmaps() {
    let Some(setup) = wic_target(32, 32) else {
        skip("Direct2D 1.1 or WIC is unavailable");
        return;
    };
    let Some(text) = dwrite() else {
        skip("DirectWrite is unavailable");
        return;
    };
    let target = setup.target.0;
    unsafe {
        let bitmap_props = D2D1_BITMAP_PROPERTIES {
            pixelFormat: pixel_format(),
            dpiX: 96.0,
            dpiY: 96.0,
        };
        let mut bitmap = Com::<ID2D1Bitmap>::null();
        assert_eq!(
            (*target).CreateBitmap(
                D2D1_SIZE_U {
                    width: 8,
                    height: 8,
                },
                ptr::null(),
                0,
                &bitmap_props,
                bitmap.as_mut_ptr(),
            ),
            S_OK
        );
        let mut shared = Com::<ID2D1Bitmap>::null();
        let shared_hr = (*target).CreateSharedBitmap(
            &ID2D1Bitmap::uuidof(),
            bitmap.0.cast(),
            &bitmap_props,
            shared.as_mut_ptr(),
        );
        assert!(shared_hr == S_OK || shared_hr < 0);

        let red = color(1.0, 0.0, 0.0, 1.0);
        let mut solid = Com::<ID2D1SolidColorBrush>::null();
        assert_eq!(
            (*target).CreateSolidColorBrush(&red, ptr::null(), solid.as_mut_ptr()),
            S_OK
        );
        (*solid.0).SetColor(&color(0.0, 0.0, 1.0, 1.0));
        (*solid.0).SetOpacity(0.75);
        let matrix = identity();
        (*solid.0).SetTransform(&matrix);
        let mut brush_transform = zeroed();
        (*solid.0).GetTransform(&mut brush_transform);
        assert_eq!(brush_transform.matrix[0][0], 1.0);

        let mut bitmap_brush = Com::<ID2D1BitmapBrush>::null();
        assert_eq!(
            (*target).CreateBitmapBrush(bitmap.0, ptr::null(), ptr::null(), bitmap_brush.as_mut_ptr()),
            S_OK
        );
        (*bitmap_brush.0).SetExtendModeX(D2D1_EXTEND_MODE_WRAP);
        (*bitmap_brush.0).SetExtendModeY(D2D1_EXTEND_MODE_MIRROR);
        (*bitmap_brush.0).SetInterpolationMode(D2D1_BITMAP_INTERPOLATION_MODE_LINEAR);
        (*bitmap_brush.0).SetBitmap(bitmap.0);
        assert_eq!((*bitmap_brush.0).GetExtendModeX(), D2D1_EXTEND_MODE_WRAP);
        assert_eq!((*bitmap_brush.0).GetExtendModeY(), D2D1_EXTEND_MODE_MIRROR);
        assert_eq!(
            (*bitmap_brush.0).GetInterpolationMode(),
            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR
        );
        let mut brush_bitmap = ptr::null_mut();
        (*bitmap_brush.0).GetBitmap(&mut brush_bitmap);
        assert!(!brush_bitmap.is_null());

        let stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: color(0.0, 0.0, 0.0, 1.0),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: color(1.0, 1.0, 1.0, 1.0),
            },
        ];
        let mut gradient_stops = Com::<ID2D1GradientStopCollection>::null();
        assert_eq!(
            (*target).CreateGradientStopCollection(
                stops.as_ptr(),
                stops.len() as u32,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
                gradient_stops.as_mut_ptr(),
            ),
            S_OK
        );
        assert_eq!((*gradient_stops.0).GetGradientStopCount(), 2);
        let mut copied_stops = stops;
        (*gradient_stops.0).GetGradientStops(copied_stops.as_mut_ptr(), 2);
        assert_eq!((*gradient_stops.0).GetColorInterpolationGamma(), D2D1_GAMMA_2_2);
        assert_eq!((*gradient_stops.0).GetExtendMode(), D2D1_EXTEND_MODE_CLAMP);

        let linear_props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: point(0.0, 0.0),
            endPoint: point(8.0, 8.0),
        };
        let mut linear = Com::<ID2D1LinearGradientBrush>::null();
        assert_eq!(
            (*target).CreateLinearGradientBrush(
                &linear_props,
                ptr::null(),
                gradient_stops.0,
                linear.as_mut_ptr(),
            ),
            S_OK
        );
        (*linear.0).SetStartPoint(point(1.0, 1.0));
        (*linear.0).SetEndPoint(point(7.0, 7.0));
        let start = (*linear.0).GetStartPoint();
        let end = (*linear.0).GetEndPoint();
        assert_eq!((start.x, end.y), (1.0, 7.0));
        let mut linear_stops = ptr::null_mut();
        (*linear.0).GetGradientStopCollection(&mut linear_stops);
        assert!(!linear_stops.is_null());

        let radial_props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
            center: point(4.0, 4.0),
            gradientOriginOffset: point(0.0, 0.0),
            radiusX: 4.0,
            radiusY: 4.0,
        };
        let mut radial = Com::<ID2D1RadialGradientBrush>::null();
        assert_eq!(
            (*target).CreateRadialGradientBrush(
                &radial_props,
                ptr::null(),
                gradient_stops.0,
                radial.as_mut_ptr(),
            ),
            S_OK
        );
        (*radial.0).SetCenter(point(5.0, 5.0));
        (*radial.0).SetGradientOriginOffset(point(1.0, 1.0));
        (*radial.0).SetRadiusX(5.0);
        (*radial.0).SetRadiusY(6.0);
        assert_eq!((*radial.0).GetCenter().x, 5.0);
        assert_eq!((*radial.0).GetGradientOriginOffset().x, 1.0);
        assert_eq!((*radial.0).GetRadiusX(), 5.0);
        assert_eq!((*radial.0).GetRadiusY(), 6.0);
        let mut radial_stops = ptr::null_mut();
        (*radial.0).GetGradientStopCollection(&mut radial_stops);
        assert!(!radial_stops.is_null());

        let mut layer = Com::<ID2D1Layer>::null();
        assert_eq!((*target).CreateLayer(ptr::null(), layer.as_mut_ptr()), S_OK);
        let layer_size = (*layer.0).GetSize();
        assert!(layer_size.width >= 0.0);

        let mut state = Com::<ID2D1DrawingStateBlock1>::null();
        assert_eq!(
            (*setup.factory.0).CreateDrawingStateBlock(ptr::null(), ptr::null_mut(), state.as_mut_ptr()),
            S_OK
        );
        let mut description: D2D1_DRAWING_STATE_DESCRIPTION1 = zeroed();
        (*state.0).GetDescription(&mut description);
        description.antialiasMode = D2D1_ANTIALIAS_MODE_ALIASED;
        (*state.0).SetDescription(&description);
        (*state.0).SetTextRenderingParams(text.rendering.0);
        let mut rendering = ptr::null_mut::<IDWriteRenderingParams>();
        (*state.0).GetTextRenderingParams(&mut rendering);
        assert!(!rendering.is_null());

        assert_ne!(
            (*target).IsSupported(&render_target_properties()),
            0,
            "the equivalent render-target description is unsupported"
        );
        (*target).SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        assert_eq!(
            (*target).GetTextAntialiasMode(),
            D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE
        );
        (*target).SetTextRenderingParams(text.rendering.0);
        let mut target_rendering = ptr::null_mut::<IDWriteRenderingParams>();
        (*target).GetTextRenderingParams(&mut target_rendering);
        assert!(!target_rendering.is_null());

        let face = font_face(text.factory.0);
        let glyph_index = 0u16;
        let glyph_advance = 8.0f32;
        let glyph_offset = DWRITE_GLYPH_OFFSET {
            advanceOffset: 0.0,
            ascenderOffset: 0.0,
        };
        let font_face_ptr: *mut IDWriteFontFace =
            face.as_ref().map(|f| f.face.0).unwrap_or(ptr::null_mut());
        let glyph_run = DWRITE_GLYPH_RUN {
            fontFace: font_face_ptr,
            fontEmSize: 12.0,
            glyphCount: 1,
            glyphIndices: &glyph_index,
            glyphAdvances: &glyph_advance,
            glyphOffsets: &glyph_offset,
            isSideways: 0,
            bidiLevel: 0,
        };
        let sample = [87u16, 0];
        let layout_rect = rect(0.0, 0.0, 32.0, 32.0);
        (*target).BeginDraw();
        (*target).DrawText(
            sample.as_ptr(),
            1,
            text.format.0,
            &layout_rect,
            solid.0.cast(),
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );
        (*target).DrawTextLayout(
            point(0.0, 12.0),
            text.layout.0,
            solid.0.cast(),
            D2D1_DRAW_TEXT_OPTIONS_NONE,
        );
        if !font_face_ptr.is_null() {
            (*target).DrawGlyphRun(
                point(0.0, 24.0),
                &glyph_run,
                solid.0.cast(),
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        assert_eq!((*target).EndDraw(ptr::null_mut(), ptr::null_mut()), S_OK);
    }
}
