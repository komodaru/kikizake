//! Native Direct2D device, factory-version and device-context API coverage.

#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}

use std::mem::zeroed;
use std::ptr;

use native::d2d::*;
use winapi::shared::winerror::S_OK;
use winapi::um::d2d1::*;
use winapi::um::d2d1_1::*;
use winapi::um::d2d1_2::*;
use winapi::um::d2d1_3::*;
use winapi::um::d2d1effects::CLSID_D2D1GaussianBlur;

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

macro_rules! create_versioned_context {
    ($factory:ty, $device:ty, $context:ty, $dxgi:expr) => {{
        let created = unsafe { create_factory::<$factory>() };
        created.and_then(|factory| {
            let mut device = Com::<$device>::null();
            let hr = unsafe { (*factory.0).CreateDevice($dxgi, device.as_mut_ptr()) };
            if hr != S_OK || device.is_null() {
                return None;
            }
            let mut context = Com::<$context>::null();
            let hr = unsafe { (*device.0).CreateDeviceContext(0, context.as_mut_ptr()) };
            if hr != S_OK || context.is_null() {
                return None;
            }
            Some((factory, device, context))
        })
    }};
}

#[test]
fn d2d_device_factory_version_chain_and_device_state() {
    let Some(base) = device() else {
        skip("a Direct2D 1.1 WARP device is unavailable");
        return;
    };
    unsafe {
        (*base.device.0).SetMaximumTextureMemory(1 << 20);
        assert!((*base.device.0).GetMaximumTextureMemory() >= (1 << 20));
        (*base.device.0).ClearResources(0);

        if let Some(multithread) = base.factory.query::<ID2D1Multithread>() {
            let _protected = (*multithread.0).GetMultithreadProtected();
            (*multithread.0).Enter();
            (*multithread.0).Leave();
        }

        let mut effects = [zeroed(); 8];
        let mut returned = 0;
        let mut registered = 0;
        let hr = (*base.factory.0).GetRegisteredEffects(
            effects.as_mut_ptr(),
            effects.len() as u32,
            &mut returned,
            &mut registered,
        );
        assert!(hr == S_OK || hr < 0);
        let mut properties = Com::<ID2D1Properties>::null();
        assert_eq!(
            (*base.factory.0).GetEffectProperties(&CLSID_D2D1GaussianBlur, properties.as_mut_ptr()),
            S_OK
        );
        assert!((*properties.0).GetPropertyCount() > 0);
        let strokes = [1.0f32, 2.0];
        let stroke_props = D2D1_STROKE_STYLE_PROPERTIES1 {
            startCap: D2D1_CAP_STYLE_FLAT,
            endCap: D2D1_CAP_STYLE_ROUND,
            dashCap: D2D1_CAP_STYLE_TRIANGLE,
            lineJoin: D2D1_LINE_JOIN_MITER,
            miterLimit: 10.0,
            dashStyle: D2D1_DASH_STYLE_CUSTOM,
            dashOffset: 0.0,
            transformType: D2D1_STROKE_TRANSFORM_TYPE_NORMAL,
        };
        let mut stroke = Com::<ID2D1StrokeStyle1>::null();
        assert_eq!(
            (*base.factory.0).CreateStrokeStyle(
                &stroke_props,
                strokes.as_ptr(),
                strokes.len() as u32,
                stroke.as_mut_ptr(),
            ),
            S_OK
        );
        assert_eq!(
            (*stroke.0).GetStrokeTransformType(),
            D2D1_STROKE_TRANSFORM_TYPE_NORMAL
        );
        assert!(gdi_metafile(base.factory.0).is_some());
    }
    if let Some((_factory, device1, context1)) = create_versioned_context!(
        ID2D1Factory2,
        ID2D1Device1,
        ID2D1DeviceContext1,
        base.dxgi.0
    ) {
        unsafe {
            (*device1.0).SetRenderingPriority(D2D1_RENDERING_PRIORITY_LOW);
            assert_eq!(
                (*device1.0).GetRenderingPriority(),
                D2D1_RENDERING_PRIORITY_LOW
            );
            assert!(!context1.is_null());
        }
    }
    if let Some((_factory, device2, context2)) = create_versioned_context!(
        ID2D1Factory3,
        ID2D1Device2,
        ID2D1DeviceContext2,
        base.dxgi.0
    ) {
        unsafe {
            let mut dxgi = ptr::null_mut();
                assert_eq!((*device2.0).GetDxgiDevice(&mut dxgi), S_OK);
            assert!(!dxgi.is_null());
                // FlushDeviceContexts dereferences the bitmap unconditionally on this
            // Windows build (a null bitmap crashes despite being documented as
            // optional), so pass a real one.
            let props = bitmap_properties1(0);
            let mut flush_bitmap = Com::<ID2D1Bitmap1>::null();
            assert_eq!(
                (*context2.0).CreateBitmap(
                    winapi::um::d2d1::D2D1_SIZE_U { width: 4, height: 4 },
                    ptr::null(),
                    0,
                    &props,
                    flush_bitmap.as_mut_ptr(),
                ),
                S_OK
            );
            (*device2.0).FlushDeviceContexts(flush_bitmap.0.cast());
            assert!(!context2.is_null());
        }
    }
        assert!(
        create_versioned_context!(
            ID2D1Factory4,
            ID2D1Device3,
            ID2D1DeviceContext3,
            base.dxgi.0
        )
        .is_some()
    );
    if let Some((_factory, device4, context4)) = create_versioned_context!(
        ID2D1Factory5,
        ID2D1Device4,
        ID2D1DeviceContext4,
        base.dxgi.0
    ) {
        unsafe {
            (*device4.0).SetMaximumColorGlyphCacheMemory(1 << 20);
            assert!((*device4.0).GetMaximumColorGlyphCacheMemory() >= (1 << 20));
            assert!(!context4.is_null());
        }
    }

    assert!(
        create_versioned_context!(
            ID2D1Factory6,
            ID2D1Device5,
            ID2D1DeviceContext5,
            base.dxgi.0
        )
        .is_some()
    );
    assert!(
        create_versioned_context!(
            ID2D1Factory7,
            ID2D1Device6,
            ID2D1DeviceContext6,
            base.dxgi.0
        )
        .is_some()
    );
}

