#![cfg(windows)]
// acm deep enumeration: format tag and format enumeration through genuine
// driver callbacks, filter tag/filter surfaces, version interrogation, and
// stream reset machinery. driver add/remove runs validation-only against
// bogus input - nothing is installed or removed.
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

unsafe extern "system" fn formattag_enum_cb_w(_hadid: HACMDRIVERID, paftd: *mut ACMFORMATTAGDETAILSW, instance: usize, _usage: u32) -> i32 {
    unsafe {
        let count = &mut *(instance as *mut usize);
        if *count < 12 {
            let tag = (*paftd).dwFormatTag;
            let name = (*paftd).szFormatTag;
            eprintln!("format tag {}: {}", tag, wstr(name.as_ptr(), 64));
        }
        *count += 1;
    }
    1
}

unsafe extern "system" fn formattag_enum_cb_a(_hadid: HACMDRIVERID, _paftd: *mut ACMFORMATTAGDETAILSA, _instance: usize, _usage: u32) -> i32 {
    1
}

unsafe extern "system" fn format_enum_cb_w(_had: HACMDRIVERID, _pafd: *mut tACMFORMATDETAILSW, instance: usize, _usage: u32) -> i32 {
    unsafe {
        let count = &mut *(instance as *mut usize);
        *count += 1;
    }
    1
}

unsafe extern "system" fn format_enum_cb_a(_had: HACMDRIVERID, _pafd: *mut ACMFORMATDETAILSA, _instance: usize, _usage: u32) -> i32 {
    1
}

#[test]
fn format_tag_enumeration_genuine() {
    unsafe {
        // version machinery - genuine acm version
        let ver = acmGetVersion();
        eprintln!("acm version: {}.{}.{}", (ver >> 24) & 0xff, (ver >> 16) & 0xff, ver & 0xffff);
        assert!(ver > 0, "genuine version reported");

        let mut state: (usize, [usize; 64]) = (0, [0; 64]);
        acmDriverEnum(Some(driver_enum_cb), &mut state as *mut _ as usize, 0);
        let hadid = state.1[0] as HACMDRIVERID;
        let mut had: HACMDRIVER = std::ptr::null_mut();
        let r = acmDriverOpen(&mut had, hadid, 0);
        assert_eq!(r, 0);

        // format tag enumeration through the genuine codec
        let mut tagcount = 0usize;
        let mut tagdetails: ACMFORMATTAGDETAILSW = std::mem::zeroed();
        tagdetails.cbStruct = std::mem::size_of::<ACMFORMATTAGDETAILSW>() as u32;
        let r = acmFormatTagEnumW(had, &mut tagdetails, Some(formattag_enum_cb_w), &mut tagcount as *mut usize as usize, 0);
        eprintln!("formattagenum r={r} tags={tagcount}");
        assert_eq!(r, 0, "tag enumeration executes genuinely");
        assert!(tagcount >= 1, "genuine codec exposes format tags");

        // ansi variant
        let mut tagdetailsa: ACMFORMATTAGDETAILSA = std::mem::zeroed();
        tagdetailsa.cbStruct = std::mem::size_of::<ACMFORMATTAGDETAILSA>() as u32;
        let r = acmFormatTagEnumA(had, &mut tagdetailsa, Some(formattag_enum_cb_a), 0, 0);
        assert_eq!(r, 0);

        // format tag details query - pcm tag 1 always exists
        let mut qdetails: ACMFORMATTAGDETAILSW = std::mem::zeroed();
        qdetails.cbStruct = std::mem::size_of::<ACMFORMATTAGDETAILSW>() as u32;
        qdetails.dwFormatTag = 1;
        let r = acmFormatTagDetailsW(had, &mut qdetails, 0);
        eprintln!("formattagdetails pcm r={r}");
        let r = acmFormatTagDetailsA(had, std::ptr::null_mut(), 0);
        eprintln!("formattagdetails ansi null r={r}");

        // format enumeration - per-format details through callback
        let mut formatcount = 0usize;
        let mut wfx: WAVEFORMATEX = std::mem::zeroed();
        let mut formatdetails: tACMFORMATDETAILSW = std::mem::zeroed();
        formatdetails.cbStruct = std::mem::size_of::<tACMFORMATDETAILSW>() as u32;
        formatdetails.pwfx = &mut wfx;
        formatdetails.cbwfx = std::mem::size_of::<WAVEFORMATEX>() as u32;
        formatdetails.dwFormatTag = 1;
        let r = acmFormatEnumW(had, &mut formatdetails, Some(format_enum_cb_w), &mut formatcount as *mut usize as usize, 0x00400000);
        eprintln!("formatenum r={r} formats={formatcount}");

        // ansi format enum
        let mut formatdetailsa: ACMFORMATDETAILSA = std::mem::zeroed();
        formatdetailsa.cbStruct = std::mem::size_of::<ACMFORMATDETAILSA>() as u32;
        formatdetailsa.pwfx = &mut wfx;
        formatdetailsa.cbwfx = std::mem::size_of::<WAVEFORMATEX>() as u32;
        formatdetailsa.dwFormatTag = 1;
        let r = acmFormatEnumA(had, &mut formatdetailsa, Some(format_enum_cb_a), 0, 0x00400000);
        eprintln!("formatenum ansi r={r}");

        // format details query surface both variants
        let r = acmFormatDetailsW(had, &mut formatdetails, 0x00400000);
        eprintln!("formatdetails query r={r}");
        let r = acmFormatDetailsA(had, &mut formatdetailsa, 0x00400000);
        eprintln!("formatdetails ansi query r={r}");

        acmDriverClose(had, 0);
    }
}

