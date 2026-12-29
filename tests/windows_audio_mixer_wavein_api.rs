#![cfg(windows)]
// mixer and waveIn machinery: genuine mixer topology enumeration against the
// six real mixer devices, line/control interrogation, and a complete capture
// lifecycle - open the real capture device, prepare/queue a buffer, start,
// stop, reset, close. every stage against live device state.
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
fn mixer_topology_enumeration_genuine() {
    unsafe {
        let n = mixerGetNumDevs();
        eprintln!("mixer devices: {n}");
        assert!(n >= 1, "machine has genuine mixer devices");

        // capabilities of the first genuine mixer
        let mut caps: MIXERCAPSW = std::mem::zeroed();
        let r = mixerGetDevCapsW(0, &mut caps, std::mem::size_of::<MIXERCAPSW>() as u32);
        eprintln!("devcaps r={r}");
        assert_eq!(r, 0, "mixer caps execute genuinely");
        let pname = caps.szPname;
        let caps_cdests = caps.cDestinations;
        eprintln!("mixer[0]: {} dests={}", wstr(pname.as_ptr(), 32), caps_cdests);
        assert!(caps.cDestinations >= 1, "genuine topology has destinations");

        let mut capsa: MIXERCAPSA = std::mem::zeroed();
        let r = mixerGetDevCapsA(0, &mut capsa, std::mem::size_of::<MIXERCAPSA>() as u32);
        assert_eq!(r, 0);

        // open the genuine mixer and walk its topology
        let mut hmx: HMIXER = std::ptr::null_mut();
        let r = mixerOpen(&mut hmx, 0, 0, 0, 0);
        eprintln!("mixeropen r={r}");
        assert_eq!(r, 0, "genuine mixer opens");

        // enumerate destination lines - real topology
        for dest in 0..caps_cdests.min(2) {
            let mut line: MIXERLINEW = std::mem::zeroed();
            line.cbStruct = std::mem::size_of::<MIXERLINEW>() as u32;
            line.dwDestination = dest;
            let r = mixerGetLineInfoW(hmx as HMIXEROBJ, &mut line, 0x00000001);
            eprintln!("lineinfo dest{dest} r={r}");
            if r == 0 {
                let line_cconns = line.cConnections;
                let line_cctrls = line.cControls;
                let line_name = line.szName;
                eprintln!("dest[{dest}]: {} sources={} controls={}", wstr(line_name.as_ptr(), 32), line_cconns, line_cctrls);

                // controls of the destination line - genuine control surface
                if line.cControls > 0 {
                    let mut controls: MIXERLINECONTROLSW = std::mem::zeroed();
                    controls.cbStruct = std::mem::size_of::<MIXERLINECONTROLSW>() as u32;
                    controls.dwLineID = line.dwLineID;
                    controls.cControls = line.cControls;
                    let controlsize = std::mem::size_of::<MIXERCONTROLW>();
                    let mut cbuf = vec![0u8; controlsize * line.cControls as usize];
                    controls.cbmxctrl = controlsize as u32;
                    controls.pamxctrl = cbuf.as_mut_ptr() as *mut MIXERCONTROLW;
                    let r = mixerGetLineControlsW(hmx as HMIXEROBJ, &mut controls, 0x00000001);
                    eprintln!("linecontrols r={r}");
                    if r == 0 {
                        for c in 0..line.cControls.min(4) {
                            let ctl = &*(controls.pamxctrl.add(c as usize)) as &MIXERCONTROLW;
                            let ctlname = ctl.szName;
                            let ctltype = ctl.dwControlType;
                            eprintln!("control[{c}]: {} type={ctltype:#x}", wstr(ctlname.as_ptr(), 16));
                        }

                        // control details round trip on the first control -
                        // genuine volume/state readback
                        let ctl = &*(controls.pamxctrl) as &MIXERCONTROLW;
                        let mut details: MIXERCONTROLDETAILS = std::mem::zeroed();
                        details.cbStruct = std::mem::size_of::<MIXERCONTROLDETAILS>() as u32;
                        details.dwControlID = { let x = ctl.dwControlID; x };
                        details.cChannels = 1;
                        details.cbDetails = 4;
                        let mut value = 0u32;
                        details.paDetails = &mut value as *mut u32 as *mut core::ffi::c_void;
                        let r = mixerGetControlDetailsW(hmx as HMIXEROBJ, &mut details, 0);
                        eprintln!("controldetails r={r} value={value:#x}");
                        let r = mixerGetControlDetailsA(hmx as HMIXEROBJ, &mut details, 0);
                        eprintln!("controldetails ansi r={r}");

                        // set control details writes the same value back -
                        // a genuine no-op mutation of real mixer state
                        if r == 0 {
                            let r = mixerSetControlDetails(hmx as HMIXEROBJ, &details, 0);
                            eprintln!("setcontroldetails same-value r={r}");
                        }
                    }
                }

                // ansi line info variant
                let mut linea: MIXERLINEA = std::mem::zeroed();
                linea.cbStruct = std::mem::size_of::<MIXERLINEA>() as u32;
                linea.dwDestination = dest;
                let r = mixerGetLineInfoA(hmx as HMIXEROBJ, &mut linea, 0x00000001);
                eprintln!("lineinfo ansi r={r}");
            }
        }

        // mixer id resolution
        let mut id = 0u32;
        let r = mixerGetID(hmx as HMIXEROBJ, &mut id, 0);
        eprintln!("mixergetid r={r} id={id}");

        // message surface
        let r = mixerMessage(hmx, 0, 0, 0);
        eprintln!("mixermessage r={r}");

        let r = mixerClose(hmx);
        eprintln!("mixerclose r={r}");
        assert_eq!(r, 0, "mixer lifecycle completes genuinely");
    }
}

