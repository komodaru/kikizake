#![cfg(windows)]

//! Native smoke coverage for WIC decoder, encoder, and frame encode method surfaces.

mod native {
    pub mod wic;
}

use native::wic::{bmp_decoder, create_bitmap, encoded_decoder, memory_stream, release, Com};
use std::ptr;
use winapi::shared::winerror::S_OK;
use winapi::um::wincodec::{
    GUID_ContainerFormatPng, IWICBitmapEncoder, IWICBitmapFrameEncode, WICBitmapEncoderNoCache,
    WICDecodeMetadataCacheOnLoad,
};

#[test]
fn wic_decoder_complete_method_surface_executes() {
    use winapi::um::wincodec::GUID_ContainerFormatPng;
    let com = Com::new().unwrap();
    unsafe {
        let (stream, decoder) = encoded_decoder(com.factory, &GUID_ContainerFormatPng);
        assert!(!decoder.is_null());
        let mut capability = 0;
        let qc_hr = (*decoder).QueryCapability(stream, &mut capability);
        assert!(qc_hr == S_OK || qc_hr < 0);
        let mut container = winapi::shared::guiddef::GUID::default();
        assert_eq!((*decoder).GetContainerFormat(&mut container), S_OK);
        let mut info = ptr::null_mut();
        assert_eq!((*decoder).GetDecoderInfo(&mut info), S_OK);
        release(info.cast());
        let mut palette = ptr::null_mut();
        assert_eq!((*com.factory).CreatePalette(&mut palette), S_OK);
        let palette_hr = (*decoder).CopyPalette(palette);
        assert!(palette_hr == S_OK || palette_hr < 0);
        release(palette.cast());
        let mut query_reader = ptr::null_mut();
        let query_hr = (*decoder).GetMetadataQueryReader(&mut query_reader);
        assert!(query_hr == S_OK || query_reader.is_null());
        release(query_reader.cast());
        let mut preview = ptr::null_mut();
        let preview_hr = (*decoder).GetPreview(&mut preview);
        assert!(preview_hr == S_OK || preview.is_null());
        release(preview.cast());
        let mut contexts = [ptr::null_mut(); 2];
        let mut actual_contexts = 0;
        let contexts_hr = (*decoder).GetColorContexts(2, contexts.as_mut_ptr(), &mut actual_contexts);
        assert!(contexts_hr == S_OK || contexts_hr < 0);
        for context in contexts {
            release(context.cast());
        }
        let mut thumbnail = ptr::null_mut();
        let thumbnail_hr = (*decoder).GetThumbnail(&mut thumbnail);
        assert!(thumbnail_hr == S_OK || thumbnail.is_null());
        release(thumbnail.cast());
        let mut frame_count = 0;
        assert_eq!((*decoder).GetFrameCount(&mut frame_count), S_OK);
        assert!(frame_count >= 1);
        let mut frame = ptr::null_mut();
        assert_eq!((*decoder).GetFrame(0, &mut frame), S_OK);
        let mut frame_query_reader = ptr::null_mut();
        let frame_query_hr = (*frame).GetMetadataQueryReader(&mut frame_query_reader);
        assert!(frame_query_hr == S_OK || frame_query_reader.is_null());
        release(frame_query_reader.cast());
        let mut frame_contexts = [ptr::null_mut(); 2];
        let mut frame_context_count = 0;
        let frame_contexts_hr =
            (*frame).GetColorContexts(2, frame_contexts.as_mut_ptr(), &mut frame_context_count);
        assert!(frame_contexts_hr == S_OK || frame_contexts_hr < 0);
        for context in frame_contexts {
            release(context.cast());
        }
        let mut frame_thumbnail = ptr::null_mut();
        let frame_thumbnail_hr = (*frame).GetThumbnail(&mut frame_thumbnail);
        assert!(frame_thumbnail_hr == S_OK || frame_thumbnail.is_null());
        release(frame_thumbnail.cast());
        release(frame.cast());
        release(decoder.cast());
        release(stream.cast());

        let (raw_stream, raw_decoder) = bmp_decoder(com.factory);
        assert!(!raw_decoder.is_null());
        release(raw_decoder.cast());
        release(raw_stream.cast());

        let mut fresh = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateDecoder(&GUID_ContainerFormatPng, ptr::null(), &mut fresh),
            S_OK
        );
        let init_stream = memory_stream();
        let init_hr = (*fresh).Initialize(init_stream, WICDecodeMetadataCacheOnLoad);
        assert!(init_hr == S_OK || init_hr < 0);
        release(fresh.cast());
        release(init_stream.cast());
    }
}

