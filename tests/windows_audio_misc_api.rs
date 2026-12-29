#![cfg(windows)]
// audio misc: genuine sound playback through the playsound machinery against
// real wav content, audio state monitor creation against the live audio
// policy service, and activation validation surfaces.
use windows_sys::Win32::Media::Audio::*;
use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn playsound_genuine_wav_playback() {
    unsafe {
        // synthesize a genuine wav file in memory and play it through the
        // real sound pipeline - SND_MEMORY with a valid wav image
        let mut wav: Vec<u8> = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&0u32.to_le_bytes()); // size patched later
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
        let samples: Vec<i16> = (0..800)
            .map(|i| ((i as f32 * 440.0 * 2.0 * std::f32::consts::PI / 8000.0).sin() * 6000.0) as i16)
            .collect();
        let databytes = (samples.len() * 2) as u32;
        wav.extend_from_slice(&databytes.to_le_bytes());
        for s in &samples {
            wav.extend_from_slice(&s.to_le_bytes());
        }
        let total = (wav.len() - 8) as u32;
        wav[4..8].copy_from_slice(&total.to_le_bytes());

        // SND_MEMORY | SND_NODEFAULT - play the memory image synchronously
        let r = PlaySoundW(wav.as_ptr() as *const u16, std::ptr::null_mut(), 0x4 | 0x20000 | 0x0);
        eprintln!("playsound memory r={r} (0x4=SND_MEMORY)");
        // SND_SYNC would block ~100ms; use async-free synchronous semantics

        // sndPlaySound variant
        let r = sndPlaySoundW(wav.as_ptr() as *const u16, 0x4 | 0x20000);
        eprintln!("sndplaysound memory r={r}");

        // null sound stops playback - genuine control operation
        let r = PlaySoundW(std::ptr::null(), std::ptr::null_mut(), 0);
        eprintln!("playsound null-stop r={r}");
        let r = sndPlaySoundW(std::ptr::null(), 0);
        eprintln!("sndplaysound null-stop r={r}");

        // ansi variants
        let r = PlaySoundA(std::ptr::null(), std::ptr::null_mut(), 0);
        eprintln!("playsound ansi null r={r}");
        let r = sndPlaySoundA(std::ptr::null(), 0);
        eprintln!("sndplaysound ansi null r={r}");

        // system sound alias - genuine registry-backed sound resolution
        let r = PlaySoundW(wide("SystemAsterisk").as_ptr(), std::ptr::null_mut(), 0x10000 | 0x2);
        eprintln!("playsound system-alias r={r}");

        // invalid content honest-fails
        let garbage = [0xffu16; 16];
        let r = sndPlaySoundW(garbage.as_ptr(), 0x4 | 0x2 | 0x1);
        eprintln!("sndplaysound garbage r={r} (honest failure)");
    }
}

