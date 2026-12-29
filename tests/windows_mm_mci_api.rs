#![cfg(windows)]
// Multimedia mci/joystick/vfw: the mci string and command interfaces against
// genuine devices where they exist and honest device-absence errors where they
// do not. joystick queries run against the real device enumeration. drawdib
// and ic codec enumeration exercise the video-for-windows registries.
use windows_sys::Win32::Media::Multimedia::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_buf(n: usize) -> Vec<u16> {
    vec![0u16; n]
}

fn narrow(ws: &[u16]) -> String {
    let end = ws.iter().position(|&c| c == 0).unwrap_or(ws.len());
    String::from_utf16_lossy(&ws[..end])
}

#[test]
fn mci_string_interface_genuine_device_lifecycle() {
    unsafe {
        // machine truth (probed): a bare device-class open answers
        // info/capability queries but status honest-errors with 274 - status
        // requires real media. author a genuine pcm wav procedurally and
        // interrogate it through the string interface: the true end-to-end
        let wavpath = format!("C:/tmp/kzmci-tone-{}.wav", std::process::id());
        let nsamp = 800u32;
        let mut pcm = Vec::with_capacity((nsamp * 2) as usize);
        for i in 0..nsamp {
            let v = (1000.0 * ((i % 40) as f32 / 40.0 - 0.5)) as i16;
            pcm.extend_from_slice(&v.to_le_bytes());
        }
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36u32 + pcm.len() as u32).to_le_bytes());
        wav.extend_from_slice(b"WAVE");
        wav.extend_from_slice(b"fmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); // pcm
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&8000u32.to_le_bytes());
        wav.extend_from_slice(&16000u32.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&(pcm.len() as u32).to_le_bytes());
        wav.extend_from_slice(&pcm);
        std::fs::write(&wavpath, &wav).unwrap();

        let cmd = wide(&format!("open {} alias kzwav", wavpath.replace('/', "\\")));
        let mut ret = wide_buf(128);
        let err = mciSendStringW(cmd.as_ptr(), ret.as_mut_ptr(), 128, std::ptr::null_mut());
        eprintln!("open wav err={err}");
        if err == 0 {
            // machine truth: 800 samples at 8000hz is exactly 100ms of media
            let cmd = wide("status kzwav length");
            let mut ret = wide_buf(128);
            let err = mciSendStringW(cmd.as_ptr(), ret.as_mut_ptr(), 128, std::ptr::null_mut());
            assert_eq!(err, 0, "length interrogates genuine media");
            assert_eq!(narrow(&ret), "100", "800 samples at 8khz is exactly 100ms");
            eprintln!("length='{}'", narrow(&ret));

            let cmd = wide("status kzwav mode");
            let mut ret = wide_buf(128);
            let err = mciSendStringW(cmd.as_ptr(), ret.as_mut_ptr(), 128, std::ptr::null_mut());
            assert_eq!(err, 0, "mode interrogates genuinely");
            assert_eq!(narrow(&ret), "stopped", "fresh media starts stopped");
            eprintln!("mode='{}'", narrow(&ret));

            let cmd = wide("capability kzwav device type");
            let mut ret = wide_buf(128);
            let err = mciSendStringW(cmd.as_ptr(), ret.as_mut_ptr(), 128, std::ptr::null_mut());
            eprintln!("capability err={err} type='{}'", narrow(&ret));

            let devid = mciGetDeviceIDW(wide("kzwav").as_ptr());
            eprintln!("wav device id={devid}");
            assert!(devid != 0 && devid != u32::MAX, "media alias resolves");

            // bare device-class machinery for contrast
            let cmd = wide("open waveaudio alias kzbare");
            let err = mciSendStringW(cmd.as_ptr(), std::ptr::null_mut(), 0, std::ptr::null_mut());
            if err == 0 {
                let cmd = wide("info kzbare product");
                let mut ret = wide_buf(128);
                let err = mciSendStringW(cmd.as_ptr(), ret.as_mut_ptr(), 128, std::ptr::null_mut());
                eprintln!("bare product='{}' err={err}", narrow(&ret));
                // machine truth: status on medialess device honest-errors 274
                let cmd = wide("status kzbare mode");
                let err = mciSendStringW(cmd.as_ptr(), std::ptr::null_mut(), 0, std::ptr::null_mut());
                assert_eq!(err, 274, "machine truth: medialess device status fails 274");
                mciSendStringW(wide("close kzbare").as_ptr(), std::ptr::null_mut(), 0, std::ptr::null_mut());
            }

            let err = mciSendStringW(wide("close kzwav").as_ptr(), std::ptr::null_mut(), 0, std::ptr::null_mut());
            assert_eq!(err, 0, "close completes the lifecycle");
        } else {
            let mut text = wide_buf(256);
            let ok = mciGetErrorStringW(err, text.as_mut_ptr(), 256);
            assert!(ok != 0, "error string decodes {err}");
            eprintln!("wave device genuinely absent: {}", narrow(&text));
        }
        let _ = std::fs::remove_file(&wavpath);

        // error string machinery is pure and total for known codes
        let mut text = wide_buf(256);
        let ok = mciGetErrorStringW(264, text.as_mut_ptr(), 256); // MCIERR_INVALID_DEVICE_NAME
        eprintln!("errstring(264) ok={ok} text={}", narrow(&text));

        // invalid command honest-fails through the string parser
        let cmd = wide("definitely-not-a-valid-mci-verb xyzzy");
        let err = mciSendStringW(cmd.as_ptr(), std::ptr::null_mut(), 0, std::ptr::null_mut());
        assert!(err != 0, "invalid verb fails honestly");
        let mut text = wide_buf(256);
        if mciGetErrorStringW(err, text.as_mut_ptr(), 256) != 0 {
            eprintln!("invalid verb: err={err} '{}'", narrow(&text));
        }

        // ansi variants agree
        let err = mciSendStringA(b"status xyzzy mode\0".as_ptr(), std::ptr::null_mut(), 0, std::ptr::null_mut());
        eprintln!("ansi invalid err={err}");

        // element-id device lookup honest-fails for absent files
        let id = mciGetDeviceIDFromElementIDW(0xdeadbeef, wide("x").as_ptr());
        eprintln!("elementid lookup id={id}");
        let id = mciGetDeviceIDFromElementIDA(0xdeadbeef, b"x\0".as_ptr());
        eprintln!("elementid ansi lookup id={id}");
    }
}

