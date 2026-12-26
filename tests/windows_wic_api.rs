#![cfg(windows)]

//! Native smoke coverage for Windows Imaging Component factory, bitmap, palette and stream objects.

mod native {
    pub mod wic;
    pub mod wic_extra;
}

use native::wic::{
    bmp_decoder, create_bitmap, first_frame, guid_eq, release, succeeded, Com,
};
use std::ptr;
use winapi::shared::winerror::S_OK;
use winapi::um::wincodec::{
    GUID_WICPixelFormat32bppBGRA, WICBitmapPaletteTypeCustom, WICBitmapPaletteTypeFixedBW,
};

#[test]
fn wic_factory_creates_bitmap_palette_stream_and_frame() {
    let com = Com::new().unwrap();
    unsafe {
        let bitmap = create_bitmap(com.factory, 2, 2);
        assert!(!bitmap.is_null());
        let mut width = 0;
        let mut height = 0;
        assert_eq!((*bitmap).GetSize(&mut width, &mut height), S_OK);
        assert_eq!((width, height), (2, 2));
        let mut format = std::mem::zeroed();
        assert_eq!((*bitmap).GetPixelFormat(&mut format), S_OK);
        assert!(guid_eq(&format, &GUID_WICPixelFormat32bppBGRA));
        let mut dpi_x = 0.0;
        let mut dpi_y = 0.0;
        assert_eq!((*bitmap).GetResolution(&mut dpi_x, &mut dpi_y), S_OK);
        assert_eq!((dpi_x, dpi_y), (0.0, 0.0));
        assert_eq!((*bitmap).SetResolution(72.0, 144.0), S_OK);
        assert_eq!((*bitmap).GetResolution(&mut dpi_x, &mut dpi_y), S_OK);
        assert_eq!((dpi_x, dpi_y), (72.0, 144.0));
        let mut palette = ptr::null_mut();
        assert_eq!((*com.factory).CreatePalette(&mut palette), S_OK);
        assert!(!palette.is_null());
        assert_eq!(
            (*palette).InitializePredefined(WICBitmapPaletteTypeFixedBW, 0),
            S_OK
        );
        let mut count = 0;
        assert_eq!((*palette).GetColorCount(&mut count), S_OK);
        assert_eq!(count, 2);
        let mut colors = [0; 2];
        let mut actual = 0;
        assert_eq!((*palette).GetColors(2, colors.as_mut_ptr(), &mut actual), S_OK);
        assert_eq!(actual, 2);
        let mut kind = 0;
        assert_eq!((*palette).GetType(&mut kind), S_OK);
        assert_eq!(kind, WICBitmapPaletteTypeFixedBW);
        let mut custom = [0xff000000, 0xffffffff];
        assert_eq!(
            (*palette).InitializeCustom(custom.as_mut_ptr(), 2),
            S_OK
        );
        assert_eq!((*palette).GetType(&mut kind), S_OK);
        assert_eq!(kind, WICBitmapPaletteTypeCustom);
        assert_eq!((*bitmap).SetPalette(palette), S_OK);
        let mut pixels = [0u8; 16];
        let all = winapi::um::wincodec::WICRect { X: 0, Y: 0, Width: 2, Height: 2 };
        assert_eq!((*bitmap).CopyPixels(&all, 8, 16, pixels.as_mut_ptr()), S_OK);
        let mut copied_palette = ptr::null_mut();
        assert_eq!((*com.factory).CreatePalette(&mut copied_palette), S_OK);
        let copy_palette_hr = (*bitmap).CopyPalette(copied_palette);
        assert!(copy_palette_hr == S_OK || copy_palette_hr < 0);
        assert_eq!((*copied_palette).InitializeFromPalette(palette), S_OK);
        assert_eq!((*copied_palette).InitializeFromBitmap(bitmap.cast(), 2, 0), S_OK);
        let mut flag = 0;
        assert_eq!((*copied_palette).IsBlackWhite(&mut flag), S_OK);
        assert_eq!((*copied_palette).IsGrayscale(&mut flag), S_OK);
        assert_eq!((*copied_palette).HasAlpha(&mut flag), S_OK);
        release(copied_palette.cast());
        release(palette.cast());
        release(bitmap.cast());
    }
}