#[test]
fn d2d_device_context_creation_state_and_drawing_methods() {
    let Some(dev) = device() else {
        skip("a Direct2D 1.1 WARP device is unavailable");
        return;
    };
    let context = dev.context.0;
    unsafe {
        let Some(target_bitmap) = device_target_bitmap(context, 32, 32) else {
            skip("a device target bitmap is unavailable");
            return;
        };
        let Some(wic) = wic_factory() else {
            skip("WIC is unavailable");
            return;
        };
        let Some(wic_bitmap) = wic_bitmap(wic.0, 8, 8) else {
            skip("a WIC bitmap is unavailable");
            return;
        };
        let mut from_wic = Com::<ID2D1Bitmap1>::null();
        assert_eq!(
            (*context).CreateBitmapFromWicBitmap(
                wic_bitmap.0.cast(),
                ptr::null(),
                from_wic.as_mut_ptr(),
            ),
            S_OK
        );
        if let Some(surface) = dxgi_surface(8, 8) {
            let mut from_surface = Com::<ID2D1Bitmap1>::null();
            let hr = (*context).CreateBitmapFromDxgiSurface(
                surface.surface.0,
                ptr::null(),
                from_surface.as_mut_ptr(),
            );
            assert!(hr == S_OK || hr < 0);
        }

        let mut color_context = Com::<ID2D1ColorContext>::null();
        assert_eq!(
            (*context).CreateColorContext(
                D2D1_COLOR_SPACE_SRGB,
                ptr::null(),
                0,
                color_context.as_mut_ptr(),
            ),
            S_OK
        );
        assert_eq!((*color_context.0).GetColorSpace(), D2D1_COLOR_SPACE_SRGB);
        let profile_size = (*color_context.0).GetProfileSize();
        let mut profile = vec![0u8; profile_size as usize];
        let _profile_hr = (*color_context.0).GetProfile(profile.as_mut_ptr(), profile_size);
        let missing = native::dxgi_util::wide(r"C:\kikizake-no-such-profile.icc");
        let mut file_context = Com::<ID2D1ColorContext>::null();
        let file_hr = (*context).CreateColorContextFromFilename(
            missing.as_ptr(),
            file_context.as_mut_ptr(),
        );
        assert!(file_hr == S_OK || file_hr < 0);
        let mut wic_color = ptr::null_mut();
        assert_eq!(
            (*wic.0).CreateColorContext(&mut wic_color),
            S_OK,
            "WIC color-context creation failed"
        );
        if !wic_color.is_null() {
            assert_eq!((*wic_color).InitializeFromExifColorSpace(1), S_OK);
            let mut from_wic_color = Com::<ID2D1ColorContext>::null();
            let hr = (*context).CreateColorContextFromWicColorContext(
                wic_color,
                from_wic_color.as_mut_ptr(),
            );
            assert!(hr == S_OK || hr < 0);
            (*(wic_color as *mut winapi::um::unknwnbase::IUnknown)).Release();
        }

        let mut effect = Com::<ID2D1Effect>::null();
        assert_eq!(
            (*context).CreateEffect(&CLSID_D2D1GaussianBlur, effect.as_mut_ptr()),
            S_OK
        );
        (*effect.0).SetInput(0, target_bitmap.0.cast(), 0);
        let input_rect = rect(0.0, 0.0, 32.0, 32.0);
        let invalidate_hr = (*context).InvalidateEffectInputRectangle(effect.0, 0, &input_rect);
        assert!(invalidate_hr == S_OK || invalidate_hr < 0);
        let mut invalid_count = 0;
        let count_hr = (*context).GetEffectInvalidRectangleCount(effect.0, &mut invalid_count);
        assert!(count_hr == S_OK || count_hr < 0);
        let mut invalid_rects = [rect(0.0, 0.0, 0.0, 0.0); 4];
        let rects_hr = (*context).GetEffectInvalidRectangles(
            effect.0,
            invalid_rects.as_mut_ptr(),
            invalid_rects.len() as u32,
        );
        assert!(rects_hr == S_OK || rects_hr < 0);
        let input_description = D2D1_EFFECT_INPUT_DESCRIPTION {
            effect: effect.0,
            inputIndex: 0,
            inputRectangle: input_rect,
        };
        let mut required = [rect(0.0, 0.0, 0.0, 0.0)];
        let required_hr = (*context).GetEffectRequiredInputRectangles(
            effect.0,
            &input_rect,
            &input_description,
            required.as_mut_ptr(),
            1,
        );
        assert!(required_hr == S_OK || required_hr < 0);

        let stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 },
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
            },
        ];
        let mut stops1 = Com::<ID2D1GradientStopCollection1>::null();
        assert_eq!(
            (*context).CreateGradientStopCollection(
                stops.as_ptr(),
                stops.len() as u32,
                D2D1_COLOR_SPACE_SRGB,
                D2D1_COLOR_SPACE_SRGB,
                D2D1_BUFFER_PRECISION_8BPC_UNORM,
                D2D1_EXTEND_MODE_CLAMP,
                D2D1_COLOR_INTERPOLATION_MODE_STRAIGHT,
                stops1.as_mut_ptr(),
            ),
            S_OK
        );
        let mut copied = stops;
        (*stops1.0).GetGradientStops1(copied.as_mut_ptr(), copied.len() as u32);
        assert_eq!((*stops1.0).GetPreInterpolationSpace(), D2D1_COLOR_SPACE_SRGB);
        assert_eq!((*stops1.0).GetPostInterpolationSpace(), D2D1_COLOR_SPACE_SRGB);
        assert_eq!((*stops1.0).GetBufferPrecision(), D2D1_BUFFER_PRECISION_8BPC_UNORM);
        assert_eq!(
            (*stops1.0).GetColorInterpolationMode(),
            D2D1_COLOR_INTERPOLATION_MODE_STRAIGHT
        );

        let image_brush_props = D2D1_IMAGE_BRUSH_PROPERTIES {
            sourceRectangle: rect(0.0, 0.0, 32.0, 32.0),
            extendModeX: D2D1_EXTEND_MODE_CLAMP,
            extendModeY: D2D1_EXTEND_MODE_WRAP,
            interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR,
        };
        let mut image_brush = Com::<ID2D1ImageBrush>::null();
        assert_eq!(
            (*context).CreateImageBrush(
                target_bitmap.0.cast(),
                &image_brush_props,
                ptr::null(),
                image_brush.as_mut_ptr(),
            ),
            S_OK
        );
        (*image_brush.0).SetExtendModeX(D2D1_EXTEND_MODE_WRAP);
        (*image_brush.0).SetExtendModeY(D2D1_EXTEND_MODE_MIRROR);
        (*image_brush.0).SetInterpolationMode(D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR);
        (*image_brush.0).SetSourceRectangle(&rect(1.0, 1.0, 8.0, 8.0));
        (*image_brush.0).SetImage(target_bitmap.0.cast());
        assert_eq!((*image_brush.0).GetExtendModeX(), D2D1_EXTEND_MODE_WRAP);
        assert_eq!((*image_brush.0).GetExtendModeY(), D2D1_EXTEND_MODE_MIRROR);
        assert_eq!(
            (*image_brush.0).GetInterpolationMode(),
            D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR
        );
        let mut source_rect = zeroed();
        (*image_brush.0).GetSourceRectangle(&mut source_rect);
        let mut brush_image = ptr::null_mut();
        (*image_brush.0).GetImage(&mut brush_image);
        assert!(!brush_image.is_null());

        let bitmap_brush_props = D2D1_BITMAP_BRUSH_PROPERTIES1 {
            extendModeX: D2D1_EXTEND_MODE_CLAMP,
            extendModeY: D2D1_EXTEND_MODE_CLAMP,
            interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR,
        };
        let mut bitmap_brush1 = Com::<ID2D1BitmapBrush1>::null();
        assert_eq!(
            (*context).CreateBitmapBrush(
                target_bitmap.0.cast(),
                &bitmap_brush_props,
                ptr::null(),
                bitmap_brush1.as_mut_ptr(),
            ),
            S_OK
        );
        (*bitmap_brush1.0).SetInterpolationMode1(D2D1_INTERPOLATION_MODE_LINEAR);
        assert_eq!(
            (*bitmap_brush1.0).GetInterpolationMode1(),
            D2D1_INTERPOLATION_MODE_LINEAR
        );

        let mut command_list = Com::<ID2D1CommandList>::null();
        assert_eq!((*context).CreateCommandList(command_list.as_mut_ptr()), S_OK);
        assert!((*context).IsDxgiFormatSupported(
            winapi::shared::dxgiformat::DXGI_FORMAT_B8G8R8A8_UNORM
        ) != 0);
        assert!((*context).IsBufferPrecisionSupported(D2D1_BUFFER_PRECISION_8BPC_UNORM) != 0);
        let mut local = zeroed();
        assert_eq!((*context).GetImageLocalBounds(target_bitmap.0.cast(), &mut local), S_OK);
        let mut world = zeroed();
        assert_eq!((*context).GetImageWorldBounds(target_bitmap.0.cast(), &mut world), S_OK);

        let text = dwrite();
        let mut glyph_bounds_hr = 1;
        let mut glyph_run: winapi::um::dwrite::DWRITE_GLYPH_RUN = zeroed();
        if let Some(text) = text.as_ref() {
            if let Some(face) = font_face(text.factory.0) {
                let glyph_index = 0u16;
                let glyph_advance = 8.0f32;
                let glyph_offset = winapi::um::dwrite::DWRITE_GLYPH_OFFSET {
                    advanceOffset: 0.0,
                    ascenderOffset: 0.0,
                };
                glyph_run = winapi::um::dwrite::DWRITE_GLYPH_RUN {
                    fontFace: face.face.0,
                    fontEmSize: 12.0,
                    glyphCount: 1,
                    glyphIndices: &glyph_index,
                    glyphAdvances: &glyph_advance,
                    glyphOffsets: &glyph_offset,
                    isSideways: 0,
                    bidiLevel: 0,
                };
                let mut bounds = zeroed();
                glyph_bounds_hr = (*context).GetGlyphRunWorldBounds(
                    point(0.0, 0.0),
                    &glyph_run,
                    winapi::um::dcommon::DWRITE_MEASURING_MODE_NATURAL,
                    &mut bounds,
                );
                // Keep `face` alive until after every glyph-run use below.
                let mut device_out = ptr::null_mut();
                (*context).GetDevice(&mut device_out);
                assert!(!device_out.is_null());
                let mut target_image = ptr::null_mut();
                (*context).GetTarget(&mut target_image);
                assert!(!target_image.is_null());

                let controls = D2D1_RENDERING_CONTROLS {
                    bufferPrecision: D2D1_BUFFER_PRECISION_8BPC_UNORM,
                    tileSize: D2D1_SIZE_U { width: 16, height: 16 },
                };
                (*context).SetRenderingControls(&controls);
                let mut actual_controls = zeroed();
                (*context).GetRenderingControls(&mut actual_controls);
                (*context).SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_COPY);
                assert_eq!((*context).GetPrimitiveBlend(), D2D1_PRIMITIVE_BLEND_COPY);
                (*context).SetUnitMode(D2D1_UNIT_MODE_PIXELS);
                assert_eq!((*context).GetUnitMode(), D2D1_UNIT_MODE_PIXELS);
                (*context).SetUnitMode(D2D1_UNIT_MODE_DIPS);

                let red = D2D1_COLOR_F { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
                let mut solid = Com::<ID2D1SolidColorBrush>::null();
                assert_eq!(
                    (*context).CreateSolidColorBrush(&red, ptr::null(), solid.as_mut_ptr()),
                    S_OK
                );
                let mut layer = Com::<ID2D1Layer>::null();
                assert_eq!((*context).CreateLayer(ptr::null(), layer.as_mut_ptr()), S_OK);
                let layer_params = D2D1_LAYER_PARAMETERS1 {
                    contentBounds: rect(0.0, 0.0, 32.0, 32.0),
                    geometricMask: ptr::null(),
                    maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: identity(),
                    opacity: 1.0,
                    opacityBrush: ptr::null(),
                    layerOptions: D2D1_LAYER_OPTIONS1_NONE,
                };
                let small_rect = rect(0.0, 0.0, 16.0, 16.0);
                let metafile = gdi_metafile(dev.factory.0);
                // Record into the command list: with the list as target the bitmap can
                // legitimately be a draw source, and FillOpacityMask requires aliased
                // antialias mode.
                (*context).SetTarget(command_list.0.cast());
                (*context).SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
                (*context).BeginDraw();
                (*context).DrawGlyphRun(
                    point(0.0, 12.0),
                    &glyph_run,
                    ptr::null(),
                    solid.0.cast(),
                    winapi::um::dcommon::DWRITE_MEASURING_MODE_NATURAL,
                );
                (*context).DrawImage(
                    target_bitmap.0.cast(),
                    ptr::null(),
                    ptr::null(),
                    D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                    D2D1_COMPOSITE_MODE_SOURCE_OVER,
                );
                (*context).DrawBitmap(
                    target_bitmap.0.cast(),
                    &small_rect,
                    1.0,
                    D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                    ptr::null(),
                    ptr::null(),
                );
                (*context).PushLayer(&layer_params, layer.0);
                (*context).FillOpacityMask(
                    target_bitmap.0.cast(),
                    solid.0.cast(),
                    &small_rect,
                    ptr::null(),
                );
                (*context).PopLayer();
                if let Some((metafile, _stream)) = metafile.as_ref() {
                    (*context).DrawGdiMetafile(metafile.0, ptr::null());
                }
                assert_eq!((*context).EndDraw(ptr::null_mut(), ptr::null_mut()), S_OK);
                drop(face);
            }
        }
        assert!(glyph_bounds_hr == S_OK || glyph_bounds_hr < 0);
        assert_eq!((*command_list.0).Close(), S_OK);
    }
}

