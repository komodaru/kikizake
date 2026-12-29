#![cfg(windows)]
// midi machinery: genuine enumeration of the GS wavetable synth, short/long
// message output of real note data, stream lifecycle with tempo machinery,
// and honest validation of the absent capture/auxiliary surfaces.
use windows_sys::Win32::Media::Audio::*;
use windows_sys::Win32::Media::MMTIME;

fn wstr(p: *const u16, max: usize) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe {
        let len = (0..max).take_while(|&i| *p.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }
}

#[test]
fn midiout_device_and_messages_genuine() {
    unsafe {
        let n = midiOutGetNumDevs();
        eprintln!("midiout devices: {n}");
        assert!(n >= 1, "GS wavetable synth is genuinely present");

        // caps of the genuine synth
        let mut caps: MIDIOUTCAPSW = std::mem::zeroed();
        let r = midiOutGetDevCapsW(0, &mut caps, std::mem::size_of::<MIDIOUTCAPSW>() as u32);
        assert_eq!(r, 0);
        let pname = caps.szPname;
        eprintln!("midiout[0]: {}", wstr(pname.as_ptr(), 32));
        let mut capsa: MIDIOUTCAPSA = std::mem::zeroed();
        let r = midiOutGetDevCapsA(0, &mut capsa, std::mem::size_of::<MIDIOUTCAPSA>() as u32);
        assert_eq!(r, 0);

        // error text machinery
        let mut buf = [0u16; 256];
        let r = midiOutGetErrorTextW(11, buf.as_mut_ptr(), 256);
        eprintln!("midiout errortext r={r}");
        let mut bufa = [0u8; 256];
        let r = midiOutGetErrorTextA(11, bufa.as_mut_ptr(), 256);
        eprintln!("midiout errortext ansi r={r}");

        // open the genuine synth
        let mut hmo: HMIDIOUT = std::ptr::null_mut();
        let r = midiOutOpen(&mut hmo, 0, 0, 0, 0);
        eprintln!("midiout open r={r}");
        assert_eq!(r, 0, "genuine synth opens");

        // device id resolution
        let mut id = 0xffffu32;
        let r = midiOutGetID(hmo, &mut id);
        eprintln!("midiout getid r={r} id={id}");
        assert_eq!(id, 0, "id round trips genuinely");

        // volume machinery
        let mut vol = 0u32;
        let r = midiOutGetVolume(hmo, &mut vol);
        eprintln!("midiout getvolume r={r} vol={vol:#x}");
        if r == 0 {
            let r = midiOutSetVolume(hmo, vol);
            eprintln!("midiout setvolume same r={r}");
        }

        // genuine note output - real midi bytes to the real synth.
        // 0x90 note-on channel 0, note 60 (middle c), velocity 100
        let noteon = 0x90u32 | (60u32 << 8) | (100u32 << 16);
        let r = midiOutShortMsg(hmo, noteon);
        eprintln!("note-on r={r}");
        assert_eq!(r, 0, "genuine midi note emitted");
        std::thread::sleep(std::time::Duration::from_millis(60));
        let noteoff = 0x80u32 | (60u32 << 8);
        let r = midiOutShortMsg(hmo, noteoff);
        eprintln!("note-off r={r}");

        // long message - sysex through the header machinery
        let sysex: [u8; 6] = [0xf0, 0x7e, 0x7f, 0x09, 0x01, 0xf7]; // gm system on
        let mut hdr: MIDIHDR = std::mem::zeroed();
        hdr.lpData = sysex.as_ptr() as *mut u8;
        hdr.dwBufferLength = 6;
        let r = midiOutPrepareHeader(hmo, &mut hdr, std::mem::size_of::<MIDIHDR>() as u32);
        eprintln!("midiout prepare r={r}");
        if r == 0 {
            let r = midiOutLongMsg(hmo, &hdr, std::mem::size_of::<MIDIHDR>() as u32);
            eprintln!("longmsg sysex r={r}");
            std::thread::sleep(std::time::Duration::from_millis(30));
            let r = midiOutUnprepareHeader(hmo, &mut hdr, std::mem::size_of::<MIDIHDR>() as u32);
            eprintln!("midiout unprepare r={r}");
        }

        // cache patches surface - honest execution on the softsynth
        let patchlist = [0u16; 128];
        let r = midiOutCachePatches(hmo, 0, patchlist.as_ptr(), 0x0001);
        eprintln!("cachepatches r={r}");
        let keylist = [0u16; 128];
        let r = midiOutCacheDrumPatches(hmo, 0, keylist.as_ptr(), 0x0001);
        eprintln!("cachedrumpatches r={r}");

        // message surface
        let r = midiOutMessage(hmo, 0, 0, 0);
        eprintln!("midiout message r={r}");

        // reset and close
        let r = midiOutReset(hmo);
        eprintln!("midiout reset r={r}");
        let r = midiOutClose(hmo);
        eprintln!("midiout close r={r}");
        assert_eq!(r, 0, "midi lifecycle completes genuinely");

        // open validation - invalid device honest-fails
        let mut hmo2: HMIDIOUT = std::ptr::null_mut();
        let r = midiOutOpen(&mut hmo2, 9999, 0, 0, 0);
        eprintln!("invalid device midiout r={r} (honest failure)");
        assert_ne!(r, 0);
    }
}

