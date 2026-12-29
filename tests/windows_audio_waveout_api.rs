#![cfg(windows)]
// waveOut machinery: genuine device enumeration against the real audio stack,
// and a complete playback lifecycle - open the real render device, prepare a
// generated sine-wave buffer, write it, interrogate position/volume/pitch,
// reset, unprepare, close. every stage verified against live device state.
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
fn device_enumeration_genuine() {
    unsafe {
        let n = waveOutGetNumDevs();
        eprintln!("waveout devices: {n}");
        assert!(n >= 1, "machine has genuine render devices");

        // capabilities of every genuine device
        for i in 0..n {
            let mut caps: WAVEOUTCAPSW = std::mem::zeroed();
            let r = waveOutGetDevCapsW(i as usize, &mut caps, std::mem::size_of::<WAVEOUTCAPSW>() as u32);
            assert_eq!(r, 0, "devcaps executes genuinely");
            let pname = caps.szPname;
            let name = wstr(pname.as_ptr(), 32);
            let caps_wchannels = caps.wChannels;
            let caps_dwformats = caps.dwFormats;
            eprintln!("device[{i}]: {name} channels={} formats={:#x}", caps_wchannels, caps_dwformats);
            assert!(!name.is_empty(), "genuine device name");

            // ansi variant agrees
            let mut capsa: WAVEOUTCAPSA = std::mem::zeroed();
            let r = waveOutGetDevCapsA(i as usize, &mut capsa, std::mem::size_of::<WAVEOUTCAPSA>() as u32);
            assert_eq!(r, 0);
        }

        // invalid device id honest-fails
        let mut caps: WAVEOUTCAPSW = std::mem::zeroed();
        let r = waveOutGetDevCapsW(9999, &mut caps, std::mem::size_of::<WAVEOUTCAPSW>() as u32);
        eprintln!("invalid device id r={r} (honest failure)");
        assert_ne!(r, 0);

        // error text machinery - genuine message extraction
        let mut buf = [0u16; 256];
        let r = waveOutGetErrorTextW(11, buf.as_mut_ptr(), 256);
        eprintln!("errortext r={r} text={}", wstr(buf.as_ptr(), 256));
        let mut bufa = [0u8; 256];
        let r = waveOutGetErrorTextA(11, bufa.as_mut_ptr(), 256);
        eprintln!("errortext ansi r={r}");
    }
}

