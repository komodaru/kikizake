#![cfg(windows)]

//! Native smoke coverage for WIC codec-specific and newer Windows imaging interfaces.

mod native {
    pub mod wic;
    pub mod wic_extra;
}

use native::wic::{
    create_bitmap, encoded_decoder, encoder, first_frame, query, release, Com,
    GUID_CONTAINERFORMATHEIF_VALUE,
};
use std::mem::zeroed;
use std::ptr;
use winapi::shared::winerror::S_OK;
use winapi::um::wincodec::{
    GUID_ContainerFormatJpeg, GUID_ContainerFormatPng, GUID_ContainerFormatTiff,
    GUID_WICPixelFormat32bppBGRA, GUID_WICPixelFormat8bppCb, GUID_WICPixelFormat8bppCr,
    GUID_WICPixelFormat8bppY, IWICBitmapCodecProgressNotification, IWICBitmapSourceTransform,
    IWICDdsDecoder, IWICDdsEncoder, IWICDdsFrameDecode, IWICFastMetadataEncoder, IWICJpegFrameDecode, IWICJpegFrameEncode,
    IWICPlanarBitmapFrameEncode, IWICPlanarBitmapSourceTransform, IWICPlanarFormatConverter,
    IWICProgressiveLevelControl, WICBitmapPlane, WICBitmapPlaneDescription,
    WICJpegIndexingOptionsGenerateOnDemand, WICPlanarOptionsDefault, WICDdsAlphaModeStraight,
    WICDdsParameters, WICDdsTexture2D,
};
use winapi::um::wincodecsdk::{IWICPersistStream, IWICStreamProvider};
use winapi::Interface;

fn accept(_hr: i32) {}

#[test]
fn wic_source_transform_progressive_and_stream_provider_methods_execute() {
    let com = Com::new().unwrap();
    unsafe {
        let (stream, decoder) = encoded_decoder(com.factory, &GUID_ContainerFormatPng);
        assert!(!decoder.is_null());
        let frame = first_frame(decoder);
        assert!(!frame.is_null());
        let transform = query::<IWICBitmapSourceTransform>(frame.cast(), &IWICBitmapSourceTransform::uuidof());
        assert!(!transform.is_null());
        let mut width = 1;
        let mut height = 1;
        accept((*transform).GetClosestSize(&mut width, &mut height));
        let mut format = GUID_WICPixelFormat32bppBGRA;
        accept((*transform).GetClosestPixelFormat(&mut format));
        let mut supported = 0;
        accept((*transform).DoesSupportTransform(0, &mut supported));
        let mut pixels = [0u8; 64];
        accept((*transform).CopyPixels(ptr::null(), 2, 2, &format, 0, 8, 64, pixels.as_mut_ptr()));
        release(transform.cast());

        let progressive = query::<IWICProgressiveLevelControl>(
            frame.cast(),
            &IWICProgressiveLevelControl::uuidof(),
        );
        assert!(!progressive.is_null());
        let mut levels = 0;
        accept((*progressive).GetLevelCount(&mut levels));
        let mut current = 0;
        accept((*progressive).GetCurrentLevel(&mut current));
        accept((*progressive).SetCurrentLevel(0));
        release(progressive.cast());

        let provider = query::<IWICStreamProvider>(frame.cast(), &IWICStreamProvider::uuidof());
        assert!(!provider.is_null());
        let mut provider_stream = ptr::null_mut();
        accept((*provider).GetStream(&mut provider_stream));
        release(provider_stream.cast());
        let mut persist_options = 0;
        accept((*provider).GetPersistOptions(&mut persist_options));
        let mut vendor = winapi::shared::guiddef::GUID::default();
        accept((*provider).GetPreferredVendorGUID(&mut vendor));
        accept((*provider).RefreshStream());
        release(provider.cast());

        release(frame.cast());
        release(decoder.cast());
        release(stream.cast());
    }
}