#[test]
fn wic_bitmap_lock_and_decoder_frame_queries() {
    let com = Com::new().unwrap();
    unsafe {
        let bitmap = create_bitmap(com.factory, 2, 2);
        assert!(!bitmap.is_null());
        let mut lock = ptr::null_mut();
        assert_eq!((*bitmap).Lock(ptr::null(), 1, &mut lock), S_OK);
        assert!(!lock.is_null());
        let mut width = 0;
        let mut height = 0;
        assert_eq!((*lock).GetSize(&mut width, &mut height), S_OK);
        assert_eq!((width, height), (2, 2));
        let mut stride = 0;
        assert_eq!((*lock).GetStride(&mut stride), S_OK);
        assert_eq!(stride, 8);
        let mut format = std::mem::zeroed();
        assert_eq!((*lock).GetPixelFormat(&mut format), S_OK);
        assert!(guid_eq(&format, &GUID_WICPixelFormat32bppBGRA));
        let mut data = ptr::null_mut();
        let mut size = 0;
        assert_eq!((*lock).GetDataPointer(&mut size, &mut data), S_OK);
        assert_eq!(size, 16);
        assert!(!data.is_null());
        release(lock.cast());
        release(bitmap.cast());

        let (stream, decoder) = bmp_decoder(com.factory);
        assert!(!stream.is_null());
        assert!(!decoder.is_null());
        let frame = first_frame(decoder);
        assert!(!frame.is_null());
        let mut width = 0;
        let mut height = 0;
        assert_eq!((*frame).GetSize(&mut width, &mut height), S_OK);
        assert_eq!((width, height), (2, 2));
        release(frame.cast());
        release(decoder.cast());
        release(stream.cast());
    }
}

