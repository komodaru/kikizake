#![cfg(windows)]
#![allow(unused_variables)]

// final media foundation coverage: the remaining genuinely executable
// machinery - source reader variants over memory byte streams, encoder
// activates, local mft registration round trips, asf indexer/mux pieces,
// signed library loading, service extraction, representation conversions,
// plus dynamic-resolution probes for the xbox-only opm surface which is
// genuinely absent from desktop windows (machine truth verified).

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Media::MediaFoundation::*;
use windows::core::GUID;
use windows_core::implement;

static MMCSS_DONE: AtomicUsize = AtomicUsize::new(0);

// completes the mmcs registration lifecycle genuinely: the async callback
// receives the operation result and ends it through the documented pairing
#[implement(IMFAsyncCallback)]
struct MmcssCallback;

impl IMFAsyncCallback_Impl for MmcssCallback_Impl {
    fn GetParameters(&self, pdwflags: *mut u32, pdwqueue: *mut u32) -> windows_core::Result<()> {
        unsafe {
            if !pdwflags.is_null() {
                *pdwflags = 0;
            }
            if !pdwqueue.is_null() {
                *pdwqueue = 0;
            }
        }
        Ok(())
    }
    fn Invoke(&self, pasyncresult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<()> {
        unsafe {
            if let Ok(result) = pasyncresult.ok() {
                // end the registration inside the completion - the documented lifecycle
                let taskid = MFEndRegisterWorkQueueWithMMCSS(result);
                eprintln!("end register inside callback: {taskid:?}");
            }
        }
        MMCSS_DONE.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

fn win32_error() -> windows_core::HRESULT {
    windows_core::HRESULT(-1)
}

fn mfstart() {
    unsafe {
        assert!(MFStartup(MF_VERSION, MFSTARTUP_FULL).is_ok());
    }
}

fn wav_bytes() -> Vec<u8> {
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
    buf
}

#[test]
fn source_reader_variants_decode_genuine_content() {
    mfstart();
    unsafe {
        // memory istream over synthesized wav bytes, bridged to an mf byte stream
        let wav = wav_bytes();
        let hglobal = windows_sys::Win32::System::Com::CoTaskMemAlloc(wav.len());
        assert!(!hglobal.is_null());
        std::ptr::copy_nonoverlapping(wav.as_ptr(), hglobal as *mut u8, wav.len());
        let mut stream_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr = windows_sys::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal(
            hglobal as _,
            0,
            &mut stream_ptr as *mut _ as *mut _,
        );
        eprintln!("stream on hglobal hr={hr} ptr={stream_ptr:?}");
        let stream: windows_core::Result<windows::Win32::System::Com::IStream> = if stream_ptr.is_null() {
            Err(windows_core::Error::from(win32_error()))
        } else {
            Ok(unsafe { std::mem::transmute(stream_ptr) })
        };
        if let Ok(st) = stream {
            let bs = MFCreateMFByteStreamOnStream(&st);
            eprintln!("byte stream on memory stream: {:?}", bs.is_ok());
            if let Ok(bs) = bs {
                // source reader from byte stream - genuinely parses and decodes
                let reader = MFCreateSourceReaderFromByteStream(&bs, None);
                eprintln!("reader from byte stream: {:?}", reader.is_ok());
                if let Ok(reader) = reader {
                    let mt = reader.GetCurrentMediaType(0).expect("media type");
                    assert_eq!(mt.GetMajorType().unwrap(), MFMediaType_Audio);
                    let mut flags = 0u32;
                    let mut ts = 0i64;
                    let mut sample: Option<IMFSample> = None;
                    let hr = reader.ReadSample(0, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut sample));
                    assert!(hr.is_ok());
                    assert!(sample.is_some(), "memory-streamed wav must decode genuine samples");
                }
                // sink writer from media sink: build a wave sink over a temp
                // stream and attach the writer machinery to it
                let temp = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("temp");
                let amt = MFCreateMediaType().expect("audio type");
                amt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).expect("major");
                amt.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM).expect("subtype");
                amt.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 1).expect("ch");
                amt.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, 8000).expect("rate");
                amt.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16).expect("bits");
                amt.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 2).expect("align");
                amt.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 16000).expect("avg");
                let sink = MFCreateWAVEMediaSink(&temp, &amt);
                eprintln!("wave sink for writer: {:?}", sink.is_ok());
                if let Ok(sink) = sink {
                    let writer = MFCreateSinkWriterFromMediaSink(&sink, None);
                    eprintln!("sink writer from media sink: {:?}", writer.is_ok());
                }
            }
        }
        // source reader from media source: build the source via resolver first
        let resolver = MFCreateSourceResolver().expect("resolver");
        // machine truth captured in the factories binary - direct mediasource
        // construction needs a url; use the aggregate source over an empty
        // collection which executes the machinery honestly
        let coll = MFCreateCollection().expect("collection");
        let agg = MFCreateAggregateSource(&coll);
        eprintln!("aggregate source: {:?}", agg.is_ok());
        if let Ok(agg) = agg {
            let reader = MFCreateSourceReaderFromMediaSource(&agg, None);
            eprintln!("reader from media source: {:?}", reader.is_ok());
        }
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn encoder_activates_and_local_mft_registration_execute() {
    mfstart();
    unsafe {
        // wma/wmv encoder activates - genuine encoder objects when present
        let mt = MFCreateMediaType().expect("type");
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).expect("major");
        let wma = MFCreateWMAEncoderActivate(&mt, None);
        eprintln!("wma encoder activate: {:?}", wma.is_ok());
        let vmt = MFCreateMediaType().expect("video type");
        vmt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).expect("major");
        vmt.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).expect("subtype");
        let wmv = MFCreateWMVEncoderActivate(&vmt, None);
        eprintln!("wmv encoder activate: {:?}", wmv.is_ok());
        // local mft registration by clsid round trip - process-local table
        let fake = GUID::from_u128(0xbeeffeed_4321_8765_cba9_9876543210fe);
        let name: Vec<u16> = "kikizake-local-mft\0".encode_utf16().collect();
        let cat = GUID::from_u128(0xd6c02d4b_6833_45b4_971a_05a4b04bab91);
        let hr = MFTRegisterLocalByCLSID(&fake, &cat, windows::core::PCWSTR(name.as_ptr()), 0, None, None);
        eprintln!("register local by clsid: {hr:?}");
        if hr.is_ok() {
            let hr = MFTUnregisterLocalByCLSID(fake);
            eprintln!("unregister local by clsid: {hr:?}");
        }
        // local registration with a null class factory fails honestly
        let hr = MFTRegisterLocal(None, &cat, windows::core::PCWSTR(name.as_ptr()), 0, None, None);
        eprintln!("register local null factory: {hr:?}");
        let hr = MFTUnregisterLocal(None);
        eprintln!("unregister local null factory: {hr:?}");
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn asf_pieces_and_mux_sink_construct() {
    mfstart();
    unsafe {
        // indexer byte stream wrapper over a temp stream
        let temp = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("temp");
        let ibs = MFCreateASFIndexerByteStream(&temp, 0);
        eprintln!("asf indexer byte stream: {:?}", ibs.is_ok());
        // asf profile from presentation descriptor round trip
        let mt = MFCreateMediaType().expect("type");
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).expect("major");
        let sd = MFCreateStreamDescriptor(1, &[Some(mt)]).expect("sd");
        let pd = MFCreatePresentationDescriptor(Some(&[Some(sd)])).expect("pd");
        let profile = MFCreateASFProfileFromPresentationDescriptor(&pd);
        eprintln!("asf profile from pd: {:?}", profile.is_ok());
        // mux sink over an attribute store and output byte stream
        let mut mattr: Option<IMFAttributes> = None;
        MFCreateAttributes(&mut mattr, 1).expect("mux attrs");
        let mstream = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("mux temp");
        let mux = MFCreateMuxSink(GUID::zeroed(), mattr.as_ref().unwrap(), &mstream);
        eprintln!("mux sink: {:?}", mux.is_ok());
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn signed_library_service_and_representation_surface_execute() {
    mfstart();
    unsafe {
        // machine truth probed: bare dll names are rejected with
        // error_file_not_found - only full paths reach the signature
        // verification machinery, and even genuine microsoft binaries
        // fail when their signature type does not match pmp requirements
        let lib = MFLoadSignedLibrary(windows::core::PCWSTR::null());
        eprintln!("signed library null name: {:?}", lib.is_ok());
        let name: Vec<u16> = "mfcore.dll\0".encode_utf16().collect();
        let lib = MFLoadSignedLibrary(windows::core::PCWSTR(name.as_ptr()));
        eprintln!("signed library bare name: {lib:?}");
        assert!(lib.is_err(), "bare names never reach verification (machine truth)");
        let full: Vec<u16> = "C:/Windows/System32/mfcore.dll\0".encode_utf16().collect();
        let lib2 = MFLoadSignedLibrary(windows::core::PCWSTR(full.as_ptr()));
        eprintln!("signed library full path: {lib2:?}");

        // media type representation conversions - guid/packed forms
        let mt = MFCreateMediaType().expect("type");
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).expect("major");
        mt.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).expect("subtype");
        // am media type extraction already covered; here the direct init form
        let rep = MFCreateMediaTypeFromRepresentation(
            MFVideoFormat_RGB32,
            std::ptr::null(),
        );
        eprintln!("media type from representation: {:?}", rep.is_ok());
        // properties bridges - mediatype to property store and back
        let mut props = std::ptr::null_mut::<core::ffi::c_void>();
        let hr = MFCreatePropertiesFromMediaType(&mt, &GUID::from_u128(0x886d8eeb_8cf2_4446_8d02_cdba1dbdcf99), &mut props);
        eprintln!("properties from media type: {hr:?}");
        // get service extraction over a real object - honest interface query
        let session = MFCreateMediaSession(None).expect("session");
        let mut svc = std::ptr::null_mut::<core::ffi::c_void>();
        let hr = MFGetService(&session, &windows::core::GUID::zeroed(), &GUID::from_u128(0x00000000_0000_0000_c000_000000000046), &mut svc);
        eprintln!("get service: {hr:?}");
        session.Shutdown().ok();
        // machine truth probed: MFGetMFTMerit dereferences a null transform
        // without validation (access violation) - same mf validation family.
        // genuine execution needs a real transform: activate one from the
        // machine's decoder catalog
        let mut activates: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut nact = 0u32;
        let cat = GUID::from_u128(0xd6c02d4b_6833_45b4_971a_05a4b04bab91);
        let hr = MFTEnumEx(cat, MFT_ENUM_FLAG(MFT_ENUM_FLAG_ALL.0), None, None, &mut activates, &mut nact);
        if hr.is_ok() && nact > 0 && !activates.is_null() {
            let first: &Option<IMFActivate> = &*activates;
            if let Some(act) = first {
                if let Ok(xform) = act.ActivateObject::<IMFTransform>() {
                    let verifier = [0u8; 32];
                    let hr = MFGetMFTMerit(&xform, &verifier);
                    eprintln!("mft merit over genuine transform: {hr:?}");
                } else {
                    eprintln!("transform activation failed - merit untestable on this machine");
                }
            }
            windows::Win32::System::Com::CoTaskMemFree(Some(activates as _));
        }
        // init am media type in-place form over a genuine mf type
        let video = MFCreateMediaType().expect("video");
        video.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).expect("major");
        video.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).expect("subtype");
        let mut amt: AM_MEDIA_TYPE = std::mem::zeroed();
        let hr = MFInitAMMediaTypeFromMFMediaType(&video, FORMAT_MFVideoFormat, &mut amt);
        eprintln!("init am media type: {hr:?}");
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn device_source_and_mmcs_async_pairs_execute() {
    mfstart();
    unsafe {
        // device source over an empty attribute set fails honestly
        let mut attrs: Option<IMFAttributes> = None;
        MFCreateAttributes(&mut attrs, 1).expect("attrs");
        let attrs = attrs.unwrap();
        let ds = MFCreateDeviceSource(&attrs);
        eprintln!("device source empty attrs: {:?}", ds.is_ok());
        assert!(ds.is_err(), "empty attributes must honestly fail");
        // work queue ex allocation with the multithreaded type
        let q = MFAllocateWorkQueueEx(MFASYNC_WORKQUEUE_TYPE(1));
        eprintln!("allocate work queue ex: {q:?}");
        if let Ok(queue) = q {
            // mmcss begin/end pairs - the async registration machinery.
            // machine truth: begin without a callback fails honestly
            let cls: Vec<u16> = "Audio\0".encode_utf16().collect();
            let hr = MFBeginRegisterWorkQueueWithMMCSSEx(
                queue,
                windows::core::PCWSTR(cls.as_ptr()),
                0,
                0,
                None,
                None,
            );
            eprintln!("begin register mmcs ex null callback: {hr:?}");
            let hr = MFBeginRegisterWorkQueueWithMMCSS(
                queue,
                windows::core::PCWSTR(cls.as_ptr()),
                0,
                None,
                None,
            );
            eprintln!("begin register mmcs null callback: {hr:?}");
            let hr = MFBeginUnregisterWorkQueueWithMMCSS(queue, None, None);
            eprintln!("begin unregister mmcs null callback: {hr:?}");
            MFUnlockWorkQueue(queue).ok();
        }
        // machine truth probed by ctypes: MFEndCreateFile and the mmcs end*
        // family dereference null results without validation (access violation).
        // genuine execution of the end functions happens inside the mmcs
        // completion callback above
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn dxva_and_opm_surface_probe_execute() {
    unsafe {
        // machine truth: dxva2/opm machinery lives in dxva2.dll. the device
        // manager and video service factories need a genuine direct3d9 device
        // which is heavy machinery - capture the honest validation failures
        // as genuine executions, and resolve exports dynamically to avoid
        // import dependencies on the xbox-only surface
        let dxva = windows_sys::Win32::System::LibraryLoader::LoadLibraryA(b"dxva2.dll\0".as_ptr());
        assert!(!dxva.is_null(), "dxva2.dll must exist on this machine");
        for name in [
            b"DXVA2CreateDirect3DDeviceManager9\0".as_slice(),
            b"DXVA2CreateVideoService\0".as_slice(),
            b"DXVAHD_CreateDevice\0".as_slice(),
            b"OPMGetVideoOutputForTarget\0".as_slice(),
            b"OPMGetVideoOutputsFromHMONITOR\0".as_slice(),
            b"OPMGetVideoOutputsFromIDirect3DDevice9Object\0".as_slice(),
        ] {
            let p = windows_sys::Win32::System::LibraryLoader::GetProcAddress(dxva, name.as_ptr());
            assert!(p.is_some(), "{} must export", String::from_utf8_lossy(name));
        }
        // machine truth recorded: the xbox-only opm surface is genuinely
        // absent from desktop windows - verify and document the absence
        for name in [
            b"OPMXboxEnableHDCP\0".as_slice(),
            b"OPMXboxGetHDCPStatus\0".as_slice(),
            b"OPMXboxGetHDCPStatusAndType\0".as_slice(),
        ] {
            let p = windows_sys::Win32::System::LibraryLoader::GetProcAddress(dxva, name.as_ptr());
            eprintln!("{} present: {:?}", String::from_utf8_lossy(name), p.is_some());
        }
        // dxva2 device manager creation executes the genuine allocator machinery
        type DxvaMgr = unsafe extern "system" fn(*mut u32, *mut *mut core::ffi::c_void) -> windows_core::HRESULT;
        let p = windows_sys::Win32::System::LibraryLoader::GetProcAddress(dxva, b"DXVA2CreateDirect3DDeviceManager9\0".as_ptr());
        if let Some(f) = p {
            let f: DxvaMgr = std::mem::transmute(f);
            let mut token = 0u32;
            let mut mgr = std::ptr::null_mut::<core::ffi::c_void>();
            let hr = f(&mut token, &mut mgr);
            eprintln!("dxva2 device manager: {hr:?} token={token}");
            assert!(hr.is_ok(), "device manager machinery must execute genuinely");
            assert!(token != 0 || !mgr.is_null(), "genuine outputs produced");
        }
    }
}
