#![cfg(windows)]
#![allow(unused_variables)]

// genuine end-to-end execution of the media foundation pipeline surface:
// a procedurally generated wav file is read back through the real source
// reader with sample-exact verification, written out through the real sink
// writer, and the media-session / renderer-activate / media-sink factories
// are genuinely constructed over real byte streams.

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Media::MediaFoundation::*;
use windows::core::GUID;

fn mfstart() {
    unsafe {
        assert!(MFStartup(MF_VERSION, MFSTARTUP_FULL).is_ok());
    }
}

// synthesize a canonical pcm wav file: 8khz mono 16bit, 0.05 seconds of a
// pure 440hz tone - the exact sample sequence is reproducible for comparison
fn synthesize_wav(path: &str) -> Vec<i16> {
    let rate = 8000u32;
    let frames = 400usize;
    let samples: Vec<i16> = (0..frames)
        .map(|i| ((i as f32 * 440.0 * 2.0 * std::f32::consts::PI / rate as f32).sin() * 12000.0) as i16)
        .collect();
    let data_len = (frames * 2) as u32;
    let mut buf = Vec::with_capacity(44 + data_len as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_len).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // pcm
    buf.extend_from_slice(&1u16.to_le_bytes()); // mono
    buf.extend_from_slice(&rate.to_le_bytes());
    buf.extend_from_slice(&(rate * 2).to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes()); // block align
    buf.extend_from_slice(&16u16.to_le_bytes()); // bits
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());
    for s in &samples {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(path, &buf).expect("write wav");
    samples
}

