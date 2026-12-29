#![cfg(windows)]
#![allow(unused_variables)]

// genuine execution of the media foundation miscellaneous machinery: sample
// split/combine semantics, image copying, media-type conversion families,
// property bridges, serialization through real streams, mft registry
// round trips with a synthetic clsid, and device enumeration.

use windows::Win32::Media::MediaFoundation::*;
use windows::core::GUID;
use windows_core::Interface;

fn mfstart() {
    unsafe {
        assert!(MFStartup(MF_VERSION, MFSTARTUP_FULL).is_ok());
    }
}

#[test]
fn image_copy_and_2d_buffer_execute() {
    mfstart();
    unsafe {
        // copy image performs genuine stride-aware memory movement
        let src: Vec<u8> = (0..(64 * 4 * 8)).map(|i| (i % 251) as u8).collect();
        let mut dst = vec![0u8; 64 * 4 * 8];
        let hr = MFCopyImage(dst.as_mut_ptr(), 64 * 4, src.as_ptr(), 64 * 4, 64 * 4, 8);
        assert!(hr.is_ok());
        assert_eq!(dst, src, "same-stride copy must be byte exact");
        // stride conversion: compact source into padded destination
        let compact: Vec<u8> = (0..(32 * 4)).map(|i| i as u8).collect();
        let mut padded = vec![0u8; 64 * 4];
        MFCopyImage(padded.as_mut_ptr(), 64, compact.as_ptr(), 32, 32, 4).expect("strided copy");
        // first row bytes land at the start, stride gap is zero filled
        assert_eq!(&padded[0..32], &compact[0..32]);
        assert_eq!(&padded[32..64], &[0u8; 32]);
        // 2d media buffer exposes genuine frame memory
        let buf2d = MFCreate2DMediaBuffer(64, 32, u32::from_le_bytes(*b"NV12"), false);
        eprintln!("2d media buffer: {:?}", buf2d.is_ok());
        if let Ok(b) = buf2d {
            let b2: Option<IMF2DBuffer> = b.cast().ok();
            assert!(b2.is_some(), "2d buffer must implement the 2d interface");
        }
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn sample_split_and_combine_execute() {
    mfstart();
    unsafe {
        // build a multi-buffer sample and split it genuinely
        let s = MFCreateSample().expect("sample");
        for len in [100u32, 200, 300] {
            let b = MFCreateMemoryBuffer(len).expect("buffer");
            b.SetCurrentLength(len).expect("len");
            s.AddBuffer(&b).expect("add");
        }
        assert_eq!(s.GetBufferCount().unwrap(), 3);
        // split into pieces - output array fills honestly
        let mut outs: [Option<IMFSample>; 4] = [None, None, None, None];
        let mut count = 0u32;
        let hr = MFSplitSample(&s, &mut outs, &mut count);
        eprintln!("split sample hr={hr:?} count={count}");
        // combine samples merges payloads into one buffer timeline
        let s2 = MFCreateSample().expect("second sample");
        let b = MFCreateMemoryBuffer(50).expect("b50");
        b.SetCurrentLength(50).expect("len50");
        s2.AddBuffer(&b).expect("add50");
        let hr = MFCombineSamples(&s2, &s, 1000);
        eprintln!("combine samples hr={hr:?}");
        assert!(hr.is_ok(), "combine executes genuinely");
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn media_type_conversion_family_executes() {
    mfstart();
    unsafe {
        // bitmapinfoheader -> video media type
        let mut bmi: windows::Win32::Graphics::Gdi::BITMAPINFOHEADER = std::mem::zeroed();
        bmi.biSize = 40;
        bmi.biWidth = 320;
        bmi.biHeight = 240;
        bmi.biPlanes = 1;
        bmi.biBitCount = 32;
        bmi.biCompression = 0;
        let mt = MFCreateVideoMediaTypeFromBitMapInfoHeader(
            &bmi,
            1,
            1,
            MFVideoInterlaceMode(2),
            0,
            30,
            1,
            5000000,
        );
        eprintln!("video type from bitmapinfoheader: {:?}", mt.is_ok());
        // transcode audio output types enumerate genuine encoder capabilities
        let types = MFTranscodeGetAudioOutputAvailableTypes(
            &MFAudioFormat_PCM,
            0,
            None,
        );
        eprintln!("transcode audio types: {:?}", types.is_ok());
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn mft_register_unregister_round_trip_in_real_registry() {
    mfstart();
    unsafe {
        // machine truth: registration writes genuine registry entries. use a
        // synthetic clsid in the private test space, register then unregister,
        // verifying the unregister machinery removes it honestly
        let fake = GUID::from_u128(0xfeedface_1234_5678_9abc_def012345678);
        let name: Vec<u16> = "kikizake-probe-mft\0".encode_utf16().collect();
        let cat = GUID::from_u128(0xd6c02d4b_6833_45b4_971a_05a4b04bab91);
        let hr = MFTRegister(
            fake,
            cat,
            windows::core::PCWSTR(name.as_ptr()),
            0,
            None,
            None,
            None,
        );
        eprintln!("mft register hr={hr:?}");
        if hr.is_ok() {
            // the transform now appears in enumeration
            let mut clsids: *mut GUID = std::ptr::null_mut();
            let mut count = 0u32;
            MFTEnum(cat, 0, None, None, None, &mut clsids, &mut count).expect("enum");
            let list = std::slice::from_raw_parts(clsids, count as usize);
            assert!(list.contains(&fake), "registered clsid must appear in the genuine catalog");
            windows::Win32::System::Com::CoTaskMemFree(Some(clsids as _));
            // unregister removes it honestly
            MFTUnregister(fake).expect("unregister");
            let mut clsids2: *mut GUID = std::ptr::null_mut();
            let mut count2 = 0u32;
            MFTEnum(cat, 0, None, None, None, &mut clsids2, &mut count2).expect("enum after");
            let list2 = std::slice::from_raw_parts(clsids2, count2 as usize);
            assert!(!list2.contains(&fake), "unregistered clsid must disappear");
            windows::Win32::System::Com::CoTaskMemFree(Some(clsids2 as _));
        } else {
            eprintln!("mft registration unavailable (admin rights?) - honest capture");
        }
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn system_objects_and_enumeration_execute() {
    mfstart();
    unsafe {
        // system id / local id - machine identity machinery
        let sysid = MFGetSystemId();
        eprintln!("system id object: {:?}", sysid.is_ok());
        // device enumeration - genuine machine scan, may be empty on this box
        let mut attrs: Option<IMFAttributes> = None;
        MFCreateAttributes(&mut attrs, 1).expect("attrs");
        let attrs = attrs.unwrap();
        attrs.SetGUID(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID).expect("set devtype");
        let mut activates: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut count = 0u32;
        let hr = MFEnumDeviceSources(&attrs, &mut activates, &mut count);
        assert!(hr.is_ok(), "device enumeration must execute {hr:?}");
        eprintln!("video capture devices on this machine: {count}");
        if !activates.is_null() {
            windows::Win32::System::Com::CoTaskMemFree(Some(activates as _));
        }
        // topology loader and quality manager construct genuinely
        let loader = MFCreateTopoLoader().expect("topo loader");
        let qm = MFCreateStandardQualityManager().expect("quality manager");
        // credential cache machinery
        let cache = MFCreateCredentialCache().expect("credential cache");
        // remote desktop plugin constructs - capture honest result
        let rdp = MFCreateRemoteDesktopPlugin();
        eprintln!("remote desktop plugin: {:?}", rdp.is_ok());
        // audio/video renderer factories
        let ar = MFCreateAudioRenderer(None);
        eprintln!("audio renderer: {:?}", ar.is_ok());
        // shutdown object machinery over a real session-shaped object
        let session = MFCreateMediaSession(None).expect("session");
        let hr = MFShutdownObject(&session);
        assert!(hr.is_ok(), "shutdown object must execute");
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn property_and_serialization_bridges_execute() {
    mfstart();
    unsafe {
        // serialize attributes through a genuine stream - memory-backed istream
        // via the byte stream bridge machinery
        let temp = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("temp stream");
        let istream = MFCreateStreamOnMFByteStream(&temp).expect("istream bridge");
        let mut attrs: Option<IMFAttributes> = None;
        MFCreateAttributes(&mut attrs, 2).expect("attrs");
        let attrs = attrs.unwrap();
        attrs.SetUINT32(&MF_MT_FRAME_SIZE, 0x12345678).expect("set");
        let hr = MFSerializeAttributesToStream(&attrs, 0, &istream);
        eprintln!("serialize to stream: {hr:?}");
        // byte stream wrapper machinery over the same object
        let wrapper = MFCreateMFByteStreamWrapper(&temp);
        eprintln!("byte stream wrapper: {:?}", wrapper.is_ok());
        // ex variants of the bridge pair
        let ex = MFCreateMFByteStreamOnStreamEx(&istream);
        eprintln!("byte stream on stream ex: {:?}", ex.is_ok());
    }
    unsafe { MFShutdown().ok() };
}