#[test]
fn wic_dds_decoder_and_frame_methods_execute() {
    let com = Com::new().unwrap();
    unsafe {
        let (stream, decoder) = encoded_decoder(
            com.factory,
            &winapi::um::wincodec::GUID_ContainerFormatDds,
        );
        assert!(!decoder.is_null());
        let dds = query::<IWICDdsDecoder>(decoder.cast(), &IWICDdsDecoder::uuidof());
        assert!(!dds.is_null());
        let mut parameters = zeroed();
        accept((*dds).GetParameters(&mut parameters));
        let mut dds_frame = ptr::null_mut();
        accept((*dds).GetFrame(0, 0, 0, &mut dds_frame));
        if dds_frame.is_null() {
            dds_frame = first_frame(decoder).cast();
        }
        assert!(!dds_frame.is_null());
        let frame = query::<IWICDdsFrameDecode>(dds_frame.cast(), &IWICDdsFrameDecode::uuidof());
        assert!(!frame.is_null());
        let mut width_blocks = 0;
        let mut height_blocks = 0;
        accept((*frame).GetSizeInBlocks(&mut width_blocks, &mut height_blocks));
        let mut format_info = zeroed();
        accept((*frame).GetFormatInfo(&mut format_info));
        let mut blocks = [0u8; 1024];
        accept((*frame).CopyBlocks(ptr::null(), 64, 1024, blocks.as_mut_ptr()));
        release(frame.cast());
        release(dds_frame.cast());
        release(dds.cast());
        release(decoder.cast());
        release(stream.cast());

        let out_stream = native::wic::memory_stream();
        let mut out_encoder = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateEncoder(
                &winapi::um::wincodec::GUID_ContainerFormatDds,
                ptr::null(),
                &mut out_encoder,
            ),
            S_OK
        );
        assert_eq!(
            (*out_encoder).Initialize(out_stream, winapi::um::wincodec::WICBitmapEncoderNoCache),
            S_OK
        );
        let dds_encoder = query::<IWICDdsEncoder>(out_encoder.cast(), &IWICDdsEncoder::uuidof());
        assert!(!dds_encoder.is_null());
        let parameters = WICDdsParameters {
            Width: 2,
            Height: 2,
            Depth: 1,
            MipLevels: 1,
            ArraySize: 1,
            DxgiFormat: winapi::shared::dxgiformat::DXGI_FORMAT_B8G8R8A8_UNORM,
            Dimension: WICDdsTexture2D,
            AlphaMode: WICDdsAlphaModeStraight,
        };
        accept((*dds_encoder).SetParameters(&parameters));
        let mut actual_parameters = zeroed();
        accept((*dds_encoder).GetParameters(&mut actual_parameters));
        let mut new_frame = ptr::null_mut();
        let mut array_index = 0;
        let mut mip_level = 0;
        let mut slice_index = 0;
        accept((*dds_encoder).CreateNewFrame(
            &mut new_frame,
            &mut array_index,
            &mut mip_level,
            &mut slice_index,
        ));
        release(new_frame.cast());
        release(dds_encoder.cast());
        release(out_encoder.cast());
        release(out_stream.cast());
    }
}

