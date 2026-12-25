#![cfg(windows)]

//! Native smoke coverage for WIC component enumeration and component-information interfaces.

mod native {
    pub mod wic;
}

use native::wic::{bmp_2x2, first_component, memory_stream, release, wide, Com};
use std::ptr;
use winapi::shared::winerror::S_OK;
use winapi::um::wincodec::{
    GUID_ContainerFormatBmp, GUID_ContainerFormatJpeg, GUID_ContainerFormatPng,
    IWICBitmapDecoderInfo, IWICBitmapEncoderInfo, IWICComponentInfo, IWICFormatConverterInfo,
    IWICPixelFormatInfo, IWICPixelFormatInfo2, WICDecoder, WICEncoder, WICMetadataReader,
    WICMetadataWriter, WICPixelFormat, WICPixelFormatConverter,
};
use winapi::um::wincodecsdk::{IWICMetadataReaderInfo, IWICMetadataWriterInfo};
use winapi::Interface;

#[test]
fn wic_component_info_queries_common_fields() {
    let com = Com::new().unwrap();
    unsafe {
        let info: *mut IWICComponentInfo =
            first_component(com.factory, WICDecoder as u32, &IWICComponentInfo::uuidof());
        assert!(!info.is_null());
        let mut kind = 0;
        assert_eq!((*info).GetComponentType(&mut kind), S_OK);
        assert_eq!(kind, WICDecoder as u32);
        let mut clsid = winapi::shared::guiddef::GUID::default();
        assert_eq!((*info).GetCLSID(&mut clsid), S_OK);
        let mut status = 0;
        assert_eq!((*info).GetSigningStatus(&mut status), S_OK);
        let mut vendor = winapi::shared::guiddef::GUID::default();
        assert_eq!((*info).GetVendorGUID(&mut vendor), S_OK);
        for which in 0..4 {
            let mut text = [0u16; 256];
            let mut actual = 0;
            let hr = match which {
                0 => (*info).GetAuthor(256, text.as_mut_ptr(), &mut actual),
                1 => (*info).GetVersion(256, text.as_mut_ptr(), &mut actual),
                2 => (*info).GetSpecVersion(256, text.as_mut_ptr(), &mut actual),
                _ => (*info).GetFriendlyName(256, text.as_mut_ptr(), &mut actual),
            };
            assert_eq!(hr, S_OK);
            assert!(actual > 0);
        }
        release(info.cast());
    }
}

#[test]
fn wic_codec_decoder_and_encoder_info_queries() {
    let com = Com::new().unwrap();
    unsafe {
        let decoder_info: *mut IWICBitmapDecoderInfo =
            first_component(com.factory, WICDecoder as u32, &IWICBitmapDecoderInfo::uuidof());
        assert!(!decoder_info.is_null());
        let mut container = winapi::shared::guiddef::GUID::default();
        assert_eq!((*decoder_info).GetContainerFormat(&mut container), S_OK);
        let mut formats = [winapi::shared::guiddef::GUID::default(); 16];
        let mut format_count = 0;
        assert_eq!((*decoder_info).GetPixelFormats(16, formats.as_mut_ptr(), &mut format_count), S_OK);
        for which in 0..4 {
            let mut text = [0u16; 256];
            let mut actual = 0;
            let hr = match which {
                0 => (*decoder_info).GetColorManagementVersion(256, text.as_mut_ptr(), &mut actual),
                1 => (*decoder_info).GetDeviceManufacturer(256, text.as_mut_ptr(), &mut actual),
                2 => (*decoder_info).GetDeviceModels(256, text.as_mut_ptr(), &mut actual),
                _ => (*decoder_info).GetMimeTypes(256, text.as_mut_ptr(), &mut actual),
            };
            assert!(hr == S_OK || actual == 0);
        }
        let mut extensions = [0u16; 256];
        let mut extension_count = 0;
        assert_eq!(
            (*decoder_info).GetFileExtensions(256, extensions.as_mut_ptr(), &mut extension_count),
            S_OK
        );
        let mut flag = 0;
        assert_eq!((*decoder_info).DoesSupportAnimation(&mut flag), S_OK);
        assert_eq!((*decoder_info).DoesSupportChromakey(&mut flag), S_OK);
        assert_eq!((*decoder_info).DoesSupportLossless(&mut flag), S_OK);
        assert_eq!((*decoder_info).DoesSupportMultiframe(&mut flag), S_OK);
        let mime = wide("image/bmp");
        let mime_hr = (*decoder_info).MatchesMimeType(mime.as_ptr(), &mut flag);
        assert!(mime_hr == S_OK || mime_hr < 0);

        let mut count = 0;
        let mut bytes = 0;
        let patterns_hr = (*decoder_info).GetPatterns(0, ptr::null_mut(), &mut count, &mut bytes);
        assert!(patterns_hr == S_OK || patterns_hr < 0);
        let stream = memory_stream();
        let bmp = bmp_2x2();
        let mut written = 0;
        assert_eq!((*stream).Write(bmp.as_ptr().cast(), bmp.len() as u32, &mut written), S_OK);
        assert_eq!((*decoder_info).MatchesPattern(stream, &mut flag), S_OK);
        release(stream.cast());
        let mut decoder_instance = ptr::null_mut();
        assert_eq!((*decoder_info).CreateInstance(&mut decoder_instance), S_OK);
        release(decoder_instance.cast());
        release(decoder_info.cast());

        let encoder_info: *mut IWICBitmapEncoderInfo =
            first_component(com.factory, WICEncoder as u32, &IWICBitmapEncoderInfo::uuidof());
        assert!(!encoder_info.is_null());
        let mut encoder_instance = ptr::null_mut();
        assert_eq!((*encoder_info).CreateInstance(&mut encoder_instance), S_OK);
        release(encoder_instance.cast());
        release(encoder_info.cast());
    }
}