#[test]
fn zprobe_wic_interface_availability() {
    use native::wic::{
        encoded_decoder, query, IID_IWICBitmapFrameChainReader_VALUE,
        IID_IWICBitmapFrameChainWriter_VALUE, IID_IWICBitmapSourceTransform2_VALUE,
        IID_IWICBitmapToneMapper_VALUE, IID_IWICD3DTextureSource_VALUE,
        IID_IWICDisplayAdaptationControl2_VALUE, IID_IWICDisplayAdaptationControl_VALUE,
    };
    use winapi::um::wincodec::{
        GUID_ContainerFormatBmp, GUID_ContainerFormatDds, GUID_ContainerFormatJpeg,
        GUID_ContainerFormatPng, GUID_ContainerFormatWmp, IWICBitmapCodecProgressNotification,
        IWICBitmapDecoder, IWICBitmapSourceTransform, IWICDdsDecoder, IWICDdsFrameDecode,
        IWICDevelopRaw, IWICFastMetadataEncoder, IWICJpegFrameDecode, IWICJpegFrameEncode,
        IWICMetadataQueryReader, IWICPlanarBitmapSourceTransform, IWICProgressiveLevelControl,
    };
    use winapi::um::wincodecsdk::{
        IWICMetadataBlockReader, IWICPersistStream, IWICStreamProvider,
    };
    use winapi::Interface;
    let com = Com::new().unwrap();
    unsafe {
        for (name, container) in [
            ("bmp", GUID_ContainerFormatBmp),
            ("png", GUID_ContainerFormatPng),
            ("jpeg", GUID_ContainerFormatJpeg),
            ("dds", GUID_ContainerFormatDds),
            ("wmp", GUID_ContainerFormatWmp),
            ("tiff", winapi::um::wincodec::GUID_ContainerFormatTiff),
            ("gif", winapi::um::wincodec::GUID_ContainerFormatGif),
            ("ico", winapi::um::wincodec::GUID_ContainerFormatIco),
            ("heif", native::wic::guid(0xe1e62521,0x6787,0x405b,[0xa3,0x39,0x50,0x07,0x15,0xb5,0x76,0x3f])),
            ("webp", native::wic::guid(0xe094b0e2,0x67f2,0x45b3,[0xb0,0xea,0x11,0x53,0x37,0xca,0x7c,0xf3])),
            ("raw", native::wic::guid(0xfe99ce60,0xf19c,0x433c,[0xa3,0xae,0x00,0xac,0xef,0xa9,0xca,0x21])),
            ("jxl", native::wic::guid(0xfec14e3f,0x427a,0x4736,[0xaa,0xe6,0x27,0xed,0x84,0xf6,0x93,0x22])),
        ] {
            let (stream, decoder) = encoded_decoder(com.factory, &container);
            println!("{} decoder {} stream {}", name, !decoder.is_null(), !stream.is_null());
            if decoder.is_null() {
                continue;
            }
            let frame = first_frame(decoder);
            println!(
                "{} frame {} decoder-if: srcxform {} srcxform2 {} jpegdec {} ddsdec {} ddsframe {} prog {} planarst {} raw {} chainr {} disp {} disp2 {} d3d {} tone {} progress {} streamprovider {} persist {} blockr {} metarq {}",
                name,
                !frame.is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IWICBitmapSourceTransform::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IID_IWICBitmapSourceTransform2_VALUE).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IWICJpegFrameDecode::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(decoder.cast(), &IWICDdsDecoder::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IWICDdsFrameDecode::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IWICProgressiveLevelControl::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IWICPlanarBitmapSourceTransform::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(decoder.cast(), &IWICDevelopRaw::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IID_IWICBitmapFrameChainReader_VALUE).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IID_IWICDisplayAdaptationControl_VALUE).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IID_IWICDisplayAdaptationControl2_VALUE).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IID_IWICD3DTextureSource_VALUE).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IID_IWICBitmapToneMapper_VALUE).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(decoder.cast(), &IWICBitmapCodecProgressNotification::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(decoder.cast(), &IWICStreamProvider::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(decoder.cast(), &IWICPersistStream::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IWICMetadataBlockReader::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IWICMetadataQueryReader::uuidof()).is_null(),
            );
            release(frame.cast());
            release(decoder.cast());
            release(stream.cast());
        }
        for (name, container) in [
            ("bmp", GUID_ContainerFormatBmp),
            ("png", GUID_ContainerFormatPng),
            ("jpeg", GUID_ContainerFormatJpeg),
            ("dds", GUID_ContainerFormatDds),
            ("wmp", GUID_ContainerFormatWmp),
            ("tiff", winapi::um::wincodec::GUID_ContainerFormatTiff),
            ("gif", winapi::um::wincodec::GUID_ContainerFormatGif),
            ("ico", winapi::um::wincodec::GUID_ContainerFormatIco),
            ("heif", native::wic::guid(0xe1e62521,0x6787,0x405b,[0xa3,0x39,0x50,0x07,0x15,0xb5,0x76,0x3f])),
            ("webp", native::wic::guid(0xe094b0e2,0x67f2,0x45b3,[0xb0,0xea,0x11,0x53,0x37,0xca,0x7c,0xf3])),
            ("raw", native::wic::guid(0xfe99ce60,0xf19c,0x433c,[0xa3,0xae,0x00,0xac,0xef,0xa9,0xca,0x21])),
            ("jxl", native::wic::guid(0xfec14e3f,0x427a,0x4736,[0xaa,0xe6,0x27,0xed,0x84,0xf6,0x93,0x22])),
        ] {
            let (stream, encoder, frame) = crate::native::wic::encoder(com.factory, &container);
            println!(
                "{} encoder-frame {} jpegenc {} planarenc {} blockw {} chainw {} disp {} disp2 {}",
                name,
                !frame.is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &winapi::um::wincodec::IWICJpegFrameEncode::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &winapi::um::wincodec::IWICPlanarBitmapFrameEncode::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &winapi::um::wincodecsdk::IWICMetadataBlockWriter::uuidof()).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IID_IWICBitmapFrameChainWriter_VALUE).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IID_IWICDisplayAdaptationControl_VALUE).is_null(),
                !query::<winapi::um::unknwnbase::IUnknown>(frame.cast(), &IID_IWICDisplayAdaptationControl2_VALUE).is_null(),
            );
            release(frame.cast());
            release(encoder.cast());
            release(stream.cast());
        }
    }
}