#[test]
fn wic_jpeg_decode_encode_and_planar_frame_methods_execute() {
    let com = Com::new().unwrap();
    unsafe {
        let (stream, decoder) = encoded_decoder(com.factory, &GUID_ContainerFormatJpeg);
        assert!(!decoder.is_null());
        let frame = first_frame(decoder);
        assert!(!frame.is_null());
        let jpeg = query::<IWICJpegFrameDecode>(frame.cast(), &IWICJpegFrameDecode::uuidof());
        assert!(!jpeg.is_null());
        let mut supported = 0;
        accept((*jpeg).DoesSupportIndexing(&mut supported));
        accept((*jpeg).SetIndexing(WICJpegIndexingOptionsGenerateOnDemand, 1));
        accept((*jpeg).ClearIndexing());
        let mut ac = zeroed();
        accept((*jpeg).GetAcHuffmanTable(0, 0, &mut ac));
        let mut dc = zeroed();
        accept((*jpeg).GetDcHuffmanTable(0, 0, &mut dc));
        let mut quant = zeroed();
        accept((*jpeg).GetQuantizationTable(0, 0, &mut quant));
        let mut frame_header = zeroed();
        accept((*jpeg).GetFrameHeader(&mut frame_header));
        let mut scan_header = zeroed();
        accept((*jpeg).GetScanHeader(0, &mut scan_header));
        let mut scan = [0u8; 2048];
        let mut actual = 0;
        accept((*jpeg).CopyScan(0, 0, 2048, scan.as_mut_ptr(), &mut actual));
        let mut minimal = [0u8; 2048];
        let mut minimal_actual = 0;
        accept((*jpeg).CopyMinimalStream(0, 2048, minimal.as_mut_ptr(), &mut minimal_actual));
        release(jpeg.cast());

        let planar = query::<IWICPlanarBitmapSourceTransform>(
            frame.cast(),
            &IWICPlanarBitmapSourceTransform::uuidof(),
        );
        assert!(!planar.is_null());
        let formats = [GUID_WICPixelFormat8bppY, GUID_WICPixelFormat8bppCb, GUID_WICPixelFormat8bppCr];
        let mut descriptions = [WICBitmapPlaneDescription {
            Format: GUID_WICPixelFormat8bppY,
            Width: 2,
            Height: 2,
        }; 3];
        let mut width = 2;
        let mut height = 2;
        let mut planar_supported = 0;
        accept((*planar).DoesSupportTransform(
            &mut width,
            &mut height,
            0,
            WICPlanarOptionsDefault,
            formats.as_ptr(),
            descriptions.as_mut_ptr(),
            3,
            &mut planar_supported,
        ));
        let mut y = [0u8; 16];
        let mut cb = [0u8; 16];
        let mut cr = [0u8; 16];
        let planes = [
            WICBitmapPlane { Format: formats[0], pbBuffer: y.as_mut_ptr(), cbStride: 2, cbBufferSize: 16 },
            WICBitmapPlane { Format: formats[1], pbBuffer: cb.as_mut_ptr(), cbStride: 2, cbBufferSize: 16 },
            WICBitmapPlane { Format: formats[2], pbBuffer: cr.as_mut_ptr(), cbStride: 2, cbBufferSize: 16 },
        ];
        accept((*planar).CopyPixels(ptr::null(), 2, 2, 0, WICPlanarOptionsDefault, planes.as_ptr(), 3));
        release(planar.cast());
        release(frame.cast());
        release(decoder.cast());
        release(stream.cast());

        let (out_stream, out_encoder, out_frame) = encoder(com.factory, &GUID_ContainerFormatJpeg);
        assert!(!out_frame.is_null());
        let jpeg_encode = query::<IWICJpegFrameEncode>(out_frame.cast(), &IWICJpegFrameEncode::uuidof());
        assert!(!jpeg_encode.is_null());
        accept((*jpeg_encode).GetAcHuffmanTable(0, 0, &mut ac));
        accept((*jpeg_encode).GetDcHuffmanTable(0, 0, &mut dc));
        accept((*jpeg_encode).GetQuantizationTable(0, 0, &mut quant));
        accept((*jpeg_encode).WriteScan(scan.len() as u32, scan.as_ptr()));
        release(jpeg_encode.cast());

        let planar_encode = query::<IWICPlanarBitmapFrameEncode>(
            out_frame.cast(),
            &IWICPlanarBitmapFrameEncode::uuidof(),
        );
        assert!(!planar_encode.is_null());
        accept((*planar_encode).WritePixels(2, planes.as_ptr(), 3));
        let bitmap = create_bitmap(com.factory, 2, 2);
        let sources = [bitmap.cast::<winapi::um::wincodec::IWICBitmapSource>()];
        accept((*planar_encode).WriteSource(sources.as_ptr().cast(), 1, ptr::null()));
        release(bitmap.cast());
        release(planar_encode.cast());
        release(out_frame.cast());
        release(out_encoder.cast());
        release(out_stream.cast());
    }
}

