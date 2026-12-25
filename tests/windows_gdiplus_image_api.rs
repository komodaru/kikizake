#![cfg(windows)]

mod native {
    pub mod gdiplus;
    pub mod printticket;
}

use std::ffi::c_void;
use std::ptr;

use native::gdiplus::{
    PIXEL_FORMAT_8BPP_INDEXED, PIXEL_FORMAT_32BPP_ARGB, PNG48, fixture, ok, wide,
};
use native::printticket::{Stream, stream_from_bytes};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi as gdi;
use windows_sys::Win32::Graphics::GdiPlus as gp;
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

#[link(name = "gdiplus")]
unsafe extern "system" {
    fn GdipCreateBitmapFromDirectDrawSurface(
        surface: *mut c_void,
        bitmap: *mut *mut gp::GpBitmap,
    ) -> gp::Status;
}

fn invoked(status: gp::Status, what: &str) {
    assert!(
        (0..=21).contains(&status),
        "{what} returned impossible status {status}"
    );
}

fn temp_png(name: &str) -> String {
    let path = std::env::temp_dir().join(format!(
        "kikizake-gdiplus-{}-{name}.png",
        std::process::id()
    ));
    std::fs::write(&path, PNG48).expect("write PNG fixture");
    path.to_string_lossy().into_owned()
}

unsafe fn dispose_image(image: *mut gp::GpImage) {
    if !image.is_null() {
        gp::GdipDisposeImage(image);
    }
}

unsafe fn pcwstr_text(mut p: windows_sys::core::PCWSTR) -> String {
    let mut units = Vec::new();
    if p.is_null() {
        return String::new();
    }
    while unsafe { *p } != 0 {
        units.push(unsafe { *p });
        p = unsafe { p.add(1) };
    }
    String::from_utf16_lossy(&units)
}

unsafe fn encoder_clsid(mime: &str) -> windows_sys::core::GUID {
    let mut count = 0;
    let mut size = 0;
    ok(
        gp::GdipGetImageEncodersSize(&mut count, &mut size),
        "GdipGetImageEncodersSize",
    );
    assert!(count > 0 && size > 0);
    let mut storage = vec![0u8; size as usize];
    let infos = storage.as_mut_ptr().cast::<gp::ImageCodecInfo>();
    ok(
        gp::GdipGetImageEncoders(count, size, infos),
        "GdipGetImageEncoders",
    );
    for i in 0..count as isize {
        let info = unsafe { &*infos.offset(i) };
        if unsafe { pcwstr_text(info.MimeType) } == mime {
            return info.Clsid;
        }
    }
    panic!("{mime} encoder not found");
}

unsafe fn png_encoder_clsid() -> windows_sys::core::GUID {
    unsafe { encoder_clsid("image/png") }
}

#[repr(C)]
struct AbortVtbl {
    abort: unsafe extern "system" fn(*mut c_void) -> i32,
}

#[repr(C)]
struct AbortCallback {
    vtbl: &'static AbortVtbl,
    calls: std::cell::Cell<u32>,
}

unsafe extern "system" fn abort_impl(this: *mut c_void) -> i32 {
    let this = this.cast::<AbortCallback>();
    unsafe { (*this).calls.set((*this).calls.get() + 1) };
    0
}

static ABORT_VTBL: AbortVtbl = AbortVtbl { abort: abort_impl };

fn abort_callback() -> Box<AbortCallback> {
    Box::new(AbortCallback {
        vtbl: &ABORT_VTBL,
        calls: std::cell::Cell::new(0),
    })
}

