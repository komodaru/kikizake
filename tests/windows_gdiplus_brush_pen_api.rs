#![cfg(windows)]

mod native {
    pub mod gdiplus;
}

use std::ptr;

use native::gdiplus::{POINTS_F, POINTS_I, RECTS_F, RECTS_I, fixture, ok};
use windows_sys::Win32::Graphics::GdiPlus as gp;

macro_rules! transform_surface {
    ($obj:expr, $matrix:expr, $set:ident, $multiply:ident, $scale:ident, $rotate:ident, $translate:ident, $reset:ident) => {{
        ok(gp::$set($obj, $matrix), concat!(stringify!($set)));
        ok(
            gp::$multiply($obj, $matrix, gp::MatrixOrderAppend),
            concat!(stringify!($multiply)),
        );
        ok(
            gp::$scale($obj, 1.25, 0.75, gp::MatrixOrderAppend),
            concat!(stringify!($scale)),
        );
        ok(
            gp::$rotate($obj, 10.0, gp::MatrixOrderAppend),
            concat!(stringify!($rotate)),
        );
        ok(
            gp::$translate($obj, 1.0, 2.0, gp::MatrixOrderAppend),
            concat!(stringify!($translate)),
        );
        ok(gp::$reset($obj), concat!(stringify!($reset)));
    }};
}