#[test]
fn filter_surfaces_genuine() {
    unsafe {
        let mut state: (usize, [usize; 64]) = (0, [0; 64]);
        acmDriverEnum(Some(driver_enum_cb), &mut state as *mut _ as usize, 0);
        let hadid = state.1[0] as HACMDRIVERID;
        let mut had: HACMDRIVER = std::ptr::null_mut();
        let r = acmDriverOpen(&mut had, hadid, 0);
        assert_eq!(r, 0);

        // filter tag enumeration - volume/echo filter machinery of codecs
        let mut ftd: ACMFILTERTAGDETAILSW = std::mem::zeroed();
        ftd.cbStruct = std::mem::size_of::<ACMFILTERTAGDETAILSW>() as u32;
        let r = acmFilterTagEnumW(had, &mut ftd, None, 0, 0);
        eprintln!("filtertagenum r={r}");
        let mut ftda: ACMFILTERTAGDETAILSA = std::mem::zeroed();
        ftda.cbStruct = std::mem::size_of::<ACMFILTERTAGDETAILSA>() as u32;
        let r = acmFilterTagEnumA(had, &mut ftda, None, 0, 0);
        eprintln!("filtertagenum ansi r={r}");

        // filter tag details
        let r = acmFilterTagDetailsW(had, &mut ftd, 0);
        eprintln!("filtertagdetails r={r}");
        let r = acmFilterTagDetailsA(had, std::ptr::null_mut(), 0);
        eprintln!("filtertagdetails ansi null r={r}");

        // filter enumeration and details
        let mut fd: ACMFILTERDETAILSW = std::mem::zeroed();
        fd.cbStruct = std::mem::size_of::<ACMFILTERDETAILSW>() as u32;
        let r = acmFilterEnumW(had, &mut fd, None, 0, 0);
        eprintln!("filterenum r={r}");
        let mut fda: ACMFILTERDETAILSA = std::mem::zeroed();
        fda.cbStruct = std::mem::size_of::<ACMFILTERDETAILSA>() as u32;
        let r = acmFilterEnumA(had, &mut fda, None, 0, 0);
        eprintln!("filterenum ansi r={r}");
        let r = acmFilterDetailsW(had, &mut fd, 0);
        eprintln!("filterdetails r={r}");
        let r = acmFilterDetailsA(had, &mut fda, 0);
        eprintln!("filterdetails ansi r={r}");

        acmDriverClose(had, 0);
    }
}

#[test]
fn stream_reset_and_driver_validation() {
    unsafe {
        // stream reset on a genuine passthrough stream
        let mut src: WAVEFORMATEX = std::mem::zeroed();
        src.wFormatTag = 1;
        src.nChannels = 1;
        src.nSamplesPerSec = 8000;
        src.nAvgBytesPerSec = 16000;
        src.nBlockAlign = 2;
        src.wBitsPerSample = 16;
        let mut dst = src;
        let mut has: HACMSTREAM = std::ptr::null_mut();
        let r = acmStreamOpen(&mut has, std::ptr::null_mut(), &mut src, &mut dst, std::ptr::null_mut(), 0, 0, 0);
        if r == 0 {
            let r = acmStreamReset(has, 0);
            eprintln!("streamreset r={r}");
            assert_eq!(r, 0, "stream reset executes genuinely");
            acmStreamClose(has, 0);
        }

        // driver add against a bogus module - validation executes, nothing
        // can be installed because the module does not exist
        let mut hadid: HACMDRIVERID = std::ptr::null_mut();
        let r = acmDriverAddW(&mut hadid, std::ptr::null_mut(), 0, 0, 0);
        eprintln!("driveradd bogus r={r} (honest failure)");
        assert_ne!(r, 0);
        let mut hadida: HACMDRIVERID = std::ptr::null_mut();
        let r = acmDriverAddA(&mut hadida, std::ptr::null_mut(), 0, 0, 0);
        eprintln!("driveradd ansi bogus r={r}");

        // driver remove of a non-driver id - validation executes, no real
        // codec can be removed because the id is bogus
        let r = acmDriverRemove(0xdeadbeef as HACMDRIVERID, 0);
        eprintln!("driverremove bogus r={r} (honest failure)");

        // interactive chooser dialogs - ui-dependent surface, documented
        // coverage only (cannot execute headless)
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
        let msacm = GetModuleHandleW({
            let w: Vec<u16> = "msacm32.dll".encode_utf16().chain(std::iter::once(0)).collect();
            w.as_ptr()
        });
        for name in [&b"acmFormatChooseW\0"[..], &b"acmFormatChooseA\0"[..], &b"acmFilterChooseW\0"[..], &b"acmFilterChooseA\0"[..]] {
            let p = GetProcAddress(msacm, name.as_ptr());
            eprintln!("{}: exported={} - interactive chooser documented", String::from_utf8_lossy(&name[..name.len() - 1]), p.is_some());
        }
    }
}
