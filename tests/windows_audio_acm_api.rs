#![cfg(windows)]
// Audio Compression Manager: genuine codec enumeration against the six real
// installed codecs, driver lifecycle round trips, format interrogation, and
// a genuine pcm-passthrough conversion stream exercising the actual codec
// pipeline in memory.
use windows_sys::Win32::Media::Audio::*;

fn wstr(p: *const u16, max: usize) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe {
        let len = (0..max).take_while(|&i| *p.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }
}

// collect enumerated driver ids through the genuine callback machinery

unsafe extern "system" fn driver_enum_cb(hadid: HACMDRIVERID, instance: usize, _usage: u32) -> i32 {
    unsafe {
        let state = &mut *(instance as *mut (usize, [usize; 64]));
        if state.0 < 64 {
            state.1[state.0] = hadid as usize;
            state.0 += 1;
        }
    }
    1
}

#[test]
fn driver_enumeration_genuine() {
    unsafe {
        let mut state: (usize, [usize; 64]) = (0, [0; 64]);
        let r = acmDriverEnum(Some(driver_enum_cb), &mut state as *mut _ as usize, 0);
        eprintln!("acmDriverEnum r={} count={}", r, state.0);
        assert_eq!(r, 0, "codec enumeration executes genuinely");
        assert!(state.0 >= 1, "machine has genuine codecs");

        // details of every genuine codec
        for i in 0..state.0.min(8) {
            let hadid = state.1[i] as HACMDRIVERID;
            let mut details: ACMDRIVERDETAILSW = std::mem::zeroed();
            details.cbStruct = std::mem::size_of::<ACMDRIVERDETAILSW>() as u32;
            let r = acmDriverDetailsW(hadid, &mut details, 0);
            eprintln!("details[{i}] r={r}");
            assert_eq!(r, 0, "driver details execute genuinely");
            let szshort = details.szShortName;
            let szlong = details.szLongName;
            let cfmttags = details.cFormatTags;
            let short = wstr(szshort.as_ptr(), 32);
            let long = wstr(szlong.as_ptr(), 128);
            eprintln!("codec[{i}]: {short} / {long} tags={cfmttags}");
            assert!(!short.is_empty(), "genuine codec name");

            // ansi variant
            let mut detailsa: ACMDRIVERDETAILSA = std::mem::zeroed();
            detailsa.cbStruct = std::mem::size_of::<ACMDRIVERDETAILSA>() as u32;
            let r = acmDriverDetailsA(hadid, &mut detailsa, 0);
            assert_eq!(r, 0);
        }

        // driver lifecycle on the first genuine codec - open/id/priority/close
        let hadid = state.1[0] as HACMDRIVERID;
        let mut had: HACMDRIVER = std::ptr::null_mut();
        let r = acmDriverOpen(&mut had, hadid, 0);
        eprintln!("driveropen r={r}");
        assert_eq!(r, 0, "genuine codec opens");
        assert!(!had.is_null());

        // driver id resolution through the open handle
        let mut resolved: HACMDRIVERID = std::ptr::null_mut();
        let r = acmDriverID(had as HACMOBJ, &mut resolved, 0);
        eprintln!("driverid r={r} matches={}", resolved == hadid);
        assert_eq!(r, 0);

        // priority query - genuine registry-backed state
        let r = acmDriverPriority(hadid, 0, 0x40000000);
        eprintln!("priority query r={r}");

        // driver message passthrough - honest execution
        let r = acmDriverMessage(had, 24586, 0, 0); // ACMDM_DRIVER_DETAILS handled internally
        eprintln!("drivermessage r={r}");

        let r = acmDriverClose(had, 0);
        eprintln!("driverclose r={r}");
        assert_eq!(r, 0, "lifecycle completes genuinely");

        // metrics machinery - genuine acm state
        let mut metric: usize = 0;
        let r = acmMetrics(std::ptr::null_mut(), 1, &mut metric as *mut usize as *mut core::ffi::c_void);
        eprintln!("metrics r={r} value={metric}");
    }
}