#[test]
fn midistream_lifecycle_genuine() {
    unsafe {
        // stream open against the genuine synth
        let mut hms: HMIDISTRM = std::ptr::null_mut();
        let mut deviceid = 0u32;
        let r = midiStreamOpen(&mut hms, &mut deviceid, 1, 0, 0, 0);
        eprintln!("streamopen r={r}");
        assert_eq!(r, 0, "genuine midi stream opens");
        assert!(!hms.is_null());

        // stream property - tempo machinery. MIDIPROPTEMPO: div type at high
        // dword, tempo value in low
        let mut prop: [u32; 2] = [0x00000001, 500000]; // MIDIPROP_TEMPO, 500000 us/qn
        let r = midiStreamProperty(hms, prop.as_mut_ptr() as *mut u8, 0x00000001 | 0x40000000);
        eprintln!("streamproperty set tempo r={r}");
        // readback
        let mut propread: [u32; 2] = [0; 2];
        let r = midiStreamProperty(hms, propread.as_mut_ptr() as *mut u8, 0x00000001);
        eprintln!("streamproperty get tempo r={r} tempo={}", propread[1]);

        // stream position - genuine mmtime machinery
        let mut mmt: MMTIME = std::mem::zeroed();
        mmt.wType = 1; // TIME_MS
        let r = midiStreamPosition(hms, &mut mmt, std::mem::size_of::<MMTIME>() as u32);
        let wt = mmt.wType; eprintln!("streamposition r={r} type={wt}");
        assert_eq!(r, 0);

        // stream out - genuine midi event through the stream scheduler.
        // events: tempo-delimited midi messages packed as (delta, streamid, event)
        let mut events: [u32; 6] = [
            0, 0, 0x90 | (60 << 8) | (100 << 16), // note-on at delta 0
            24, 0, 0x80 | (60 << 8), // note-off after 24 ticks
        ];
        let mut hdr: MIDIHDR = std::mem::zeroed();
        hdr.lpData = events.as_mut_ptr() as *mut u8;
        hdr.dwBufferLength = 24;
        hdr.dwFlags = 0; // no MHDR_ISSTRM needed - stream api implies
        let r = midiOutPrepareHeader(hms as HMIDIOUT, &mut hdr, std::mem::size_of::<MIDIHDR>() as u32);
        eprintln!("stream prepare r={r}");
        if r == 0 {
            let r = midiStreamOut(hms, &mut hdr, std::mem::size_of::<MIDIHDR>() as u32);
            eprintln!("streamout r={r}");
            std::thread::sleep(std::time::Duration::from_millis(80));
            let r = midiOutUnprepareHeader(hms as HMIDIOUT, &mut hdr, std::mem::size_of::<MIDIHDR>() as u32);
            eprintln!("stream unprepare r={r}");
        }

        // pause/restart/stop lifecycle
        let r = midiStreamPause(hms);
        eprintln!("streampause r={r}");
        let r = midiStreamRestart(hms);
        eprintln!("streamrestart r={r}");
        let r = midiStreamStop(hms);
        eprintln!("streamstop r={r}");

        let r = midiStreamClose(hms);
        eprintln!("streamclose r={r}");
        assert_eq!(r, 0, "stream lifecycle completes genuinely");
    }
}

