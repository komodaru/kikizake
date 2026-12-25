#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
    pub mod wic;
}

use std::mem::zeroed;
use std::ptr;

use native::d2d::{Com, device, device_target_bitmap, succeeded, wic_factory};
use native::wic::{
    WINCODEC_ERR_CODECNOTHUMBNAIL, WINCODEC_ERR_UNSUPPORTEDOPERATION, encoder, first_frame, release,
};
use winapi::shared::guiddef::GUID;
use winapi::shared::ntdef::LARGE_INTEGER;
use winapi::shared::winerror::S_OK;
use winapi::um::d2d1::{D2D1_COLOR_F, ID2D1Image};
use winapi::um::d2d1_1::ID2D1Bitmap1;
use winapi::um::objidlbase::{IStream, STREAM_SEEK_SET};
use winapi::um::wincodec::{
    GUID_ContainerFormatJpeg, GUID_ContainerFormatPng, GUID_ContainerFormatTiff, IWICBitmapDecoder,
    IWICBitmapEncoder, IWICBitmapFrameDecode, IWICBitmapFrameEncode, IWICImageEncoder,
    IWICImagingFactory, IWICImagingFactory2, WICDecodeMetadataCacheOnLoad,
};

struct EncodeObjects {
    stream: *mut IStream,
    bitmap_encoder: *mut IWICBitmapEncoder,
    frame: *mut IWICBitmapFrameEncode,
}

impl Drop for EncodeObjects {
    fn drop(&mut self) {
        unsafe {
            release(self.frame.cast());
            release(self.bitmap_encoder.cast());
            release(self.stream.cast());
        }
    }
}

fn new_encode_objects(factory: *mut IWICImagingFactory, container: &GUID) -> EncodeObjects {
    let (stream, bitmap_encoder, frame) = unsafe { encoder(factory, container) };
    assert!(!stream.is_null(), "WIC encoder stream creation failed");
    assert!(
        !bitmap_encoder.is_null(),
        "WIC bitmap encoder creation failed"
    );
    assert!(!frame.is_null(), "WIC bitmap frame encoder creation failed");
    EncodeObjects {
        stream,
        bitmap_encoder,
        frame,
    }
}

fn make_d2d_image() -> Option<(native::d2d::Device, Com<ID2D1Bitmap1>)> {
    let dev = device()?;
    let bitmap = unsafe { device_target_bitmap(dev.context.0, 16, 16)? };
    unsafe {
        (*dev.context.0).BeginDraw();
        let color = D2D1_COLOR_F {
            r: 0.125,
            g: 0.5,
            b: 0.875,
            a: 1.0,
        };
        (*dev.context.0).Clear(&color);
        assert_eq!(
            (*dev.context.0).EndDraw(ptr::null_mut(), ptr::null_mut()),
            S_OK
        );
        (*dev.context.0).SetTarget(ptr::null_mut());
    }
    Some((dev, bitmap))
}

fn image_encoder_for(
    factory: &Com<IWICImagingFactory>,
    dev: &native::d2d::Device,
) -> Option<Com<IWICImageEncoder>> {
    let factory2 = unsafe { factory.query::<IWICImagingFactory2>()? };
    let mut image_encoder = Com::null();
    let hr = unsafe { (*factory2.0).CreateImageEncoder(dev.device.0, image_encoder.as_mut_ptr()) };
    (succeeded(hr) && !image_encoder.is_null()).then_some(image_encoder)
}

unsafe fn rewind(stream: *mut IStream) {
    let mut zero: LARGE_INTEGER = unsafe { zeroed() };
    unsafe { *zero.QuadPart_mut() = 0 };
    assert_eq!(
        unsafe { (*stream).Seek(zero, STREAM_SEEK_SET, ptr::null_mut()) },
        S_OK
    );
}

unsafe fn decode_first_frame(
    factory: *mut IWICImagingFactory,
    stream: *mut IStream,
) -> (*mut IWICBitmapDecoder, *mut IWICBitmapFrameDecode) {
    unsafe { rewind(stream) };
    let mut decoder = ptr::null_mut();
    assert_eq!(
        unsafe {
            (*factory).CreateDecoderFromStream(
                stream,
                ptr::null(),
                WICDecodeMetadataCacheOnLoad,
                &mut decoder,
            )
        },
        S_OK
    );
    let frame = unsafe { first_frame(decoder) };
    assert!(
        !frame.is_null(),
        "encoded image did not decode to a first frame"
    );
    (decoder, frame)
}