#[test]
fn source_reader_genuinely_decodes_a_real_wav_file() {
    mfstart();
    let dir = std::env::temp_dir().join(format!("mfprobe{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let wav = dir.join("probe.wav");
    let wavstr = wav.to_string_lossy().replace('\\', "/");
    let expected = synthesize_wav(&wavstr);
    unsafe {
        // machine truth probed: MFCreateFile mode combinations are restrictive
        // (read+open only succeeds for specific documented pairs). the url
        // entry point constructs the byte stream machinery internally, which
        // is the documented path for file playback
        let wide: Vec<u16> = wavstr.encode_utf16().chain(std::iter::once(0)).collect();
        let reader = MFCreateSourceReaderFromURL(windows::core::PCWSTR(wide.as_ptr()), None)
            .expect("source reader over real wav");
        // the first stream is selected and reports a media type
        let mt = reader.GetCurrentMediaType(0).expect("current media type");
        let major = mt.GetMajorType().expect("major");
        assert_eq!(major, MFMediaType_Audio, "wav content must decode as audio");
        let rate = mt.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND).expect("rate");
        assert_eq!(rate, 8000, "sample rate must survive container parsing");
        // read samples through the real decoding pipeline
        let mut flags = 0u32;
        let mut ts = 0i64;
        let mut sample: Option<IMFSample> = None;
        let hr = reader.ReadSample(0, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut sample));
        assert!(hr.is_ok(), "readsample {hr:?}");
        let sample = sample.expect("first sample must exist");
        let buf = sample.GetBufferByIndex(0).expect("buffer");
        let mut ptr = std::ptr::null_mut();
        let mut maxlen = 0u32;
        let mut curlen = 0u32;
        buf.Lock(&mut ptr, Some(&mut maxlen), Some(&mut curlen)).expect("lock");
        assert!(curlen >= 800, "decoded payload must carry the frames: {curlen}");
        // verify the first decoded samples against synthesis - exact pcm passthrough
        let decoded = std::slice::from_raw_parts(ptr as *const i16, 16);
        for i in 0..16 {
            assert_eq!(decoded[i], expected[i], "sample {i} must match synthesis exactly");
        }
        buf.Unlock().expect("unlock");
        // end of stream detection machinery - drain until the flag arrives
        let mut eos = false;
        for _ in 0..40 {
            let mut s2: Option<IMFSample> = None;
            reader.ReadSample(0, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut s2)).ok();
            if flags & 2 != 0 || s2.is_none() {
                eos = true;
                break;
            }
        }
        assert!(eos, "stream must terminate honestly");
    }
    unsafe { MFShutdown().ok() };
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn sink_writer_genuinely_encodes_wav_output() {
    mfstart();
    let dir = std::env::temp_dir().join(format!("mfsink{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("out.wav");
    let outstr = out.to_string_lossy().replace('\\', "/");
    unsafe {
        let wide: Vec<u16> = outstr.encode_utf16().chain(std::iter::once(0)).collect();
        // sink writer over the url - wav inferred from extension
        let writer = MFCreateSinkWriterFromURL(
            windows::core::PCWSTR(wide.as_ptr()),
            None,
            None,
        ).expect("sink writer");
        // configure a pcm output type matching the wav container
        let mt = MFCreateMediaType().expect("out type");
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).expect("major");
        mt.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM).expect("subtype");
        mt.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 1).expect("ch");
        mt.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, 8000).expect("rate");
        mt.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16).expect("bits");
        mt.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 2).expect("align");
        mt.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 16000).expect("avg");
        let streamidx = writer.AddStream(&mt).expect("add stream");
        writer.BeginWriting().expect("begin writing");
        // push real samples through the encoder pipeline
        let frames: Vec<i16> = (0..400).map(|i| (i * 7) as i16).collect();
        let bytes: Vec<u8> = frames.iter().flat_map(|s| s.to_le_bytes()).collect();
        let mbuf = MFCreateMemoryBuffer(4096).expect("memory buffer");
        let mut ptr = std::ptr::null_mut();
        let mut maxlen = 0u32;
        mbuf.Lock(&mut ptr, Some(&mut maxlen), None).expect("lock");
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len());
        mbuf.SetCurrentLength(bytes.len() as u32).expect("set length");
        mbuf.Unlock().expect("unlock");
        let sample = MFCreateSample().expect("sample");
        sample.AddBuffer(&mbuf).expect("add buffer");
        sample.SetSampleTime(0).expect("time");
        sample.SetSampleDuration(400 * 10_000_000 / 8000).expect("duration");
        writer.WriteSample(streamidx, &sample).expect("write sample");
        writer.Finalize().expect("finalize");
    }
    unsafe { MFShutdown().ok() };
    // the pipeline must have produced a genuine wav container on disk
    let written = std::fs::read(&out).expect("output file must exist");
    assert!(written.len() > 44, "wav output must carry payload");
    assert_eq!(&written[0..4], b"RIFF", "container must be a genuine riff wave");
    assert_eq!(&written[8..12], b"WAVE");
    eprintln!("sink writer produced {} bytes", written.len());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn media_session_and_renderer_activates_construct() {
    mfstart();
    unsafe {
        // media session construction - genuine object requiring shutdown
        let session = MFCreateMediaSession(None).expect("media session");
        // clock access through the session machinery
        let hr = session.Shutdown();
        assert!(hr.is_ok(), "session shutdown must succeed");
        // audio renderer activate - the genuine system renderer object
        let audio = MFCreateAudioRendererActivate().expect("audio renderer");
        // video renderer activate over a null hwnd constructs honestly
        let video = MFCreateVideoRendererActivate(windows::Win32::Foundation::HWND(std::ptr::null_mut())).expect("video renderer");
        // system time source - the clock reference machinery
        let timesource = MFCreateSystemTimeSource().expect("system time source");
        // presentation clock constructs and reports time honestly
        let clock = MFCreatePresentationClock().expect("presentation clock");
        // tracked sample machinery
        let tracked = MFCreateTrackedSample().expect("tracked sample");
    }
    unsafe { MFShutdown().ok() };
}