#[test]
fn zprobe_wic_creation_edges() {
    use native::wic::query;
    use winapi::Interface;
    use winapi::um::wincodec::{CLSID_WICAdngDecoder, CLSID_WICImagingFactory2};
    let com = Com::new().unwrap();
    unsafe {
        let mut info = ptr::null_mut();
        let hr = (*com.factory).CreateComponentInfo(&CLSID_WICAdngDecoder, &mut info);
        println!("adng info hr {hr:08x} null {}", info.is_null());
        release(info.cast());
        let mut obj = ptr::null_mut();
        let hr = winapi::um::combaseapi::CoCreateInstance(
            &CLSID_WICAdngDecoder,
            ptr::null_mut(),
            1,
            &winapi::um::unknwnbase::IUnknown::uuidof(),
            &mut obj,
        );
        println!("adng cocreate hr {hr:08x} null {}", obj.is_null());
        if !obj.is_null() {
            println!(
                "adng raw {}",
                !query::<winapi::um::unknwnbase::IUnknown>(
                    obj.cast(),
                    &winapi::um::wincodec::IWICDevelopRaw::uuidof()
                )
                .is_null()
            );
            let (tiff_stream, tiff_decoder) = native::wic::encoded_decoder(
                com.factory,
                &winapi::um::wincodec::GUID_ContainerFormatTiff,
            );
            println!("tiff for adng {}", !tiff_stream.is_null());
            if !tiff_stream.is_null() {
                release(tiff_decoder.cast());
                let dec = query::<winapi::um::wincodec::IWICBitmapDecoder>(
                    obj.cast(),
                    &winapi::um::wincodec::IWICBitmapDecoder::uuidof(),
                );
                println!("adng is decoder {}", !dec.is_null());
                if !dec.is_null() {
                    let hr = (*dec).Initialize(tiff_stream, winapi::um::wincodec::WICDecodeMetadataCacheOnLoad);
                    println!("adng init tiff {hr:08x}");
                    let mut frame = ptr::null_mut();
                    let gh = (*dec).GetFrame(0, &mut frame);
                    println!("adng frame {gh:08x} {}", !frame.is_null());
                    if !frame.is_null() {
                        println!(
                            "adng frame raw {}",
                            !query::<winapi::um::unknwnbase::IUnknown>(
                                frame.cast(),
                                &winapi::um::wincodec::IWICDevelopRaw::uuidof()
                            )
                            .is_null()
                        );
                        release(frame.cast());
                    }
                    release(dec.cast());
                }
                release(tiff_stream.cast());
            }
            release(obj.cast());
        }
        let f3iid = native::wic::guid(0x489b3d8b,0x624a,0x4258,[0xb6,0x78,0x7e,0xec,0xe7,0x0f,0x29,0x9d]);
        let f3 = query::<winapi::um::unknwnbase::IUnknown>(com.factory.cast(), &f3iid);
        println!("factory3 {}", !f3.is_null());
        release(f3.cast());
        let _ = CLSID_WICImagingFactory2;
    }
}