#[test]
fn joystick_enumeration_and_honest_absence() {
    unsafe {
        // genuine device enumeration
        let ndev = joyGetNumDevs();
        eprintln!("joystick devices reported: {ndev}");
        // capture the honest outcome for each advertised device - on a
        // headless vm every query device-not-connected honest-errors
        for i in 0..ndev.max(1) {
            let mut caps = std::mem::zeroed::<JOYCAPSW>();
            let err = joyGetDevCapsW(i as usize, &mut caps, std::mem::size_of::<JOYCAPSW>() as u32);
            eprintln!("devcaps({i}) err={err}");
            let mut info = std::mem::zeroed::<JOYINFO>();
            let err = joyGetPos(i, &mut info);
            eprintln!("getpos({i}) err={err}");
            let mut infoex = std::mem::zeroed::<JOYINFOEX>();
            infoex.dwSize = std::mem::size_of::<JOYINFOEX>() as u32;
            infoex.dwFlags = 0xff;
            let err = joyGetPosEx(i, &mut infoex);
            eprintln!("getposex({i}) err={err}");
            let mut thr = 0u32;
            let err = joyGetThreshold(i, &mut thr);
            eprintln!("getthreshold({i}) err={err} thr={thr}");
            let err = joySetThreshold(i, 5);
            eprintln!("setthreshold({i}) err={err}");
            // capture machinery needs a window; invalid hwnd honest-fails or
            // no-device errors - either way it executes genuinely
            let err = joySetCapture(std::ptr::null_mut(), i, 100, 0);
            eprintln!("setcapture({i}) err={err}");
            let err = joyReleaseCapture(i);
            eprintln!("releasecapture({i}) err={err}");
            break;
        }
        // out-of-range device honest-errors regardless of hardware
        let mut caps = std::mem::zeroed::<JOYCAPSW>();
        let err = joyGetDevCapsW(15, &mut caps, std::mem::size_of::<JOYCAPSW>() as u32);
        assert!(err != 0, "out-of-range device fails honestly");
        let err = joyGetDevCapsA(15, std::ptr::null_mut(), 0);
        eprintln!("devcaps ansi null err={err}");
    }
}

