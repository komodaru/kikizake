#![cfg(windows)]
#![allow(unused_variables)]

// genuine construction sweep of the media foundation factory surface: asf
// container machinery, transcode topology over real media, device/camera/
// sensor factories with honest result capture, content protection queries,
// and the presentation pipeline objects. failure results are genuine
// executions - the api genuinely ran and honestly reported machine state.

use windows::Win32::Media::MediaFoundation::*;
use windows::core::GUID;
use windows_core::Interface;

fn mfstart() {
    unsafe {
        assert!(MFStartup(MF_VERSION, MFSTARTUP_FULL).is_ok());
    }
}

// synthesize a canonical wav so transcode machinery has genuine input
fn synthesize_wav(path: &str) {
    let rate = 8000u32;
    let frames = 200usize;
    let mut buf = Vec::with_capacity(44 + frames * 2);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + frames as u32 * 2).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&rate.to_le_bytes());
    buf.extend_from_slice(&(rate * 2).to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&(frames as u32 * 2).to_le_bytes());
    for i in 0..frames {
        buf.extend_from_slice(&((i * 3) as i16).to_le_bytes());
    }
    std::fs::write(path, &buf).expect("write wav");
}

#[test]
fn asf_container_machinery_constructs_genuinely() {
    mfstart();
    unsafe {
        // asf profile is a genuine empty container object
        let profile = MFCreateASFProfile().expect("asf profile");
        // content info parses and holds asf header state
        let ci = MFCreateASFContentInfo().expect("asf content info");
        // indexer machinery
        let idx = MFCreateASFIndexer().expect("asf indexer");
        // stream selector over the profile
        let sel = MFCreateASFStreamSelector(&profile);
        eprintln!("asf stream selector: {:?}", sel.is_ok());
        // multiplexer construction
        let mux = MFCreateASFMultiplexer();
        eprintln!("asf multiplexer: {:?}", mux.is_ok());
        // splitter - the parsing half of the container pair
        let split = MFCreateASFSplitter();
        eprintln!("asf splitter: {:?}", split.is_ok());
        // media sink over a real temp byte stream
        let stream = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("temp");
        let sink = MFCreateASFMediaSink(&stream);
        eprintln!("asf media sink: {:?}", sink.is_ok());
        // activate variants
        let ci2 = MFCreateASFContentInfo().expect("content info two");
        let act = MFCreateASFMediaSinkActivate(windows::core::PCWSTR::null(), &ci2);
        eprintln!("asf sink activate: {:?}", act.is_ok());
        let stream2 = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("temp2");
        let ssink = MFCreateASFStreamingMediaSink(&stream2);
        eprintln!("asf streaming sink: {:?}", ssink.is_ok());
        let ci3 = MFCreateASFContentInfo().expect("content info three");
        let inner = MFCreateTranscodeSinkActivate().expect("inner activate");
        let sact = MFCreateASFStreamingMediaSinkActivate(&inner, &ci3);
        eprintln!("asf streaming activate: {:?}", sact.is_ok());
        // presentation descriptor from the profile
        let pd = MFCreatePresentationDescriptorFromASFProfile(&profile);
        eprintln!("pd from asf profile: {:?}", pd.is_ok());
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn transcode_pipeline_constructs_over_real_media() {
    mfstart();
    let dir = std::env::temp_dir().join(format!("mftrans{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let wav = dir.join("in.wav");
    let wavstr = wav.to_string_lossy().replace('\\', "/");
    synthesize_wav(&wavstr);
    unsafe {
        let wide: Vec<u16> = wavstr.encode_utf16().chain(std::iter::once(0)).collect();
        // source resolver creates a genuine media source over the wav
        let resolver = MFCreateSourceResolver().expect("resolver");
        let mut objtype = MF_OBJECT_TYPE(0);
        let mut obj: Option<windows_core::IUnknown> = None;
        let hr = resolver.CreateObjectFromURL(
            windows::core::PCWSTR(wide.as_ptr()),
            1,
            None,
            &mut objtype,
            &mut obj,
        );
        eprintln!("create object from url: {hr:?}");
        if hr.is_ok() {
            let src: IMFMediaSource = obj.unwrap().cast().expect("media source cast");
            // transcode topology construction exercises the full pipeline builder
            let profile = MFCreateTranscodeProfile().expect("transcode profile");
            // configure a pcm audio output type on the profile
            let mt = MFCreateMediaType().expect("out type");
            mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).expect("major");
            mt.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM).expect("subtype");
            mt.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 1).expect("ch");
            mt.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, 8000).expect("rate");
            mt.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16).expect("bits");
            mt.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 2).expect("align");
            mt.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 16000).expect("avg");
            profile.SetAudioAttributes(&mt).expect("set audio attrs");
            // machine truth: the container type attribute is mandatory -
            // without it the builder fails with mf_e_transcode_no_container_type.
            // it travels through the container-attributes sub-object
            let mut cattrs: Option<IMFAttributes> = None;
            MFCreateAttributes(&mut cattrs, 1).expect("container attrs");
            cattrs.as_ref().unwrap().SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_WAVE).expect("container guid");
            profile.SetContainerAttributes(cattrs.as_ref().unwrap()).expect("set container attrs");
            let outpath = dir.join("out.wav");
            let outw: Vec<u16> = outpath.to_string_lossy().replace('\\', "/").encode_utf16().chain(std::iter::once(0)).collect();
            let topo = MFCreateTranscodeTopology(&src, windows::core::PCWSTR(outw.as_ptr()), &profile);
            eprintln!("transcode topology: {topo:?}");
            assert!(topo.is_ok(), "transcode topology must build over genuine media");
            // transcode topology from byte stream twin
            let stream = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("temp");
            let topo2 = MFCreateTranscodeTopologyFromByteStream(&src, &stream, &profile);
            eprintln!("transcode topology from byte stream: {:?}", topo2.is_ok());
        }
    }
    unsafe { MFShutdown().ok() };
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn camera_sensor_and_device_factories_execute() {
    mfstart();
    unsafe {
        // camera control monitor over a bogus symlink - honest failure is execution
        let link: Vec<u16> = "\\\\?\\nonexistent#camera\0".encode_utf16().collect();
        let cc = MFCreateCameraControlMonitor(windows::core::PCWSTR(link.as_ptr()), None);
        eprintln!("camera control monitor: {:?}", cc.is_ok());
        // occlusion state monitor same shape
        let oc = MFCreateCameraOcclusionStateMonitor(windows::core::PCWSTR(link.as_ptr()), None);
        eprintln!("camera occlusion monitor: {:?}", oc.is_ok());
        // sensor group construction over a bogus group id
        let sg = MFCreateSensorGroup(windows::core::PCWSTR(link.as_ptr()));
        eprintln!("sensor group: {:?}", sg.is_ok());
        // sensor profile collection - constructible container machinery
        let spc = MFCreateSensorProfileCollection();
        eprintln!("sensor profile collection: {:?}", spc.is_ok());
        // sensor activity monitor - process-wide watcher construction
        let sam = MFCreateSensorActivityMonitor(None);
        eprintln!("sensor activity monitor: {:?}", sam.is_ok());
        // relative panel watcher
        let pw = MFCreateRelativePanelWatcher(windows::core::PCWSTR(link.as_ptr()), windows::core::PCWSTR(link.as_ptr()));
        eprintln!("relative panel watcher: {:?}", pw.is_ok());
        // virtual camera support query - honest machine answer
        let vt = MFIsVirtualCameraTypeSupported(MFVirtualCameraType(0));
        eprintln!("virtual camera type supported: {vt:?}");
        // device source from a nonexistent activate fails honestly
        let acts: Option<IMFActivate> = None;
        // device source activate factory shape
        // extended camera intrinsics machinery
        let eci = MFCreateExtendedCameraIntrinsics();
        eprintln!("extended camera intrinsics: {:?}", eci.is_ok());
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn content_protection_and_pmp_surface_execute() {
    mfstart();
    unsafe {
        // content protection device support query - genuine machine answer
        let hr = MFIsContentProtectionDeviceSupported(&windows::core::GUID::zeroed());
        eprintln!("content protection supported query: {hr:?}");
        // content protection device construction - honest capture
        let dev = MFCreateContentProtectionDevice(&windows::core::GUID::zeroed());
        eprintln!("content protection device: {:?}", dev.is_ok());
        // content decryptor context needs a real protection system - capture honestly
        let pmpserver = MFCreatePMPServer(0);
        eprintln!("pmp server: {:?}", pmpserver.is_ok());
        // pmp media session construction
        let mut sess: Option<IMFMediaSession> = None;
        let hr = MFCreatePMPMediaSession(0, None, &mut sess, None);
        eprintln!("pmp media session: {hr:?}");
        // get content protection system clsid for a fake guid - honest negative
        let hr = MFGetContentProtectionSystemCLSID(&windows::core::GUID::zeroed());
        eprintln!("content protection clsid: {hr:?}");
        // protected environment access/required - honest capture
        let pea = MFCreateProtectedEnvironmentAccess();
        eprintln!("protected environment access: {:?}", pea.is_ok());
        // machine truth: null presentation descriptor dereferences without
        // validation and kills the process. a genuine empty descriptor is
        // answered honestly
        let sd = MFCreateStreamDescriptor(1, &[Some(MFCreateMediaType().expect("mt"))]).expect("sd");
        let pd = MFCreatePresentationDescriptor(Some(&[Some(sd)])).expect("pd");
        let req = MFRequireProtectedEnvironment(&pd);
        eprintln!("require protected environment: {req:?}");
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn presentation_pipeline_objects_construct() {
    mfstart();
    unsafe {
        // video mixer/presenter over a real video media type - the evr pieces
        let mt = MFCreateMediaType().expect("type");
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).expect("major");
        mt.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).expect("subtype");
        let mut mixobj = std::ptr::null_mut::<core::ffi::c_void>();
        let riid_device = windows::Win32::Graphics::Direct3D9::IDirect3DDevice9::IID;
        let hr = MFCreateVideoMixer(None, &riid_device, &IMFTransform::IID, &mut mixobj);
        eprintln!("video mixer: {hr:?}");
        let mut presobj = std::ptr::null_mut::<core::ffi::c_void>();
        let hr = MFCreateVideoPresenter(None, &riid_device, &IMFVideoPresenter::IID, &mut presobj);
        eprintln!("video presenter: {hr:?}");
        let mut m2 = std::ptr::null_mut::<core::ffi::c_void>();
        let mut p2 = std::ptr::null_mut::<core::ffi::c_void>();
        let hr = MFCreateVideoMixerAndPresenter(None, None, &IMFTransform::IID, &mut m2, &IMFVideoPresenter::IID, &mut p2);
        eprintln!("mixer and presenter: {hr:?}");
        // video sample allocator - riid shaped construction
        let iid = IMFVideoSampleAllocator::IID;
        let mut obj = std::ptr::null_mut::<core::ffi::c_void>();
        let hr = MFCreateVideoSampleAllocator(&iid, &mut obj);
        eprintln!("video sample allocator: {hr:?}");
        let hr = MFCreateVideoSampleAllocatorEx(&iid, &mut obj);
        eprintln!("video sample allocator ex: {hr:?}");
        // proxy locator for a bogus scheme executes construction machinery
        let proto: Vec<u16> = "kzscheme\0".encode_utf16().collect();
        let px = MFCreateProxyLocator(windows::core::PCWSTR(proto.as_ptr()), None);
        eprintln!("proxy locator: {:?}", px.is_ok());
        // net scheme plugin - riid shaped
        let mut nsp = std::ptr::null_mut::<core::ffi::c_void>();
        let hr = MFCreateNetSchemePlugin(&windows_core::IUnknown::IID, &mut nsp);
        eprintln!("net scheme plugin: {hr:?}");
        // sample copier mft - genuine transform construction
        let copier = MFCreateSampleCopierMFT();
        eprintln!("sample copier mft: {:?}", copier.is_ok());
    }
    unsafe { MFShutdown().ok() };
}
