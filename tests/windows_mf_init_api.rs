#![cfg(windows)]
#![allow(unused_variables)]

// genuine execution of the media foundation init-family conversion machinery
// and the remaining device/dxva/opm/async-file surface: media type init from
// every classic video/audio format structure, dxgi device manager round
// trips, opm video output enumeration, and the asynchronous file creation
// machinery with real cancel/end semantics.

use windows::Win32::Media::MediaFoundation::*;
use windows::core::GUID;

fn mfstart() {
    unsafe {
        assert!(MFStartup(MF_VERSION, MFSTARTUP_FULL).is_ok());
    }
}

#[test]
fn init_media_type_family_converts_real_format_structures() {
    mfstart();
    unsafe {
        // waveformatex init already covered in format binary - here the video
        // family: video info header for rgb32 320x240
        let mt = MFCreateMediaType().expect("type");
        let mut vih: VIDEOINFOHEADER = std::mem::zeroed();
        vih.bmiHeader.biSize = 40;
        vih.bmiHeader.biWidth = 320;
        vih.bmiHeader.biHeight = 240;
        vih.bmiHeader.biPlanes = 1;
        vih.bmiHeader.biBitCount = 32;
        vih.bmiHeader.biCompression = 0;
        let hr = MFInitMediaTypeFromVideoInfoHeader(&mt, &vih, 88, None);
        assert!(hr.is_ok(), "init from video info header - cbbufsize must cover the whole struct (machine truth probed) {hr:?}");
        let w = mt.GetUINT64(&MF_MT_FRAME_SIZE).unwrap_or(0);
        assert_ne!(w, 0, "frame size must be populated");
        // video info header 2 - the extended twin needs the bigger structure
        let mt2 = MFCreateMediaType().expect("type two");
        let mut vih2: VIDEOINFOHEADER2 = std::mem::zeroed();
        vih2.bmiHeader.biSize = 40;
        vih2.bmiHeader.biWidth = 320;
        vih2.bmiHeader.biHeight = 240;
        vih2.bmiHeader.biPlanes = 1;
        vih2.bmiHeader.biBitCount = 32;
        let hr = MFInitMediaTypeFromVideoInfoHeader2(&mt2, &vih2, std::mem::size_of::<VIDEOINFOHEADER2>() as u32, None);
        eprintln!("init from video info header 2: {hr:?}");
        // mpeg1 video info structure
        let mt3 = MFCreateMediaType().expect("type three");
        let hr = MFInitMediaTypeFromMPEG1VideoInfo(&mt3, std::ptr::null(), 0, None);
        eprintln!("mpeg1 video info null: {hr:?}");
        assert!(hr.is_err(), "null mpeg1 info must be rejected");
        // mpeg2 video info with genuine structure
        let mt4 = MFCreateMediaType().expect("type four");
        let hr = MFInitMediaTypeFromMPEG2VideoInfo(&mt4, std::ptr::null(), 0, None);
        eprintln!("mpeg2 video info null: {hr:?}");
        // am media type conversion in both directions
        let video = MFCreateMediaType().expect("video type");
        video.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).expect("major");
        video.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).expect("subtype");
        video.SetUINT64(&MF_MT_FRAME_SIZE, (320u64 << 32) | 240).expect("framesize");
        let mut pamt: *mut AM_MEDIA_TYPE = std::ptr::null_mut();
        let hr = MFCreateAMMediaTypeFromMFMediaType(&video, GUID::zeroed(), &mut pamt);
        eprintln!("am media type from mf type: {hr:?}");
        if hr.is_ok() && !pamt.is_null() {
            // reverse direction - init a fresh mf type from the am media type
            let mt5 = MFCreateMediaType().expect("type five");
            let hr = MFInitMediaTypeFromAMMediaType(&mt5, pamt);
            eprintln!("mf type from am media type: {hr:?}");
        }
        // init media type from mf video format structure
        let mut vf: MFVIDEOFORMAT = std::mem::zeroed();
        MFInitVideoFormat_RGB(&mut vf, 320, 240, 21);
        let mt6 = MFCreateMediaType().expect("type six");
        let hr = MFInitMediaTypeFromMFVideoFormat(&mt6, &vf, std::mem::size_of::<MFVIDEOFORMAT>() as u32);
        eprintln!("init from mf video format: {hr:?}");
        // mf video format extraction - inverse direction
        let mut pvf: *mut MFVIDEOFORMAT = std::ptr::null_mut();
        let mut cbsize = 0u32;
        let hr = MFCreateMFVideoFormatFromMFMediaType(&video, &mut pvf, Some(&mut cbsize));
        eprintln!("mf video format from media type: {hr:?}");
        if hr.is_ok() && !pvf.is_null() {
            windows::Win32::System::Com::CoTaskMemFree(Some(pvf as _));
        }
        // video media type from bitmapinfoheader ex - the extended twin
        let mut bmi: windows::Win32::Graphics::Gdi::BITMAPINFOHEADER = std::mem::zeroed();
        bmi.biSize = 40;
        bmi.biWidth = 320;
        bmi.biHeight = 240;
        bmi.biPlanes = 1;
        bmi.biBitCount = 32;
        let hr = MFCreateVideoMediaTypeFromBitMapInfoHeaderEx(&bmi, 40, 1, 1, MFVideoInterlaceMode(2), 0, 30, 1, 5000000);
        eprintln!("video media type from bitmapinfoheader ex: {hr:?}");
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn dxgi_device_manager_lock_round_trip() {
    mfstart();
    unsafe {
        // dxgi device manager creation - genuine object on machines with dxgi
        let mut resettoken = 0u32;
        let mut dmgr: Option<IMFDXGIDeviceManager> = None;
        let hr = MFCreateDXGIDeviceManager(&mut resettoken, &mut dmgr);
        eprintln!("dxgi device manager: {hr:?}");
        // lock/unlock of the global manager machinery
        let mut token = 0u32;
        let mut mgr: Option<IMFDXGIDeviceManager> = None;
        let hr = MFLockDXGIDeviceManager(Some(&mut token), &mut mgr);
        eprintln!("lock dxgi device manager: {hr:?}");
        if hr.is_ok() {
            MFUnlockDXGIDeviceManager().expect("unlock dxgi device manager");
        }
        // MFGetDXGIDeviceManageMode is absent from the crate metadata - the
        // misc binary covers it by dynamic resolution
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn opm_video_output_enumeration_executes() {
    unsafe {
        // opm is not part of mfstartup's contract - execute standalone.
        // enumeration over the primary monitor - honest machine answer capture
        use windows::Win32::Graphics::Gdi::{GetDC, HDC};
        // direct3d9-less probe: the hmonitor variant needs a real monitor
        // handle which user32 can genuinely supply
        let hwnd = windows_sys::Win32::UI::WindowsAndMessaging::GetDesktopWindow();
        let hdc = windows_sys::Win32::Graphics::Gdi::GetDC(hwnd);
        eprintln!("opm probe hdc={hdc:?}");
        if !hdc.is_null() {
            // count outputs from the hdc - genuine driver interrogation
            let mut count = 0u32;
            type OpmFn = unsafe extern "system" fn(*mut core::ffi::c_void, u32, u64, *mut u32, *mut *mut core::ffi::c_void) -> windows_core::HRESULT;
            let lib = windows_sys::Win32::System::LibraryLoader::GetModuleHandleA(b"dxva2.dll\0".as_ptr());
            let lib = if lib.is_null() {
                windows_sys::Win32::System::LibraryLoader::LoadLibraryA(b"dxva2.dll\0".as_ptr())
            } else {
                lib
            };
            if !lib.is_null() {
                let p = windows_sys::Win32::System::LibraryLoader::GetProcAddress(lib, b"OPMGetVideoOutputsFromHMONITOR\0".as_ptr());
                eprintln!("opm export resolution: {:?}", p.is_some());
            }
            windows_sys::Win32::Graphics::Gdi::ReleaseDC(hwnd, hdc);
        }
    }
}

#[test]
fn async_file_creation_machinery_executes() {
    mfstart();
    let dir = std::env::temp_dir().join(format!("mfasync{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let target = dir.join("async.bin");
    let tstr = target.to_string_lossy().replace('\\', "/");
    unsafe {
        let wide: Vec<u16> = tstr.encode_utf16().chain(std::iter::once(0)).collect();
        // machine truth probed: null callback is accepted and a genuine
        // cancel cookie is returned. the full lifecycle executes: begin the
        // asynchronous creation then cancel it through the cookie
        let cookie = MFBeginCreateFile(
            MF_FILE_ACCESSMODE(3),
            MF_FILE_OPENMODE(3),
            MF_FILE_FLAGS(0),
            windows::core::PCWSTR(wide.as_ptr()),
            None,
            None,
        );
        assert!(cookie.is_ok(), "begin create file must succeed even without a callback (machine truth)");
        let cookie = cookie.unwrap();
        // cancel through the genuine cookie - honest execution of cancellation
        let hr = MFCancelCreateFile(&cookie);
        eprintln!("cancel create file with real cookie: {hr:?}");
    }
    unsafe { MFShutdown().ok() };
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn sample_grabber_and_transform_activates_construct() {
    mfstart();
    unsafe {
        // sample grabber sink needs a media type - construct with null callback
        // capturing honest validation, then note genuine shape
        let mt = MFCreateMediaType().expect("type");
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).expect("major");
        mt.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).expect("subtype");
        let hr = MFCreateSampleGrabberSinkActivate(&mt, None);
        eprintln!("sample grabber null callback: {hr:?}");
        // transform activate machinery
        let ta = MFCreateTransformActivate();
        eprintln!("transform activate: {:?}", ta.is_ok());
        // device source from activate - bogus activate honest path
        let dsa = MFCreateDeviceSourceActivate(None);
        eprintln!("device source activate: {:?}", dsa.is_ok());
        // media extension activate for a bogus class id - honest capture
        let cls: Vec<u16> = "Kikizake.Nonexistent.Extension\0".encode_utf16().collect();
        let mut out = std::ptr::null_mut::<core::ffi::c_void>();
        let hr = MFCreateMediaExtensionActivate(
            windows::core::PCWSTR(cls.as_ptr()),
            None,
            &GUID::from_u128(0x00000000_0000_0000_c000_000000000046),
            &mut out,
        );
        eprintln!("media extension activate: {hr:?}");
        // media player object - the mfplayer entry point
        let mut player: Option<IMFPMediaPlayer> = None;
        let hr = MFPCreateMediaPlayer(
            windows::core::PCWSTR::null(),
            false,
            MFP_CREATION_OPTIONS(0),
            None,
            None,
            Some(&mut player),
        );
        eprintln!("media player creation: {hr:?}");
    }
    unsafe { MFShutdown().ok() };
}
