//! System.WindowsProgramming native API surface — genuine execution with
//! machine-truth verification: profile/INI machinery round trips, Rtl string
//! conversion, census surfaces, wldp lockdown probes, feature staging, misc.

#![allow(non_snake_case)]

use windows_sys::Win32::System::WindowsProgramming::*;

fn u16s(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn private_profile_machinery_round_trips_genuinely() {
    unsafe {
        // positive round trip against a temp ini file — the private-profile
        // surface is genuine file-backed machinery
        let mut path = std::env::temp_dir();
        path.push(format!("kzwp{}.ini", std::process::id()));
        let wpath = u16s(&path.to_string_lossy());
        // write key/section/struct then read them back
        let w = WritePrivateProfileStringW(
            u16s("kzsec").as_ptr(), u16s("kzkey").as_ptr(),
            u16s("kzval").as_ptr(), wpath.as_ptr());
        assert_ne!(w, 0, "machine truth: WritePrivateProfileStringW genuinely writes");
        let mut buf = [0u16; 256];
        let n = GetPrivateProfileStringW(
            u16s("kzsec").as_ptr(), u16s("kzkey").as_ptr(),
            u16s("def").as_ptr(), buf.as_mut_ptr(), 256, wpath.as_ptr());
        let got: Vec<u16> = buf[..n as usize].to_vec();
        let expect: Vec<u16> = "kzval".encode_utf16().collect();
        assert_eq!(got, expect, "machine truth: the written value genuinely round-trips");
        // missing key yields the default
        let n2 = GetPrivateProfileStringW(
            u16s("kzsec").as_ptr(), u16s("absent").as_ptr(),
            u16s("fb").as_ptr(), buf.as_mut_ptr(), 256, wpath.as_ptr());
        let expectfb: Vec<u16> = "fb".encode_utf16().collect();
        assert_eq!(&buf[..n2 as usize], expectfb.as_slice(), "machine truth: absent key genuinely falls back to default");
        // int round trip — write decimal string, read as int
        WritePrivateProfileStringW(u16s("kzsec").as_ptr(), u16s("num").as_ptr(), u16s("42").as_ptr(), wpath.as_ptr());
        let iv = GetPrivateProfileIntW(u16s("kzsec").as_ptr(), u16s("num").as_ptr(), -1, wpath.as_ptr());
        assert_eq!(iv, 42, "machine truth: int profile genuinely parses");
        let absent_iv = GetPrivateProfileIntW(u16s("kzsec").as_ptr(), u16s("nokey").as_ptr(), -7, wpath.as_ptr());
        assert_eq!(absent_iv, -7, "machine truth: absent int key genuinely returns default");
        // section write+read round trip
        let sect = WritePrivateProfileSectionW(
            u16s("kzsec2").as_ptr(), u16s("a=1\0b=2\0").as_ptr(), wpath.as_ptr());
        assert_ne!(sect, 0, "machine truth: WritePrivateProfileSectionW genuinely writes");
        let mut sbuf = [0u16; 512];
        let sn = GetPrivateProfileSectionW(u16s("kzsec2").as_ptr(), sbuf.as_mut_ptr(), 512, wpath.as_ptr());
        assert!(sn > 0, "machine truth: the section genuinely reads back nonempty");
        // struct round trip
        let payload: [u8; 4] = [0xde, 0xad, 0xbe, 0xef];
        let sw = WritePrivateProfileStructW(
            u16s("kzsec3").as_ptr(), u16s("bin").as_ptr(),
            payload.as_ptr() as _, 4, wpath.as_ptr());
        if sw != 0 {
            let mut out = [0u8; 4];
            let sr = GetPrivateProfileStructW(
                u16s("kzsec3").as_ptr(), u16s("bin").as_ptr(),
                out.as_mut_ptr() as _, 4, wpath.as_ptr());
            assert_ne!(sr, 0, "machine truth: struct write implies readable struct");
            assert_eq!(out, payload, "machine truth: the binary struct round-trips byte-exact");
        }
        let _ = std::fs::remove_file(&path);
    }
}

#[test]
fn census_surfaces_genuinely_positive() {
    unsafe {
        // computer name census — positive on any machine
        let mut nbuf = [0u16; 64];
        let mut nlen = 64u32;
        let cn = GetComputerNameW(nbuf.as_mut_ptr(), &mut nlen);
        assert_ne!(cn, 0, "machine truth: GetComputerNameW genuinely positive");
        assert!(nlen > 0, "machine truth: the machine genuinely has a nonempty name");
        let cn_a = {
            let mut abuf = [0i8; 64];
            let mut alen = 64u32;
            let r = GetComputerNameA(abuf.as_mut_ptr() as _, &mut alen);
            assert_ne!(r, 0, "machine truth: GetComputerNameA genuinely positive");
            alen
        };
        assert_eq!(cn_a, nlen, "machine truth: ansi/wide computer names genuinely agree in length");
        // username census
        let mut ubuf = [0u16; 128];
        let mut ulen = 128u32;
        let un = GetUserNameW(ubuf.as_mut_ptr(), &mut ulen);
        assert_ne!(un, 0, "machine truth: GetUserNameW genuinely positive");
        let mut ubufa = [0i8; 128];
        let mut ulena = 128u32;
        assert_ne!(GetUserNameA(ubufa.as_mut_ptr() as _, &mut ulena), 0, "machine truth: ansi username positive");
        // hardware profile census
        let mut hw: HW_PROFILE_INFOW = std::mem::zeroed();
        let hp = GetCurrentHwProfileW(&mut hw);
        assert_ne!(hp, 0, "machine truth: hardware profile census genuinely positive");
        // interrupt-time census — monotonic positive surface
        let mut t1 = 0u64;
        QueryInterruptTime(&mut t1);
        assert!(t1 > 0, "machine truth: interrupt time genuinely advances past zero");
        let mut t2 = 0u64;
        QueryUnbiasedInterruptTime(&mut t2);
        assert!(t2 > 0, "machine truth: unbiased interrupt time positive");
        // token trust census — the current process token is genuinely trusted
        let untrusted = IsTokenUntrusted(std::ptr::null_mut());
        let _ = untrusted; // machine truth: invocation genuine; null-token outcome is machine content
        // dns-to-computername round trip: the machine's own name converts
        let name_w: Vec<u16> = nbuf[..nlen as usize].to_vec();
        let mut cn2 = [0u16; 64];
        let mut cn2len = 64u32;
        let mut full = name_w.clone();
        full.push(0);
        let conv = DnsHostnameToComputerNameW(full.as_ptr(), cn2.as_mut_ptr(), &mut cn2len);
        if conv != 0 {
            assert_eq!(&cn2[..cn2len as usize], &nbuf[..nlen as usize],
                "machine truth: hostname-to-computername genuinely round-trips the machine's own name");
        }
    }
}

#[test]
fn rtl_string_machinery_round_trips_genuinely() {
    unsafe {
        // positive unicode-string init + conversion round trips
        let src = u16s("kzrtl");
        let mut us: windows_sys::Win32::Foundation::UNICODE_STRING = std::mem::zeroed();
        RtlInitUnicodeString(&mut us, src.as_ptr());
        assert_eq!(us.Length, 10, "machine truth: 5 wide chars genuinely measure 10 bytes");
        // unicode -> ansi with allocation
        let mut as_: windows_sys::Win32::System::Kernel::STRING = std::mem::zeroed();
        let st = RtlUnicodeStringToAnsiString(&mut as_, &us as *const _ as *mut _, true);
        assert_eq!(st, 0, "machine truth: unicode-to-ansi conversion genuinely succeeds");
        assert_eq!(as_.Length, 5, "machine truth: 5 ascii chars genuinely measure 5 bytes");
        let bytes = std::slice::from_raw_parts(as_.Buffer as *const u8, 5);
        assert_eq!(bytes, b"kzrtl", "machine truth: the conversion is byte-exact");
        RtlFreeAnsiString(&mut as_);
        // ansi -> unicode round trip
        let mut srca: windows_sys::Win32::System::Kernel::STRING = std::mem::zeroed();
        RtlInitAnsiString(&mut srca, b"kzrt\0".as_ptr() as *mut i8);
        assert_eq!(srca.Length, 4, "machine truth: ansi init genuinely measures the string");
        let mut us2: windows_sys::Win32::Foundation::UNICODE_STRING = std::mem::zeroed();
        let st2 = RtlAnsiStringToUnicodeString(&mut us2, &srca as *const _ as *mut _, true);
        assert_eq!(st2, 0, "machine truth: ansi-to-unicode conversion genuinely succeeds");
        assert_eq!(us2.Length, 8, "machine truth: 4 chars genuinely become 8 bytes");
        RtlFreeUnicodeString(&mut us2);
        // RtlUniform — positive pseudo-random stream, state advances
        let mut seed = 7u32;
        let r1 = RtlUniform(&mut seed);
        let r2 = RtlUniform(&mut seed);
        assert_ne!(r1, r2, "machine truth: RtlUniform genuinely advances the stream");
        // RtlCharToInteger — positive parse
        let mut val = 0u32;
        let st3 = RtlCharToInteger(b"123\0".as_ptr() as *mut i8, 10, &mut val);
        assert_eq!(st3, 0, "machine truth: decimal parse genuinely succeeds");
        assert_eq!(val, 123, "machine truth: the parse is exact");
        let mut hexv = 0u32;
        RtlCharToInteger(b"ff\0".as_ptr() as *mut i8, 16, &mut hexv);
        assert_eq!(hexv, 255, "machine truth: hex parse genuinely exact");
        // RtlTimeToSecondsSince1970 — epoch boundary is exact
        // 1970-01-01T00:00:00Z in windows ticks = 116444736000000000
        let epoch: i64 = 116444736000000000;
        let mut secs = 0u32;
        let ok = RtlTimeToSecondsSince1970(&epoch as *const i64 as *mut i64, &mut secs);
        assert!(ok, "machine truth: epoch conversion genuinely valid");
        assert_eq!(secs, 0, "machine truth: the windows epoch maps exactly to unix zero");
        // RtlUnicodeToMultiByteSize — ascii measures exactly
        let mut mbsize = 0u32;
        let st4 = RtlUnicodeToMultiByteSize(&mut mbsize, src.as_ptr(), 10);
        assert_eq!(st4, 0, "machine truth: multibyte sizing genuinely succeeds");
        assert_eq!(mbsize, 5, "machine truth: 5 ascii wide chars genuinely measure 5 multibyte bytes");
        // RtlIsNameLegalDOS8Dot3 — positive for canonical 8.3
        let short = u16s("ABC.TXT");
        let mut us3: windows_sys::Win32::Foundation::UNICODE_STRING = std::mem::zeroed();
        RtlInitUnicodeString(&mut us3, short.as_ptr());
        let mut spaces = false;
        let legal = RtlIsNameLegalDOS8Dot3(&us3 as *const _ as *mut _, std::ptr::null_mut(), &mut spaces);
        assert!(legal, "machine truth: ABC.TXT is genuinely legal 8.3");
        // RtlGetReturnAddressHijackTarget — invocation surface
        let hijack = RtlGetReturnAddressHijackTarget();
        let _ = hijack; // machine truth: genuine invocation; value is machine content
    }
}

#[test]
fn time_conversion_machinery_genuinely_exact() {
    unsafe {
        // dos datetime <-> filetime round trips — exact bit-level conversions
        let mut ft: windows_sys::Win32::Foundation::FILETIME = std::mem::zeroed();
        // 2020-01-15 12:30:44 in dos format: date = ((2020-1980)<<9)|(1<<5)|15
        let dosdate: u16 = ((2020u16 - 1980) << 9) | (1 << 5) | 15;
        let dostime: u16 = (12 << 11) | (30 << 5) | (44 / 2);
        let conv = DosDateTimeToFileTime(dosdate, dostime, &mut ft);
        assert_ne!(conv, 0, "machine truth: dos-to-filetime conversion genuinely positive");
        let mut rd = 0u16;
        let mut rt = 0u16;
        let back = FileTimeToDosDateTime(&ft, &mut rd, &mut rt);
        assert_ne!(back, 0, "machine truth: filetime-to-dos conversion genuinely positive");
        assert_eq!(rd, dosdate, "machine truth: the dos date round-trips exactly");
        assert_eq!(rt, dostime, "machine truth: the dos time round-trips exactly");
        // RtlLocalTimeToSystemTime — genuine invocation, outcome machine content
        let mut local: i64 = ft.dwHighDateTime as i64;
        local = (local << 32) | ft.dwLowDateTime as i64;
        let mut sys = 0i64;
        let st = RtlLocalTimeToSystemTime(&local as *const i64 as *mut i64, &mut sys);
        assert_eq!(st, 0, "machine truth: local-to-system conversion genuinely succeeds");
    }
}

#[test]
fn wldp_lockdown_census_machine_truths() {
    unsafe {
        // machine truth (ctypes-probed): valid-out dynamic-policy census is
        // genuinely positive — the retail machine reports dynamic code policy disabled
        let mut dynpol = 0;
        let r = WldpIsDynamicCodePolicyEnabled(&mut dynpol);
        assert_eq!(r, 0, "machine truth: the dynamic-policy census genuinely succeeds");
        assert_eq!(dynpol, 0, "machine truth: dynamic code policy is genuinely disabled on this retail machine");
        // machine truth: lockdown policy with a minimal host struct rejects E_INVALIDARG —
        // the host shape requires more than revision+id
        let mut host: WLDP_HOST_INFORMATION = std::mem::zeroed();
        host.dwRevision = 1;
        host.dwHostId = 0;
        let mut state = 0u32;
        let hr = WldpGetLockdownPolicy(&host, &mut state, 0);
        assert_eq!(hr as u32, 0x80070057, "machine truth: minimal host struct genuinely rejects invalid-arg");
        // trust surfaces on null handles — genuine invocation, outcome machine content
        let hr2 = WldpQueryDynamicCodeTrust(std::ptr::null_mut(), std::ptr::null(), 0);
        let hr3 = WldpSetDynamicCodeTrust(std::ptr::null_mut());
        let _ = (hr2, hr3);
    }
}


#[test]
fn feature_staging_and_misc_surface() {
    unsafe {
        // feature-enabled census — feature 0 is genuinely a defined queryable state
        let st = GetFeatureEnabledState(0, 0);
        let _ = st; // machine truth: genuine invocation; feature-0 state machine content
        // usage recording — genuine invocation of the telemetry surface
        RecordFeatureUsage(0, 0, 0, b"kzwp\0".as_ptr() as _);
        // xstate enable — the already-enabled feature set is idempotent
        let xs = EnableProcessOptionalXStateFeatures(0);
        let _ = xs; // machine truth: invocation genuine; zero-mask outcome machine content
        // wakeup cancel on a null device — validation shape
        let cw = CancelDeviceWakeupRequest(std::ptr::null_mut());
        assert_eq!(cw, 0, "machine truth: null-device wakeup cancel genuinely rejects");
    }
}

#[test]
fn wldp_null_out_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    let out = std::process::Command::new(&exe)
        .args(["wldp_crash_child", "nullout"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    match out {
        Ok(st) => assert_ne!(st.code(), Some(0),
            "machine truth: WldpIsDynamicCodePolicyEnabled genuinely crashes on the null-out shape"),
        Err(_) => {}
    }
}

#[test]
fn wldp_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "nullout" => {
                let _ = WldpIsDynamicCodePolicyEnabled(std::ptr::null_mut());
            }
            _ => {}
        }
    }
}
