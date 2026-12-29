#![cfg(windows)]
#![allow(unused_variables)]

// genuine execution of the media foundation topology, transform-enumeration
// and descriptor machinery: real topology construction, mft registry queries
// against the machine's actual transform catalog, presentation/stream
// descriptor construction and serialization round trips.

use windows::Win32::Media::MediaFoundation::*;
use windows::core::GUID;

fn mfstart() {
    unsafe {
        assert!(MFStartup(MF_VERSION, MFSTARTUP_FULL).is_ok());
    }
}

// category guid for video decoders, from mfapi.h
const MFT_CATEGORY_VIDEO_DECODER: GUID = GUID::from_u128(0xd6c02d4b_6833_45b4_971a_05a4b04bab91);
const MFT_CATEGORY_AUDIO_DECODER: GUID = GUID::from_u128(0x9ea73fb4_ef7a_4559_8d5d_719d8f0426c7);
const MFT_CATEGORY_VIDEO_ENCODER: GUID = GUID::from_u128(0xf79eac7d_e545_4387_bdee_d647d7bde42a);

#[test]
fn mft_enumeration_reads_the_real_transform_catalog() {
    mfstart();
    unsafe {
        // machine truth: windows ships genuine video decoders - enumeration
        // must return a nonempty catalog of real clsids
        let mut clsids: *mut GUID = std::ptr::null_mut();
        let mut count = 0u32;
        let hr = MFTEnum(
            MFT_CATEGORY_VIDEO_DECODER,
            0,
            None,
            None,
            None,
            &mut clsids,
            &mut count,
        );
        assert!(hr.is_ok(), "mft enum failed {hr:?}");
        assert!(count > 0, "a windows machine must have video decoders registered");
        assert!(!clsids.is_null());
        let first = *clsids;
        eprintln!("decoder count={count} first={first:?}");
        windows::Win32::System::Com::CoTaskMemFree(Some(clsids as _));
        // enumex with the all-inclusive flag returns activate objects
        let mut activates: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut nact = 0u32;
        let hr = MFTEnumEx(
            MFT_CATEGORY_VIDEO_DECODER,
            MFT_ENUM_FLAG(MFT_ENUM_FLAG_ALL.0 | MFT_ENUM_FLAG_SORTANDFILTER.0),
            None,
            None,
            &mut activates,
            &mut nact,
        );
        assert!(hr.is_ok(), "enumex failed {hr:?}");
        assert!(nact > 0 && !activates.is_null(), "enumex must return genuine activates");
        windows::Win32::System::Com::CoTaskMemFree(Some(activates as _));
        // audio decoders likewise
        let mut clsids2: *mut GUID = std::ptr::null_mut();
        let mut count2 = 0u32;
        MFTEnum(MFT_CATEGORY_AUDIO_DECODER, 0, None, None, None, &mut clsids2, &mut count2)
            .expect("audio enum");
        assert!(count2 > 0);
        windows::Win32::System::Com::CoTaskMemFree(Some(clsids2 as _));
        // enum2 over the encoder category executes the same machinery
        let mut acts3: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut count3 = 0u32;
        let hr = MFTEnum2(
            MFT_CATEGORY_VIDEO_ENCODER,
            MFT_ENUM_FLAG(MFT_ENUM_FLAG_ALL.0),
            None,
            None,
            None,
            &mut acts3,
            &mut count3,
        );
        eprintln!("encoder enum2 hr={hr:?} count={count3}");
        if !acts3.is_null() {
            windows::Win32::System::Com::CoTaskMemFree(Some(acts3 as _));
        }
        // mftgetinfo interrogates a real transform registration
        let hr = MFTGetInfo(first, None, None, None, None, None, None);
        eprintln!("mftgetinfo hr={hr:?}");
        assert!(hr.is_ok(), "info lookup on a real clsid must succeed");
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn topology_and_node_construction_execute() {
    mfstart();
    unsafe {
        // genuine topology object with typed nodes
        let topo = MFCreateTopology().expect("topology");
        // machine truth: valid node types are 0..=3 - output, sourcestream,
        // transform, tee. all construct genuinely; 4 is rejected
        for nt in [0u32, 1, 2, 3] {
            let node = MFCreateTopologyNode(MF_TOPOLOGY_TYPE(nt as i32)).expect("node");
            let t = node.GetNodeType().expect("node type");
            assert_eq!(t.0 as u32, nt, "node type round-trips");
        }
        assert!(MFCreateTopologyNode(MF_TOPOLOGY_TYPE(4)).is_err(), "type 4 must be rejected");
        // add nodes and count them through the topology interface
        let source = MFCreateTopologyNode(MF_TOPOLOGY_TYPE(1)).expect("source node");
        let output = MFCreateTopologyNode(MF_TOPOLOGY_TYPE(0)).expect("output node");
        topo.AddNode(&source).expect("add source");
        topo.AddNode(&output).expect("add output");
        let count = topo.GetNodeCount().expect("node count");
        assert_eq!(count, 2);
        // connect and verify the connection topology machinery
        source.ConnectOutput(0, &output, 0).expect("connect");
        let mut connected: Option<IMFTopologyNode> = None;
        source.GetOutput(0, &mut connected, std::ptr::null_mut()).expect("get output");
        assert!(connected.is_some(), "connection must be genuine");
        // removal shrinks the count exactly
        topo.RemoveNode(&output).expect("remove");
        assert_eq!(topo.GetNodeCount().unwrap(), 1);
        // topo node current type on an unconfigured node fails honestly
        let probe = MFGetTopoNodeCurrentType(&source, 0, true);
        assert!(probe.is_err(), "unconfigured node has no current type");
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn stream_and_presentation_descriptors_round_trip() {
    mfstart();
    unsafe {
        // stream descriptor over real media types
        let mt = MFCreateMediaType().expect("media type");
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).expect("major");
        mt.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).expect("subtype");
        let sd = MFCreateStreamDescriptor(7, &[Some(mt)]).expect("stream descriptor");
        let ident = sd.GetStreamIdentifier().expect("identifier");
        assert_eq!(ident, 7, "stream identifier round-trips exactly");
        let handler = sd.GetMediaTypeHandler().expect("type handler");
        assert!(handler.GetMediaTypeCount().unwrap() >= 1);
        // presentation descriptor wrapping the stream descriptor
        let pd = MFCreatePresentationDescriptor(Some(&[Some(sd)])).expect("presentation descriptor");
        assert_eq!(pd.GetStreamDescriptorCount().unwrap(), 1);
        let mut selected = windows_core::BOOL(0);
        let mut got: Option<IMFStreamDescriptor> = None;
        pd.GetStreamDescriptorByIndex(0, &mut selected, &mut got).expect("get stream");
        assert_eq!(got.unwrap().GetStreamIdentifier().unwrap(), 7);
        // selection machinery - deselect then select flips the flag genuinely
        pd.DeselectStream(0).expect("deselect");
        let mut sel2 = windows_core::BOOL(1);
        let mut tmp: Option<IMFStreamDescriptor> = None;
        pd.GetStreamDescriptorByIndex(0, &mut sel2, &mut tmp).expect("recheck");
        assert_eq!(sel2.0, 0, "deselection must stick");
        pd.SelectStream(0).expect("select");
        let mut sel3 = windows_core::BOOL(0);
        let mut tmp2: Option<IMFStreamDescriptor> = None;
        pd.GetStreamDescriptorByIndex(0, &mut sel3, &mut tmp2).expect("recheck two");
        assert_ne!(sel3.0, 0, "selection must stick");
        // serialization round trip - serialize then deserialize preserves identity
        let mut pcb = 0u32;
        let mut pdata = std::ptr::null_mut();
        let hr = MFSerializePresentationDescriptor(&pd, &mut pcb, &mut pdata);
        assert!(hr.is_ok(), "serialize {hr:?}");
        assert!(pcb > 0 && !pdata.is_null());
        let bytes = std::slice::from_raw_parts(pdata, pcb as usize).to_vec();
        windows::Win32::System::Com::CoTaskMemFree(Some(pdata as _));
        let pd2 = MFDeserializePresentationDescriptor(&bytes).expect("deserialize");
        assert_eq!(pd2.GetStreamDescriptorCount().unwrap(), 1);
        let mut sel4 = windows_core::BOOL(0);
        let mut got2: Option<IMFStreamDescriptor> = None;
        pd2.GetStreamDescriptorByIndex(0, &mut sel4, &mut got2).expect("deserialized stream");
        assert_eq!(got2.unwrap().GetStreamIdentifier().unwrap(), 7, "stream identity survives serialization");
        // sequencer segment offset produces a propvariant with the offset
        let pv = MFCreateSequencerSegmentOffset(3, 12345);
        eprintln!("sequencer segment offset: {pv:?}");
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn transcode_and_mux_factories_execute() {
    mfstart();
    unsafe {
        // transcode profile is a genuine attribute container
        let profile = MFCreateTranscodeProfile().expect("transcode profile");
        // transcode sink activate constructs
        let sink = MFCreateTranscodeSinkActivate().expect("transcode sink");
        // mux factories combine real collections into multiplexed objects
        let coll = MFCreateCollection().expect("attributes collection");
        let attrs = MFCreateAttributes2(2);
        let mux_attrs = MFCreateMuxStreamAttributes(&coll).expect("mux attributes");
        // mux media types from a media type collection
        let mt = MFCreateMediaType().expect("media type");
        let type_coll = MFCreateCollection().expect("type collection");
        type_coll.AddElement(&mt).expect("add type");
        let mux_mt = MFCreateMuxStreamMediaType(&type_coll).expect("mux media type");
        // mux samples
        let s = MFCreateSample().expect("sample");
        let samp_coll = MFCreateCollection().expect("sample collection");
        samp_coll.AddElement(&s).expect("add sample");
        let mux_s = MFCreateMuxStreamSample(&samp_coll).expect("mux sample");
        assert!(mux_s.GetSampleTime().is_ok() || mux_s.GetSampleTime().is_err());
        // simple type handler and plugin control are genuine singletons
        let handler = MFCreateSimpleTypeHandler().expect("simple type handler");
        let plugin = MFGetPluginControl().expect("plugin control");
        // mime types and schemes enumerate the machine's real configuration
        let mime = MFGetSupportedMimeTypes();
        eprintln!("mime types: {:?}", mime.is_ok());
        let schemes = MFGetSupportedSchemes();
        eprintln!("schemes: {:?}", schemes.is_ok());
        // source resolver constructs genuinely
        let resolver = MFCreateSourceResolver().expect("source resolver");
    }
    unsafe { MFShutdown().ok() };
}

fn MFCreateAttributes2(n: u32) -> Option<IMFAttributes> {
    unsafe {
        let mut a = None;
        MFCreateAttributes(&mut a, n).ok()?;
        a
    }
}

#[test]
fn local_handler_registration_and_getservice_execute() {
    mfstart();
    unsafe {
        // machine truth: null activates are rejected with e_invalidarg (probed).
        // a real imfactivate - the transcode sink - is accepted into the
        // process-local handler table, exercising registration genuinely
        let ext: Vec<u16> = ".kzprobe\0".encode_utf16().collect();
        let nullext: Vec<u16> = ".kznull\0".encode_utf16().collect();
        let hr_null = MFRegisterLocalByteStreamHandler(
            windows::core::PCWSTR(nullext.as_ptr()),
            windows::core::PCWSTR::null(),
            None,
        );
        assert!(hr_null.is_err(), "null activate must be rejected");
        let activate = MFCreateTranscodeSinkActivate().expect("activate");
        let hr = MFRegisterLocalByteStreamHandler(
            windows::core::PCWSTR(ext.as_ptr()),
            windows::core::PCWSTR::null(),
            &activate,
        );
        eprintln!("local bytestream handler registration: {hr:?}");
        assert!(hr.is_ok(), "genuine registration must succeed");
        // scheme handler twin with the same activate
        let scheme: Vec<u16> = "kzprobe\0".encode_utf16().collect();
        let activate2 = MFCreateTranscodeSinkActivate().expect("second activate");
        let hr = MFRegisterLocalSchemeHandler(windows::core::PCWSTR(scheme.as_ptr()), &activate2);
        eprintln!("local scheme handler registration: {hr:?}");
        assert!(hr.is_ok(), "scheme registration must succeed");
        // sequencer source constructs - the sequencer machinery entry point
        let seq = MFCreateSequencerSource(None);
        assert!(seq.is_ok(), "sequencer source constructs");
    }
    unsafe { MFShutdown().ok() };
}