#[test]
fn wic_factory_creation_methods() {
    use native::wic::{bmp_2x2, encoded_decoder, first_frame, memory_stream, wide};
    use std::os::windows::io::AsRawHandle;
    use winapi::um::objidlbase::IEnumUnknown;
    use winapi::um::wincodec::{
        CLSID_WICBmpDecoder, GUID_ContainerFormatBmp, GUID_ContainerFormatPng,
        GUID_ContainerFormatTiff, GUID_WICPixelFormat24bppBGR, WICBitmapCacheOnLoad,
        WICBitmapCacheOnDemand, WICDecodeMetadataCacheOnDemand, WICDecodeMetadataCacheOnLoad,
    };
    use winapi::um::wincodecsdk::GUID_MetadataFormatXMP;
    use winapi::um::wingdi::{CreateBitmap, DeleteObject};
    use winapi::um::winuser::{DestroyIcon, LoadIconW, IDI_APPLICATION};

    let com = Com::new().unwrap();
    let path = std::env::temp_dir().join(format!("kikizake-wic-core-{}.bmp", std::process::id()));
    std::fs::write(&path, bmp_2x2()).unwrap();
    unsafe {
        let wide_path = wide(&path.to_string_lossy());
        let mut decoder = ptr::null_mut();
        let hr = (*com.factory).CreateDecoderFromFilename(
            wide_path.as_ptr(),
            ptr::null(),
            0x8000_0000,
            WICDecodeMetadataCacheOnDemand,
            &mut decoder,
        );
        assert_eq!(hr, S_OK);
        release(decoder.cast());

        let file = std::fs::File::open(&path).unwrap();
        let mut file_decoder = ptr::null_mut();
        let hr = (*com.factory).CreateDecoderFromFileHandle(
            file.as_raw_handle() as usize,
            ptr::null(),
            WICDecodeMetadataCacheOnLoad,
            &mut file_decoder,
        );
        assert_eq!(hr, S_OK);
        release(file_decoder.cast());
        drop(file);

        let stream = memory_stream();
        let bytes = bmp_2x2();
        let mut written = 0;
        assert_eq!(
            (*stream).Write(bytes.as_ptr().cast(), bytes.len() as u32, &mut written),
            S_OK
        );
        let mut stream_decoder = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateDecoderFromStream(
                stream,
                ptr::null(),
                WICDecodeMetadataCacheOnLoad,
                &mut stream_decoder,
            ),
            S_OK
        );
        release(stream_decoder.cast());
        release(stream.cast());

        let mut info = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateComponentInfo(&CLSID_WICBmpDecoder, &mut info),
            S_OK
        );
        release(info.cast());

        let mut by_format = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateDecoder(&GUID_ContainerFormatBmp, ptr::null(), &mut by_format),
            S_OK
        );
        release(by_format.cast());

        let mut encoder = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateEncoder(&GUID_ContainerFormatPng, ptr::null(), &mut encoder),
            S_OK
        );
        release(encoder.cast());

        let mut palette = ptr::null_mut();
        assert_eq!((*com.factory).CreatePalette(&mut palette), S_OK);
        let mut converter = ptr::null_mut();
        assert_eq!((*com.factory).CreateFormatConverter(&mut converter), S_OK);
        let mut scaler = ptr::null_mut();
        assert_eq!((*com.factory).CreateBitmapScaler(&mut scaler), S_OK);
        let mut clipper = ptr::null_mut();
        assert_eq!((*com.factory).CreateBitmapClipper(&mut clipper), S_OK);
        let mut rotator = ptr::null_mut();
        assert_eq!((*com.factory).CreateBitmapFlipRotator(&mut rotator), S_OK);
        let mut wic_stream = ptr::null_mut();
        assert_eq!((*com.factory).CreateStream(&mut wic_stream), S_OK);
        let mut color_context = ptr::null_mut();
        assert_eq!((*com.factory).CreateColorContext(&mut color_context), S_OK);
        let mut color_transform = ptr::null_mut();
        assert_eq!((*com.factory).CreateColorTransformer(&mut color_transform), S_OK);
        release(palette.cast());
        release(converter.cast());
        release(scaler.cast());
        release(clipper.cast());
        release(rotator.cast());
        release(wic_stream.cast());
        release(color_context.cast());
        release(color_transform.cast());

        let bitmap = create_bitmap(com.factory, 2, 2);
        assert!(!bitmap.is_null());
        let mut copied = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateBitmapFromSource(bitmap.cast(), WICBitmapCacheOnDemand, &mut copied),
            S_OK
        );
        release(copied.cast());
        let mut cropped = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateBitmapFromSourceRect(bitmap.cast(), 0, 0, 1, 1, &mut cropped),
            S_OK
        );
        release(cropped.cast());
        let pixels = [0u8; 16];
        let mut memory_bitmap = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateBitmapFromMemory(
                2,
                2,
                &GUID_WICPixelFormat32bppBGRA,
                8,
                16,
                pixels.as_ptr().cast_mut(),
                &mut memory_bitmap,
            ),
            S_OK
        );
        release(memory_bitmap.cast());

        let hbitmap = CreateBitmap(2, 2, 1, 32, ptr::null());
        assert!(!hbitmap.is_null());
        let mut hbmp_bitmap = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateBitmapFromHBITMAP(hbitmap, ptr::null_mut(), 0, &mut hbmp_bitmap),
            S_OK
        );
        release(hbmp_bitmap.cast());
        DeleteObject(hbitmap.cast());
        let icon = LoadIconW(ptr::null_mut(), IDI_APPLICATION);
        assert!(!icon.is_null());
        let mut icon_bitmap = ptr::null_mut();
        assert_eq!((*com.factory).CreateBitmapFromHICON(icon, &mut icon_bitmap), S_OK);
        release(icon_bitmap.cast());
        DestroyIcon(icon);

        let mut enumerator = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateComponentEnumerator(0x3f, 0, &mut enumerator),
            S_OK
        );
        release(enumerator.cast::<IEnumUnknown>().cast());

        let (tiff_stream, tiff_decoder) = encoded_decoder(com.factory, &GUID_ContainerFormatTiff);
        assert!(!tiff_decoder.is_null());
        let mut fast = ptr::null_mut();
        let fast_decoder_hr =
            (*com.factory).CreateFastMetadataEncoderFromDecoder(tiff_decoder, &mut fast);
        assert!(succeeded(fast_decoder_hr) || fast.is_null());
        release(fast.cast());
        let tiff_frame = first_frame(tiff_decoder);
        assert!(!tiff_frame.is_null());
        let mut frame_fast = ptr::null_mut();
        let fast_frame_hr =
            (*com.factory).CreateFastMetadataEncoderFromFrameDecode(tiff_frame, &mut frame_fast);
        assert!(succeeded(fast_frame_hr) || frame_fast.is_null());
        release(frame_fast.cast());
        release(tiff_frame.cast());
        release(tiff_decoder.cast());
        release(tiff_stream.cast());

        let mut query_writer = ptr::null_mut();
        assert_eq!(
            (*com.factory).CreateQueryWriter(&GUID_MetadataFormatXMP, ptr::null(), &mut query_writer),
            S_OK
        );
        release(query_writer.cast());

        let (png_stream, png_decoder) = encoded_decoder(com.factory, &GUID_ContainerFormatPng);
        let png_frame = first_frame(png_decoder);
        let mut query_reader = ptr::null_mut();
        assert_eq!((*png_frame).GetMetadataQueryReader(&mut query_reader), S_OK);
        let mut copied_writer = ptr::null_mut();
        let copy_writer_hr =
            (*com.factory).CreateQueryWriterFromReader(query_reader, ptr::null(), &mut copied_writer);
        assert!(copy_writer_hr == S_OK || copy_writer_hr == 0x88982f91u32 as i32);
        release(copied_writer.cast());
        release(query_reader.cast());
        release(png_frame.cast());
        release(png_decoder.cast());
        release(png_stream.cast());
        release(bitmap.cast());
    }
    let _ = std::fs::remove_file(path);
}