#[test]
fn gdiplus_image_creation_query_and_property_surface_executes() {
    let f = fixture();
    unsafe {
        let bitmap = f.bitmap.0;
        let image = bitmap.cast::<gp::GpImage>();
        let mut width = 0;
        let mut height = 0;
        ok(
            gp::GdipGetImageWidth(image, &mut width),
            "GdipGetImageWidth",
        );
        ok(
            gp::GdipGetImageHeight(image, &mut height),
            "GdipGetImageHeight",
        );
        assert_eq!((width, height), (40, 32));
        let mut fw = 0.0;
        let mut fh = 0.0;
        ok(
            gp::GdipGetImageDimension(image, &mut fw, &mut fh),
            "GdipGetImageDimension",
        );
        assert_eq!((fw, fh), (40.0, 32.0));
        let mut bounds = gp::RectF::default();
        let mut unit = 0;
        ok(
            gp::GdipGetImageBounds(image, &mut bounds, &mut unit),
            "GdipGetImageBounds",
        );
        let mut flags = 0;
        ok(
            gp::GdipGetImageFlags(image, &mut flags),
            "GdipGetImageFlags",
        );
        let mut raw = windows_sys::core::GUID::default();
        ok(
            gp::GdipGetImageRawFormat(image, &mut raw),
            "GdipGetImageRawFormat",
        );
        let mut image_type = 0;
        ok(
            gp::GdipGetImageType(image, &mut image_type),
            "GdipGetImageType",
        );
        assert_eq!(image_type, gp::ImageTypeBitmap);
        let mut xdpi = 0.0;
        let mut ydpi = 0.0;
        ok(
            gp::GdipGetImageHorizontalResolution(image, &mut xdpi),
            "GdipGetImageHorizontalResolution",
        );
        ok(
            gp::GdipGetImageVerticalResolution(image, &mut ydpi),
            "GdipGetImageVerticalResolution",
        );
        ok(
            gp::GdipImageForceValidation(image),
            "GdipImageForceValidation",
        );

        let mut cloned_image = ptr::null_mut();
        ok(
            gp::GdipCloneImage(image, &mut cloned_image),
            "GdipCloneImage",
        );
        dispose_image(cloned_image);
        let mut area = ptr::null_mut();
        ok(
            gp::GdipCloneBitmapArea(
                0.0,
                0.0,
                8.0,
                8.0,
                PIXEL_FORMAT_32BPP_ARGB,
                bitmap,
                &mut area,
            ),
            "GdipCloneBitmapArea",
        );
        dispose_image(area.cast());
        area = ptr::null_mut();
        ok(
            gp::GdipCloneBitmapAreaI(0, 0, 8, 8, PIXEL_FORMAT_32BPP_ARGB, bitmap, &mut area),
            "GdipCloneBitmapAreaI",
        );
        dispose_image(area.cast());
        let mut pixel_format = 0;
        ok(
            gp::GdipGetImagePixelFormat(image, &mut pixel_format),
            "GdipGetImagePixelFormat",
        );
        assert_eq!(pixel_format, PIXEL_FORMAT_32BPP_ARGB);
        ok(
            gp::GdipBitmapSetPixel(bitmap, 0, 0, 0xff112233),
            "GdipBitmapSetPixel",
        );
        let mut pixel = 0;
        ok(
            gp::GdipBitmapGetPixel(bitmap, 0, 0, &mut pixel),
            "GdipBitmapGetPixel",
        );
        assert_eq!(pixel, 0xff112233);
        let lock_rect = gp::Rect {
            X: 0,
            Y: 0,
            Width: 4,
            Height: 4,
        };
        let mut locked = gp::BitmapData::default();
        ok(
            gp::GdipBitmapLockBits(
                bitmap,
                &lock_rect,
                (gp::ImageLockModeRead | gp::ImageLockModeWrite) as u32,
                PIXEL_FORMAT_32BPP_ARGB,
                &mut locked,
            ),
            "GdipBitmapLockBits",
        );
        assert!(!locked.Scan0.is_null());
        *(locked.Scan0 as *mut u32) = 0xff445566;
        ok(
            gp::GdipBitmapUnlockBits(bitmap, &mut locked),
            "GdipBitmapUnlockBits",
        );
        let mut rotated = ptr::null_mut();
        ok(
            gp::GdipCloneImage(image, &mut rotated),
            "GdipCloneImage for RotateFlip",
        );
        ok(
            gp::GdipImageRotateFlip(rotated, gp::Rotate90FlipNone),
            "GdipImageRotateFlip",
        );
        dispose_image(rotated);

        let mut graphics_bitmap = ptr::null_mut();
        ok(
            gp::GdipCreateBitmapFromGraphics(8, 8, f.graphics.0, &mut graphics_bitmap),
            "GdipCreateBitmapFromGraphics",
        );
        dispose_image(graphics_bitmap.cast());

        ok(
            gp::GdipBitmapSetResolution(bitmap, 120.0, 120.0),
            "GdipBitmapSetResolution",
        );
        let mut thumbnail = ptr::null_mut();
        ok(
            gp::GdipGetImageThumbnail(image, 4, 4, &mut thumbnail, 0, ptr::null_mut()),
            "GdipGetImageThumbnail",
        );
        dispose_image(thumbnail);

        let mut frame_dimension_count = 0;
        ok(
            gp::GdipImageGetFrameDimensionsCount(image, &mut frame_dimension_count),
            "GdipImageGetFrameDimensionsCount",
        );
        assert!(frame_dimension_count > 0);
        let mut dimensions =
            vec![windows_sys::core::GUID::default(); frame_dimension_count as usize];
        ok(
            gp::GdipImageGetFrameDimensionsList(
                image,
                dimensions.as_mut_ptr(),
                frame_dimension_count,
            ),
            "GdipImageGetFrameDimensionsList",
        );
        let mut frame_count = 0;
        ok(
            gp::GdipImageGetFrameCount(image, &dimensions[0], &mut frame_count),
            "GdipImageGetFrameCount",
        );
        assert!(frame_count > 0);
        ok(
            gp::GdipImageSelectActiveFrame(image, &dimensions[0], 0),
            "GdipImageSelectActiveFrame",
        );

        let text = b"kikizake\0";
        let item = gp::PropertyItem {
            id: gp::PropertyTagImageDescription,
            length: text.len() as u32,
            r#type: gp::PropertyTagTypeASCII as u16,
            value: text.as_ptr() as *mut c_void,
        };
        let set_status = gp::GdipSetPropertyItem(image, &item);
        invoked(set_status, "GdipSetPropertyItem");
        let mut total_size = 0;
        let mut property_count = 0;
        ok(
            gp::GdipGetPropertySize(image, &mut total_size, &mut property_count),
            "GdipGetPropertySize",
        );
        if property_count > 0 {
            let mut ids = vec![0u32; property_count as usize];
            ok(
                gp::GdipGetPropertyIdList(image, property_count, ids.as_mut_ptr()),
                "GdipGetPropertyIdList",
            );
            let propid = ids[0];
            let mut item_size = 0;
            ok(
                gp::GdipGetPropertyItemSize(image, propid, &mut item_size),
                "GdipGetPropertyItemSize",
            );
            let mut item_buffer = vec![0u8; item_size as usize];
            ok(
                gp::GdipGetPropertyItem(image, propid, item_size, item_buffer.as_mut_ptr().cast()),
                "GdipGetPropertyItem",
            );
            let mut all_buffer = vec![0u8; total_size as usize];
            ok(
                gp::GdipGetAllPropertyItems(
                    image,
                    total_size,
                    property_count,
                    all_buffer.as_mut_ptr().cast(),
                ),
                "GdipGetAllPropertyItems",
            );
        }
        let mut count = 0;
        ok(
            gp::GdipGetPropertyCount(image, &mut count),
            "GdipGetPropertyCount",
        );
        invoked(
            gp::GdipRemovePropertyItem(image, gp::PropertyTagImageDescription),
            "GdipRemovePropertyItem",
        );

        let mut item_data = gp::ImageItemData {
            Size: std::mem::size_of::<gp::ImageItemData>() as u32,
            ..Default::default()
        };
        invoked(
            gp::GdipFindFirstImageItem(image, &mut item_data),
            "GdipFindFirstImageItem",
        );
        invoked(
            gp::GdipFindNextImageItem(image, &mut item_data),
            "GdipFindNextImageItem",
        );
        invoked(
            gp::GdipGetImageItemData(image, &mut item_data),
            "GdipGetImageItemData",
        );
    }
}