#[test]
fn wic_fast_metadata_persist_stream_and_progress_methods_execute() {
    use winapi::um::wincodecsdk::{GUID_MetadataFormatChunktEXt, IWICComponentFactory};
    let com = Com::new().unwrap();
    unsafe {
        let (stream, decoder) = encoded_decoder(com.factory, &GUID_ContainerFormatTiff);
        assert!(!decoder.is_null());
        let frame = first_frame(decoder);
        assert!(!frame.is_null());
        let mut fast = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateFastMetadataEncoderFromFrameDecode(frame, &mut fast),
            S_OK
        );
        let fast: *mut IWICFastMetadataEncoder = fast;
        let mut writer = ptr::null_mut();
        accept((*fast).GetMetadataQueryWriter(&mut writer));
        release(writer.cast());
        accept((*fast).Commit());
        release(fast.cast());
        release(frame.cast());
        release(decoder.cast());
        release(stream.cast());

        let mut component_factory = ptr::null_mut();
        assert_eq!(
            (*com.factory).QueryInterface(&IWICComponentFactory::uuidof(), &mut component_factory),
            S_OK
        );
        let component_factory: *mut IWICComponentFactory = component_factory.cast();
        let mut metadata_writer = ptr::null_mut();
        assert_eq!(
            (*component_factory).CreateMetadataWriter(
                &GUID_MetadataFormatChunktEXt,
                ptr::null(),
                0,
                &mut metadata_writer,
            ),
            S_OK
        );
        let persist = query::<IWICPersistStream>(metadata_writer.cast(), &IWICPersistStream::uuidof());
        if !persist.is_null() {
            let memory = native::wic::memory_stream();
            accept((*persist).LoadEx(memory, ptr::null(), 0));
            accept((*persist).SaveEx(memory, 0, 1));
            release(memory.cast());
            release(persist.cast());
        }
        release(metadata_writer.cast());
        release(component_factory.cast());

        let (png_stream, png_decoder) = encoded_decoder(com.factory, &GUID_ContainerFormatPng);
        let progress = query::<IWICBitmapCodecProgressNotification>(
            png_decoder.cast(),
            &IWICBitmapCodecProgressNotification::uuidof(),
        );
        if !progress.is_null() {
            accept((*progress).RegisterProgressNotification(None, ptr::null_mut(), 0));
            release(progress.cast());
        }
        release(png_decoder.cast());
        release(png_stream.cast());
        let (enc_stream, enc, enc_frame) = encoder(com.factory, &GUID_ContainerFormatPng);
        let enc_progress = query::<IWICBitmapCodecProgressNotification>(
            enc.cast(),
            &IWICBitmapCodecProgressNotification::uuidof(),
        );
        if !enc_progress.is_null() {
            accept((*enc_progress).RegisterProgressNotification(None, ptr::null_mut(), 0));
            release(enc_progress.cast());
        }
        release(enc_frame.cast());
        release(enc.cast());
        release(enc_stream.cast());
    }
}