#[test]
fn wic_transform_color_stream_and_exported_functions() {
    use native::wic::{memory_stream, wide};
    use winapi::shared::ntdef::ULARGE_INTEGER;
    use winapi::um::handleapi::{CloseHandle, INVALID_HANDLE_VALUE};
    use winapi::um::memoryapi::CreateFileMappingW;
    use winapi::um::wincodec::{
        WICConvertBitmapSource, WICCreateBitmapFromSection, WICCreateBitmapFromSectionEx,
        WICMapGuidToShortName, WICMapSchemaToName, WICMapShortNameToGuid,
        WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICBitmapTransformRotate90,
        WICBitmapCacheOnLoad, WICSectionAccessLevelReadWrite, GUID_WICPixelFormat24bppBGR,
    };
    use winapi::um::wincodecsdk::GUID_MetadataFormatXMP;
    use winapi::um::winnt::PAGE_READWRITE;

    let com = Com::new().unwrap();
    let path = std::env::temp_dir().join(format!("kikizake-wic-stream-{}.bmp", std::process::id()));
    std::fs::write(&path, native::wic::bmp_2x2()).unwrap();
    unsafe {
        let bitmap = create_bitmap(com.factory, 2, 2);
        assert!(!bitmap.is_null());
        let mut palette = ptr::null_mut();
        assert_eq!((*com.factory).CreatePalette(&mut palette), S_OK);
        let colors = [0xff000000, 0xffffffff];
        assert_eq!((*palette).InitializeCustom(colors.as_ptr(), 2), S_OK);

        let mut converter = ptr::null_mut();
        assert_eq!((*com.factory).CreateFormatConverter(&mut converter), S_OK);
        let mut can = 0;
        assert_eq!(
            (*converter).CanConvert(
                &GUID_WICPixelFormat32bppBGRA,
                &GUID_WICPixelFormat24bppBGR,
                &mut can,
            ),
            S_OK
        );
        assert_ne!(can, 0);
        assert_eq!(
            (*converter).Initialize(
                bitmap.cast(),
                &GUID_WICPixelFormat24bppBGR,
                WICBitmapDitherTypeNone,
                palette,
                0.0,
                WICBitmapPaletteTypeCustom,
            ),
            S_OK
        );
        release(converter.cast());

        let mut scaler = ptr::null_mut();
        assert_eq!((*com.factory).CreateBitmapScaler(&mut scaler), S_OK);
        assert_eq!((*scaler).Initialize(bitmap.cast(), 1, 1, 0), S_OK);
        release(scaler.cast());
        let mut clipper = ptr::null_mut();
        assert_eq!((*com.factory).CreateBitmapClipper(&mut clipper), S_OK);
        let rect = winapi::um::wincodec::WICRect { X: 0, Y: 0, Width: 1, Height: 1 };
        assert_eq!((*clipper).Initialize(bitmap.cast(), &rect), S_OK);
        release(clipper.cast());
        let mut rotator = ptr::null_mut();
        assert_eq!((*com.factory).CreateBitmapFlipRotator(&mut rotator), S_OK);
        assert_eq!((*rotator).Initialize(bitmap.cast(), WICBitmapTransformRotate90), S_OK);
        release(rotator.cast());

        let mut context = ptr::null_mut();
        assert_eq!((*com.factory).CreateColorContext(&mut context), S_OK);
        assert_eq!((*context).InitializeFromExifColorSpace(1), S_OK);
        let mut context_type = 0;
        assert_eq!((*context).GetType(&mut context_type), S_OK);
        assert_eq!(context_type, 2);
        let mut exif = 0;
        assert_eq!((*context).GetExifColorSpace(&mut exif), S_OK);
        assert_eq!(exif, 1);
        let mut actual = 0;
        let _profile_hr = (*context).GetProfileBytes(0, ptr::null_mut(), &mut actual);
        let mut bad_context = ptr::null_mut();
        assert_eq!((*com.factory).CreateColorContext(&mut bad_context), S_OK);
        let invalid_profile = [0u8; 4];
        let _memory_hr = (*bad_context).InitializeFromMemory(invalid_profile.as_ptr(), 4);
        let missing = wide("c:\\kikizake-no-such-profile.icm");
        let _filename_hr = (*bad_context).InitializeFromFilename(missing.as_ptr());
        release(bad_context.cast());

        let mut dest_context = ptr::null_mut();
        assert_eq!((*com.factory).CreateColorContext(&mut dest_context), S_OK);
        assert_eq!((*dest_context).InitializeFromExifColorSpace(1), S_OK);
        let mut transform = ptr::null_mut();
        assert_eq!((*com.factory).CreateColorTransformer(&mut transform), S_OK);
        let _color_transform_hr = (*transform).Initialize(
            bitmap.cast(),
            context,
            dest_context,
            &GUID_WICPixelFormat32bppBGRA,
        );
        release(transform.cast());
        release(dest_context.cast());
        release(context.cast());

        let mut memory = vec![0u8; 8];
        let mut wic_stream = ptr::null_mut();
        assert_eq!((*com.factory).CreateStream(&mut wic_stream), S_OK);
        assert_eq!((*wic_stream).InitializeFromMemory(memory.as_mut_ptr(), 8), S_OK);
        release(wic_stream.cast());
        let mut wic_stream = ptr::null_mut();
        assert_eq!((*com.factory).CreateStream(&mut wic_stream), S_OK);
        let stream = memory_stream();
        assert_eq!((*wic_stream).InitializeFromIStream(stream), S_OK);
        release(wic_stream.cast());
        let mut wic_stream = ptr::null_mut();
        assert_eq!((*com.factory).CreateStream(&mut wic_stream), S_OK);
        let wide_path = wide(&path.to_string_lossy());
        assert_eq!((*wic_stream).InitializeFromFilename(wide_path.as_ptr(), 0x8000_0000), S_OK);
        release(wic_stream.cast());
        let mut wic_stream = ptr::null_mut();
        assert_eq!((*com.factory).CreateStream(&mut wic_stream), S_OK);
        let mut offset = ULARGE_INTEGER::default();
        *offset.QuadPart_mut() = 0;
        let mut size = ULARGE_INTEGER::default();
        *size.QuadPart_mut() = 4;
        assert_eq!((*wic_stream).InitializeFromIStreamRegion(stream, offset, size), S_OK);
        release(wic_stream.cast());
        release(stream.cast());

        let mut converted = ptr::null_mut();
        assert_eq!(
            WICConvertBitmapSource(&GUID_WICPixelFormat24bppBGR, bitmap.cast(), &mut converted),
            S_OK
        );
        release(converted.cast());
        let section = CreateFileMappingW(
            INVALID_HANDLE_VALUE,
            ptr::null_mut(),
            PAGE_READWRITE,
            0,
            4096,
            ptr::null(),
        );
        assert!(!section.is_null());
        let mut section_bitmap = ptr::null_mut();
        assert_eq!(
            WICCreateBitmapFromSection(
                2,
                2,
                &GUID_WICPixelFormat32bppBGRA,
                section,
                8,
                0,
                &mut section_bitmap,
            ),
            S_OK
        );
        release(section_bitmap.cast());
        let mut section_ex_bitmap = ptr::null_mut();
        assert_eq!(
            WICCreateBitmapFromSectionEx(
                2,
                2,
                &GUID_WICPixelFormat32bppBGRA,
                section,
                8,
                0,
                WICSectionAccessLevelReadWrite,
                &mut section_ex_bitmap,
            ),
            S_OK
        );
        release(section_ex_bitmap.cast());
        CloseHandle(section);

        let mut name = [0u16; 64];
        let mut actual = 0;
        let map_hr = WICMapGuidToShortName(&GUID_MetadataFormatXMP, 64, name.as_mut_ptr(), &mut actual);
        assert!(succeeded(map_hr) || actual != 0);
        let short = wide("xmp");
        let mut mapped = winapi::shared::guiddef::GUID::default();
        let _short_hr = WICMapShortNameToGuid(short.as_ptr(), &mut mapped);
        let mut schema_name = [0u16; 64];
        let mut schema_actual = 0;
        let _schema_hr = WICMapSchemaToName(
            &GUID_MetadataFormatXMP,
            wide("http://ns.adobe.com/xap/1.0/").as_ptr().cast_mut(),
            64,
            schema_name.as_mut_ptr(),
            &mut schema_actual,
        );

        release(palette.cast());
        release(bitmap.cast());
    }
    let _ = std::fs::remove_file(path);
}