#[test]
fn gdiplus_bitmap_interop_palette_histogram_and_effect_surface_executes() {
    let f = fixture();
    unsafe {
        let bitmap = f.bitmap.0;
        let mut hbitmap = ptr::null_mut();
        ok(
            gp::GdipCreateHBITMAPFromBitmap(bitmap, &mut hbitmap, 0xff000000),
            "GdipCreateHBITMAPFromBitmap",
        );
        assert!(!hbitmap.is_null());
        let mut from_hbitmap = ptr::null_mut();
        ok(
            gp::GdipCreateBitmapFromHBITMAP(hbitmap, ptr::null_mut(), &mut from_hbitmap),
            "GdipCreateBitmapFromHBITMAP",
        );
        dispose_image(from_hbitmap.cast());
        gdi::DeleteObject(hbitmap.cast());

        let mut hicon = ptr::null_mut();
        ok(
            gp::GdipCreateHICONFromBitmap(bitmap, &mut hicon),
            "GdipCreateHICONFromBitmap",
        );
        assert!(!hicon.is_null());
        let mut from_hicon = ptr::null_mut();
        ok(
            gp::GdipCreateBitmapFromHICON(hicon, &mut from_hicon),
            "GdipCreateBitmapFromHICON",
        );
        dispose_image(from_hicon.cast());
        wm::DestroyIcon(hicon);

        let mut info = gdi::BITMAPINFO::default();
        info.bmiHeader.biSize = std::mem::size_of::<gdi::BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = 2;
        info.bmiHeader.biHeight = 2;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = gdi::BI_RGB;
        let pixels = [0xff0000ffu32, 0xff00ff00, 0xffff0000, 0xffffffff];
        let mut dib_bitmap = ptr::null_mut();
        ok(
            gp::GdipCreateBitmapFromGdiDib(&info, pixels.as_ptr() as *mut c_void, &mut dib_bitmap),
            "GdipCreateBitmapFromGdiDib",
        );
        dispose_image(dib_bitmap.cast());

        let resource_name = wide("KIKIZAKE_MISSING_BITMAP");
        let mut resource_bitmap = ptr::null_mut();
        invoked(
            gp::GdipCreateBitmapFromResource(
                ptr::null_mut(),
                resource_name.as_ptr(),
                &mut resource_bitmap,
            ),
            "GdipCreateBitmapFromResource",
        );
        if !resource_bitmap.is_null() {
            dispose_image(resource_bitmap.cast());
        }
        let mut dd_bitmap = ptr::null_mut();
        invoked(
            GdipCreateBitmapFromDirectDrawSurface(ptr::null_mut(), &mut dd_bitmap),
            "GdipCreateBitmapFromDirectDrawSurface",
        );
        if !dd_bitmap.is_null() {
            dispose_image(dd_bitmap.cast());
        }

        let mut indexed = ptr::null_mut();
        ok(
            gp::GdipCreateBitmapFromScan0(
                4,
                4,
                0,
                PIXEL_FORMAT_8BPP_INDEXED,
                ptr::null(),
                &mut indexed,
            ),
            "GdipCreateBitmapFromScan0 indexed",
        );
        let mut palette_size = 0;
        ok(
            gp::GdipGetImagePaletteSize(indexed.cast(), &mut palette_size),
            "GdipGetImagePaletteSize",
        );
        assert!(palette_size >= std::mem::size_of::<gp::ColorPalette>() as i32);
        let mut palette_storage = vec![0u32; (palette_size as usize + 3) / 4];
        let palette = palette_storage.as_mut_ptr().cast::<gp::ColorPalette>();
        ok(
            gp::GdipGetImagePalette(indexed.cast(), palette, palette_size),
            "GdipGetImagePalette",
        );
        ok(
            gp::GdipInitializePalette(palette, gp::PaletteTypeFixedHalftone256, 256, 1, bitmap),
            "GdipInitializePalette",
        );
        ok(
            gp::GdipSetImagePalette(indexed.cast(), palette),
            "GdipSetImagePalette",
        );
        dispose_image(indexed.cast());

        let mut entries = 0;
        ok(
            gp::GdipBitmapGetHistogramSize(gp::HistogramFormatARGB, &mut entries),
            "GdipGetHistogramSize",
        );
        assert!(entries > 0);
        let mut ch0 = vec![0u32; entries as usize];
        let mut ch1 = vec![0u32; entries as usize];
        let mut ch2 = vec![0u32; entries as usize];
        let mut ch3 = vec![0u32; entries as usize];
        ok(
            gp::GdipBitmapGetHistogram(
                bitmap,
                gp::HistogramFormatARGB,
                entries,
                ch0.as_mut_ptr(),
                ch1.as_mut_ptr(),
                ch2.as_mut_ptr(),
                ch3.as_mut_ptr(),
            ),
            "GdipBitmapGetHistogram",
        );

        let mut converted = ptr::null_mut();
        ok(
            gp::GdipCloneImage(bitmap.cast(), &mut converted),
            "GdipCloneImage for convert",
        );
        invoked(
            gp::GdipBitmapConvertFormat(
                converted.cast(),
                PIXEL_FORMAT_8BPP_INDEXED,
                gp::DitherTypeSolid,
                gp::PaletteTypeFixedHalftone256,
                palette,
                0.0,
            ),
            "GdipBitmapConvertFormat",
        );
        dispose_image(converted);

        let mut effect = ptr::null_mut();
        ok(
            gp::GdipCreateEffect(gp::BlurEffectGuid, &mut effect),
            "GdipCreateEffect",
        );
        let mut parameter_size = 0;
        ok(
            gp::GdipGetEffectParameterSize(effect, &mut parameter_size),
            "GdipGetEffectParameterSize",
        );
        assert_eq!(
            parameter_size as usize,
            std::mem::size_of::<gp::BlurParams>()
        );
        let mut params = gp::BlurParams {
            radius: 1.5,
            expandEdge: 0,
        };
        ok(
            gp::GdipGetEffectParameters(
                effect,
                &mut parameter_size,
                (&mut params as *mut gp::BlurParams).cast(),
            ),
            "GdipGetEffectParameters",
        );
        params.radius = 2.0;
        ok(
            gp::GdipSetEffectParameters(
                effect,
                (&params as *const gp::BlurParams).cast(),
                parameter_size,
            ),
            "GdipSetEffectParameters",
        );
        let roi = RECT {
            left: 0,
            top: 0,
            right: 8,
            bottom: 8,
        };
        let mut aux = ptr::null_mut();
        let mut aux_size = 0;
        invoked(
            gp::GdipBitmapApplyEffect(
                bitmap,
                effect,
                &roi as *const RECT as *mut RECT,
                0,
                &mut aux,
                &mut aux_size,
            ),
            "GdipBitmapApplyEffect",
        );
        let mut inputs = [bitmap];
        let mut output = ptr::null_mut();
        let mut output_rect = RECT::default();
        invoked(
            gp::GdipBitmapCreateApplyEffect(
                inputs.as_mut_ptr(),
                1,
                effect,
                &roi as *const RECT as *mut RECT,
                &mut output_rect,
                &mut output,
                0,
                &mut aux,
                &mut aux_size,
            ),
            "GdipBitmapCreateApplyEffect",
        );
        if !output.is_null() {
            dispose_image(output.cast());
        }
        gp::GdipDeleteEffect(effect);

        let mut cached = ptr::null_mut();
        ok(
            gp::GdipCreateCachedBitmap(bitmap, f.graphics.0, &mut cached),
            "GdipCreateCachedBitmap",
        );
        ok(
            gp::GdipDrawCachedBitmap(f.graphics.0, cached, 1, 1),
            "GdipDrawCachedBitmap",
        );
        ok(gp::GdipDeleteCachedBitmap(cached), "GdipDeleteCachedBitmap");
    }
}