#[test]
fn wic_image_encoder_write_frame_encodes_d2d_bitmap_to_png() {
    let Some((dev, bitmap)) = make_d2d_image() else {
        eprintln!("skipping WIC image encoder: Direct2D/WARP device is unavailable");
        return;
    };
    let Some(factory) = wic_factory() else {
        eprintln!("skipping WIC image encoder: WIC factory is unavailable");
        return;
    };
    let Some(image_encoder) = image_encoder_for(&factory, &dev) else {
        eprintln!("skipping WIC image encoder: IWICImagingFactory2 is unavailable");
        return;
    };

    let objects = new_encode_objects(factory.0, &GUID_ContainerFormatPng);
    unsafe {
        assert_eq!((*objects.frame).Initialize(ptr::null_mut()), S_OK);
        assert_eq!(
            (*image_encoder.0).WriteFrame(
                bitmap.0 as *const ID2D1Image,
                objects.frame,
                ptr::null(),
            ),
            S_OK
        );
        assert_eq!((*objects.frame).Commit(), S_OK);
        assert_eq!((*objects.bitmap_encoder).Commit(), S_OK);

        let (decoder, decoded_frame) = decode_first_frame(factory.0, objects.stream);
        let (mut width, mut height) = (0, 0);
        assert_eq!((*decoded_frame).GetSize(&mut width, &mut height), S_OK);
        assert_eq!((width, height), (16, 16));
        release(decoded_frame.cast());
        release(decoder.cast());
    }
}

#[test]
fn wic_image_encoder_frame_thumbnails_decode_and_container_thumbnail_is_explicit() {
    let Some((dev, bitmap)) = make_d2d_image() else {
        eprintln!("skipping WIC image encoder thumbnails: Direct2D/WARP device is unavailable");
        return;
    };
    let Some(factory) = wic_factory() else {
        eprintln!("skipping WIC image encoder thumbnails: WIC factory is unavailable");
        return;
    };
    let Some(image_encoder) = image_encoder_for(&factory, &dev) else {
        eprintln!("skipping WIC image encoder thumbnails: IWICImagingFactory2 is unavailable");
        return;
    };

    for container in [&GUID_ContainerFormatJpeg, &GUID_ContainerFormatTiff] {
        let objects = new_encode_objects(factory.0, container);
        unsafe {
            assert_eq!((*objects.frame).Initialize(ptr::null_mut()), S_OK);

            let container_thumbnail = (*image_encoder.0).WriteThumbnail(
                bitmap.0 as *const ID2D1Image,
                objects.bitmap_encoder,
                ptr::null(),
            );
            assert!(
                container_thumbnail == S_OK
                    || container_thumbnail == WINCODEC_ERR_UNSUPPORTEDOPERATION
                    || container_thumbnail == WINCODEC_ERR_CODECNOTHUMBNAIL,
                "WriteThumbnail returned unexpected HRESULT {container_thumbnail:#010x}"
            );

            assert_eq!(
                (*image_encoder.0).WriteFrameThumbnail(
                    bitmap.0 as *const ID2D1Image,
                    objects.frame,
                    ptr::null(),
                ),
                S_OK
            );
            assert_eq!(
                (*image_encoder.0).WriteFrame(
                    bitmap.0 as *const ID2D1Image,
                    objects.frame,
                    ptr::null(),
                ),
                S_OK
            );
            assert_eq!((*objects.frame).Commit(), S_OK);
            assert_eq!((*objects.bitmap_encoder).Commit(), S_OK);

            let (decoder, decoded_frame) = decode_first_frame(factory.0, objects.stream);
            let mut thumbnail = ptr::null_mut();
            assert_eq!((*decoded_frame).GetThumbnail(&mut thumbnail), S_OK);
            assert!(!thumbnail.is_null(), "encoded frame thumbnail is missing");
            let (mut width, mut height) = (0, 0);
            assert_eq!((*thumbnail).GetSize(&mut width, &mut height), S_OK);
            assert!(width > 0 && height > 0);
            release(thumbnail.cast());
            release(decoded_frame.cast());
            release(decoder.cast());
        }
    }
}