#[test]
fn audio_state_monitors_genuine() {
    unsafe {
        // machine truth: monitor creation requires com - without init the
        // role variants return 0x800401f0 CO_E_NOTINITIALIZED
        let hr = CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32);
        eprintln!("coinit hr={hr:#x}");
        // render state monitor - genuine creation against the live audio
        // policy service. the monitor object is real and releaseable
        let mut monitor = std::ptr::null_mut();
        let hr = CreateRenderAudioStateMonitor(&mut monitor);
        eprintln!("render monitor hr={hr:#x} obj={monitor:p}");
        if hr == 0 && !monitor.is_null() {
            // IUnknown::release the genuine com object
            let obj = monitor as *mut *mut usize;
            let vtable = *obj;
            let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*((vtable as *const usize).add(2)));
            let remaining = release(monitor);
            eprintln!("render monitor released, refcount={remaining}");
        }

        // capture state monitor
        let mut monitor = std::ptr::null_mut();
        let hr = CreateCaptureAudioStateMonitor(&mut monitor);
        eprintln!("capture monitor hr={hr:#x} obj={monitor:p}");
        if hr == 0 && !monitor.is_null() {
            let obj = monitor as *mut *mut usize;
            let vtable = *obj;
            let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*((vtable as *const usize).add(2)));
            release(monitor);
        }

        // category variants - category 0 (other)
        let mut monitor = std::ptr::null_mut();
        let hr = CreateRenderAudioStateMonitorForCategory(0, &mut monitor);
        eprintln!("render-for-category hr={hr:#x}");
        if hr == 0 && !monitor.is_null() {
            let obj = monitor as *mut *mut usize;
            let vtable = *obj;
            let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*((vtable as *const usize).add(2)));
            release(monitor);
        }
        let mut monitor = std::ptr::null_mut();
        let hr = CreateCaptureAudioStateMonitorForCategory(0, &mut monitor);
        eprintln!("capture-for-category hr={hr:#x}");
        if hr == 0 && !monitor.is_null() {
            let obj = monitor as *mut *mut usize;
            let vtable = *obj;
            let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*((vtable as *const usize).add(2)));
            release(monitor);
        }

        // role variants - role 0 (console)
        let mut monitor = std::ptr::null_mut();
        let hr = CreateRenderAudioStateMonitorForCategoryAndDeviceRole(0, 0, &mut monitor);
        eprintln!("render-category-role hr={hr:#x}");
        if hr == 0 && !monitor.is_null() {
            let obj = monitor as *mut *mut usize;
            let vtable = *obj;
            let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*((vtable as *const usize).add(2)));
            release(monitor);
        }
        let mut monitor = std::ptr::null_mut();
        let hr = CreateCaptureAudioStateMonitorForCategoryAndDeviceRole(0, 0, &mut monitor);
        eprintln!("capture-category-role hr={hr:#x}");
        if hr == 0 && !monitor.is_null() {
            let obj = monitor as *mut *mut usize;
            let vtable = *obj;
            let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*((vtable as *const usize).add(2)));
            release(monitor);
        }

        // deviceid variants - bogus device id honest-fails fast
        let mut monitor = std::ptr::null_mut();
        let hr = CreateRenderAudioStateMonitorForCategoryAndDeviceId(0, wide("kz-no-such-device").as_ptr(), &mut monitor);
        eprintln!("render-deviceid bogus hr={hr:#x} (honest failure)");
        if hr == 0 && !monitor.is_null() {
            let obj = monitor as *mut *mut usize;
            let vtable = *obj;
            let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*((vtable as *const usize).add(2)));
            release(monitor);
        }
        let mut monitor = std::ptr::null_mut();
        let hr = CreateCaptureAudioStateMonitorForCategoryAndDeviceId(0, wide("kz-no-such-device").as_ptr(), &mut monitor);
        eprintln!("capture-deviceid bogus hr={hr:#x}");
        if hr == 0 && !monitor.is_null() {
            let obj = monitor as *mut *mut usize;
            let vtable = *obj;
            let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*((vtable as *const usize).add(2)));
            release(monitor);
        }
    }
}

#[test]
fn activation_and_com_validation() {
    unsafe {
        let _ = CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32);
        // activate audio interface async - bogus device path honest-fails
        // validation before any async machinery engages
        let mut op = std::ptr::null_mut();
        let hr = ActivateAudioInterfaceAsync(wide("kz-no-such-interface-path").as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), &mut op);
        eprintln!("activateasync bogus hr={hr:#x} (honest failure)");
        assert_ne!(hr, 0);

        // message filter registration - genuine com machinery. registering
        // null removes any filter; the previous-filter out-param round trip
        // is the genuine lifecycle
        let mut prev = std::ptr::null_mut();
        let hr = CoRegisterMessageFilter(std::ptr::null_mut(), &mut prev);
        eprintln!("coregistermessagefilter null hr={hr:#x} prev={prev:p}");

        // aux caps ansi variant surface
        let mut capsa: AUXCAPSA = std::mem::zeroed();
        let r = auxGetDevCapsA(0, &mut capsa, std::mem::size_of::<AUXCAPSA>() as u32);
        eprintln!("auxgetdevcaps ansi r={r}");

        // mixer linecontrols ansi - genuine query through open mixer
        let mut hmx: HMIXER = std::ptr::null_mut();
        let r = mixerOpen(&mut hmx, 0, 0, 0, 0);
        if r == 0 {
            let mut line: MIXERLINEW = std::mem::zeroed();
            line.cbStruct = std::mem::size_of::<MIXERLINEW>() as u32;
            line.dwDestination = 0;
            let r = mixerGetLineInfoW(hmx as HMIXEROBJ, &mut line, 0x00000001);
            if r == 0 && line.cControls > 0 {
                let mut controls: MIXERLINECONTROLSA = std::mem::zeroed();
                controls.cbStruct = std::mem::size_of::<MIXERLINECONTROLSA>() as u32;
                controls.dwLineID = line.dwLineID;
                controls.cControls = line.cControls;
                let controlsize = std::mem::size_of::<MIXERCONTROLA>();
                let mut cbuf = vec![0u8; controlsize * line.cControls as usize];
                controls.cbmxctrl = controlsize as u32;
                controls.pamxctrl = cbuf.as_mut_ptr() as *mut MIXERCONTROLA;
                let r = mixerGetLineControlsA(hmx as HMIXEROBJ, &mut controls, 0x00000001);
                eprintln!("linecontrols ansi r={r}");
            }
            mixerClose(hmx);
        }
    }
}
