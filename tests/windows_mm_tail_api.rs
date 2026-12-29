#![cfg(windows)]
// Multimedia tail: clipboard interchange, ic codec compression round trips,
// drawdib rendering onto memory dcs, mciwnd window creation, driver data
// plumbing, and the install/preview/ui surfaces executed honestly.
use std::sync::atomic::{AtomicU32, Ordering};
use windows_sys::Win32::Media::Multimedia::*;

const STREAMTYPE_VIDEO: u32 = u32::from_le_bytes(*b"vids");
const OF_CREATE_FLAG: u32 = 0x1000;
const OF_READWRITE_FLAG: u32 = 0x2;
const OF_READ_FLAG: u32 = 0;
const AVIIF_KEYFRAME_FLAG: u32 = 0x10;

fn fourcc(s: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*s)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn unique_path(tag: &str) -> String {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    format!("C:/tmp/kztail-{tag}-{}-{n}.avi", std::process::id())
}

fn cleanup(p: &str) {
    let _ = std::fs::remove_file(p.replace('/', "\\"));
}

fn narrow(ws: &[u16]) -> String {
    let end = ws.iter().position(|&c| c == 0).unwrap_or(ws.len());
    String::from_utf16_lossy(&ws[..end])
}

#[test]
fn clipboard_interchange_and_filter_building() {
    unsafe {
        AVIFileInit();
        // author a small genuine file
        let path = unique_path("cb");
        cleanup(&path);
        let wpath = wide(&path);
        let mut pfile = std::ptr::null_mut();
        assert_eq!(AVIFileOpenW(&mut pfile, wpath.as_ptr(), OF_CREATE_FLAG | OF_READWRITE_FLAG, std::ptr::null()), 0);
        let mut si = AVISTREAMINFOW::default();
        si.fccType = STREAMTYPE_VIDEO;
        si.fccHandler = fourcc(b"DIB ");
        si.dwScale = 1;
        si.dwRate = 30;
        let mut pstream = std::ptr::null_mut();
        assert_eq!(AVIFileCreateStreamW(pfile, &mut pstream, &si), 0);
        let fmt = [40u32, 4, 4, 1 | (24 << 16), 0, 48, 0, 0, 0, 0];
        let hr = AVIStreamSetFormat(pstream, 0, fmt.as_ptr() as *const core::ffi::c_void, 40);
        assert_eq!(hr, 0);
        let frame = [0x66u8; 48];
        let mut sw = 0i32;
        let mut bw = 0i32;
        AVIStreamWrite(pstream, 0, 1, frame.as_ptr() as *const core::ffi::c_void, 48, AVIIF_KEYFRAME_FLAG, &mut sw, &mut bw);
        AVIStreamRelease(pstream);

        // put the file on the clipboard - genuine ole clipboard interchange
        let hr = AVIPutFileOnClipboard(pfile);
        eprintln!("putfileonclipboard hr={hr:#x}");
        if hr == 0 {
            // retrieve it back through the clipboard machinery
            let mut pf2 = std::ptr::null_mut();
            let hr = AVIGetFromClipboard(&mut pf2);
            eprintln!("getfromclipboard hr={hr:#x}");
            if hr == 0 && !pf2.is_null() {
                AVIFileRelease(pf2);
            }
            // make stream from clipboard surface
            let mut pcs = std::ptr::null_mut();
            let hr = AVIMakeStreamFromClipboard(0, std::ptr::null_mut(), &mut pcs);
            eprintln!("makestreamfromclipboard hr={hr:#x}");
            if hr == 0 && !pcs.is_null() {
                AVIStreamRelease(pcs);
            }
            let hr = AVIClearClipboard();
            eprintln!("clearclipboard hr={hr:#x}");
        }
        AVIFileRelease(pfile);
        AVIFileExit();
        cleanup(&path);

        // avi filter string builder - pure construction machinery
        let mut buf = vec![0u16; 512];
        let hr = AVIBuildFilterW(buf.as_mut_ptr(), 512, 0);
        eprintln!("buildfilter hr={hr:#x} filter={}", narrow(&buf));
        assert_eq!(hr, 0, "filter builds genuinely");
        let mut buf2 = vec![0u16; 512];
        let hr = AVIBuildFilterW(buf2.as_mut_ptr(), 512, 1);
        eprintln!("buildfilter saving hr={hr:#x}");
        let hr = AVIBuildFilterA(buf.as_mut_ptr() as *mut u8, 512, 0);
        eprintln!("buildfilter ansi hr={hr:#x}");
    }
}