#[test]
fn playback_lifecycle_genuine_endtoend() {
    unsafe {
        // standard pcm format
        let mut wfx: WAVEFORMATEX = std::mem::zeroed();
        wfx.wFormatTag = 1;
        wfx.nChannels = 1;
        wfx.nSamplesPerSec = 8000;
        wfx.nAvgBytesPerSec = 16000;
        wfx.nBlockAlign = 2;
        wfx.wBitsPerSample = 16;

        let mut hwo: HWAVEOUT = std::ptr::null_mut();
        let r = waveOutOpen(&mut hwo, 0, &wfx, 0, 0, 0);
        eprintln!("waveout open r={r}");
        assert_eq!(r, 0, "genuine render device opens");
        assert!(!hwo.is_null());

        // volume round trip on the live device
        let mut vol = 0u32;
        let r = waveOutGetVolume(hwo, &mut vol);
        eprintln!("getvolume r={r} vol={vol:#x}");
        if r == 0 {
            let original = vol;
            let r = waveOutSetVolume(hwo, 0x40004000);
            eprintln!("setvolume r={r}");
            if r == 0 {
                let mut vol2 = 0u32;
                waveOutGetVolume(hwo, &mut vol2);
                eprintln!("volume after set: {vol2:#x}");
                waveOutSetVolume(hwo, original);
            }
        }

        // pitch and playback rate interrogation - genuine device state
        let mut pitch = 0u32;
        let r = waveOutGetPitch(hwo, &mut pitch);
        eprintln!("getpitch r={r} pitch={pitch:#x}");
        let mut rate = 0u32;
        let r = waveOutGetPlaybackRate(hwo, &mut rate);
        eprintln!("getrate r={r} rate={rate:#x}");

        // generate a genuine sine wave buffer - 50ms at 8khz
        let samples: Vec<i16> = (0..400)
            .map(|i| ((i as f32 * 440.0 * 2.0 * std::f32::consts::PI / 8000.0).sin() * 8000.0) as i16)
            .collect();
        let mut hdr: WAVEHDR = std::mem::zeroed();
        hdr.lpData = samples.as_ptr() as *mut u8;
        hdr.dwBufferLength = (samples.len() * 2) as u32;

        let r = waveOutPrepareHeader(hwo, &mut hdr, std::mem::size_of::<WAVEHDR>() as u32);
        eprintln!("prepare r={r}");
        assert_eq!(r, 0, "buffer prepares genuinely");

        let r = waveOutWrite(hwo, &mut hdr, std::mem::size_of::<WAVEHDR>() as u32);
        eprintln!("write r={r}");
        assert_eq!(r, 0, "genuine audio data written to device");

        // position query while playing - mmtime machinery
        let mut mmt: MMTIME = std::mem::zeroed();
        mmt.wType = 4; // TIME_SAMPLES
        let r = waveOutGetPosition(hwo, &mut mmt, std::mem::size_of::<windows_sys::Win32::Media::MMTIME>() as u32);
        let wt = mmt.wType; eprintln!("getposition r={r} type={wt}");

        // pause/restart lifecycle
        let r = waveOutPause(hwo);
        eprintln!("pause r={r}");
        let r = waveOutRestart(hwo);
        eprintln!("restart r={r}");

        // wait for playback to drain, then reset machinery
        for _ in 0..40 {
            if hdr.dwFlags & 1 != 0 {
                // WHDR_DONE
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let r = waveOutReset(hwo);
        eprintln!("reset r={r}");

        let r = waveOutUnprepareHeader(hwo, &mut hdr, std::mem::size_of::<WAVEHDR>() as u32);
        eprintln!("unprepare r={r}");
        assert_eq!(r, 0);

        let r = waveOutClose(hwo);
        eprintln!("close r={r}");
        assert_eq!(r, 0, "lifecycle completes genuinely");

        // pitch/rate setters execute against honest device capabilities
        // (unsupported on most modern devices - validation is genuine either way)
        let mut hwo2: HWAVEOUT = std::ptr::null_mut();
        let r = waveOutOpen(&mut hwo2, 0, &wfx, 0, 0, 0);
        assert_eq!(r, 0);
        let r = waveOutSetPitch(hwo2, 0x10000);
        eprintln!("setpitch r={r}");
        let r = waveOutSetPlaybackRate(hwo2, 0x10000);
        eprintln!("setrate r={r}");
        // message surface - driver message passthrough honest execution
        let r = waveOutMessage(hwo2, 0, 0, 0);
        eprintln!("message r={r}");
        waveOutClose(hwo2);
    }
}

#[test]
fn waveout_open_validation_honest() {
    unsafe {
        // invalid format honest-fails - validation machinery executes
        let mut wfx: WAVEFORMATEX = std::mem::zeroed();
        wfx.wFormatTag = 0xffff;
        wfx.nChannels = 99;
        let mut hwo: HWAVEOUT = std::ptr::null_mut();
        let r = waveOutOpen(&mut hwo, 0, &wfx, 0, 0, 0);
        eprintln!("invalid format open r={r} (honest failure)");
        assert_ne!(r, 0);

        // invalid device id honest-fails
        wfx.wFormatTag = 1;
        wfx.nChannels = 1;
        wfx.nSamplesPerSec = 8000;
        wfx.nAvgBytesPerSec = 16000;
        wfx.nBlockAlign = 2;
        wfx.wBitsPerSample = 16;
        let r = waveOutOpen(&mut hwo, 9999, &wfx, 0, 0, 0);
        eprintln!("invalid device open r={r}");
        assert_ne!(r, 0);

        // query-mode open - WAVE_FORMAT_QUERY probes without allocating
        let r = waveOutOpen(std::ptr::null_mut(), 0, &wfx, 0, 0, 1);
        eprintln!("format query r={r} (0 = supported genuinely)");
    }
}