#[test]
fn gdiplus_image_attributes_surface_executes() {
    let _f = fixture();
    unsafe {
        let mut attrs = ptr::null_mut();
        ok(
            gp::GdipCreateImageAttributes(&mut attrs),
            "GdipCreateImageAttributes",
        );
        let mut clone = ptr::null_mut();
        ok(
            gp::GdipCloneImageAttributes(attrs, &mut clone),
            "GdipCloneImageAttributes",
        );

        let mut matrix_values = [0.0f32; 25];
        matrix_values[0] = 1.0;
        matrix_values[6] = 1.0;
        matrix_values[12] = 1.0;
        matrix_values[18] = 1.0;
        matrix_values[24] = 1.0;
        let identity = gp::ColorMatrix { m: matrix_values };
        ok(
            gp::GdipSetImageAttributesColorMatrix(
                attrs,
                gp::ColorAdjustTypeBitmap,
                1,
                &identity,
                ptr::null(),
                gp::ColorMatrixFlagsDefault,
            ),
            "GdipSetImageAttributesColorMatrix",
        );
        ok(
            gp::GdipSetImageAttributesGamma(attrs, gp::ColorAdjustTypeBitmap, 1, 1.2),
            "GdipSetImageAttributesGamma",
        );
        ok(
            gp::GdipSetImageAttributesThreshold(attrs, gp::ColorAdjustTypeBitmap, 1, 0.5),
            "GdipSetImageAttributesThreshold",
        );
        ok(
            gp::GdipSetImageAttributesColorKeys(
                attrs,
                gp::ColorAdjustTypeBitmap,
                1,
                0xff000000,
                0xff000010,
            ),
            "GdipSetImageAttributesColorKeys",
        );
        let map = gp::ColorMap {
            oldColor: gp::Color { Argb: 0xff000000 },
            newColor: gp::Color { Argb: 0xffffffff },
        };
        ok(
            gp::GdipSetImageAttributesRemapTable(attrs, gp::ColorAdjustTypeBitmap, 1, 1, &map),
            "GdipSetImageAttributesRemapTable",
        );
        ok(
            gp::GdipSetImageAttributesOutputChannel(
                attrs,
                gp::ColorAdjustTypeBitmap,
                1,
                gp::ColorChannelFlagsC,
            ),
            "GdipSetImageAttributesOutputChannel",
        );
        let profile_path = r"C:\Windows\System32\spool\drivers\color\sRGB Color Space Profile.icm";
        let profile = wide(profile_path);
        invoked(
            gp::GdipSetImageAttributesOutputChannelColorProfile(
                attrs,
                gp::ColorAdjustTypeBitmap,
                1,
                profile.as_ptr(),
            ),
            "GdipSetImageAttributesOutputChannelColorProfile",
        );
        ok(
            gp::GdipSetImageAttributesCachedBackground(attrs, 1),
            "GdipSetImageAttributesCachedBackground",
        );
        ok(
            gp::GdipSetImageAttributesWrapMode(attrs, gp::WrapModeTileFlipX, 0xff000000, 1),
            "GdipSetImageAttributesWrapMode",
        );
        ok(
            gp::GdipSetImageAttributesNoOp(attrs, gp::ColorAdjustTypeBitmap, 1),
            "GdipSetImageAttributesNoOp",
        );

        let mut palette_storage = vec![0u32; 258];
        let palette = palette_storage.as_mut_ptr().cast::<gp::ColorPalette>();
        (*palette).Count = 256;
        invoked(
            gp::GdipGetImageAttributesAdjustedPalette(attrs, palette, gp::ColorAdjustTypeBitmap),
            "GdipGetImageAttributesAdjustedPalette",
        );
        ok(
            gp::GdipResetImageAttributes(attrs, gp::ColorAdjustTypeBitmap),
            "GdipResetImageAttributes",
        );
        ok(
            gp::GdipSetImageAttributesToIdentity(attrs, gp::ColorAdjustTypeBitmap),
            "GdipSetImageAttributesToIdentity",
        );
        gp::GdipDisposeImageAttributes(clone);
        gp::GdipDisposeImageAttributes(attrs);
    }
}