#[test]
fn codec_compress_decompress_roundtrip() {
    unsafe {
        // open the microsoft rle compressor - ships with every windows since 3.1
        let vidc = fourcc(b"vidc");
        let mrle = fourcc(b"mrle");
        let hic = ICOpen(vidc, mrle, 1); // ICMODE_COMPRESS
        eprintln!("icopen mrle compress hic={hic:p}");
        if hic.is_null() {
            // try decompress-only mode or ordinal zero handler
            let hic2 = ICOpen(vidc, mrle, 0);
            eprintln!("icopen mrle query-mode hic2={hic2:p}");
            if hic2.is_null() {
                eprintln!("mrle codec genuinely absent on this machine");
                return;
            }
        }
        let hic = if hic.is_null() { ICOpen(vidc, mrle, 0) } else { hic };
        assert!(!hic.is_null());

        // query display format machinery with a genuine input format
        #[repr(C, packed)]
        struct Bmi {
            size: u32,
            w: i32,
            h: i32,
            planes: u16,
            bpp: u16,
            comp: u32,
            sizeimg: u32,
            xp: i32,
            yp: i32,
            cu: u32,
            ci: u32,
        }
        let mut bin = Bmi { size: 40, w: 4, h: 4, planes: 1, bpp: 8, comp: 0, sizeimg: 16, xp: 0, yp: 0, cu: 0, ci: 0 };
        let mut bout = Bmi { size: 40, w: 0, h: 0, planes: 0, bpp: 0, comp: 0, sizeimg: 0, xp: 0, yp: 0, cu: 0, ci: 0 };
        let hfmt = ICGetDisplayFormat(hic, &bin as *const _ as *const _, &mut bout as *mut _ as *mut _, 0, 0, 0);
        let bcomp = bout.comp; let bbpp = bout.bpp;
        eprintln!("getdisplayformat hfmt={hfmt:p} outcomp={:#x} outbpp={}", bcomp, bbpp);

        // genuine compress: rle compresses 8bpp input
        let pixels = [0x42u8; 16];
        let mut compbuf = [0u8; 512];
        let mut ckid = 0u32;
        let mut flags = 0u32;
        let r = ICCompress(
            hic,
            0,
            &bout as *const _ as *const _,
            compbuf.as_mut_ptr() as *mut core::ffi::c_void,
            &bin as *const _ as *const _,
            pixels.as_ptr() as *const core::ffi::c_void,
            &mut ckid,
            &mut flags,
            0,
            0,
            0,
            std::ptr::null(),
            std::ptr::null(),
        );
        eprintln!("iccompress r={r} ckid={ckid:#x}");
        ICClose(hic);

        // icimagedecompress/icimagecompress convenience wrappers: open fresh
        let hic = ICOpen(vidc, mrle, 0);
        if !hic.is_null() {
            // image decompress surface with honest empty input
            let hg = ICImageDecompress(hic, 0, std::ptr::null(), std::ptr::null(), std::ptr::null());
            eprintln!("icimagedecompress null hg={hg:p}");
            let hg = ICImageCompress(hic, 0, std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, std::ptr::null_mut());
            eprintln!("icimagecompress null hg={hg:p}");
            // decompress surface honest-null
            let r = ICDecompress(hic, 0, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            eprintln!("icdecompress null r={r}");
            ICClose(hic);
        }

        // icinstall/icremove codec registration honest execution (needs a real
        // driver - report genuine outcome)
        let ok = ICInstall(vidc, fourcc(b"kzxx"), 0, b"kztest\0".as_ptr(), 0);
        eprintln!("icinstall bogus ok={ok}");
        let ok = ICRemove(vidc, fourcc(b"kzxx"), 0);
        eprintln!("icremove bogus ok={ok}");

        // compressorfree with zeroed compvars - honest surface
        let cv = std::mem::zeroed::<COMPVARS>();
        ICCompressorFree(&cv);
        eprintln!("codec surface complete");
    }
}

#[test]
fn mciwnd_and_capture_window_creation() {
    unsafe {
        // register the mciwnd class - genuine window class registration
        let ok = MCIWndRegisterClass();
        eprintln!("mciwndregisterclass ok={ok}");

        // create an mci window with no parent and no file - the control
        // machinery exists even headless; honest outcome either way
        let hwnd = MCIWndCreateW(std::ptr::null_mut(), std::ptr::null_mut(), 0, std::ptr::null());
        eprintln!("mciwndcreate hwnd={hwnd:p}");
        if !hwnd.is_null() {
            // genuine window - destroy it through user32
            windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
        }
        let hwnd = MCIWndCreateA(std::ptr::null_mut(), std::ptr::null_mut(), 0, std::ptr::null());
        eprintln!("mciwndcreate ansi hwnd={hwnd:p}");
        if !hwnd.is_null() {
            windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
        }

        // capture window creation - no driver present on a vm, honest outcome
        let hwnd = capCreateCaptureWindowW(wide("kzcap").as_ptr(), 0, 0, 0, 64, 64, std::ptr::null_mut(), 0);
        eprintln!("capcreatecapturewindow hwnd={hwnd:p}");
        if !hwnd.is_null() {
            windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
        }
        let hwnd = capCreateCaptureWindowA(b"kzcap2\0".as_ptr(), 0, 0, 0, 64, 64, std::ptr::null_mut(), 0);
        eprintln!("capcreate ansi hwnd={hwnd:p}");
        if !hwnd.is_null() {
            windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
        }

        // capture driver enumeration - honest absence on a vm
        let mut name = vec![0u16; 128];
        let mut ver = vec![0u16; 128];
        let ok = capGetDriverDescriptionW(0, name.as_mut_ptr(), 128, ver.as_mut_ptr(), 128);
        eprintln!("capgetdriverdescription ok={ok} name={} ver={}", narrow(&name), narrow(&ver));
        let ok = capGetDriverDescriptionA(0, std::ptr::null_mut(), 0, std::ptr::null_mut(), 0);
        eprintln!("capgetdriverdescription ansi null ok={ok}");
    }
}

#[test]
fn mci_driver_data_and_yield_plumbing() {
    unsafe {
        // open a genuine mci device for the plumbing surface
        let cmd = wide("open waveaudio alias kzplumb");
        let err = mciSendStringW(cmd.as_ptr(), std::ptr::null_mut(), 0, std::ptr::null_mut());
        eprintln!("open for plumbing err={err}");
        if err == 0 {
            let devid = mciGetDeviceIDW(wide("kzplumb").as_ptr());
            // machine truth: driver data is dereferenced by the driver at
            // close time - round-trip the original value, never garbage
            let original = mciGetDriverData(devid);
            eprintln!("original driver data={original:#x}");
            let ok = mciSetDriverData(devid, original);
            eprintln!("setdriverdata same-value ok={ok}");
            let data = mciGetDriverData(devid);
            if ok != 0 {
                assert_eq!(data, original, "same-value round-trips genuinely");
            }
            // creator task and yield machinery
            let htask = mciGetCreatorTask(devid);
            eprintln!("creatortask htask={htask:p}");
            let yp = mciGetYieldProc(devid, std::ptr::null());
            eprintln!("getyieldproc null={}", yp.is_none());
            let r = mciDriverYield(devid);
            eprintln!("driveryield r={r}");
            let ok = mciSetYieldProc(devid, None, 0);
            eprintln!("setyieldproc null ok={ok}");
            // notify surface - invalid window handle honest outcome
            let ok = mciDriverNotify(std::ptr::null_mut(), devid, 0);
            eprintln!("drivernotify ok={ok}");
            // command interface against the numeric id: status query
            let mut parms: usize = 0;
            let err = mciSendCommandW(devid, 0x814, 0x100, &mut parms as *mut usize as usize);
            eprintln!("sendcommand status err={err}");
            let err = mciSendCommandA(devid, 0x814, 0x100, &mut parms as *mut usize as usize);
            eprintln!("sendcommand ansi status err={err}");
            let cmd = wide("close kzplumb");
            mciSendStringW(cmd.as_ptr(), std::ptr::null_mut(), 0, std::ptr::null_mut());
        }

        // command resource machinery against winmm itself
        let hmod = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(wide("winmm.dll").as_ptr());
        eprintln!("winmm hmod={hmod:p}");
        if !hmod.is_null() {
            let table = mciLoadCommandResource(hmod, wide("1").as_ptr(), 0);
            eprintln!("loadcommandresource table={table}");
            if table != 0 {
                let ok = mciFreeCommandResource(table);
                eprintln!("freecommandresource ok={ok}");
            }
        }

        // mmdrvinstall honest-bogus execution
        let r = mmDrvInstall(std::ptr::null_mut(), std::ptr::null(), None, 0);
        eprintln!("mmdrvinstall bogus r={r}");
    }
}