#[test]
fn gdiplus_brush_surface_executes() {
    let f = fixture();
    unsafe {
        let mut solid = ptr::null_mut();
        ok(
            gp::GdipCreateSolidFill(0xff102030, &mut solid),
            "GdipCreateSolidFill",
        );
        let mut color = 0;
        ok(
            gp::GdipGetSolidFillColor(solid, &mut color),
            "GdipGetSolidFillColor",
        );
        assert_eq!(color, 0xff102030);
        ok(
            gp::GdipSetSolidFillColor(solid, 0xff405060),
            "GdipSetSolidFillColor",
        );

        let mut hatch = ptr::null_mut();
        ok(
            gp::GdipCreateHatchBrush(gp::HatchStyleHorizontal, 0xffff0000, 0xff0000ff, &mut hatch),
            "GdipCreateHatchBrush",
        );
        let mut hatch_style = 0;
        ok(
            gp::GdipGetHatchStyle(hatch, &mut hatch_style),
            "GdipGetHatchStyle",
        );
        assert_eq!(hatch_style, gp::HatchStyleHorizontal);
        let mut fore = 0;
        let mut back = 0;
        ok(
            gp::GdipGetHatchForegroundColor(hatch, &mut fore),
            "GdipGetHatchForegroundColor",
        );
        ok(
            gp::GdipGetHatchBackgroundColor(hatch, &mut back),
            "GdipGetHatchBackgroundColor",
        );
        assert_eq!((fore, back), (0xffff0000, 0xff0000ff));

        let mut clone = ptr::null_mut();
        ok(
            gp::GdipCloneBrush(solid.cast(), &mut clone),
            "GdipCloneBrush",
        );
        gp::GdipDeleteBrush(clone);
        gp::GdipDeleteBrush(hatch.cast());
        gp::GdipDeleteBrush(solid.cast());

        let mut line_variants = Vec::new();
        let mut line = ptr::null_mut();
        ok(
            gp::GdipCreateLineBrush(
                &POINTS_F[0],
                &POINTS_F[1],
                0xffff0000,
                0xff0000ff,
                gp::WrapModeTile,
                &mut line,
            ),
            "GdipCreateLineBrush",
        );
        assert!(!line.is_null());
        line_variants.push(line);

        let mut line_rect = ptr::null_mut();
        ok(
            gp::GdipCreateLineBrushFromRect(
                &RECTS_F[0],
                0xffff0000,
                0xff0000ff,
                gp::LinearGradientModeHorizontal,
                gp::WrapModeTile,
                &mut line_rect,
            ),
            "GdipCreateLineBrushFromRect",
        );
        assert!(!line_rect.is_null());
        line_variants.push(line_rect);

        let mut line_rect_i = ptr::null_mut();
        ok(
            gp::GdipCreateLineBrushFromRectI(
                &RECTS_I[0],
                0xffff0000,
                0xff0000ff,
                gp::LinearGradientModeVertical,
                gp::WrapModeTile,
                &mut line_rect_i,
            ),
            "GdipCreateLineBrushFromRectI",
        );
        assert!(!line_rect_i.is_null());
        line_variants.push(line_rect_i);

        let mut line_angle = ptr::null_mut();
        ok(
            gp::GdipCreateLineBrushFromRectWithAngle(
                &RECTS_F[0],
                0xffff0000,
                0xff0000ff,
                45.0,
                1,
                gp::WrapModeTile,
                &mut line_angle,
            ),
            "GdipCreateLineBrushFromRectWithAngle",
        );
        assert!(!line_angle.is_null());
        line_variants.push(line_angle);

        let mut line_angle_i = ptr::null_mut();
        ok(
            gp::GdipCreateLineBrushFromRectWithAngleI(
                &RECTS_I[0],
                0xffff0000,
                0xff0000ff,
                45.0,
                1,
                gp::WrapModeTile,
                &mut line_angle_i,
            ),
            "GdipCreateLineBrushFromRectWithAngleI",
        );
        assert!(!line_angle_i.is_null());
        line_variants.push(line_angle_i);

        let mut line_i = ptr::null_mut();
        ok(
            gp::GdipCreateLineBrushI(
                &POINTS_I[0],
                &POINTS_I[1],
                0xffff0000,
                0xff0000ff,
                gp::WrapModeTile,
                &mut line_i,
            ),
            "GdipCreateLineBrushI",
        );
        assert!(!line_i.is_null());
        line_variants.push(line_i);
        let line = line_variants[0];
        for extra in line_variants.drain(1..) {
            gp::GdipDeleteBrush(extra.cast());
        }

        ok(
            gp::GdipSetLineColors(line, 0xff00ff00, 0xff000080),
            "GdipSetLineColors",
        );
        let mut colors = [0u32; 2];
        ok(
            gp::GdipGetLineColors(line, colors.as_mut_ptr()),
            "GdipGetLineColors",
        );
        assert_eq!(colors, [0xff00ff00, 0xff000080]);
        let blend = [0.0f32, 0.5, 1.0];
        let positions = [0.0f32, 0.4, 1.0];
        ok(
            gp::GdipSetLineBlend(line, blend.as_ptr(), positions.as_ptr(), 3),
            "GdipSetLineBlend",
        );
        let mut blend_count = 0;
        ok(
            gp::GdipGetLineBlendCount(line, &mut blend_count),
            "GdipGetLineBlendCount",
        );
        assert_eq!(blend_count, 3);
        let mut got_blend = [0.0f32; 3];
        let mut got_positions = [0.0f32; 3];
        ok(
            gp::GdipGetLineBlend(line, got_blend.as_mut_ptr(), got_positions.as_mut_ptr(), 3),
            "GdipGetLineBlend",
        );
        let preset = [0xffff0000u32, 0xff00ff00, 0xff0000ff];
        ok(
            gp::GdipSetLinePresetBlend(line, preset.as_ptr(), positions.as_ptr(), 3),
            "GdipSetLinePresetBlend",
        );
        let mut preset_count = 0;
        ok(
            gp::GdipGetLinePresetBlendCount(line, &mut preset_count),
            "GdipGetLinePresetBlendCount",
        );
        assert_eq!(preset_count, 3);
        let mut got_preset = [0u32; 3];
        ok(
            gp::GdipGetLinePresetBlend(
                line,
                got_preset.as_mut_ptr(),
                got_positions.as_mut_ptr(),
                3,
            ),
            "GdipGetLinePresetBlend",
        );
        ok(
            gp::GdipSetLineSigmaBlend(line, 0.5, 1.0),
            "GdipSetLineSigmaBlend",
        );
        ok(
            gp::GdipSetLineLinearBlend(line, 0.5, 1.0),
            "GdipSetLineLinearBlend",
        );
        ok(
            gp::GdipSetLineGammaCorrection(line, 1),
            "GdipSetLineGammaCorrection",
        );
        let mut gamma = 0;
        ok(
            gp::GdipGetLineGammaCorrection(line, &mut gamma),
            "GdipGetLineGammaCorrection",
        );
        assert_ne!(gamma, 0);
        ok(
            gp::GdipSetLineWrapMode(line, gp::WrapModeTileFlipX),
            "GdipSetLineWrapMode",
        );
        let mut wrap = 0;
        ok(
            gp::GdipGetLineWrapMode(line, &mut wrap),
            "GdipGetLineWrapMode",
        );
        assert_eq!(wrap, gp::WrapModeTileFlipX);
        let mut rect = gp::RectF::default();
        ok(gp::GdipGetLineRect(line, &mut rect), "GdipGetLineRect");
        let mut rect_i = gp::Rect::default();
        ok(gp::GdipGetLineRectI(line, &mut rect_i), "GdipGetLineRectI");
        ok(
            gp::GdipGetLineTransform(line, f.matrix.0),
            "GdipGetLineTransform",
        );
        transform_surface!(
            line,
            f.matrix.0,
            GdipSetLineTransform,
            GdipMultiplyLineTransform,
            GdipScaleLineTransform,
            GdipRotateLineTransform,
            GdipTranslateLineTransform,
            GdipResetLineTransform
        );
        gp::GdipDeleteBrush(line.cast());

        let mut attrs = ptr::null_mut();
        ok(
            gp::GdipCreateImageAttributes(&mut attrs),
            "GdipCreateImageAttributes",
        );
        let mut textures = Vec::new();
        let mut texture = ptr::null_mut();
        ok(
            gp::GdipCreateTexture2(
                f.bitmap.0.cast(),
                gp::WrapModeTile,
                0.0,
                0.0,
                10.0,
                10.0,
                &mut texture,
            ),
            "GdipCreateTexture2",
        );
        textures.push(texture);
        texture = ptr::null_mut();
        ok(
            gp::GdipCreateTexture2I(
                f.bitmap.0.cast(),
                gp::WrapModeTile,
                0,
                0,
                10,
                10,
                &mut texture,
            ),
            "GdipCreateTexture2I",
        );
        textures.push(texture);
        texture = ptr::null_mut();
        ok(
            gp::GdipCreateTextureIA(f.bitmap.0.cast(), attrs, 0.0, 0.0, 10.0, 10.0, &mut texture),
            "GdipCreateTextureIA",
        );
        textures.push(texture);
        texture = ptr::null_mut();
        ok(
            gp::GdipCreateTextureIAI(f.bitmap.0.cast(), attrs, 0, 0, 10, 10, &mut texture),
            "GdipCreateTextureIAI",
        );
        textures.push(texture);
        let texture = textures[0];
        for extra in textures.drain(1..) {
            gp::GdipDeleteBrush(extra.cast());
        }
        ok(
            gp::GdipSetTextureWrapMode(texture, gp::WrapModeTileFlipY),
            "GdipSetTextureWrapMode",
        );
        let mut texture_wrap = 0;
        ok(
            gp::GdipGetTextureWrapMode(texture, &mut texture_wrap),
            "GdipGetTextureWrapMode",
        );
        assert_eq!(texture_wrap, gp::WrapModeTileFlipY);
        let mut texture_image = ptr::null_mut();
        ok(
            gp::GdipGetTextureImage(texture, &mut texture_image),
            "GdipGetTextureImage",
        );
        if !texture_image.is_null() {
            gp::GdipDisposeImage(texture_image);
        }
        ok(
            gp::GdipGetTextureTransform(texture, f.matrix.0),
            "GdipGetTextureTransform",
        );
        transform_surface!(
            texture,
            f.matrix.0,
            GdipSetTextureTransform,
            GdipMultiplyTextureTransform,
            GdipScaleTextureTransform,
            GdipRotateTextureTransform,
            GdipTranslateTextureTransform,
            GdipResetTextureTransform
        );
        gp::GdipDeleteBrush(texture.cast());
        let mut plain_texture = ptr::null_mut();
        ok(
            gp::GdipCreateTexture(f.bitmap.0.cast(), gp::WrapModeTile, &mut plain_texture),
            "GdipCreateTexture",
        );
        let mut brush_type = -1;
        ok(
            gp::GdipGetBrushType(plain_texture.cast(), &mut brush_type),
            "GdipGetBrushType",
        );
        assert_eq!(brush_type, gp::BrushTypeTextureFill);
        gp::GdipDeleteBrush(plain_texture.cast());
        gp::GdipDisposeImageAttributes(attrs);
    }
}