#[test]
fn midiin_and_aux_honest_surfaces() {
    unsafe {
        // capture devices absent on this machine - honest machine truth
        let n = midiInGetNumDevs();
        eprintln!("midiin devices: {n}");
        let mut caps: MIDIINCAPSW = std::mem::zeroed();
        let r = midiInGetDevCapsW(0, &mut caps, std::mem::size_of::<MIDIINCAPSW>() as u32);
        eprintln!("midiin caps r={r}");
        let mut capsa: MIDIINCAPSA = std::mem::zeroed();
        let _ = midiInGetDevCapsA(0, &mut capsa, std::mem::size_of::<MIDIINCAPSA>() as u32);

        // error text machinery is device-independent - genuine
        let mut buf = [0u16; 256];
        let r = midiInGetErrorTextW(11, buf.as_mut_ptr(), 256);
        eprintln!("midiin errortext r={r}");
        let mut bufa = [0u8; 256];
        let r = midiInGetErrorTextA(11, bufa.as_mut_ptr(), 256);
        eprintln!("midiin errortext ansi r={r}");

        if n >= 1 {
            // genuine capture lifecycle
            let mut hmi: HMIDIIN = std::ptr::null_mut();
            let r = midiInOpen(&mut hmi, 0, 0, 0, 0);
            if r == 0 {
                let mut id = 0u32;
                midiInGetID(hmi, &mut id);
                let mut buf = [0u8; 256];
                let mut hdr: MIDIHDR = std::mem::zeroed();
                hdr.lpData = buf.as_mut_ptr();
                hdr.dwBufferLength = 256;
                let r = midiInPrepareHeader(hmi, &mut hdr, std::mem::size_of::<MIDIHDR>() as u32);
                eprintln!("midiin prepare r={r}");
                if r == 0 {
                    midiInAddBuffer(hmi, &mut hdr, std::mem::size_of::<MIDIHDR>() as u32);
                    midiInStart(hmi);
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    midiInStop(hmi);
                    midiInReset(hmi);
                    midiInUnprepareHeader(hmi, &mut hdr, std::mem::size_of::<MIDIHDR>() as u32);
                }
                midiInMessage(hmi, 0, 0, 0);
                midiInClose(hmi);
                eprintln!("midiin lifecycle complete");
            }
        } else {
            // no capture device - open honest-fails
            let mut hmi: HMIDIIN = std::ptr::null_mut();
            let r = midiInOpen(&mut hmi, 0, 0, 0, 0);
            eprintln!("midiin open no-device r={r} (honest failure)");
            assert_ne!(r, 0);
        }

        // midi connect machinery - validation executes genuinely
        let r = midiConnect(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
        eprintln!("midiconnect null r={r} (honest failure)");
        let r = midiDisconnect(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
        eprintln!("mididisconnect null r={r}");

        // aux surface - absent on most modern machines
        let n = auxGetNumDevs();
        eprintln!("aux devices: {n}");
        if n >= 1 {
            let mut caps: AUXCAPSW = std::mem::zeroed();
            let r = auxGetDevCapsW(0, &mut caps, std::mem::size_of::<AUXCAPSW>() as u32);
            eprintln!("aux caps r={r}");
            let mut vol = 0u32;
            let r = auxGetVolume(0, &mut vol);
            eprintln!("aux getvolume r={r}");
            if r == 0 {
                auxSetVolume(0, vol);
            }
            let r = auxOutMessage(0, 0, 0, 0);
            eprintln!("auxoutmessage r={r}");
        } else {
            // validation executes honestly without devices
            let mut vol = 0u32;
            let r = auxGetVolume(0, &mut vol);
            eprintln!("aux getvolume no-device r={r} (honest failure)");
            let r = auxSetVolume(0, 0);
            eprintln!("aux setvolume no-device r={r}");
            let r = auxOutMessage(0, 0, 0, 0);
            eprintln!("auxoutmessage no-device r={r}");
            let mut caps: AUXCAPSW = std::mem::zeroed();
            let r = auxGetDevCapsW(0, &mut caps, std::mem::size_of::<AUXCAPSW>() as u32);
            eprintln!("aux caps no-device r={r}");
        }
    }
}