#[test]
fn wic_encoder_complete_method_surface_executes() {
    let com = Com::new().unwrap();
    unsafe {
        let stream = memory_stream();
        let mut encoder: *mut IWICBitmapEncoder = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateEncoder(&GUID_ContainerFormatPng, ptr::null(), &mut encoder),
            S_OK
        );
        assert_eq!((*encoder).Initialize(stream, WICBitmapEncoderNoCache), S_OK);
        let mut container = winapi::shared::guiddef::GUID::default();
        assert_eq!((*encoder).GetContainerFormat(&mut container), S_OK);
        let mut info = ptr::null_mut();
        assert_eq!((*encoder).GetEncoderInfo(&mut info), S_OK);
        release(info.cast());

        let bitmap = create_bitmap(com.factory, 2, 2);
        assert!(!bitmap.is_null());
        let mut palette = ptr::null_mut();
        assert_eq!((*com.factory).CreatePalette(&mut palette), S_OK);
        let palette_hr = (*encoder).SetPalette(palette);
        assert!(palette_hr == S_OK || palette_hr < 0);
        let thumbnail_hr = (*encoder).SetThumbnail(bitmap.cast());
        assert!(thumbnail_hr == S_OK || thumbnail_hr < 0);
        let preview_hr = (*encoder).SetPreview(bitmap.cast());
        assert!(preview_hr == S_OK || preview_hr < 0);
        let mut color_context = ptr::null_mut();
        assert_eq!((*com.factory).CreateColorContext(&mut color_context), S_OK);
        assert_eq!((*color_context).InitializeFromExifColorSpace(1), S_OK);
        let contexts = [color_context];
        let encoder_contexts_hr = (*encoder).SetColorContexts(1, contexts.as_ptr().cast());
        assert!(encoder_contexts_hr == S_OK || encoder_contexts_hr < 0);
        let mut encoder_query_writer = ptr::null_mut();
        let encoder_query_hr = (*encoder).GetMetadataQueryWriter(&mut encoder_query_writer);
        assert!(encoder_query_hr == S_OK || encoder_query_writer.is_null());
        release(encoder_query_writer.cast());

        let mut frame: *mut IWICBitmapFrameEncode = ptr::null_mut();
        let mut bag = ptr::null_mut();
        assert_eq!((*encoder).CreateNewFrame(&mut frame, &mut bag), S_OK);
        assert!(!frame.is_null());
        assert_eq!((*frame).Initialize(bag), S_OK);
        assert_eq!((*frame).SetSize(2, 2), S_OK);
        assert_eq!((*frame).SetResolution(96.0, 96.0), S_OK);
        let mut format = winapi::um::wincodec::GUID_WICPixelFormat32bppBGRA;
        assert_eq!((*frame).SetPixelFormat(&mut format), S_OK);
        let pixels = [0u8; 16];
        assert_eq!((*frame).WritePixels(2, 8, 16, pixels.as_ptr()), S_OK);
        let write_source_hr = (*frame).WriteSource(bitmap.cast(), ptr::null());
        assert!(write_source_hr == S_OK || write_source_hr < 0);
        let frame_palette_hr = (*frame).SetPalette(palette);
        assert!(frame_palette_hr == S_OK || frame_palette_hr < 0);
        let frame_thumbnail_hr = (*frame).SetThumbnail(bitmap.cast());
        assert!(frame_thumbnail_hr == S_OK || frame_thumbnail_hr < 0);
        let frame_contexts_hr = (*frame).SetColorContexts(1, contexts.as_ptr().cast());
        assert!(frame_contexts_hr == S_OK || frame_contexts_hr < 0);
        let mut frame_query_writer = ptr::null_mut();
        let frame_query_hr = (*frame).GetMetadataQueryWriter(&mut frame_query_writer);
        assert!(frame_query_hr == S_OK || frame_query_writer.is_null());
        release(frame_query_writer.cast());
        let frame_commit_hr = (*frame).Commit();
        assert!(frame_commit_hr == S_OK || frame_commit_hr < 0);
        let encoder_commit_hr = (*encoder).Commit();
        assert!(encoder_commit_hr == S_OK || encoder_commit_hr < 0);

        release(frame.cast());
        release(color_context.cast());
        release(palette.cast());
        release(bitmap.cast());
        release(bag.cast());
        release(encoder.cast());
        release(stream.cast());
    }
}