#[test]
fn wic_format_converter_and_pixel_format_info_queries() {
    let com = Com::new().unwrap();
    unsafe {
        let converter_info: *mut IWICFormatConverterInfo = first_component(
            com.factory,
            WICPixelFormatConverter as u32,
            &IWICFormatConverterInfo::uuidof(),
        );
        assert!(!converter_info.is_null());
        let mut formats = [winapi::shared::guiddef::GUID::default(); 32];
        let mut actual = 0;
        assert_eq!((*converter_info).GetPixelFormats(32, formats.as_mut_ptr(), &mut actual), S_OK);
        assert!(actual > 0);
        let mut converter = ptr::null_mut();
        assert_eq!((*converter_info).CreateInstance(&mut converter), S_OK);
        release(converter.cast());
        release(converter_info.cast());

        let pixel_info: *mut IWICPixelFormatInfo =
            first_component(com.factory, WICPixelFormat as u32, &IWICPixelFormatInfo::uuidof());
        assert!(!pixel_info.is_null());
        let mut format = winapi::shared::guiddef::GUID::default();
        assert_eq!((*pixel_info).GetFormatGUID(&mut format), S_OK);
        let mut color_context = ptr::null_mut();
        let context_hr = (*pixel_info).GetColorContext(&mut color_context);
        assert!(context_hr == S_OK || color_context.is_null());
        release(color_context.cast());
        let mut bits = 0;
        assert_eq!((*pixel_info).GetBitsPerPixel(&mut bits), S_OK);
        assert!(bits > 0);
        let mut channels = 0;
        assert_eq!((*pixel_info).GetChannelCount(&mut channels), S_OK);
        let mut mask = [0u8; 32];
        let mut mask_actual = 0;
        assert_eq!((*pixel_info).GetChannelMask(0, 32, mask.as_mut_ptr(), &mut mask_actual), S_OK);
        release(pixel_info.cast());

        let pixel_info2: *mut IWICPixelFormatInfo2 =
            first_component(com.factory, WICPixelFormat as u32, &IWICPixelFormatInfo2::uuidof());
        assert!(!pixel_info2.is_null());
        let mut transparency = 0;
        assert_eq!((*pixel_info2).SupportsTransparency(&mut transparency), S_OK);
        let mut numeric = 0;
        assert_eq!((*pixel_info2).GetNumericRepresentation(&mut numeric), S_OK);
        release(pixel_info2.cast());
    }
}

#[test]
fn wic_metadata_handler_reader_and_writer_info_queries() {
    let com = Com::new().unwrap();
    unsafe {
        let reader_info: *mut IWICMetadataReaderInfo =
            first_component(com.factory, WICMetadataReader as u32, &IWICMetadataReaderInfo::uuidof());
        assert!(!reader_info.is_null());
        let mut metadata_format = winapi::shared::guiddef::GUID::default();
        assert_eq!((*reader_info).GetMetadataFormat(&mut metadata_format), S_OK);
        let mut containers = [winapi::shared::guiddef::GUID::default(); 8];
        let mut container_count = 0;
        assert_eq!(
            (*reader_info).GetContainerFormats(8, containers.as_mut_ptr(), &mut container_count),
            S_OK
        );
        let mut manufacturer = [0u16; 128];
        let mut manufacturer_count = 0;
        assert_eq!(
            (*reader_info).GetDeviceManufacturer(128, manufacturer.as_mut_ptr(), &mut manufacturer_count),
            S_OK
        );
        let mut models = [0u16; 128];
        let mut model_count = 0;
        assert_eq!((*reader_info).GetDeviceModels(128, models.as_mut_ptr(), &mut model_count), S_OK);
        let mut flag = 0;
        assert_eq!((*reader_info).DoesRequireFullStream(&mut flag), S_OK);
        assert_eq!((*reader_info).DoesSupportPadding(&mut flag), S_OK);
        assert_eq!((*reader_info).DoesRequireFixedSize(&mut flag), S_OK);
        let mut pattern_count = 0;
        let mut pattern_bytes = 0;
        let patterns_hr = (*reader_info).GetPatterns(
            &GUID_ContainerFormatPng,
            0,
            ptr::null_mut(),
            &mut pattern_count,
            &mut pattern_bytes,
        );
        assert!(patterns_hr == S_OK || patterns_hr < 0);
        let stream = memory_stream();
        assert!(!stream.is_null());
        let matches_hr = (*reader_info).MatchesPattern(&GUID_ContainerFormatJpeg, stream, &mut flag);
        assert!(matches_hr == S_OK || matches_hr < 0);
        release(stream.cast());
        let mut reader = ptr::null_mut();
        assert_eq!((*reader_info).CreateInstance(&mut reader), S_OK);
        release(reader.cast());
        release(reader_info.cast());

        let writer_info: *mut IWICMetadataWriterInfo =
            first_component(com.factory, WICMetadataWriter as u32, &IWICMetadataWriterInfo::uuidof());
        assert!(!writer_info.is_null());
        let mut header = winapi::um::wincodecsdk::WICMetadataHeader::default();
        let mut header_bytes = 0;
        let header_hr = (*writer_info).GetHeader(
            &GUID_ContainerFormatBmp,
            0,
            &mut header,
            &mut header_bytes,
        );
        assert!(header_hr == S_OK || header_hr < 0);
        let mut writer = ptr::null_mut();
        assert_eq!((*writer_info).CreateInstance(&mut writer), S_OK);
        release(writer.cast());
        release(writer_info.cast());
    }
}