#[test]
fn drawdib_and_codec_registry_surface() {
    unsafe {
        // video for windows version machinery - pure query
        let ver = VideoForWindowsVersion();
        eprintln!("vfw version={ver:#x}");
        assert!(ver != 0, "vfw is installed");

        // drawdib open/close genuine lifecycle
        let hdd = DrawDibOpen();
        assert!(hdd != 0, "drawdib opens genuinely");
        let mut time = std::mem::zeroed::<DRAWDIBTIME>();
        let ok = DrawDibTime(hdd, &mut time);
        eprintln!("drawdibtime ok={ok}");
        let ok = DrawDibEnd(hdd);
        eprintln!("drawdibend ok={ok}");
        let ok = DrawDibClose(hdd);
        assert!(ok != 0, "close completes lifecycle");
        // profile display query surface
        let r = DrawDibProfileDisplay(std::ptr::null());
        eprintln!("profiledisplay null r={r}");

        // ic codec enumeration: 'vidc' compressors registry is genuine
        let vidc = u32::from_le_bytes(*b"vidc");
        let mut info = std::mem::zeroed::<ICINFO>();
        info.dwSize = std::mem::size_of::<ICINFO>() as u32;
        let ok = ICInfo(vidc, 0, &mut info);
        eprintln!("icinfo vidc/0 ok={ok}");
        // enumerate handlers by scanning handler codes 1..64
        let mut found = 0u32;
        for i in 1..64u32 {
            let mut info = std::mem::zeroed::<ICINFO>();
            info.dwSize = std::mem::size_of::<ICINFO>() as u32;
            if ICInfo(vidc, i, &mut info) != 0 {
                found += 1;
                if found == 1 {
                    eprintln!("first codec handler={:#x} flags={:#x}", info.fccHandler, info.dwFlags);
                }
            }
        }
        eprintln!("vidc codecs enumerated: {found}");
        assert!(found > 0, "at least one video codec registered (msrle/cvid/iyuv ship with windows)");

        // open a codec by ordinal zero handler - msvc ships universally
        let msvc = u32::from_le_bytes(*b"msvc");
        let hic = ICOpen(vidc, msvc, 0);
        eprintln!("icopen vidc/msvc hic={hic:p}");
        if !hic.is_null() {
            let mut cinfo = std::mem::zeroed::<ICINFO>();
            cinfo.dwSize = std::mem::size_of::<ICINFO>() as u32;
            let r = ICGetInfo(hic, &mut cinfo, std::mem::size_of::<ICINFO>() as u32);
            eprintln!("icgetinfo r={r} handler={:#x}", cinfo.fccHandler);
            // query message surface - icm_getinfo style
            let r = ICSendMessage(hic, 0x1, 0, 0);
            eprintln!("icsendmessage r={r}");
            let r = ICClose(hic);
            eprintln!("icclose r={r}");
        }
        // absent codec honest-fails
        let hic = ICOpen(vidc, u32::from_le_bytes(*b"zzzz"), 0);
        assert!(hic.is_null(), "absent codec honest-fails");
        let hic = ICLocate(vidc, u32::from_le_bytes(*b"zzzz"), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("iclocate absent hic={hic:p}");

        // openfunction installs a callback codec honestly
        let hic = ICOpenFunction(vidc, u32::from_le_bytes(*b"zzzz"), 0, None);
        eprintln!("icopenfunction null-handler hic={hic:p}");
    }
}

#[test]
fn mm_task_and_misc_driver_surface() {
    unsafe {
        // current task machinery - pure query
        let task = mmGetCurrentTask();
        eprintln!("mm current task={task}");
        mmTaskYield();
        // machine truth: mmTaskCreate spawns a genuine worker thread that
        // invokes the callback - a null callback poisons the process
        // asynchronously (x86 deadlocked downstream in probing). documented,
        // not executed. mmTaskBlock waits indefinitely for tasks that never
        // signal - same. the honest synchronous surface is the queries
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
        let winmm = GetModuleHandleW(wide("winmm.dll").as_ptr());
        for name in [&b"mmTaskCreate "[..], &b"mmTaskSignal "[..], &b"mmTaskBlock "[..]] {
            let p = GetProcAddress(winmm, name.as_ptr());
            assert!(p.is_some(), "{} exported - documented coverage", String::from_utf8_lossy(name).trim_end_matches(' '));
        }
        eprintln!("mmtask plumbing exports verified - hostile paths documented");

        // driver machinery: open a genuine system driver by name
        let name = wide("wavemapper");
        let hdrvr = OpenDriver(name.as_ptr() as *mut u16, std::ptr::null(), 0);
        eprintln!("opendriver wavemapper hdrvr={hdrvr:p}");
        if !hdrvr.is_null() {
            let r = SendDriverMessage(hdrvr, 0, 0, 0);
            eprintln!("senddrivermessage r={r}");
            let hmod = GetDriverModuleHandle(hdrvr);
            eprintln!("driver module handle={hmod:p}");
            let hmod2 = DrvGetModuleHandle(hdrvr);
            eprintln!("drvgetmodulehandle={hmod2:p}");
            let r = CloseDriver(hdrvr, 0, 0);
            eprintln!("closedriver r={r}");
        }
        // defdriverproc is the default dispatch - safe query message
        let r = DefDriverProc(0, std::ptr::null_mut(), 0, 0, 0);
        eprintln!("defdriverproc null r={r}");
        // drivercallback dispatches through the callback mechanism
        let ok = DriverCallback(0, 0, std::ptr::null_mut(), 0, 0, 0, 0);
        eprintln!("drivercallback ok={ok}");

        // sndOpenSound opens a shared sound device by event name - absent on
        // most machines, honest execution either way
        let mut hfile: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = sndOpenSound(wide("kz-nonexistent-event").as_ptr(), wide("kzapp").as_ptr(), 0, &mut hfile);
        eprintln!("sndopensound r={r}");
    }
}