#[test]
fn gdiplus_path_gradient_surface_executes() {
    let f = fixture();
    unsafe {
        let mut variants = Vec::new();
        let mut gradient = ptr::null_mut();
        ok(
            gp::GdipCreatePathGradient(POINTS_F.as_ptr(), 4, gp::WrapModeTile, &mut gradient),
            "GdipCreatePathGradient",
        );
        variants.push(gradient);
        gradient = ptr::null_mut();
        ok(
            gp::GdipCreatePathGradientI(POINTS_I.as_ptr(), 4, gp::WrapModeTile, &mut gradient),
            "GdipCreatePathGradientI",
        );
        variants.push(gradient);
        gradient = ptr::null_mut();
        gp::GdipAddPathRectangle(f.path.0, 0.0, 0.0, 20.0, 12.0);
        ok(
            gp::GdipCreatePathGradientFromPath(f.path.0, &mut gradient),
            "GdipCreatePathGradientFromPath",
        );
        variants.push(gradient);
        let gradient = variants[0];
        for extra in variants.drain(1..) {
            gp::GdipDeleteBrush(extra.cast());
        }

        let mut point_count = 0;
        ok(
            gp::GdipGetPathGradientPointCount(gradient, &mut point_count),
            "GdipGetPathGradientPointCount",
        );
        assert!(point_count >= 4);
        ok(
            gp::GdipSetPathGradientCenterColor(gradient, 0xffff0000),
            "GdipSetPathGradientCenterColor",
        );
        let mut center_color = 0;
        ok(
            gp::GdipGetPathGradientCenterColor(gradient, &mut center_color),
            "GdipGetPathGradientCenterColor",
        );
        assert_eq!(center_color, 0xffff0000);
        let center = gp::PointF { X: 10.0, Y: 8.0 };
        ok(
            gp::GdipSetPathGradientCenterPoint(gradient, &center),
            "GdipSetPathGradientCenterPoint",
        );
        let mut got_center = gp::PointF::default();
        ok(
            gp::GdipGetPathGradientCenterPoint(gradient, &mut got_center),
            "GdipGetPathGradientCenterPoint",
        );
        let center_i = gp::Point { X: 10, Y: 8 };
        ok(
            gp::GdipSetPathGradientCenterPointI(gradient, &center_i),
            "GdipSetPathGradientCenterPointI",
        );
        let mut got_center_i = gp::Point::default();
        ok(
            gp::GdipGetPathGradientCenterPointI(gradient, &mut got_center_i),
            "GdipGetPathGradientCenterPointI",
        );

        let surround = [0xff0000ffu32, 0xff00ff00, 0xffff00ff];
        let mut surround_count = 3;
        ok(
            gp::GdipSetPathGradientSurroundColorsWithCount(
                gradient,
                surround.as_ptr(),
                &mut surround_count,
            ),
            "GdipSetPathGradientSurroundColorsWithCount",
        );
        let mut count = 0;
        ok(
            gp::GdipGetPathGradientSurroundColorCount(gradient, &mut count),
            "GdipGetPathGradientSurroundColorCount",
        );
        assert!(count >= 3);
        let mut got_surround = [0u32; 4];
        let mut get_count = count;
        ok(
            gp::GdipGetPathGradientSurroundColorsWithCount(
                gradient,
                got_surround.as_mut_ptr(),
                &mut get_count,
            ),
            "GdipGetPathGradientSurroundColorsWithCount",
        );

        let blend = [0.0f32, 0.5, 1.0];
        let positions = [0.0f32, 0.5, 1.0];
        ok(
            gp::GdipSetPathGradientBlend(gradient, blend.as_ptr(), positions.as_ptr(), 3),
            "GdipSetPathGradientBlend",
        );
        let mut blend_count = 0;
        ok(
            gp::GdipGetPathGradientBlendCount(gradient, &mut blend_count),
            "GdipGetPathGradientBlendCount",
        );
        assert_eq!(blend_count, 3);
        let mut got_blend = [0.0f32; 3];
        let mut got_positions = [0.0f32; 3];
        ok(
            gp::GdipGetPathGradientBlend(
                gradient,
                got_blend.as_mut_ptr(),
                got_positions.as_mut_ptr(),
                3,
            ),
            "GdipGetPathGradientBlend",
        );
        let preset = [0xffff0000u32, 0xff00ff00, 0xff0000ff];
        ok(
            gp::GdipSetPathGradientPresetBlend(gradient, preset.as_ptr(), positions.as_ptr(), 3),
            "GdipSetPathGradientPresetBlend",
        );
        let mut preset_count = 0;
        ok(
            gp::GdipGetPathGradientPresetBlendCount(gradient, &mut preset_count),
            "GdipGetPathGradientPresetBlendCount",
        );
        assert_eq!(preset_count, 3);
        let mut got_preset = [0u32; 3];
        ok(
            gp::GdipGetPathGradientPresetBlend(
                gradient,
                got_preset.as_mut_ptr(),
                got_positions.as_mut_ptr(),
                3,
            ),
            "GdipGetPathGradientPresetBlend",
        );
        ok(
            gp::GdipSetPathGradientSigmaBlend(gradient, 0.5, 1.0),
            "GdipSetPathGradientSigmaBlend",
        );
        ok(
            gp::GdipSetPathGradientLinearBlend(gradient, 0.5, 1.0),
            "GdipSetPathGradientLinearBlend",
        );
        ok(
            gp::GdipSetPathGradientFocusScales(gradient, 0.5, 0.5),
            "GdipSetPathGradientFocusScales",
        );
        let mut xs = 0.0;
        let mut ys = 0.0;
        ok(
            gp::GdipGetPathGradientFocusScales(gradient, &mut xs, &mut ys),
            "GdipGetPathGradientFocusScales",
        );
        ok(
            gp::GdipSetPathGradientGammaCorrection(gradient, 1),
            "GdipSetPathGradientGammaCorrection",
        );
        let mut gamma = 0;
        ok(
            gp::GdipGetPathGradientGammaCorrection(gradient, &mut gamma),
            "GdipGetPathGradientGammaCorrection",
        );
        assert_ne!(gamma, 0);
        ok(
            gp::GdipSetPathGradientWrapMode(gradient, gp::WrapModeTileFlipX),
            "GdipSetPathGradientWrapMode",
        );
        let mut wrap = 0;
        ok(
            gp::GdipGetPathGradientWrapMode(gradient, &mut wrap),
            "GdipGetPathGradientWrapMode",
        );
        assert_eq!(wrap, gp::WrapModeTileFlipX);

        let mut rect = gp::RectF::default();
        ok(
            gp::GdipGetPathGradientRect(gradient, &mut rect),
            "GdipGetPathGradientRect",
        );
        let mut rect_i = gp::Rect::default();
        ok(
            gp::GdipGetPathGradientRectI(gradient, &mut rect_i),
            "GdipGetPathGradientRectI",
        );
        let empty = native::gdiplus::path();
        let get_path_status = gp::GdipGetPathGradientPath(gradient, empty);
        assert!(
            get_path_status == gp::Ok || get_path_status == gp::NotImplemented,
            "GdipGetPathGradientPath status {get_path_status}"
        );
        let set_path_status = gp::GdipSetPathGradientPath(gradient, f.path.0);
        assert!(
            set_path_status == gp::Ok || set_path_status == gp::NotImplemented,
            "GdipSetPathGradientPath status {set_path_status}"
        );
        gp::GdipDeletePath(empty);
        ok(
            gp::GdipGetPathGradientTransform(gradient, f.matrix.0),
            "GdipGetPathGradientTransform",
        );
        transform_surface!(
            gradient,
            f.matrix.0,
            GdipSetPathGradientTransform,
            GdipMultiplyPathGradientTransform,
            GdipScalePathGradientTransform,
            GdipRotatePathGradientTransform,
            GdipTranslatePathGradientTransform,
            GdipResetPathGradientTransform
        );
        gp::GdipDeleteBrush(gradient.cast());
    }
}