#[test]
fn wic_heif_chain_display_d3d_and_source_transform2_methods_execute() {
    use native::wic::{
        IID_IWICBitmapFrameChainReader_VALUE, IID_IWICBitmapFrameChainWriter_VALUE,
        IID_IWICBitmapSourceTransform2_VALUE, IID_IWICD3DTextureSource_VALUE,
        IID_IWICDisplayAdaptationControl2_VALUE, IID_IWICDisplayAdaptationControl_VALUE,
    };
    use native::wic_extra::{
        IWICBitmapFrameChainReader, IWICBitmapFrameChainWriter, IWICBitmapSourceTransform2,
        IWICD3DTextureSource, IWICDisplayAdaptationControl, IWICDisplayAdaptationControl2,
    };
    let com = Com::new().unwrap();
    unsafe {
        let (stream, decoder) = encoded_decoder(com.factory, &GUID_CONTAINERFORMATHEIF_VALUE);
        assert!(!decoder.is_null(), "HEIF codec is present on this Windows installation");
        let frame = first_frame(decoder);
        assert!(!frame.is_null());

        let transform2 = query::<IWICBitmapSourceTransform2>(frame.cast(), &IID_IWICBitmapSourceTransform2_VALUE);
        assert!(!transform2.is_null());
        let mut contexts = [ptr::null_mut(); 2];
        let mut actual_contexts = 0;
        accept((*transform2).GetColorContextsForPixelFormat(
            &GUID_WICPixelFormat32bppBGRA,
            2,
            contexts.as_mut_ptr(),
            &mut actual_contexts,
        ));
        for context in contexts {
            release(context.cast());
        }
        release(transform2.cast());

        let chain = query::<IWICBitmapFrameChainReader>(frame.cast(), &IID_IWICBitmapFrameChainReader_VALUE);
        assert!(!chain.is_null());
        for chain_type in 1..=7 {
            let mut count = 0;
            accept((*chain).GetChainedFrameCount(chain_type, &mut count));
            let mut chained = ptr::null_mut();
            accept((*chain).GetChainedFrame(chain_type, 0, &mut chained));
            release(chained.cast());
        }
        release(chain.cast());

        let display = query::<IWICDisplayAdaptationControl>(
            frame.cast(),
            &IID_IWICDisplayAdaptationControl_VALUE,
        );
        assert!(!display.is_null());
        let mut supported = 0;
        accept((*display).DoesSupportChangingMaxLuminance(&GUID_WICPixelFormat32bppBGRA, &mut supported));
        accept((*display).SetDisplayMaxLuminance(1000.0));
        let mut luminance = 0.0;
        accept((*display).GetDisplayMaxLuminance(&mut luminance));
        release(display.cast());

        let display2 = query::<IWICDisplayAdaptationControl2>(
            frame.cast(),
            &IID_IWICDisplayAdaptationControl2_VALUE,
        );
        assert!(!display2.is_null());
        accept((*display2).SetSdrWhiteLevel(203.0));
        let mut white = 0.0;
        accept((*display2).GetSdrWhiteLevel(&mut white));
        accept((*display2).SetToneMappingMode(1));
        let mut mode = 0;
        accept((*display2).GetToneMappingMode(&mut mode));
        let mut mode_supported = 0;
        accept((*display2).DoesSupportToneMappingMode(1, &mut mode_supported));
        release(display2.cast());

        let d3d = query::<IWICD3DTextureSource>(frame.cast(), &IID_IWICD3DTextureSource_VALUE);
        assert!(!d3d.is_null());
        let d3d11_device_iid = native::wic::guid(
            0xdb6f6ddb,
            0xac77,
            0x4e88,
            [0x82, 0x53, 0x81, 0x9d, 0xf9, 0xbb, 0xf1, 0x40],
        );
        let mut d3d_supported = 0;
        accept((*d3d).DoesSupportD3DDeviceType(&d3d11_device_iid, &mut d3d_supported));
        let mut options = ptr::null_mut();
        accept((*d3d).GetD3DTextureOptions(&mut options));
        release(options.cast());
        let mut texture = ptr::null_mut();
        accept((*d3d).GetTexture(ptr::null_mut(), ptr::null(), &d3d11_device_iid, &mut texture));
        release(texture.cast());
        let rect = winapi::um::wincodec::WICRect { X: 0, Y: 0, Width: 1, Height: 1 };
        let mut transformed = ptr::null_mut();
        accept((*d3d).GetTransformedTexture(
            &rect,
            1,
            1,
            &GUID_WICPixelFormat32bppBGRA,
            0,
            ptr::null_mut(),
            ptr::null(),
            &d3d11_device_iid,
            &mut transformed,
        ));
        release(transformed.cast());
        release(d3d.cast());
        release(frame.cast());
        release(decoder.cast());
        release(stream.cast());

        let (out_stream, out_encoder, out_frame) = encoder(com.factory, &GUID_CONTAINERFORMATHEIF_VALUE);
        assert!(!out_frame.is_null());
        let chain_writer = query::<IWICBitmapFrameChainWriter>(
            out_frame.cast(),
            &IID_IWICBitmapFrameChainWriter_VALUE,
        );
        assert!(!chain_writer.is_null());
        for chain_type in 1..=7 {
            let mut chain_supported = 0;
            accept((*chain_writer).DoesSupportChainType(chain_type, &mut chain_supported));
        }
        let mut appended = ptr::null_mut();
        let mut appended_bag = ptr::null_mut();
        accept((*chain_writer).AppendFrameToChain(7, &mut appended, &mut appended_bag));
        release(appended.cast());
        release(appended_bag.cast());
        release(chain_writer.cast());
        release(out_frame.cast());
        release(out_encoder.cast());
        release(out_stream.cast());
    }
}