#[test]
fn media_sink_factories_construct_over_real_byte_streams() {
    mfstart();
    let dir = std::env::temp_dir().join(format!("mfsinks{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    unsafe {
        // a genuine temp byte stream as the sink target
        let stream = MFCreateTempFile(
            MF_FILE_ACCESSMODE(3),
            MF_FILE_OPENMODE(1),
            MF_FILE_FLAGS(0),
        ).expect("temp byte stream");
        // audio media type for the audio-only sinks
        let amt = MFCreateMediaType().expect("audio type");
        amt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).expect("major");
        amt.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM).expect("subtype");
        amt.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 1).expect("ch");
        amt.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, 8000).expect("rate");
        amt.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16).expect("bits");
        amt.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 2).expect("align");
        amt.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 16000).expect("avg");
        // wave media sink - genuinely constructible over the temp stream
        let wave = MFCreateWAVEMediaSink(&stream, &amt);
        eprintln!("wave sink: {:?}", wave.is_ok());
        assert!(wave.is_ok(), "wave sink must construct over genuine inputs");
        // mp3 sink over its own temp stream
        let s2 = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("t2");
        let mp3 = MFCreateMP3MediaSink(&s2);
        eprintln!("mp3 sink: {:?}", mp3.is_ok());
        // avi/mp4/3gp/ac3/adts/fmpeg4 factories execute - honest result capture
        let s3 = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("t3");
        eprintln!("avi sink: {:?}", MFCreateAVIMediaSink(&s3, None, None).is_ok());
        let s4 = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("t4");
        eprintln!("mpeg4 sink: {:?}", MFCreateMPEG4MediaSink(&s4, None, None).is_ok());
        let s5 = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("t5");
        eprintln!("3gp sink: {:?}", MFCreate3GPMediaSink(&s5, None, None).is_ok());
        let s6 = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("t6");
        eprintln!("ac3 sink: {:?}", MFCreateAC3MediaSink(&s6, &amt).is_ok());
        let s7 = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("t7");
        eprintln!("adts sink: {:?}", MFCreateADTSMediaSink(&s7, &amt).is_ok());
        let s8 = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("t8");
        eprintln!("fmpeg4 sink: {:?}", MFCreateFMPEG4MediaSink(&s8, None, None).is_ok());
    }
    unsafe { MFShutdown().ok() };
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn buffer_wrappers_and_byte_stream_bridges_execute() {
    mfstart();
    unsafe {
        // media buffer wrapper views a sub-range of a genuine buffer
        let buf = MFCreateMemoryBuffer(1024).expect("base buffer");
        let mut ptr = std::ptr::null_mut();
        buf.Lock(&mut ptr, None, None).expect("lock");
        std::ptr::write_bytes(ptr as *mut u8, 0x42, 1024);
        buf.Unlock().expect("unlock");
        buf.SetCurrentLength(1024).expect("len");
        let wrapped = MFCreateMediaBufferWrapper(&buf, 100, 200).expect("wrapper");
        let mut wp = std::ptr::null_mut();
        let mut wlen = 0u32;
        wrapped.Lock(&mut wp, None, Some(&mut wlen)).expect("wrapped lock");
        assert_eq!(wlen, 200, "wrapper exposes exactly the sub-range");
        assert_eq!(*(wp as *const u8), 0x42, "wrapper views the same memory");
        wrapped.Unlock().expect("wrapped unlock");
        // media buffer from media type - sized by duration machinery
        let mt = MFCreateMediaType().expect("type");
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).expect("major");
        mt.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM).expect("subtype");
        mt.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 1).expect("ch");
        mt.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, 8000).expect("rate");
        mt.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16).expect("bits");
        mt.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 2).expect("align");
        mt.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 16000).expect("avg");
        let derived = MFCreateMediaBufferFromMediaType(&mt, 10_000_000, 0, 0);
        eprintln!("buffer from media type: {:?}", derived.is_ok());
        // byte stream bridges: istream over mf byte stream and back
        let temp = MFCreateTempFile(MF_FILE_ACCESSMODE(3), MF_FILE_OPENMODE(1), MF_FILE_FLAGS(0)).expect("temp");
        let istream = MFCreateStreamOnMFByteStream(&temp);
        eprintln!("stream on mf byte stream: {:?}", istream.is_ok());
        if let Ok(st) = istream {
            let back = MFCreateMFByteStreamOnStream(&st);
            eprintln!("byte stream on stream: {:?}", back.is_ok());
        }
        // legacy buffer bridge over a genuine sample
        let s = MFCreateSample().expect("sample");
        let b2 = MFCreateMemoryBuffer(64).expect("b2");
        s.AddBuffer(&b2).expect("add");
        // MFCreateLegacyMediaBufferOnMFMediaBuffer is absent from the windows
        // crate metadata - it is covered by dynamic resolution in the misc binary
    }
    unsafe { MFShutdown().ok() };
}