#[test]
fn gdiplus_pen_and_custom_cap_surface_executes() {
    let f = fixture();
    unsafe {
        let mut pen2 = ptr::null_mut();
        ok(
            gp::GdipCreatePen2(f.brush.0, 2.0, gp::UnitWorld, &mut pen2),
            "GdipCreatePen2",
        );
        let pen = pen2;
        let mut cloned_pen = ptr::null_mut();
        ok(gp::GdipClonePen(pen, &mut cloned_pen), "GdipClonePen");
        gp::GdipDeletePen(cloned_pen);

        ok(gp::GdipSetPenColor(pen, 0xff336699), "GdipSetPenColor");
        let mut color = 0;
        ok(gp::GdipGetPenColor(pen, &mut color), "GdipGetPenColor");
        assert_eq!(color, 0xff336699);
        ok(gp::GdipSetPenWidth(pen, 3.5), "GdipSetPenWidth");
        let mut width = 0.0;
        ok(gp::GdipGetPenWidth(pen, &mut width), "GdipGetPenWidth");
        assert_eq!(width, 3.5);
        ok(gp::GdipSetPenUnit(pen, gp::UnitPixel), "GdipSetPenUnit");
        let mut unit = 0;
        ok(gp::GdipGetPenUnit(pen, &mut unit), "GdipGetPenUnit");
        assert_eq!(unit, gp::UnitPixel);
        ok(
            gp::GdipSetPenDashStyle(pen, gp::DashStyleCustom),
            "GdipSetPenDashStyle",
        );
        let dash = [2.0f32, 1.0, 3.0, 1.0];
        ok(
            gp::GdipSetPenDashArray(pen, dash.as_ptr(), dash.len() as i32),
            "GdipSetPenDashArray",
        );
        let mut dash_count = 0;
        ok(
            gp::GdipGetPenDashCount(pen, &mut dash_count),
            "GdipGetPenDashCount",
        );
        assert_eq!(dash_count, dash.len() as i32);
        let mut got_dash = [0.0f32; 4];
        ok(
            gp::GdipGetPenDashArray(pen, got_dash.as_mut_ptr(), 4),
            "GdipGetPenDashArray",
        );
        ok(gp::GdipSetPenDashOffset(pen, 0.75), "GdipSetPenDashOffset");
        let mut offset = 0.0;
        ok(
            gp::GdipGetPenDashOffset(pen, &mut offset),
            "GdipGetPenDashOffset",
        );
        let mut dash_style = 0;
        ok(
            gp::GdipGetPenDashStyle(pen, &mut dash_style),
            "GdipGetPenDashStyle",
        );
        assert_eq!(dash_style, gp::DashStyleCustom);
        ok(
            gp::GdipSetPenDashCap197819(pen, gp::DashCapRound),
            "GdipSetPenDashCap197819",
        );
        let mut dash_cap = 0;
        ok(
            gp::GdipGetPenDashCap197819(pen, &mut dash_cap),
            "GdipGetPenDashCap197819",
        );
        assert_eq!(dash_cap, gp::DashCapRound);

        ok(
            gp::GdipSetPenLineCap197819(pen, gp::LineCapFlat, gp::LineCapSquare, gp::DashCapFlat),
            "GdipSetPenLineCap197819",
        );
        ok(
            gp::GdipSetPenStartCap(pen, gp::LineCapRound),
            "GdipSetPenStartCap",
        );
        ok(
            gp::GdipSetPenEndCap(pen, gp::LineCapTriangle),
            "GdipSetPenEndCap",
        );
        let mut start_cap = 0;
        let mut end_cap = 0;
        ok(
            gp::GdipGetPenStartCap(pen, &mut start_cap),
            "GdipGetPenStartCap",
        );
        ok(gp::GdipGetPenEndCap(pen, &mut end_cap), "GdipGetPenEndCap");
        assert_eq!(
            (start_cap, end_cap),
            (gp::LineCapRound, gp::LineCapTriangle)
        );
        ok(
            gp::GdipSetPenLineJoin(pen, gp::LineJoinRound),
            "GdipSetPenLineJoin",
        );
        let mut join = 0;
        ok(gp::GdipGetPenLineJoin(pen, &mut join), "GdipGetPenLineJoin");
        assert_eq!(join, gp::LineJoinRound);
        ok(gp::GdipSetPenMiterLimit(pen, 4.0), "GdipSetPenMiterLimit");
        let mut miter = 0.0;
        ok(
            gp::GdipGetPenMiterLimit(pen, &mut miter),
            "GdipGetPenMiterLimit",
        );
        ok(
            gp::GdipSetPenMode(pen, gp::PenAlignmentInset),
            "GdipSetPenMode",
        );
        let mut mode = 0;
        ok(gp::GdipGetPenMode(pen, &mut mode), "GdipGetPenMode");
        assert_eq!(mode, gp::PenAlignmentInset);
        let compound = [0.0f32, 0.4, 0.6, 1.0];
        ok(
            gp::GdipSetPenCompoundArray(f.pen.0, compound.as_ptr(), compound.len() as i32),
            "GdipSetPenCompoundArray",
        );
        let mut compound_count = 0;
        ok(
            gp::GdipGetPenCompoundCount(f.pen.0, &mut compound_count),
            "GdipGetPenCompoundCount",
        );
        assert_eq!(compound_count, compound.len() as i32);
        let mut got_compound = [0.0f32; 4];
        ok(
            gp::GdipGetPenCompoundArray(f.pen.0, got_compound.as_mut_ptr(), 4),
            "GdipGetPenCompoundArray",
        );
        let mut fill_type = 0;
        ok(
            gp::GdipGetPenFillType(pen, &mut fill_type),
            "GdipGetPenFillType",
        );
        ok(
            gp::GdipGetPenTransform(pen, f.matrix.0),
            "GdipGetPenTransform",
        );
        transform_surface!(
            pen,
            f.matrix.0,
            GdipSetPenTransform,
            GdipMultiplyPenTransform,
            GdipScalePenTransform,
            GdipRotatePenTransform,
            GdipTranslatePenTransform,
            GdipResetPenTransform
        );
        ok(
            gp::GdipSetPenBrushFill(pen, f.brush.0),
            "GdipSetPenBrushFill",
        );
        let mut pen_brush = ptr::null_mut();
        ok(
            gp::GdipGetPenBrushFill(pen, &mut pen_brush),
            "GdipGetPenBrushFill",
        );
        if !pen_brush.is_null() {
            gp::GdipDeleteBrush(pen_brush);
        }

        let mut arrow = ptr::null_mut();
        ok(
            gp::GdipCreateAdjustableArrowCap(4.0, 6.0, 1, &mut arrow),
            "GdipCreateAdjustableArrowCap",
        );
        ok(
            gp::GdipSetAdjustableArrowCapHeight(arrow, 5.0),
            "GdipSetAdjustableArrowCapHeight",
        );
        ok(
            gp::GdipSetAdjustableArrowCapWidth(arrow, 7.0),
            "GdipSetAdjustableArrowCapWidth",
        );
        ok(
            gp::GdipSetAdjustableArrowCapFillState(arrow, 0),
            "GdipSetAdjustableArrowCapFillState",
        );
        ok(
            gp::GdipSetAdjustableArrowCapMiddleInset(arrow, 1.5),
            "GdipSetAdjustableArrowCapMiddleInset",
        );
        let mut b = 0;
        let mut fv = 0.0;
        ok(
            gp::GdipGetAdjustableArrowCapHeight(arrow, &mut fv),
            "GdipGetAdjustableArrowCapHeight",
        );
        assert_eq!(fv, 5.0);
        ok(
            gp::GdipGetAdjustableArrowCapWidth(arrow, &mut fv),
            "GdipGetAdjustableArrowCapWidth",
        );
        assert_eq!(fv, 7.0);
        ok(
            gp::GdipGetAdjustableArrowCapFillState(arrow, &mut b),
            "GdipGetAdjustableArrowCapFillState",
        );
        assert_eq!(b, 0);
        ok(
            gp::GdipGetAdjustableArrowCapMiddleInset(arrow, &mut fv),
            "GdipGetAdjustableArrowCapMiddleInset",
        );
        assert_eq!(fv, 1.5);
        let mut cloned_cap = ptr::null_mut();
        ok(
            gp::GdipCloneCustomLineCap(arrow.cast(), &mut cloned_cap),
            "GdipCloneCustomLineCap",
        );
        gp::GdipDeleteCustomLineCap(cloned_cap);
        ok(
            gp::GdipSetPenCustomStartCap(pen, arrow.cast()),
            "GdipSetPenCustomStartCap",
        );
        ok(
            gp::GdipSetPenCustomEndCap(pen, arrow.cast()),
            "GdipSetPenCustomEndCap",
        );
        let mut got_start = ptr::null_mut();
        let mut got_end = ptr::null_mut();
        ok(
            gp::GdipGetPenCustomStartCap(pen, &mut got_start),
            "GdipGetPenCustomStartCap",
        );
        ok(
            gp::GdipGetPenCustomEndCap(pen, &mut got_end),
            "GdipGetPenCustomEndCap",
        );
        gp::GdipDeleteCustomLineCap(got_start);
        gp::GdipDeleteCustomLineCap(got_end);

        let fill_path = native::gdiplus::path();
        gp::GdipAddPathPolygon(fill_path, POINTS_F.as_ptr(), 3);
        let mut custom = ptr::null_mut();
        let fill_status = gp::GdipCreateCustomLineCap(
            fill_path,
            ptr::null_mut(),
            gp::LineCapRound,
            0.5,
            &mut custom,
        );
        assert_eq!(
            fill_status,
            gp::NotImplemented,
            "GdipCreateCustomLineCap fill-path status"
        );
        gp::GdipDeletePath(fill_path);
        let stroke_path = native::gdiplus::path();
        gp::GdipAddPathLine2(stroke_path, POINTS_F.as_ptr(), 3);
        ok(
            gp::GdipCreateCustomLineCap(
                ptr::null_mut(),
                stroke_path,
                gp::LineCapRound,
                0.5,
                &mut custom,
            ),
            "GdipCreateCustomLineCap",
        );
        gp::GdipDeletePath(stroke_path);
        assert!(!custom.is_null());
        ok(
            gp::GdipSetCustomLineCapBaseCap(custom, gp::LineCapSquare),
            "GdipSetCustomLineCapBaseCap",
        );
        ok(
            gp::GdipSetCustomLineCapBaseInset(custom, 1.0),
            "GdipSetCustomLineCapBaseInset",
        );
        ok(
            gp::GdipSetCustomLineCapStrokeCaps(custom, gp::LineCapRound, gp::LineCapTriangle),
            "GdipSetCustomLineCapStrokeCaps",
        );
        ok(
            gp::GdipSetCustomLineCapStrokeJoin(custom, gp::LineJoinBevel),
            "GdipSetCustomLineCapStrokeJoin",
        );
        ok(
            gp::GdipSetCustomLineCapWidthScale(custom, 1.25),
            "GdipSetCustomLineCapWidthScale",
        );
        let mut cap_type = 0;
        ok(
            gp::GdipGetCustomLineCapType(custom, &mut cap_type),
            "GdipGetCustomLineCapType",
        );
        assert_eq!(cap_type, gp::CustomLineCapTypeDefault);
        let mut base_cap = 0;
        ok(
            gp::GdipGetCustomLineCapBaseCap(custom, &mut base_cap),
            "GdipGetCustomLineCapBaseCap",
        );
        assert_eq!(base_cap, gp::LineCapSquare);
        let mut inset = 0.0;
        ok(
            gp::GdipGetCustomLineCapBaseInset(custom, &mut inset),
            "GdipGetCustomLineCapBaseInset",
        );
        let mut sc = 0;
        let mut ec = 0;
        ok(
            gp::GdipGetCustomLineCapStrokeCaps(custom, &mut sc, &mut ec),
            "GdipGetCustomLineCapStrokeCaps",
        );
        assert_eq!((sc, ec), (gp::LineCapRound, gp::LineCapTriangle));
        let mut stroke_join = 0;
        ok(
            gp::GdipGetCustomLineCapStrokeJoin(custom, &mut stroke_join),
            "GdipGetCustomLineCapStrokeJoin",
        );
        assert_eq!(stroke_join, gp::LineJoinBevel);
        let mut scale = 0.0;
        ok(
            gp::GdipGetCustomLineCapWidthScale(custom, &mut scale),
            "GdipGetCustomLineCapWidthScale",
        );
        assert_eq!(scale, 1.25);
        gp::GdipDeleteCustomLineCap(custom);
        gp::GdipDeleteCustomLineCap(arrow.cast());
        gp::GdipDeletePen(pen);
    }
}