#[test]
fn wic_tone_mapper_and_planar_format_converter_methods_execute() {
    use native::wic_extra::{IWICBitmapToneMapper, IWICImagingFactory3, IID_IWICIMAGINGFACTORY3_VALUE};
    use winapi::um::wincodec::GUID_WICPixelFormat128bppRGBAFloat;
    let com = Com::new().unwrap();
    unsafe {
        let factory3 = query::<IWICImagingFactory3>(com.factory.cast(), &IID_IWICIMAGINGFACTORY3_VALUE);
        assert!(!factory3.is_null());
        let bitmap = create_bitmap(com.factory, 2, 2);
        for hdr in [true, false] {
            let mut mapper = ptr::null_mut();
            accept((*factory3).CreateBitmapToneMapper(&mut mapper));
            if !mapper.is_null() {
                let mapper: *mut IWICBitmapToneMapper = mapper;
                let hr = if hdr {
                    (*mapper).InitializeForHdrTarget(
                        bitmap.cast(),
                        &GUID_WICPixelFormat128bppRGBAFloat,
                        1000.0,
                        203.0,
                        1,
                    )
                } else {
                    (*mapper).InitializeForSdrTarget(bitmap.cast(), &GUID_WICPixelFormat32bppBGRA, 1)
                };
                accept(hr);
                release(mapper.cast());
            }
        }
        release(factory3.cast());
        release(bitmap.cast());

        let mut converter = ptr::null_mut();
        assert_eq!((*com.factory).CreateFormatConverter(&mut converter), S_OK);
        let planar = query::<IWICPlanarFormatConverter>(converter.cast(), &IWICPlanarFormatConverter::uuidof());
        if !planar.is_null() {
            let formats = [GUID_WICPixelFormat8bppY];
            let mut can = 0;
            accept((*planar).CanConvert(formats.as_ptr(), 1, &GUID_WICPixelFormat32bppBGRA, &mut can));
            let plane_bitmap = create_bitmap(com.factory, 2, 2);
            let planes = [plane_bitmap.cast::<winapi::um::wincodec::IWICBitmapSource>()];
            accept((*planar).Initialize(
                planes.as_ptr().cast(),
                1,
                &GUID_WICPixelFormat32bppBGRA,
                0,
                ptr::null_mut(),
                0.0,
                0,
            ));
            release(plane_bitmap.cast());
            release(planar.cast());
        }
        release(converter.cast());
    }
}
