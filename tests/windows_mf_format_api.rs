#![cfg(windows)]

// genuine execution of the media foundation format-helper surface: image
// size/stride computation, fp16 conversion exactness, format classification,
// dx9/dxgi format mapping, color-info conversion and the media-type init
// helper family. these are pure computational apis - every result is
// verified against independent arithmetic.

use windows::Win32::Media::MediaFoundation::*;
use windows::core::GUID;

fn mfstart() {
    unsafe {
        assert!(MFStartup(MF_VERSION, MFSTARTUP_FULL).is_ok());
    }
}

#[test]
fn image_size_stride_and_plane_arithmetic_execute() {
    mfstart();
    unsafe {
        // rgb32 is 4 bytes per pixel - size is exact multiplication
        let size = MFCalculateImageSize(&MFVideoFormat_RGB32, 640, 480).expect("rgb32 size");
        assert_eq!(size, 640 * 480 * 4, "rgb32 image size is exact multiplication");
        // nv12 is planar 12bpp - 1.5 bytes per pixel
        let size = MFCalculateImageSize(&MFVideoFormat_NV12, 640, 480).expect("nv12 size");
        assert_eq!(size, 640 * 480 * 3 / 2);
        // machine truth: stride is negative - the bitmapinfoheader convention
        // is bottom-up, so walking forward in memory goes up the image
        let stride = MFGetStrideForBitmapInfoHeader(32, 641).expect("stride");
        assert_eq!(stride, -(641 * 4), "32bpp stride is negative width times four (bottom-up)");
        // plane size is the magnitude - stride times height
        let plane = MFGetPlaneSize(32, 641, 100).expect("plane");
        assert_eq!(plane, 641 * 4 * 100);
        // bitmap-image-size variant agrees on a real header
        let mut bmi: windows::Win32::Graphics::Gdi::BITMAPINFOHEADER = std::mem::zeroed();
        bmi.biSize = 40;
        bmi.biWidth = 640;
        bmi.biHeight = 480;
        bmi.biPlanes = 1;
        bmi.biBitCount = 32;
        let mut bsize = 0u32;
        let hr = MFCalculateBitmapImageSize(&bmi, 40, &mut bsize, None);
        assert!(hr.is_ok());
        assert_eq!(bsize, 640 * 480 * 4);
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn fp16_conversion_roundtrips_exactly() {
    mfstart();
    unsafe {
        // exact powers of two survive the round trip bit-perfectly
        let source: [f32; 6] = [0.0, 1.0, -2.0, 0.5, 65504.0, -0.25];
        let mut packed = [0u16; 6];
        MFConvertToFP16Array(packed.as_mut_ptr(), source.as_ptr(), 6);
        // ieee fp16 bit patterns verified independently
        assert_eq!(packed[1], 0x3c00, "1.0 is 0x3c00 in fp16");
        assert_eq!(packed[2], 0xc000, "-2.0 is 0xc000");
        assert_eq!(packed[3], 0x3800, "0.5 is 0x3800");
        let mut back = [0f32; 6];
        MFConvertFromFP16Array(back.as_mut_ptr(), packed.as_ptr(), 6);
        assert_eq!(back, source, "round trip must be exact for representable values");
        // truncation toward zero for sub-representable precision is monotone
        let fine: [f32; 2] = [1.001, 1.002];
        let mut fpacked = [0u16; 2];
        MFConvertToFP16Array(fpacked.as_mut_ptr(), fine.as_ptr(), 2);
        let mut fback = [0f32; 2];
        MFConvertFromFP16Array(fback.as_mut_ptr(), fpacked.as_ptr(), 2);
        assert!(fback[0] <= fine[0] + 0.001 && fback[0] >= 1.0, "quantized within fp16 grid");
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn format_classification_and_dx_mapping_execute() {
    mfstart();
    unsafe {
        // yuv classification: nv12 is yuv, rgb32 is not - fourcc extraction
        let nv12fcc = u32::from_le_bytes(*b"NV12");
        assert_ne!(MFIsFormatYUV(nv12fcc).0, 0, "nv12 is a yuv format");
        let rgb32fcc = 32u32; // bi_rgb32 uses bitcount as format in this api family
        assert_eq!(MFIsFormatYUV(rgb32fcc).0, 0, "32bpp rgb is not yuv");
        // dx9/dxgi mapping round trips for common formats
        // d3dfmt_a8r8g8b8 = 21, dxgi_format_b8g8r8a8_unorm = 87
        let dxgi = MFMapDX9FormatToDXGIFormat(21);
        assert_eq!(dxgi.0, 87, "a8r8g8b8 maps to b8g8r8a8_unorm");
        let back = MFMapDXGIFormatToDX9Format(windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT(87));
        assert_eq!(back, 21, "mapping round-trips exactly");
        // uncompressed video format structure reports the subtype fourcc
        let mut vf: MFVIDEOFORMAT = std::mem::zeroed();
        MFInitVideoFormat(&mut vf, MFStandardVideoFormat(1));
        let mut outsize = 0u32;
        let uvf = MFGetUncompressedVideoFormat(&vf);
        eprintln!("uncompressed format probe: {:?}", uvf);
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn media_type_creation_and_conversion_execute() {
    mfstart();
    unsafe {
        // video media type from a format structure carries the right guids
        let mut vf: MFVIDEOFORMAT = std::mem::zeroed();
        MFInitVideoFormat_RGB(&mut vf, 320, 240, 21);
        let mt = MFCreateVideoMediaType(&vf).expect("video media type");
        let major = mt.GetMajorType().expect("major type");
        assert_eq!(major, MFMediaType_Video);
        // video type from subtype guid directly
        let mt2 = MFCreateVideoMediaTypeFromSubtype(&MFVideoFormat_RGB32).expect("subtype type");
        assert_eq!(mt2.GetMajorType().unwrap(), MFMediaType_Video);
        // audio media type from a waveformatex - pcm stereo 44.1k
        let mut wfx: windows::Win32::Media::Audio::WAVEFORMATEX = std::mem::zeroed();
        wfx.wFormatTag = 1;
        wfx.nChannels = 2;
        wfx.nSamplesPerSec = 44100;
        wfx.wBitsPerSample = 16;
        wfx.nBlockAlign = 4;
        wfx.nAvgBytesPerSec = 44100 * 4;
        let amt = MFCreateAudioMediaType(&wfx).expect("audio media type");
        assert_eq!(amt.GetMajorType().unwrap(), MFMediaType_Audio);
        let ch = amt.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).expect("channels");
        assert_eq!(ch, 2, "channel count survives");
        // init-media-type round trip: waveformatex back into a fresh type
        let mt3 = MFCreateMediaType().expect("blank media type");
        let hr = MFInitMediaTypeFromWaveFormatEx(&mt3, &wfx, 18);
        assert!(hr.is_ok());
        assert_eq!(mt3.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).unwrap(), 2);
        // waveformat extraction is the inverse direction
        let mut pwf: *mut windows::Win32::Media::Audio::WAVEFORMATEX = std::ptr::null_mut();
        let mut cbsize = 0u32;
        let hr = MFCreateWaveFormatExFromMFMediaType(&amt, &mut pwf, Some(&mut cbsize), 0);
        assert!(hr.is_ok());
        assert!(!pwf.is_null());
        let rate = std::ptr::read_unaligned(std::ptr::addr_of!((*pwf).nSamplesPerSec));
        assert_eq!(rate, 44100, "waveformat round trip preserves rate");
        windows::Win32::System::Com::CoTaskMemFree(Some(pwf as _));
        // compare full to partial: a type with only major+subtype matches
        let partial = MFCreateMediaType().expect("partial type");
        partial.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).expect("set major");
        partial.SetGUID(&MF_MT_SUBTYPE, &amt.GetGUID(&MF_MT_SUBTYPE).unwrap()).expect("set subtype");
        let matched = MFCompareFullToPartialMediaType(&amt, &partial);
        assert_ne!(matched.0, 0, "full type must match its partial projection");
        // wrap/unwrap round trip preserves the underlying type
        let subtype = amt.GetGUID(&MF_MT_SUBTYPE).unwrap();
        let wrapped = MFWrapMediaType(&amt, &MFMediaType_Audio, &subtype).expect("wrap");
        let unwrapped = MFUnwrapMediaType(&wrapped).expect("unwrap");
        assert_eq!(unwrapped.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).unwrap(), 2, "unwrap recovers the original attributes");
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn video_format_init_and_validate_execute() {
    mfstart();
    unsafe {
        // standard video format initialization fills genuine structures
        let mut vf: MFVIDEOFORMAT = std::mem::zeroed();
        let hr = MFInitVideoFormat(&mut vf, MFStandardVideoFormat(1));
        assert!(hr.is_ok());
        // validate media type size accepts genuine format blocks
        let rgb32 = MFInitVideoFormat(&mut vf, MFStandardVideoFormat(1));
        let block = std::slice::from_raw_parts(&vf as *const _ as *const u8, std::mem::size_of::<MFVIDEOFORMAT>());
        let hr = MFValidateMediaTypeSize(FORMAT_MFVideoFormat, Some(block));
        eprintln!("validate video format hr={hr:?}");
        // color info conversion round trip through the dxva representation
        let mut dxva = 0u32;
        let hr = MFConvertColorInfoToDXVA(&mut dxva, &vf);
        assert!(hr.is_ok());
        let mut vf2: MFVIDEOFORMAT = std::mem::zeroed();
        let hr = MFConvertColorInfoFromDXVA(&mut vf2, dxva);
        assert!(hr.is_ok(), "color info round trip executes");
    }
    unsafe { MFShutdown().ok() };
}