#[test]
fn gdiplus_image_file_stream_codec_and_abort_surface_executes() {
    let f = fixture();
    unsafe {
        let input_path = temp_png("input");
        let input_wide = wide(&input_path);
        let mut file_bitmap = ptr::null_mut();
        ok(
            gp::GdipCreateBitmapFromFile(input_wide.as_ptr(), &mut file_bitmap),
            "GdipCreateBitmapFromFile",
        );
        dispose_image(file_bitmap.cast());
        file_bitmap = ptr::null_mut();
        ok(
            gp::GdipCreateBitmapFromFileICM(input_wide.as_ptr(), &mut file_bitmap),
            "GdipCreateBitmapFromFileICM",
        );
        dispose_image(file_bitmap.cast());
        let mut loaded = ptr::null_mut();
        ok(
            gp::GdipLoadImageFromFile(input_wide.as_ptr(), &mut loaded),
            "GdipLoadImageFromFile",
        );
        let mut loaded_icm = ptr::null_mut();
        ok(
            gp::GdipLoadImageFromFileICM(input_wide.as_ptr(), &mut loaded_icm),
            "GdipLoadImageFromFileICM",
        );
        dispose_image(loaded_icm);

        let input_stream = stream_from_bytes(&PNG48).expect("PNG memory stream");
        let mut stream_bitmap = ptr::null_mut();
        ok(
            gp::GdipCreateBitmapFromStream(input_stream.0.cast(), &mut stream_bitmap),
            "GdipCreateBitmapFromStream",
        );
        dispose_image(stream_bitmap.cast());
        let input_stream2 = stream_from_bytes(&PNG48).expect("PNG memory stream 2");
        stream_bitmap = ptr::null_mut();
        ok(
            gp::GdipCreateBitmapFromStreamICM(input_stream2.0.cast(), &mut stream_bitmap),
            "GdipCreateBitmapFromStreamICM",
        );
        dispose_image(stream_bitmap.cast());
        let input_stream3 = stream_from_bytes(&PNG48).expect("PNG memory stream 3");
        let mut stream_image = ptr::null_mut();
        ok(
            gp::GdipLoadImageFromStream(input_stream3.0.cast(), &mut stream_image),
            "GdipLoadImageFromStream",
        );
        dispose_image(stream_image);
        let input_stream4 = stream_from_bytes(&PNG48).expect("PNG memory stream 4");
        stream_image = ptr::null_mut();
        ok(
            gp::GdipLoadImageFromStreamICM(input_stream4.0.cast(), &mut stream_image),
            "GdipLoadImageFromStreamICM",
        );
        dispose_image(stream_image);

        let stream_path = std::env::temp_dir().join(format!(
            "kikizake-gdiplus-stream-{}.png",
            std::process::id()
        ));
        std::fs::write(&stream_path, PNG48).expect("write stream fixture");
        let stream_path_wide = wide(&stream_path.to_string_lossy());
        let mut file_stream_raw = ptr::null_mut();
        let stream_file_status = gp::GdipCreateStreamOnFile(
            stream_path_wide.as_ptr(),
            0x8000_0000,
            &mut file_stream_raw,
        );
        assert!(
            stream_file_status == gp::Ok || stream_file_status == gp::NotImplemented,
            "GdipCreateStreamOnFile status {stream_file_status}"
        );
        if !file_stream_raw.is_null() {
            let file_stream = Stream(file_stream_raw.cast());
            stream_image = ptr::null_mut();
            ok(
                gp::GdipLoadImageFromStream(file_stream_raw, &mut stream_image),
                "GdipLoadImageFromStream file",
            );
            dispose_image(stream_image);
            drop(file_stream);
        }

        let mut decoder_count = 0;
        let mut decoder_size = 0;
        ok(
            gp::GdipGetImageDecodersSize(&mut decoder_count, &mut decoder_size),
            "GdipGetImageDecodersSize",
        );
        assert!(decoder_count > 0 && decoder_size > 0);
        let mut decoder_storage = vec![0u8; decoder_size as usize];
        ok(
            gp::GdipGetImageDecoders(
                decoder_count,
                decoder_size,
                decoder_storage.as_mut_ptr().cast(),
            ),
            "GdipGetImageDecoders",
        );

        let encoder = png_encoder_clsid();
        let mut parameter_size = 0;
        invoked(
            gp::GdipGetEncoderParameterListSize(loaded, &encoder, &mut parameter_size),
            "GdipGetEncoderParameterListSize",
        );
        if parameter_size >= std::mem::size_of::<gp::EncoderParameters>() as u32 {
            let mut parameter_buffer = vec![0u8; parameter_size as usize];
            invoked(
                gp::GdipGetEncoderParameterList(
                    loaded,
                    &encoder,
                    parameter_size,
                    parameter_buffer.as_mut_ptr().cast(),
                ),
                "GdipGetEncoderParameterList",
            );
        }

        let output_path =
            std::env::temp_dir().join(format!("kikizake-gdiplus-out-{}.png", std::process::id()));
        let output_wide = wide(&output_path.to_string_lossy());
        ok(
            gp::GdipSaveImageToFile(
                f.bitmap.0.cast(),
                output_wide.as_ptr(),
                &encoder,
                ptr::null(),
            ),
            "GdipSaveImageToFile",
        );
        assert!(output_path.is_file());
        let output_stream = native::printticket::memory_stream().expect("output stream");
        ok(
            gp::GdipSaveImageToStream(
                f.bitmap.0.cast(),
                output_stream.0.cast(),
                &encoder,
                ptr::null(),
            ),
            "GdipSaveImageToStream",
        );
        assert!(native::printticket::stream_size(output_stream.0) > 0);
        let tiff_encoder = unsafe { encoder_clsid("image/tiff") };
        let tiff_path =
            std::env::temp_dir().join(format!("kikizake-gdiplus-multi-{}.tif", std::process::id()));
        let tiff_wide = wide(&tiff_path.to_string_lossy());
        let mut save_flag = gp::EncoderValueMultiFrame as u32;
        let mut encoder_parameters = gp::EncoderParameters {
            Count: 1,
            Parameter: [gp::EncoderParameter {
                Guid: gp::EncoderSaveFlag,
                NumberOfValues: 1,
                Type: gp::EncoderParameterValueTypeLong as u32,
                Value: (&mut save_flag as *mut u32).cast(),
            }],
        };
        ok(
            gp::GdipSaveImageToFile(
                f.bitmap.0.cast(),
                tiff_wide.as_ptr(),
                &tiff_encoder,
                &encoder_parameters,
            ),
            "GdipSaveImageToFile TIFF first frame",
        );
        save_flag = gp::EncoderValueFrameDimensionPage as u32;
        ok(
            gp::GdipSaveAddImage(f.bitmap.0.cast(), loaded, &encoder_parameters),
            "GdipSaveAddImage",
        );
        save_flag = gp::EncoderValueFlush as u32;
        ok(
            gp::GdipSaveAdd(f.bitmap.0.cast(), &encoder_parameters),
            "GdipSaveAdd",
        );
        assert!(
            std::fs::metadata(&tiff_path)
                .map(|m| m.len() > 0)
                .unwrap_or(false)
        );
        let _ = std::fs::remove_file(tiff_path);

        let image_abort = abort_callback();
        let image_abort_ptr = Box::into_raw(image_abort);
        ok(
            gp::GdipImageSetAbort(loaded, image_abort_ptr.cast()),
            "GdipImageSetAbort",
        );
        let graphics_abort = abort_callback();
        let graphics_abort_ptr = Box::into_raw(graphics_abort);
        ok(
            gp::GdipGraphicsSetAbort(f.graphics.0, graphics_abort_ptr.cast()),
            "GdipGraphicsSetAbort",
        );
        gp::GdipDrawImage(f.graphics.0, loaded, 0.0, 0.0);
        gp::GdipImageForceValidation(loaded);
        assert!(
            (*image_abort_ptr).calls.get() > 0,
            "OS did not invoke GdiplusAbort::Abort"
        );

        dispose_image(loaded);
        let _ = std::fs::remove_file(input_path);
        let _ = std::fs::remove_file(stream_path);
        let _ = std::fs::remove_file(output_path);
    }
}

#[test]
fn gdiplus_coordinate_transform_surface_executes() {
    let f = fixture();
    unsafe {
        let mut points = [gp::PointF { X: 1.0, Y: 2.0 }, gp::PointF { X: 3.0, Y: 4.0 }];
        ok(
            gp::GdipTransformPoints(
                f.graphics.0,
                gp::CoordinateSpaceDevice,
                gp::CoordinateSpaceWorld,
                points.as_mut_ptr(),
                points.len() as i32,
            ),
            "GdipTransformPoints",
        );
        let mut points_i = [gp::Point { X: 1, Y: 2 }, gp::Point { X: 3, Y: 4 }];
        ok(
            gp::GdipTransformPointsI(
                f.graphics.0,
                gp::CoordinateSpaceDevice,
                gp::CoordinateSpaceWorld,
                points_i.as_mut_ptr(),
                points_i.len() as i32,
            ),
            "GdipTransformPointsI",
        );
    }
}