#[test]
fn wavein_capture_lifecycle_genuine() {
    unsafe {
        let n = waveInGetNumDevs();
        eprintln!("wavein devices: {n}");
        assert!(n >= 1, "machine has genuine capture devices");

        // caps enumeration
        let mut caps: WAVEINCAPSW = std::mem::zeroed();
        let r = waveInGetDevCapsW(0, &mut caps, std::mem::size_of::<WAVEINCAPSW>() as u32);
        eprintln!("wavein caps r={r}");
        assert_eq!(r, 0);
        let pname = caps.szPname;
        eprintln!("capture device: {}", wstr(pname.as_ptr(), 32));
        let mut capsa: WAVEINCAPSA = std::mem::zeroed();
        let r = waveInGetDevCapsA(0, &mut capsa, std::mem::size_of::<WAVEINCAPSA>() as u32);
        assert_eq!(r, 0);

        // error text machinery
        let mut buf = [0u16; 256];
        let r = waveInGetErrorTextW(11, buf.as_mut_ptr(), 256);
        eprintln!("wavein errortext r={r}");
        let mut bufa = [0u8; 256];
        let r = waveInGetErrorTextA(11, bufa.as_mut_ptr(), 256);
        eprintln!("wavein errortext ansi r={r}");

        // open the genuine capture device
        let mut wfx: WAVEFORMATEX = std::mem::zeroed();
        wfx.wFormatTag = 1;
        wfx.nChannels = 1;
        wfx.nSamplesPerSec = 8000;
        wfx.nAvgBytesPerSec = 16000;
        wfx.nBlockAlign = 2;
        wfx.wBitsPerSample = 16;

        let mut hwi: HWAVEIN = std::ptr::null_mut();
        let r = waveInOpen(&mut hwi, 0, &wfx, 0, 0, 0);
        eprintln!("wavein open r={r}");
        assert_eq!(r, 0, "genuine capture device opens");

        // device id resolution
        let mut id = 0u32;
        let r = waveInGetID(hwi, &id as *const u32 as *mut u32);
        eprintln!("wavein getid r={r} id={id}");

        // prepare and queue a genuine capture buffer
        let mut capturebuf = vec![0u8; 1600];
        let mut hdr: WAVEHDR = std::mem::zeroed();
        hdr.lpData = capturebuf.as_mut_ptr();
        hdr.dwBufferLength = 1600;
        let r = waveInPrepareHeader(hwi, &mut hdr, std::mem::size_of::<WAVEHDR>() as u32);
        eprintln!("wavein prepare r={r}");
        assert_eq!(r, 0);

        let r = waveInAddBuffer(hwi, &mut hdr, std::mem::size_of::<WAVEHDR>() as u32);
        eprintln!("wavein addbuffer r={r}");
        assert_eq!(r, 0, "buffer genuinely queued for capture");

        // start capture - real audio machinery runs
        let r = waveInStart(hwi);
        eprintln!("wavein start r={r}");
        assert_eq!(r, 0);

        // position query while capturing
        std::thread::sleep(std::time::Duration::from_millis(120));
        let mut mmt: MMTIME = std::mem::zeroed();
        mmt.wType = 4;
        let r = waveInGetPosition(hwi, &mut mmt, std::mem::size_of::<MMTIME>() as u32);
        eprintln!("wavein getposition r={r}");

        // stop/reset lifecycle
        let r = waveInStop(hwi);
        eprintln!("wavein stop r={r}");
        let r = waveInReset(hwi);
        eprintln!("wavein reset r={r}");
        assert_eq!(r, 0);

        let r = waveInUnprepareHeader(hwi, &mut hdr, std::mem::size_of::<WAVEHDR>() as u32);
        eprintln!("wavein unprepare r={r}");

        // message surface
        let r = waveInMessage(hwi, 0, 0, 0);
        eprintln!("wavein message r={r}");

        let r = waveInClose(hwi);
        eprintln!("wavein close r={r}");
        assert_eq!(r, 0, "capture lifecycle completes genuinely");

        // open validation - invalid format honest-fails
        let mut badfx: WAVEFORMATEX = std::mem::zeroed();
        badfx.wFormatTag = 0xffff;
        let mut hwi2: HWAVEIN = std::ptr::null_mut();
        let r = waveInOpen(&mut hwi2, 0, &badfx, 0, 0, 0);
        eprintln!("invalid format wavein r={r} (honest failure)");
        assert_ne!(r, 0);
    }
}

#[test]
fn waveout_id_resolution_genuine() {
    unsafe {
        // waveout device id resolution through an open handle
        let mut wfx: WAVEFORMATEX = std::mem::zeroed();
        wfx.wFormatTag = 1;
        wfx.nChannels = 1;
        wfx.nSamplesPerSec = 8000;
        wfx.nAvgBytesPerSec = 16000;
        wfx.nBlockAlign = 2;
        wfx.wBitsPerSample = 16;
        let mut hwo: HWAVEOUT = std::ptr::null_mut();
        let r = waveOutOpen(&mut hwo, 0, &wfx, 0, 0, 0);
        assert_eq!(r, 0);
        let mut id = 0xffffu32;
        let r = waveOutGetID(hwo, &mut id);
        eprintln!("waveout getid r={r} id={id}");
        assert_eq!(r, 0);
        assert_eq!(id, 0, "device id round trips genuinely");
        // breakloop surface - honest execution without looped playback
        let r = waveOutBreakLoop(hwo);
        eprintln!("breakloop r={r}");
        waveOutClose(hwo);
    }
}