#[cfg(target_arch = "x86")]
#[test]
fn pen_transform_status_and_elements() {
    use native::gdiplus::{Matrix, Pen, matrix, pen, startup};

    assert!(startup());
    unsafe {
        let p = Pen(pen(0xff123456, 3.0));
        let base = Matrix(matrix());
        let arg = Matrix(matrix());
        let out = Matrix(matrix());
        let original = [2., 1., -1., 3., 5., -7.];
        ok(
            gp::GdipSetMatrixElements(base.0, 2., 1., -1., 3., 5., -7.),
            "base",
        );
        ok(
            gp::GdipSetMatrixElements(arg.0, 1., -2., 3., 1., 7., 11.),
            "arg",
        );

        macro_rules! check {
            ($call:expr, $status:expr, $expected:expr) => {{
                ok(gp::GdipSetPenTransform(p.0, base.0), "restore");
                assert_eq!($call, $status, "{}", stringify!($call));
                ok(
                    gp::GdipSetMatrixElements(out.0, 11., 12., 13., 14., 15., 16.),
                    "sentinel",
                );
                ok(gp::GdipGetPenTransform(p.0, out.0), "get");
                let mut got = [0.0f32; 6];
                ok(
                    gp::GdipGetMatrixElements(out.0, got.as_mut_ptr()),
                    "elements",
                );
                assert_eq!(
                    // Appending a zero x scale produces negative zero in m21.
                    got.map(f32::to_bits),
                    $expected.map(f32::to_bits),
                    "{}",
                    stringify!($call)
                );
            }};
        }

        check!(
            gp::GdipMultiplyPenTransform(p.0, arg.0, gp::MatrixOrderPrepend),
            gp::Ok,
            [4., -5., 5., 6., 8., 33.]
        );
        for order in [gp::MatrixOrderAppend, 2] {
            check!(
                gp::GdipMultiplyPenTransform(p.0, arg.0, order),
                gp::Ok,
                [5., -3., 8., 5., -9., -6.]
            );
        }
        check!(
            gp::GdipMultiplyPenTransform(p.0, ptr::null_mut(), 0),
            gp::Ok,
            original
        );
        check!(
            gp::GdipTranslatePenTransform(p.0, 7., -2., 2),
            gp::InvalidParameter,
            original
        );
        check!(
            gp::GdipScalePenTransform(p.0, -2., 3., 2),
            gp::InvalidParameter,
            original
        );
        check!(
            gp::GdipRotatePenTransform(p.0, 90., 2),
            gp::InvalidParameter,
            original
        );

        ok(
            gp::GdipSetMatrixElements(arg.0, 1., 2., 2., 4., 3., 4.),
            "singular",
        );
        check!(
            gp::GdipSetPenTransform(p.0, arg.0),
            gp::InvalidParameter,
            original
        );
        check!(
            gp::GdipMultiplyPenTransform(p.0, arg.0, gp::MatrixOrderAppend),
            gp::InvalidParameter,
            original
        );
        check!(
            gp::GdipScalePenTransform(p.0, 0., 3., gp::MatrixOrderAppend),
            gp::Ok,
            [0., 3., -0., 9., 0., -21.]
        );
        check!(
            gp::GdipResetPenTransform(p.0),
            gp::Ok,
            [1., 0., 0., 1., 0., 0.]
        );
    }
}