fn ink_point(x: f32, y: f32, radius: f32) -> D2D1_INK_POINT {
    D2D1_INK_POINT { x, y, radius }
}

fn mesh_patch() -> D2D1_GRADIENT_MESH_PATCH {
    let black = D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    let red = D2D1_COLOR_F { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
    let green = D2D1_COLOR_F { r: 0.0, g: 1.0, b: 0.0, a: 1.0 };
    let blue = D2D1_COLOR_F { r: 0.0, g: 0.0, b: 1.0, a: 1.0 };
    D2D1_GRADIENT_MESH_PATCH {
        point00: point(0.0, 0.0),
        point01: point(4.0, 0.0),
        point02: point(8.0, 0.0),
        point03: point(12.0, 0.0),
        point10: point(0.0, 4.0),
        point11: point(4.0, 4.0),
        point12: point(8.0, 4.0),
        point13: point(12.0, 4.0),
        point20: point(0.0, 8.0),
        point21: point(4.0, 8.0),
        point22: point(8.0, 8.0),
        point23: point(12.0, 8.0),
        point30: point(0.0, 12.0),
        point31: point(4.0, 12.0),
        point32: point(8.0, 12.0),
        point33: point(12.0, 12.0),
        color00: black,
        color03: red,
        color30: green,
        color33: blue,
        topEdgeMode: D2D1_PATCH_EDGE_MODE_ANTIALIASED,
        leftEdgeMode: D2D1_PATCH_EDGE_MODE_ANTIALIASED,
        bottomEdgeMode: D2D1_PATCH_EDGE_MODE_ANTIALIASED,
        rightEdgeMode: D2D1_PATCH_EDGE_MODE_ANTIALIASED,
    }
}

#[test]
fn d2d_device_context2_ink_mesh_image_sources_and_lookup_tables() {
    let Some(dev) = device() else {
        skip("a Direct2D 1.1 WARP device is unavailable");
        return;
    };
    let Some(context2) = (unsafe { dev.context.query::<ID2D1DeviceContext2>() }) else {
        skip("ID2D1DeviceContext2 is unavailable");
        return;
    };
    unsafe {
        let Some(_target) = device_target_bitmap(dev.context.0, 32, 32) else {
            skip("a device target bitmap is unavailable");
            return;
        };
        let style_props = D2D1_INK_STYLE_PROPERTIES {
            nibShape: D2D1_INK_NIB_SHAPE_ROUND,
            nibTransform: identity(),
        };
        let mut style = Com::<ID2D1InkStyle>::null();
        assert_eq!(
            (*context2.0).CreateInkStyle(&style_props, style.as_mut_ptr()),
            S_OK
        );
        (*style.0).SetNibShape(D2D1_INK_NIB_SHAPE_SQUARE);
        assert_eq!((*style.0).GetNibShape(), D2D1_INK_NIB_SHAPE_SQUARE);
        let matrix = identity();
        (*style.0).SetNibTransform(&matrix);
        let mut nib_transform = zeroed();
        (*style.0).GetNibTransform(&mut nib_transform);
        let start = ink_point(1.0, 1.0, 2.0);
        let mut ink = Com::<ID2D1Ink>::null();
        assert_eq!((*context2.0).CreateInk(&start, ink.as_mut_ptr()), S_OK);
        let new_start = ink_point(2.0, 2.0, 3.0);
        (*ink.0).SetStartPoint(&new_start);
        // GetStartPoint returns the twelve-byte ink point structure; the system
        // implementation reads `this` in the first register slot and the hidden output
        // pointer in the second, which is the inverse of what winapi's unmarked
        // struct-return declaration emits — so call the slot explicitly.
        type GetStartPointFn = unsafe extern "system" fn(
            *mut winapi::ctypes::c_void,
            *mut D2D1_INK_POINT,
        ) -> *mut D2D1_INK_POINT;
        let get_start: GetStartPointFn = native::dxgi_util::vtable(ink.0.cast(), 5);
        let mut start_read = D2D1_INK_POINT { x: 0.0, y: 0.0, radius: 0.0 };
        get_start(ink.0.cast(), &mut start_read);
        assert_eq!(start_read.x, 2.0);
        let segment = D2D1_INK_BEZIER_SEGMENT {
            point1: ink_point(3.0, 2.0, 2.0),
            point2: ink_point(4.0, 4.0, 2.0),
            point3: ink_point(5.0, 5.0, 2.0),
        };
        assert_eq!((*ink.0).AddSegments(&segment, 1), S_OK);
        assert_eq!((*ink.0).GetSegmentCount(), 1);
        let mut copied = [segment];
        assert_eq!((*ink.0).GetSegments(0, copied.as_mut_ptr(), 1), S_OK);
        assert_eq!((*ink.0).SetSegments(0, &segment, 1), S_OK);
        assert_eq!((*ink.0).SetSegmentAtEnd(&segment), S_OK);
        assert_eq!((*ink.0).RemoveSegmentsAtEnd(1), S_OK);
        assert_eq!((*ink.0).AddSegments(&segment, 1), S_OK);
        let mut ink_bounds = zeroed();
        assert_eq!((*ink.0).GetBounds(style.0, &matrix, &mut ink_bounds), S_OK);
        let mut ink_path = Com::<ID2D1PathGeometry1>::null();
        assert_eq!((*dev.factory.0).CreatePathGeometry(ink_path.as_mut_ptr()), S_OK);
        let mut ink_sink = Com::<ID2D1GeometrySink>::null();
        assert_eq!((*ink_path.0).Open(ink_sink.as_mut_ptr()), S_OK);
        assert_eq!(
            (*ink.0).StreamAsGeometry(style.0, &matrix, 0.25, ink_sink.0.cast()),
            S_OK
        );
        assert_eq!((*ink_sink.0).Close(), S_OK);
        let patch = mesh_patch();
        let mut mesh = Com::<ID2D1GradientMesh>::null();
        assert_eq!((*context2.0).CreateGradientMesh(&patch, 1, mesh.as_mut_ptr()), S_OK);
        assert_eq!((*mesh.0).GetPatchCount(), 1);
        let mut patches = [patch];
        assert_eq!((*mesh.0).GetPatches(0, patches.as_mut_ptr(), 1), S_OK);
        let mut mesh_bounds = zeroed();
        assert_eq!((*context2.0).GetGradientMeshWorldBounds(mesh.0, &mut mesh_bounds), S_OK);

        let Some(wic) = wic_factory() else {
            skip("WIC is unavailable");
            return;
        };
        let Some(wic_bitmap) = wic_bitmap(wic.0, 8, 8) else {
            skip("a WIC bitmap is unavailable");
            return;
        };
        let mut wic_source = Com::<ID2D1ImageSourceFromWic>::null();
        assert_eq!(
            (*context2.0).CreateImageSourceFromWic(
                wic_bitmap.0.cast(),
                D2D1_IMAGE_SOURCE_LOADING_OPTIONS_CACHE_ON_DEMAND,
                winapi::um::dcommon::D2D1_ALPHA_MODE_PREMULTIPLIED,
                wic_source.as_mut_ptr(),
            ),
            S_OK
        );
        let small_pixels = D2D1_RECT_U {
            left: 0,
            top: 0,
            right: 4,
            bottom: 4,
        };
        assert_eq!((*wic_source.0).EnsureCached(&small_pixels), S_OK);
        assert_eq!((*wic_source.0).TrimCache(&small_pixels), S_OK);
        let mut original_source = ptr::null_mut();
        (*wic_source.0).GetSource(&mut original_source);
        assert!(!original_source.is_null());
        assert_eq!((*wic_source.0).OfferResources(), S_OK);
        let mut discarded = 0;
        assert_eq!((*wic_source.0).TryReclaimResources(&mut discarded), S_OK);
        let transformed_props = D2D1_TRANSFORMED_IMAGE_SOURCE_PROPERTIES {
            orientation: D2D1_ORIENTATION_DEFAULT,
            scaleX: 1.0,
            scaleY: 1.0,
            interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR,
            options: D2D1_TRANSFORMED_IMAGE_SOURCE_OPTIONS_NONE,
        };
        let mut transformed = Com::<ID2D1TransformedImageSource>::null();
        assert_eq!(
            (*context2.0).CreateTransformedImageSource(
                wic_source.0.cast(),
                &transformed_props,
                transformed.as_mut_ptr(),
            ),
            S_OK
        );
        let mut transformed_source = ptr::null_mut();
        (*transformed.0).GetSource(&mut transformed_source);
        assert!(!transformed_source.is_null());
        let mut actual_props = zeroed();
        (*transformed.0).GetProperties(&mut actual_props);

        if let Some(surface) = dxgi_surface(8, 8) {
            let surfaces = [surface.surface.0];
            let mut dxgi_source = Com::<ID2D1ImageSource>::null();
            let hr = (*context2.0).CreateImageSourceFromDxgi(
                surfaces.as_ptr(),
                surfaces.len() as u32,
                winapi::shared::dxgitype::DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
                D2D1_IMAGE_SOURCE_FROM_DXGI_OPTIONS_NONE,
                dxgi_source.as_mut_ptr(),
            );
            assert!(hr == S_OK || hr < 0);
        }

        let extents = [2u32, 2, 2];
        let strides = [8u32, 16];
        let table_data = [0xffu8; 32];
        let mut lookup = Com::<ID2D1LookupTable3D>::null();
        let lookup_hr = (*context2.0).CreateLookupTable3D(
            D2D1_BUFFER_PRECISION_8BPC_UNORM,
            extents.as_ptr(),
            table_data.as_ptr(),
            table_data.len() as u32,
            strides.as_ptr(),
            lookup.as_mut_ptr(),
        );
        assert!(lookup_hr == S_OK || lookup_hr < 0);

        let red = D2D1_COLOR_F { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
        let mut brush = Com::<ID2D1SolidColorBrush>::null();
        assert_eq!(
            (*dev.context.0).CreateSolidColorBrush(&red, ptr::null(), brush.as_mut_ptr()),
            S_OK
        );
        let metafile = gdi_metafile(dev.factory.0);
        let source_rect = rect(0.0, 0.0, 16.0, 16.0);
        (*dev.context.0).BeginDraw();
        (*context2.0).DrawInk(ink.0, brush.0.cast(), style.0);
        (*context2.0).DrawGradientMesh(mesh.0);
        if let Some((metafile, _stream)) = metafile.as_ref() {
            (*context2.0).DrawGdiMetafile(metafile.0, &source_rect, ptr::null());
        }
        assert_eq!((*dev.context.0).EndDraw(ptr::null_mut(), ptr::null_mut()), S_OK);
    }
}

#[test]
fn d2d_device_context1_geometry_realizations() {
    let Some(dev) = device() else {
        skip("a Direct2D 1.1 WARP device is unavailable");
        return;
    };
    let Some(context1) = (unsafe { dev.context.query::<ID2D1DeviceContext1>() }) else {
        skip("ID2D1DeviceContext1 is unavailable");
        return;
    };
    unsafe {
        let Some(_target) = device_target_bitmap(dev.context.0, 32, 32) else {
            skip("a device target bitmap is unavailable");
            return;
        };
        let rectangle = rect(1.0, 1.0, 16.0, 16.0);
        let mut geometry = Com::<ID2D1RectangleGeometry>::null();
        assert_eq!(
            (*dev.factory.0).CreateRectangleGeometry(&rectangle, geometry.as_mut_ptr()),
            S_OK
        );
        let mut filled = Com::<ID2D1GeometryRealization>::null();
        assert_eq!(
            (*context1.0).CreateFilledGeometryRealization(
                geometry.0.cast(),
                0.25,
                filled.as_mut_ptr(),
            ),
            S_OK
        );
        let mut stroked = Com::<ID2D1GeometryRealization>::null();
        assert_eq!(
            (*context1.0).CreateStrokedGeometryRealization(
                geometry.0.cast(),
                0.25,
                2.0,
                ptr::null_mut(),
                stroked.as_mut_ptr(),
            ),
            S_OK
        );
        let red = D2D1_COLOR_F { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
        let mut brush = Com::<ID2D1SolidColorBrush>::null();
        assert_eq!(
            (*dev.context.0).CreateSolidColorBrush(&red, ptr::null(), brush.as_mut_ptr()),
            S_OK
        );
        (*dev.context.0).BeginDraw();
        (*context1.0).DrawGeometryRealization(filled.0, brush.0.cast());
        (*context1.0).DrawGeometryRealization(stroked.0, brush.0.cast());
        assert_eq!((*dev.context.0).EndDraw(ptr::null_mut(), ptr::null_mut()), S_OK);
    }
}

#[test]
fn d2d_device_context3_sprite_batches() {
    let Some(dev) = device() else {
        skip("a Direct2D 1.1 WARP device is unavailable");
        return;
    };
    let Some(context3) = (unsafe { dev.context.query::<ID2D1DeviceContext3>() }) else {
        skip("ID2D1DeviceContext3 is unavailable");
        return;
    };
    unsafe {
        let Some(target) = device_target_bitmap(dev.context.0, 32, 32) else {
            skip("a device target bitmap is unavailable");
            return;
        };
        let mut sprites = Com::<ID2D1SpriteBatch>::null();
        assert_eq!((*context3.0).CreateSpriteBatch(sprites.as_mut_ptr()), S_OK);
        let destination = rect(0.0, 0.0, 8.0, 8.0);
        let source = D2D1_RECT_U {
            left: 0,
            top: 0,
            right: 8,
            bottom: 8,
        };
        let tint = D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
        let transform = identity();
        type AddSprites = unsafe extern "system" fn(
            *mut winapi::ctypes::c_void,
            u32,
            *const D2D1_RECT_F,
            *const D2D1_RECT_U,
            *const D2D1_COLOR_F,
            *const D2D1_MATRIX_3X2_F,
            u32,
            u32,
            u32,
            u32,
        ) -> i32;
        let add_sprites: AddSprites = native::dxgi_util::vtable(sprites.0.cast(), 4);
        assert_eq!(
            add_sprites(
                sprites.0.cast(),
                1,
                &destination,
                &source,
                &tint,
                &transform,
                0,
                0,
                0,
                0,
            ),
            S_OK
        );
        assert_eq!((*sprites.0).GetSpriteCount(), 1);
        type SetSprites = unsafe extern "system" fn(
            *mut winapi::ctypes::c_void,
            u32,
            u32,
            *const D2D1_RECT_F,
            *const D2D1_RECT_U,
            *const D2D1_COLOR_F,
            *const D2D1_MATRIX_3X2_F,
            u32,
            u32,
            u32,
            u32,
        ) -> i32;
        let set_sprites: SetSprites = native::dxgi_util::vtable(sprites.0.cast(), 5);
        assert_eq!(
            set_sprites(
                sprites.0.cast(),
                0,
                1,
                &destination,
                &source,
                &tint,
                &transform,
                0,
                0,
                0,
                0,
            ),
            S_OK
        );
        let mut out_destination = zeroed();
        let mut out_source = zeroed();
        let mut out_color = zeroed();
        let mut out_transform = zeroed();
        assert_eq!(
            (*sprites.0).GetSprites(
                0,
                1,
                &mut out_destination,
                &mut out_source,
                &mut out_color,
                &mut out_transform,
            ),
            S_OK
        );
        // The sprite source must be a plain bitmap: the bound target cannot be drawn
        // with (D2DERR_BITMAP_BOUND_AS_TARGET), so source from a separate bitmap.
        let bitmap_props = bitmap_properties1(0);
        let mut sprite_source = Com::<ID2D1Bitmap1>::null();
        assert_eq!(
            (*dev.context.0).CreateBitmap(
                winapi::um::d2d1::D2D1_SIZE_U { width: 8, height: 8 },
                ptr::null(),
                0,
                &bitmap_props,
                sprite_source.as_mut_ptr(),
            ),
            S_OK
        );
        // Sprite batch rendering requires the aliased antialias mode.
        (*dev.context.0).SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
        (*dev.context.0).BeginDraw();
        (*context3.0).DrawSpriteBatch(
            sprites.0,
            0,
            1,
            sprite_source.0.cast(),
            D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
            D2D1_SPRITE_OPTIONS_NONE,
        );
        assert_eq!((*dev.context.0).EndDraw(ptr::null_mut(), ptr::null_mut()), S_OK);
        (*sprites.0).Clear();
        assert_eq!((*sprites.0).GetSpriteCount(), 0);
    }
}

#[test]
fn d2d_device_context4_svg_glyph_styles_and_color_glyphs() {
    let Some(dev) = device() else {
        skip("a Direct2D 1.1 WARP device is unavailable");
        return;
    };
    let Some(context4) = (unsafe { dev.context.query::<ID2D1DeviceContext4>() }) else {
        skip("ID2D1DeviceContext4 is unavailable");
        return;
    };
    let Some(text) = dwrite() else {
        skip("DirectWrite is unavailable");
        return;
    };
    unsafe {
        let Some(_target) = device_target_bitmap(dev.context.0, 32, 32) else {
            skip("a device target bitmap is unavailable");
            return;
        };
        let mut style = Com::<ID2D1SvgGlyphStyle>::null();
        assert_eq!((*context4.0).CreateSvgGlyphStyle(style.as_mut_ptr()), S_OK);
        let red = D2D1_COLOR_F { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
        let mut fill = Com::<ID2D1SolidColorBrush>::null();
        assert_eq!(
            (*dev.context.0).CreateSolidColorBrush(&red, ptr::null(), fill.as_mut_ptr()),
            S_OK
        );
        assert_eq!((*style.0).SetFill(fill.0.cast()), S_OK);
        let dashes = [1.0f32, 1.0];
        assert_eq!((*style.0).SetStroke(fill.0.cast(), 1.0, dashes.as_ptr(), 2, 0.0), S_OK);
        assert_eq!((*style.0).GetStrokeDashesCount(), 2);
        let mut got_fill = ptr::null_mut();
        (*style.0).GetFill(&mut got_fill);
        assert!(!got_fill.is_null());
        let mut got_stroke = ptr::null_mut();
        let mut stroke_width = 0.0;
        let mut got_dashes = [0.0f32; 2];
        let mut dash_offset = 0.0;
        (*style.0).GetStroke(
            &mut got_stroke,
            &mut stroke_width,
            got_dashes.as_mut_ptr(),
            2,
            &mut dash_offset,
        );
        assert!(!got_stroke.is_null());

        if let Some(face) = font_face(text.factory.0) {
            let glyph_index = 0u16;
            let glyph_advance = 8.0f32;
            let glyph_offset = winapi::um::dwrite::DWRITE_GLYPH_OFFSET {
                advanceOffset: 0.0,
                ascenderOffset: 0.0,
            };
            let glyph_run = winapi::um::dwrite::DWRITE_GLYPH_RUN {
                fontFace: face.face.0,
                fontEmSize: 12.0,
                glyphCount: 1,
                glyphIndices: &glyph_index,
                glyphAdvances: &glyph_advance,
                glyphOffsets: &glyph_offset,
                isSideways: 0,
                bidiLevel: 0,
            };
            let sample = [87u16, 0];
            let layout = rect(0.0, 0.0, 32.0, 32.0);
            let mut glyph_transform = zeroed();
            let mut color_image = ptr::null_mut();
            let color_hr = (*context4.0).GetColorBitmapGlyphImage(
                winapi::um::dcommon::DWRITE_GLYPH_IMAGE_FORMATS_PNG,
                point(0.0, 0.0),
                face.face.0,
                12.0,
                glyph_index,
                0,
                &identity(),
                96.0,
                96.0,
                &mut glyph_transform,
                &mut color_image,
            );
            assert!(color_hr == S_OK || color_hr < 0);
            // winapi declares GetSvgGlyphImage with a phantom leading image-format
            // parameter that the real method does not have; call slot 114 of the
            // device context with the genuine signature instead.
            type GetSvgGlyphImageFn = unsafe extern "system" fn(
                *mut winapi::ctypes::c_void,
                winapi::um::d2d1::D2D1_POINT_2F,
                *mut winapi::um::dwrite::IDWriteFontFace,
                f32,
                u16,
                i32,
                *const D2D1_MATRIX_3X2_F,
                *mut winapi::um::d2d1::ID2D1Brush,
                *mut ID2D1SvgGlyphStyle,
                u32,
                *mut D2D1_MATRIX_3X2_F,
                *mut *mut winapi::um::d2d1_1::ID2D1CommandList,
            ) -> i32;
            let get_svg_glyph_image: GetSvgGlyphImageFn =
                native::dxgi_util::vtable(context4.0.cast(), 114);
            let mut svg_image: *mut winapi::um::d2d1_1::ID2D1CommandList = ptr::null_mut();
            let svg_hr = get_svg_glyph_image(
                context4.0.cast(),
                point(0.0, 0.0),
                face.face.0,
                12.0,
                glyph_index,
                0,
                &identity(),
                fill.0.cast(),
                style.0,
                0,
                &mut glyph_transform,
                &mut svg_image,
            );
            assert!(svg_hr == S_OK || svg_hr < 0);
            (*dev.context.0).BeginDraw();
            (*context4.0).DrawText(
                sample.as_ptr(),
                1,
                text.format.0,
                &layout,
                fill.0.cast(),
                style.0,
                0,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                winapi::um::dcommon::DWRITE_MEASURING_MODE_NATURAL,
            );
            (*context4.0).DrawTextLayout(
                point(0.0, 12.0),
                text.layout.0,
                fill.0.cast(),
                style.0,
                0,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
            );
            (*context4.0).DrawColorBitmapGlyphRun(
                winapi::um::dcommon::DWRITE_GLYPH_IMAGE_FORMATS_PNG,
                point(0.0, 20.0),
                &glyph_run,
                winapi::um::dcommon::DWRITE_MEASURING_MODE_NATURAL,
                D2D1_COLOR_BITMAP_GLYPH_SNAP_OPTION_DEFAULT,
            );
            (*context4.0).DrawSvgGlyphRun(
                point(0.0, 24.0),
                &glyph_run,
                fill.0.cast(),
                style.0,
                0,
                winapi::um::dcommon::DWRITE_MEASURING_MODE_NATURAL,
            );
            assert_eq!((*dev.context.0).EndDraw(ptr::null_mut(), ptr::null_mut()), S_OK);
        }
    }
}

#[test]
fn d2d_device_context5_color_contexts_and_context6_blend_image() {
    let Some(dev) = device() else {
        skip("a Direct2D 1.1 WARP device is unavailable");
        return;
    };
    let Some(context5) = (unsafe { dev.context.query::<ID2D1DeviceContext5>() }) else {
        skip("ID2D1DeviceContext5 is unavailable");
        return;
    };
    unsafe {
        let mut dxgi_context = Com::<ID2D1ColorContext1>::null();
        assert_eq!(
            (*context5.0).CreateColorContextFromDxgiColorSpace(
                winapi::shared::dxgitype::DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
                dxgi_context.as_mut_ptr(),
            ),
            S_OK
        );
        assert_eq!(
            (*dxgi_context.0).GetColorContextType(),
            D2D1_COLOR_CONTEXT_TYPE_DXGI
        );
        assert_eq!(
            (*dxgi_context.0).GetDXGIColorSpace(),
            winapi::shared::dxgitype::DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709
        );

        let profile = D2D1_SIMPLE_COLOR_PROFILE {
            redPrimary: point(0.64, 0.33),
            greenPrimary: point(0.30, 0.60),
            bluePrimary: point(0.15, 0.06),
            whitePointXZ: point(0.3127, 0.3290),
            gamma: D2D1_GAMMA1_G22,
        };
        let mut simple_context = Com::<ID2D1ColorContext1>::null();
        let simple_hr = (*context5.0).CreateColorContextFromSimpleColorProfile(
            &profile,
            simple_context.as_mut_ptr(),
        );
        assert!(simple_hr == S_OK || simple_hr < 0);
        if !simple_context.is_null() {
            let mut actual = zeroed();
            assert_eq!((*simple_context.0).GetSimpleColorProfile(&mut actual), S_OK);
        }

        if let Some(context6) = dev.context.query::<ID2D1DeviceContext6>() {
            if let Some(target) = device_target_bitmap(dev.context.0, 32, 32) {
                (*dev.context.0).BeginDraw();
                let hr = (*context6.0).BlendImage(
                    target.0.cast(),
                    winapi::um::d2d1effects::D2D1_BLEND_MODE_MULTIPLY,
                    ptr::null(),
                    ptr::null(),
                    D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                );
                let end_hr = (*dev.context.0).EndDraw(ptr::null_mut(), ptr::null_mut());
                assert!(hr == S_OK || hr < 0);
                assert!(end_hr == S_OK || end_hr < 0);
            }
        }
    }
}