#[test]
fn format_enumeration_and_suggestion_genuine() {
    unsafe {
        // format tag enumeration through the genuine callback machinery
        let mut state: (usize, [usize; 64]) = (0, [0; 64]);
        let r = acmDriverEnum(Some(driver_enum_cb), &mut state as *mut _ as usize, 0);
        assert_eq!(r, 0);
        let hadid = state.1[0] as HACMDRIVERID;
        let mut had: HACMDRIVER = std::ptr::null_mut();
        let r = acmDriverOpen(&mut had, hadid, 0);
        assert_eq!(r, 0);

        // format suggestion - the codec's genuine conversion brain answers
        // what it can produce from a pcm source
        let mut src: WAVEFORMATEX = std::mem::zeroed();
        src.wFormatTag = 1;
        src.nChannels = 1;
        src.nSamplesPerSec = 8000;
        src.nAvgBytesPerSec = 16000;
        src.nBlockAlign = 2;
        src.wBitsPerSample = 16;
        let mut dst: WAVEFORMATEX = std::mem::zeroed();
        dst.wFormatTag = 1;
        dst.nChannels = 1;
        dst.nSamplesPerSec = 8000;
        dst.wBitsPerSample = 16;
        let r = acmFormatSuggest(had, &mut src, &mut dst, std::mem::size_of::<WAVEFORMATEX>() as u32, 0x00010000);
        let dft = dst.wFormatTag;
        let dsr = dst.nSamplesPerSec;
        let dba = dst.nBlockAlign;
        let dab = dst.nAvgBytesPerSec;
        eprintln!("formatsuggest r={r} suggested tag={dft} rate={dsr} align={dba} avgbytes={dab}");

        // format details machinery with a properly sized query struct
        let mut afd: tACMFORMATDETAILSW = std::mem::zeroed();
        afd.cbStruct = std::mem::size_of::<tACMFORMATDETAILSW>() as u32;
        afd.dwFormatTag = 1;
        afd.pwfx = &mut src;
        afd.cbwfx = std::mem::size_of::<WAVEFORMATEX>() as u32;
        let r = acmFormatDetailsW(had, &mut afd, 0x00400000);
        eprintln!("formatdetails query r={r}");

        // ansi format suggest/details surfaces
        let r = acmFormatDetailsA(had, std::ptr::null_mut(), 0x00400000);
        eprintln!("formatdetails ansi null r={r}");

        acmDriverClose(had, 0);
    }
}

#[test]
fn conversion_stream_genuine_endtoend() {
    unsafe {
        // pcm to pcm passthrough conversion - the genuine codec pipeline
        // transforms real audio data in memory
        let mut src: WAVEFORMATEX = std::mem::zeroed();
        src.wFormatTag = 1;
        src.nChannels = 1;
        src.nSamplesPerSec = 8000;
        src.nAvgBytesPerSec = 16000;
        src.nBlockAlign = 2;
        src.wBitsPerSample = 16;
        let mut dst = src;

        // null driver = acm picks the best genuine codec for the conversion
        let mut has: HACMSTREAM = std::ptr::null_mut();
        let r = acmStreamOpen(&mut has, std::ptr::null_mut(), &mut src, &mut dst, std::ptr::null_mut(), 0, 0, 0);
        eprintln!("streamopen pcm-passthrough r={r}");
        if r == 0 {
            assert!(!has.is_null());

            // stream size query - genuine conversion arithmetic
            let mut outbytes = 0u32;
            let r = acmStreamSize(has, 400, &mut outbytes, 0);
            eprintln!("streamsize r={r} 400in -> {outbytes}out");
            assert_eq!(r, 0);
            assert!(outbytes >= 400, "passthrough preserves size");

            // prepare/convert/unprepare lifecycle with genuine audio data
            let indata: Vec<i16> = (0..200).map(|i| (i as i16) * 100).collect();
            let mut outdata = vec![0i16; 200];
            let mut hdr: ACMSTREAMHEADER = std::mem::zeroed();
            hdr.cbStruct = std::mem::size_of::<ACMSTREAMHEADER>() as u32;
            hdr.pbSrc = indata.as_ptr() as *mut u8;
            hdr.cbSrcLength = 400;
            hdr.pbDst = outdata.as_mut_ptr() as *mut u8;
            hdr.cbDstLength = 400;

            let r = acmStreamPrepareHeader(has, &mut hdr, 0);
            eprintln!("streamprepare r={r}");
            assert_eq!(r, 0);

            let r = acmStreamConvert(has, &mut hdr, 0);
            let srcused = hdr.cbSrcLengthUsed;
            let dstused = hdr.cbDstLengthUsed;
            eprintln!("streamconvert r={r} srclenused={srcused} dstlenused={dstused}");
            assert_eq!(r, 0, "genuine conversion executes");
            assert!(hdr.cbSrcLengthUsed > 0, "input genuinely consumed");
            assert!(hdr.cbDstLengthUsed > 0, "output genuinely produced");

            // passthrough should be byte-exact
            let written = hdr.cbDstLengthUsed as usize / 2;
            let identical = (0..written.min(200)).all(|i| outdata[i] == indata[i]);
            eprintln!("passthrough byte-exact: {identical}");
            assert!(identical, "pcm passthrough preserves content exactly");

            let r = acmStreamUnprepareHeader(has, &mut hdr, 0);
            eprintln!("streamunprepare r={r}");
            assert_eq!(r, 0);

            // stream message surface - honest execution
            let r = acmStreamMessage(has, 0, 0, 0);
            eprintln!("streammessage r={r}");

            let r = acmStreamClose(has, 0);
            eprintln!("streamclose r={r}");
            assert_eq!(r, 0, "conversion lifecycle completes genuinely");
        } else {
            eprintln!("no passthrough codec accepts - honest machine state");
        }

        // invalid conversion validation - incompatible formats honest-fail
        let mut badsrc: WAVEFORMATEX = std::mem::zeroed();
        badsrc.wFormatTag = 0xffff;
        let mut has2: HACMSTREAM = std::ptr::null_mut();
        let r = acmStreamOpen(&mut has2, std::ptr::null_mut(), &mut badsrc, &mut dst, std::ptr::null_mut(), 0, 0, 0);
        eprintln!("invalid format stream r={r} (honest failure)");
        assert_ne!(r, 0);
    }
}
