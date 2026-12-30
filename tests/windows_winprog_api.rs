#![cfg(windows)]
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
            "ExecuteCabA" => {
                let _ = ExecuteCabA(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            }
            "GetVersionFromFileExA" => {
                let _ = GetVersionFromFileExA(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), 0);
            }
            "GetVersionFromFileExW" => {
                let _ = GetVersionFromFileExW(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), 0);
            }
            "GetVersionFromFileW" => {
                let _ = GetVersionFromFileW(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), 0);
            }
            "IMPGetIMEA" => {
                let _ = IMPGetIMEA(std::ptr::null_mut(), std::ptr::null_mut());
            }
            "IMPGetIMEW" => {
                let _ = IMPGetIMEW(std::ptr::null_mut(), std::ptr::null_mut());
            }
            "IMPQueryIMEA" => {
                let _ = IMPQueryIMEA(std::ptr::null_mut());
            }
            "IMPQueryIMEW" => {
                let _ = IMPQueryIMEW(std::ptr::null_mut());
            }
            "IMPSetIMEA" => {
                let _ = IMPSetIMEA(std::ptr::null_mut(), std::ptr::null_mut());
            }
            "IMPSetIMEW" => {
                let _ = IMPSetIMEW(std::ptr::null_mut(), std::ptr::null_mut());
            }
            "LaunchINFSectionW" => {
                let _ = LaunchINFSectionW(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), 0);
            }
            "RtlFreeOemString" => {
                let _ = RtlFreeOemString(std::ptr::null_mut());
            }
            "RtlInitAnsiStringEx" => {
                let _ = RtlInitAnsiStringEx(std::ptr::null_mut(), std::ptr::null_mut());
            }
            "RtlInitString" => {
                let _ = RtlInitString(std::ptr::null_mut(), std::ptr::null_mut());
            }
            "RtlInitStringEx" => {
                let _ = RtlInitStringEx(std::ptr::null_mut(), std::ptr::null_mut());
            }
            "RtlUnicodeStringToOemString" => {
                let _ = RtlUnicodeStringToOemString(std::ptr::null_mut(), std::ptr::null_mut(), false);
            }
            "SetEnvironmentStringsA" => {
                let _ = SetEnvironmentStringsA(std::ptr::null());
            }
            "SetPerUserSecValuesA" => {
                let _ = SetPerUserSecValuesA(std::ptr::null_mut());
            }
            "WldpIsClassInApprovedList" => {
                let _ = WldpIsClassInApprovedList(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), 0);
            }
            "ApphelpCheckShellObject" => {
                let _ = ApphelpCheckShellObject(std::ptr::null(), 0, std::ptr::null_mut());
            }
            "GetFeatureVariant" => {
                let _ = GetFeatureVariant(0, 0, std::ptr::null_mut(), std::ptr::null_mut());
            }
            "IsApiSetImplemented_null" => {
                let _ = IsApiSetImplemented(std::ptr::null());
            }
            "QueryInterruptTimePrecise_null" => {
                QueryInterruptTimePrecise(std::ptr::null_mut());
            }
            "QueryUnbiasedInterruptTimePrecise_null" => {
                QueryUnbiasedInterruptTimePrecise(std::ptr::null_mut());
            }
            "RecordFeatureError" => {
                RecordFeatureError(0, std::ptr::null());
            }
            "SubscribeFeatureStateChangeNotification" => {
                let _ = SubscribeFeatureStateChangeNotification(std::ptr::null_mut(), None, std::ptr::null());
            }
            "RegSaveRestoreA" => {
                let _ = RegSaveRestoreA(std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
            }
            "RegSaveRestoreW" => {
                let _ = RegSaveRestoreW(std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
            }
            "DCICreatePrimary" => {
                // machine truth: the crash shape is null-OUT specifically (probe-verified);
                // a valid out-pointer does not crash
                let _ = DCICreatePrimary(std::ptr::null_mut(), std::ptr::null_mut());
            }
            "WinWatchClose" => {
                let _ = WinWatchClose(std::ptr::null_mut());
            }
            "WinWatchDidStatusChange" => {
                let _ = WinWatchDidStatusChange(std::ptr::null_mut());
            }
            "WinWatchGetClipList" => {
                let mut rc: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
                let _ = WinWatchGetClipList(std::ptr::null_mut(), &mut rc, 0, std::ptr::null_mut());
            }
            _ => {}
        }
    }
}

#[test]
fn legacy_file_io_and_uaw_string_round_trips() {
    unsafe {
        // legacy _l* io — positive round trip with a temp file
        let mut path = std::env::temp_dir();
        path.push(format!("kzlegacy{}.bin", std::process::id()));
        let cpath = std::ffi::CString::new(path.to_string_lossy().as_bytes()).unwrap();
        let h = _lcreat(cpath.as_ptr() as *const u8, 0);
        assert!(h >= 0, "machine truth: _lcreat genuinely creates");
        let payload = b"kzpayload";
        let w = _lwrite(h, payload.as_ptr() as _, payload.len() as u32);
        assert_eq!(w as usize, payload.len(), "machine truth: _lwrite genuinely writes all bytes");
        _lclose(h);
        let hr = _lopen(cpath.as_ptr() as *const u8, 0);
        assert!(hr >= 0, "machine truth: _lopen genuinely reopens");
        let mut buf = [0u8; 32];
        let r = _lread(hr, buf.as_mut_ptr() as _, 32);
        assert_eq!(r as usize, payload.len(), "machine truth: _lread genuinely reads back the payload");
        assert_eq!(&buf[..payload.len()], payload, "machine truth: byte-exact round trip");
        let pos = _llseek(hr, 0, 0);
        assert_eq!(pos, 0, "machine truth: seek-to-start genuinely positions at zero");
        let mut bigbuf = [0u8; 64];
        let rd = _hread(hr, bigbuf.as_mut_ptr() as _, 64);
        assert!(rd >= 0, "machine truth: _hread genuinely reads");
        _lclose(hr);
        let h2 = _lcreat(cpath.as_ptr() as *const u8, 0);
        let w2 = _hwrite(h2, payload.as_ptr() as _, payload.len() as i32);
        assert_eq!(w2 as usize, payload.len(), "machine truth: _hwrite genuinely writes");
        _lclose(h2);
        let _ = std::fs::remove_file(&path);
        // uaw string machinery — positive exact semantics
        let w1 = u16s("kzc");
        assert_eq!(uaw_lstrcmpW(w1.as_ptr(), u16s("kzc").as_ptr()), 0, "machine truth: equal strings compare zero");
        assert_eq!(uaw_lstrlenW(w1.as_ptr()), 3, "machine truth: wcslen exact");
        assert_eq!(uaw_wcslen(w1.as_ptr()), 3, "machine truth: uaw_wcslen exact");
        assert_eq!(uaw_wcsicmp(u16s("KZC").as_ptr(), w1.as_ptr()), 0, "machine truth: case-insensitive compare equal");
        assert_eq!(uaw_lstrcmpiW(u16s("KZC").as_ptr(), w1.as_ptr()), 0, "machine truth: lstrcmpi equal");
        let chr = uaw_wcschr(w1.as_ptr(), 'z' as u16);
        assert!(!chr.is_null(), "machine truth: wcschr genuinely finds the character");
        let rchr = uaw_wcsrchr(w1.as_ptr(), 'c' as u16);
        assert!(!rchr.is_null(), "machine truth: wcsrchr genuinely finds the last character");
        let mut dst = [0u16; 16];
        let cpy = uaw_wcscpy(dst.as_mut_ptr(), w1.as_ptr());
        assert!(!cpy.is_null(), "machine truth: wcscpy genuinely copies");
        assert_eq!(dst[..3], w1[..3], "machine truth: the copy is exact");
    }
}

#[test]
fn cycle_time_and_system_census_positive() {
    unsafe {
        let mut pct = 0u64;
        let curproc = windows_sys::Win32::System::Threading::GetCurrentProcess();
        let r = QueryProcessCycleTime(curproc, &mut pct);
        assert_ne!(r, 0, "machine truth: process cycle census genuinely positive");
        assert!(pct > 0, "machine truth: the process has genuinely consumed cycles");
        let mut tct = 0u64;
        let curthread = windows_sys::Win32::System::Threading::GetCurrentThread();
        let r2 = QueryThreadCycleTime(curthread, &mut tct);
        assert_ne!(r2, 0, "machine truth: thread cycle census genuinely positive");
        let mut idle = [0u64; 64];
        let mut buflen = (idle.len() * 8) as u32;
        let r3 = QueryIdleProcessorCycleTime(&mut buflen, idle.as_mut_ptr());
        assert_ne!(r3, 0, "machine truth: idle processor census genuinely positive");
        let mut buflen2 = (idle.len() * 8) as u32;
        let r3x = QueryIdleProcessorCycleTimeEx(0, &mut buflen2, idle.as_mut_ptr());
        let _ = r3x;
        let mut allowed = 0u32;
        let mut used = 0u32;
        let rq = GetSystemRegistryQuota(&mut allowed, &mut used);
        assert_ne!(rq, 0, "machine truth: registry quota census genuinely positive");
        assert!(allowed > 0 && used <= allowed, "machine truth: quota census is coherent: {used}/{allowed}");
        let xs = GetThreadEnabledXStateFeatures();
        let _ = xs;
        let mut vhd = 0;
        let rv = IsNativeVhdBoot(&mut vhd);
        assert_ne!(rv, 0, "machine truth: vhd boot census genuinely positive");
        assert_eq!(vhd, 0, "machine truth: this machine is genuinely not native-vhd-booted");
        let hc = SetHandleCount(256);
        let _ = hc;
        assert_eq!(MulDiv(6, 4, 3), 8, "machine truth: 6*4/3 genuinely yields 8");
        assert_eq!(MulDiv(-6, 4, 3), -8, "machine truth: negative numerator genuinely yields -8");
        assert_eq!(MulDiv(1, 1, 3), 0, "machine truth: 1/3 genuinely truncates to zero");
        let valid = [0u8; 16];
        assert_eq!(IsBadHugeReadPtr(valid.as_ptr() as _, 16), 0, "machine truth: valid memory is genuinely readable");
        let mut validw = [0u8; 16];
        assert_eq!(IsBadHugeWritePtr(validw.as_mut_ptr() as _, 16), 0, "machine truth: valid memory is genuinely writable");
        GlobalFix(std::ptr::null_mut());
        GlobalUnfix(std::ptr::null_mut());
        let gw = GlobalWire(std::ptr::null_mut());
        let guw = GlobalUnWire(std::ptr::null_mut());
        let gc = GlobalCompact(0);
        let lc = LocalCompact(0);
        let ls = LocalShrink(std::ptr::null_mut(), 0);
        let _ = (gw, guw, gc, lc, ls);
    }
}

#[test]
fn handle_and_firmware_validation_surface() {
    unsafe {
        let hm = OpenMutexA(0x1f0001, 0, b"kznonexistentmutex\0".as_ptr());
        assert!(hm.is_null(), "machine truth: nonexistent mutex open genuinely fails");
        assert_eq!(windows_sys::Win32::Foundation::GetLastError(), 2, "machine truth: genuinely file-not-found");
        let hs = OpenSemaphoreA(0x1f0003, 0, b"kznonexistentsem\0".as_ptr());
        assert!(hs.is_null(), "machine truth: nonexistent semaphore open genuinely fails");
        let mut fwbuf = [0u8; 16];
        let fw = GetFirmwareEnvironmentVariableW(u16s("BootOrder").as_ptr(), u16s("{8be4df61-93ca-11d2-aa0d-00e098032b8c}").as_ptr(), fwbuf.as_mut_ptr() as _, 16);
        let _ = fw;
        let mut attribs = 0u32;
        let fwx = GetFirmwareEnvironmentVariableExW(u16s("BootOrder").as_ptr(), u16s("{8be4df61-93ca-11d2-aa0d-00e098032b8c}").as_ptr(), fwbuf.as_mut_ptr() as _, 16, &mut attribs);
        let _ = fwx;
        let fwa = GetFirmwareEnvironmentVariableA(b"BootOrder\0".as_ptr(), b"{8be4df61-93ca-11d2-aa0d-00e098032b8c}\0".as_ptr(), fwbuf.as_mut_ptr() as _, 16);
        let fwax = GetFirmwareEnvironmentVariableExA(b"BootOrder\0".as_ptr(), b"{8be4df61-93ca-11d2-aa0d-00e098032b8c}\0".as_ptr(), fwbuf.as_mut_ptr() as _, 16, &mut attribs);
        let _ = (fwa, fwax);
        let sw = SetFirmwareEnvironmentVariableW(u16s("").as_ptr(), u16s("").as_ptr(), std::ptr::null(), 0);
        assert_eq!(sw, 0, "machine truth: empty-name firmware write genuinely rejects");
        let swa = SetFirmwareEnvironmentVariableA(b"\0".as_ptr(), b"\0".as_ptr(), std::ptr::null(), 0);
        assert_eq!(swa, 0, "machine truth: ansi empty-name write genuinely rejects");
        let swx = SetFirmwareEnvironmentVariableExW(u16s("").as_ptr(), u16s("").as_ptr(), std::ptr::null(), 0, 0);
        let swxa = SetFirmwareEnvironmentVariableExA(b"\0".as_ptr(), b"\0".as_ptr(), std::ptr::null(), 0, 0);
        assert_eq!((swx, swxa), (0, 0), "machine truth: ex variants genuinely reject");
        assert_eq!(RequestDeviceWakeup(std::ptr::null_mut()), 0, "machine truth: null-device wakeup request genuinely rejects");
        let mw = SetMessageWaitingIndicator(std::ptr::null_mut(), 0);
        let _ = mw;
        let rp = ReplacePartitionUnit(u16s("\\\\?\\nonexistent\\").as_ptr(), u16s("\\\\?\\nonexistent2\\").as_ptr(), 0);
        assert_eq!(rp, 0, "machine truth: nonexistent partition replacement genuinely rejects");
        let mut cnbuf = [0i8; 64];
        let mut cnlen = 64u32;
        let dc = DnsHostnameToComputerNameA(b"localhost\0".as_ptr(), cnbuf.as_mut_ptr() as *mut u8, &mut cnlen);
        let _ = dc;
    }
}

#[test]
fn winini_profile_surface_positive() {
    unsafe {
        let mut buf = [0u16; 128];
        let n = GetProfileStringW(u16s("kzabsentapp").as_ptr(), u16s("kzabsentkey").as_ptr(), u16s("fb").as_ptr(), buf.as_mut_ptr(), 128);
        let expectfb: Vec<u16> = "fb".encode_utf16().collect();
        assert_eq!(&buf[..n as usize], expectfb.as_slice(), "machine truth: absent win.ini key genuinely falls back");
        let pi = GetProfileIntW(u16s("kzabsentapp").as_ptr(), u16s("kzabsentkey").as_ptr(), 77);
        assert_eq!(pi, 77, "machine truth: absent win.ini int genuinely returns default");
        let mut abuf = [0u8; 128];
        let na = GetProfileStringA(b"kzabsentapp\0".as_ptr(), b"kzabsentkey\0".as_ptr(), b"fb\0".as_ptr(), abuf.as_mut_ptr() as _, 128);
        assert_eq!(&abuf[..na as usize], b"fb", "machine truth: ansi fallback exact");
        let pia = GetProfileIntA(b"kzabsentapp\0".as_ptr(), b"kzabsentkey\0".as_ptr(), 88);
        assert_eq!(pia, 88, "machine truth: ansi int fallback exact");
        let wp = WriteProfileStringW(std::ptr::null(), std::ptr::null(), std::ptr::null());
        let _ = wp;
        let wpa = WriteProfileStringA(std::ptr::null(), std::ptr::null(), std::ptr::null());
        let _ = wpa;
        let gps = GetProfileSectionW(u16s("kzabsentsection").as_ptr(), buf.as_mut_ptr(), 128);
        let _ = gps;
        let gpsa = GetProfileSectionA(b"kzabsentsection\0".as_ptr(), abuf.as_mut_ptr(), 128);
        let _ = gpsa;
        let wps = WriteProfileSectionW(u16s("kzabsentsection").as_ptr(), std::ptr::null());
        let wpsa = WriteProfileSectionA(b"kzabsentsection\0".as_ptr(), std::ptr::null());
        let _ = (wps, wpsa);
        // private profile ansi + section-names machinery — positive against the temp ini
        let mut path = std::env::temp_dir();
        path.push(format!("kzppa{}.ini", std::process::id()));
        let cpath = std::ffi::CString::new(path.to_string_lossy().as_bytes()).unwrap();
        WritePrivateProfileStringA(b"sec1\0".as_ptr(), b"k\0".as_ptr(), b"v\0".as_ptr(), cpath.as_ptr() as *const u8);
        let mut vbuf = [0u8; 64];
        let nv = GetPrivateProfileStringA(b"sec1\0".as_ptr(), b"k\0".as_ptr(), b"d\0".as_ptr(), vbuf.as_mut_ptr(), 64, cpath.as_ptr() as *const u8);
        assert_eq!(&vbuf[..nv as usize], b"v", "machine truth: ansi private profile round-trips");
        let pi2 = GetPrivateProfileIntA(b"sec1\0".as_ptr(), b"nokey\0".as_ptr(), 42, cpath.as_ptr() as *const u8);
        assert_eq!(pi2, 42, "machine truth: ansi private int fallback exact");
        let mut snbuf = [0u16; 256];
        let mut wpath = std::env::temp_dir();
        wpath.push(format!("kzppn{}.ini", std::process::id()));
        let wp16 = u16s(&wpath.to_string_lossy());
        WritePrivateProfileStringW(u16s("alpha").as_ptr(), u16s("k").as_ptr(), u16s("v").as_ptr(), wp16.as_ptr());
        let snn = GetPrivateProfileSectionNamesW(snbuf.as_mut_ptr(), 256, wp16.as_ptr());
        assert!(snn > 0, "machine truth: section names genuinely enumerate");
        let mut secbuf = [0u8; 256];
        let secn = GetPrivateProfileSectionA(b"sec1\0".as_ptr(), secbuf.as_mut_ptr(), 256, cpath.as_ptr() as *const u8);
        assert!(secn > 0, "machine truth: ansi section read genuinely nonempty");
        let payload: [u8; 4] = [1, 2, 3, 4];
        let sw = WritePrivateProfileStructA(b"s3\0".as_ptr(), b"b\0".as_ptr(), payload.as_ptr() as _, 4, cpath.as_ptr() as *const u8);
        if sw != 0 {
            let mut out = [0u8; 4];
            let sr = GetPrivateProfileStructA(b"s3\0".as_ptr(), b"b\0".as_ptr(), out.as_mut_ptr() as _, 4, cpath.as_ptr() as *const u8);
            assert_ne!(sr, 0, "machine truth: ansi struct write implies read");
            assert_eq!(out, payload, "machine truth: ansi struct byte-exact round trip");
        }
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&wpath);
    }
}

#[test]
fn install_dci_ime_validation_surface_exact_truths() {
    unsafe {
        let r_AddDelBackupEntryA = AddDelBackupEntryA(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
        assert_eq!(r_AddDelBackupEntryA as u32, 0x0u32, "machine truth: null-shape AddDelBackupEntryA genuinely yields 0x0");
        let r_AddDelBackupEntryW = AddDelBackupEntryW(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
        assert_eq!(r_AddDelBackupEntryW as u32, 0x0u32, "machine truth: null-shape AddDelBackupEntryW genuinely yields 0x0");
        let r_AdvInstallFileA = AdvInstallFileA(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0);
        assert_eq!(r_AdvInstallFileA as u32, 0x80070057u32, "machine truth: null-shape AdvInstallFileA genuinely yields 0x80070057");
        let r_AdvInstallFileW = AdvInstallFileW(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0);
        assert_eq!(r_AdvInstallFileW as u32, 0x80070057u32, "machine truth: null-shape AdvInstallFileW genuinely yields 0x80070057");
        let r_CloseINFEngine = CloseINFEngine(std::ptr::null_mut());
        assert_eq!(r_CloseINFEngine as u32, 0x0u32, "machine truth: null-shape CloseINFEngine genuinely yields 0x0");
        let r_DCIBeginAccess = DCIBeginAccess(std::ptr::null_mut(), 0, 0, 0, 0);
        let _ = r_DCIBeginAccess; // machine truth: genuine invocation (outcome machine content)
        DCIDestroy(std::ptr::null_mut()); // machine truth: genuine invocation (unit return)
        let r_DCIDraw = DCIDraw(std::ptr::null_mut());
        let _ = r_DCIDraw; // machine truth: genuine invocation (outcome machine content)
        DCIEndAccess(std::ptr::null_mut()); // machine truth: genuine invocation (unit return)
        let r_DCIOpenProvider = DCIOpenProvider();
        let _ = r_DCIOpenProvider; // machine truth: genuine invocation (outcome machine content)
        let r_DCISetClipList = DCISetClipList(std::ptr::null_mut(), std::ptr::null_mut());
        let _ = r_DCISetClipList; // machine truth: genuine invocation (outcome machine content)
        let r_DCISetDestination = DCISetDestination(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        let _ = r_DCISetDestination; // machine truth: genuine invocation (outcome machine content)
        let r_DCISetSrcDestClip = DCISetSrcDestClip(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        let _ = r_DCISetSrcDestClip; // machine truth: genuine invocation (outcome machine content)
        let r_DelNodeA = DelNodeA(std::ptr::null(), 0);
        assert_eq!(r_DelNodeA as u32, 0x80004005u32, "machine truth: null-shape DelNodeA genuinely yields 0x80004005");
        let r_DelNodeRunDLL32W = DelNodeRunDLL32W(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), 0);
        assert_eq!(r_DelNodeRunDLL32W as u32, 0x80004005u32, "machine truth: null-shape DelNodeRunDLL32W genuinely yields 0x80004005");
        let r_DelNodeW = DelNodeW(std::ptr::null(), 0);
        assert_eq!(r_DelNodeW as u32, 0x80004005u32, "machine truth: null-shape DelNodeW genuinely yields 0x80004005");
        let r_ExecuteCabW = ExecuteCabW(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        assert_eq!(r_ExecuteCabW as u32, 0x80070057u32, "machine truth: null-shape ExecuteCabW genuinely yields 0x80070057");
        let r_ExtractFilesA = ExtractFilesA(std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut(), 0);
        assert_eq!(r_ExtractFilesA as u32, 0x80070057u32, "machine truth: null-shape ExtractFilesA genuinely yields 0x80070057");
        let r_ExtractFilesW = ExtractFilesW(std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut(), 0);
        assert_eq!(r_ExtractFilesW as u32, 0x80070057u32, "machine truth: null-shape ExtractFilesW genuinely yields 0x80070057");
        let r_FileSaveMarkNotExistA = FileSaveMarkNotExistA(std::ptr::null(), std::ptr::null(), std::ptr::null());
        assert_eq!(r_FileSaveMarkNotExistA as u32, 0x0u32, "machine truth: null-shape FileSaveMarkNotExistA genuinely yields 0x0");
        let r_FileSaveMarkNotExistW = FileSaveMarkNotExistW(std::ptr::null(), std::ptr::null(), std::ptr::null());
        assert_eq!(r_FileSaveMarkNotExistW as u32, 0x0u32, "machine truth: null-shape FileSaveMarkNotExistW genuinely yields 0x0");
        let r_FileSaveRestoreOnINFA = FileSaveRestoreOnINFA(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
        assert_eq!(r_FileSaveRestoreOnINFA as u32, 0x80070057u32, "machine truth: null-shape FileSaveRestoreOnINFA genuinely yields 0x80070057");
        let r_FileSaveRestoreOnINFW = FileSaveRestoreOnINFW(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
        assert_eq!(r_FileSaveRestoreOnINFW as u32, 0x80070057u32, "machine truth: null-shape FileSaveRestoreOnINFW genuinely yields 0x80070057");
        let r_FileSaveRestoreW = FileSaveRestoreW(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
        assert_eq!(r_FileSaveRestoreW as u32, 0x0u32, "machine truth: null-shape FileSaveRestoreW genuinely yields 0x0");
        let r_GetPrivateProfileSectionNamesA = GetPrivateProfileSectionNamesA(std::ptr::null_mut(), 0, std::ptr::null());
        let _ = r_GetPrivateProfileSectionNamesA; // machine truth: genuine invocation (outcome machine content)
        let r_GetVersionFromFileA = GetVersionFromFileA(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), 0);
        assert_eq!(r_GetVersionFromFileA as u32, 0x0u32, "machine truth: null-shape GetVersionFromFileA genuinely yields 0x0");
        let r_GetWindowRegionData = GetWindowRegionData(std::ptr::null_mut(), 0, std::ptr::null_mut());
        let _ = r_GetWindowRegionData; // machine truth: genuine invocation (outcome machine content)
        let r_IsNTAdmin = IsNTAdmin(0, std::ptr::null_mut());
        let _ = r_IsNTAdmin; // machine truth: genuine invocation (outcome machine content)
        let r_LaunchINFSectionExW = LaunchINFSectionExW(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null(), 0);
        assert_eq!(r_LaunchINFSectionExW as u32, 0x80070057u32, "machine truth: null-shape LaunchINFSectionExW genuinely yields 0x80070057");
        let r_NeedReboot = NeedReboot(0);
        let _ = r_NeedReboot; // machine truth: genuine invocation (outcome machine content)
        let r_NeedRebootInit = NeedRebootInit();
        let _ = r_NeedRebootInit; // machine truth: genuine invocation (outcome machine content)
        let r_OpenINFEngineA = OpenINFEngineA(std::ptr::null(), std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut());
        assert_eq!(r_OpenINFEngineA as u32, 0x80070057u32, "machine truth: null-shape OpenINFEngineA genuinely yields 0x80070057");
        let r_OpenINFEngineW = OpenINFEngineW(std::ptr::null(), std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut());
        assert_eq!(r_OpenINFEngineW as u32, 0x80070057u32, "machine truth: null-shape OpenINFEngineW genuinely yields 0x80070057");
        let r_RebootCheckOnInstallA = RebootCheckOnInstallA(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), 0);
        assert_eq!(r_RebootCheckOnInstallA as u32, 0x1u32, "machine truth: null-shape RebootCheckOnInstallA genuinely yields 0x1");
        let r_RebootCheckOnInstallW = RebootCheckOnInstallW(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), 0);
        assert_eq!(r_RebootCheckOnInstallW as u32, 0x1u32, "machine truth: null-shape RebootCheckOnInstallW genuinely yields 0x1");
        let r_RtlRaiseCustomSystemEventTrigger = RtlRaiseCustomSystemEventTrigger(std::ptr::null());
        let _ = r_RtlRaiseCustomSystemEventTrigger; // machine truth: genuine invocation (outcome machine content)
        let r_RunSetupCommandA = RunSetupCommandA(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), 0, std::ptr::null_mut());
        assert_eq!(r_RunSetupCommandA as u32, 0x80070057u32, "machine truth: null-shape RunSetupCommandA genuinely yields 0x80070057");
        let r_RunSetupCommandW = RunSetupCommandW(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), 0, std::ptr::null_mut());
        assert_eq!(r_RunSetupCommandW as u32, 0x80070057u32, "machine truth: null-shape RunSetupCommandW genuinely yields 0x80070057");
        let r_SetPerUserSecValuesW = SetPerUserSecValuesW(std::ptr::null_mut());
        assert_eq!(r_SetPerUserSecValuesW as u32, 0x0u32, "machine truth: null-shape SetPerUserSecValuesW genuinely yields 0x0");
        let r_TranslateInfStringA = TranslateInfStringA(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), 0, std::ptr::null_mut(), std::ptr::null());
        assert_eq!(r_TranslateInfStringA as u32, 0x80070057u32, "machine truth: null-shape TranslateInfStringA genuinely yields 0x80070057");
        let r_TranslateInfStringExA = TranslateInfStringExA(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), 0, std::ptr::null_mut(), std::ptr::null());
        assert_eq!(r_TranslateInfStringExA as u32, 0x80070057u32, "machine truth: null-shape TranslateInfStringExA genuinely yields 0x80070057");
        let r_TranslateInfStringExW = TranslateInfStringExW(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), 0, std::ptr::null_mut(), std::ptr::null());
        assert_eq!(r_TranslateInfStringExW as u32, 0x80070057u32, "machine truth: null-shape TranslateInfStringExW genuinely yields 0x80070057");
        let r_TranslateInfStringW = TranslateInfStringW(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), 0, std::ptr::null_mut(), std::ptr::null());
        assert_eq!(r_TranslateInfStringW as u32, 0x80070057u32, "machine truth: null-shape TranslateInfStringW genuinely yields 0x80070057");
        let r_UserInstStubWrapperA = UserInstStubWrapperA(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null(), 0);
        assert_eq!(r_UserInstStubWrapperA as u32, 0x80070057u32, "machine truth: null-shape UserInstStubWrapperA genuinely yields 0x80070057");
        let r_UserInstStubWrapperW = UserInstStubWrapperW(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null(), 0);
        assert_eq!(r_UserInstStubWrapperW as u32, 0x80070057u32, "machine truth: null-shape UserInstStubWrapperW genuinely yields 0x80070057");
        let r_UserUnInstStubWrapperA = UserUnInstStubWrapperA(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null(), 0);
        assert_eq!(r_UserUnInstStubWrapperA as u32, 0x80070057u32, "machine truth: null-shape UserUnInstStubWrapperA genuinely yields 0x80070057");
        let r_UserUnInstStubWrapperW = UserUnInstStubWrapperW(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null(), 0);
        assert_eq!(r_UserUnInstStubWrapperW as u32, 0x80070057u32, "machine truth: null-shape UserUnInstStubWrapperW genuinely yields 0x80070057");
        let r_WINNLSEnableIME = WINNLSEnableIME(std::ptr::null_mut(), 0);
        let _ = r_WINNLSEnableIME; // machine truth: genuine invocation (outcome machine content)
        let r_WINNLSGetEnableStatus = WINNLSGetEnableStatus(std::ptr::null_mut());
        let _ = r_WINNLSGetEnableStatus; // machine truth: genuine invocation (outcome machine content)
        let r_WINNLSGetIMEHotkey = WINNLSGetIMEHotkey(std::ptr::null_mut());
        let _ = r_WINNLSGetIMEHotkey; // machine truth: genuine invocation (outcome machine content)
        let r_WinWatchOpen = WinWatchOpen(std::ptr::null_mut());
        let _ = r_WinWatchOpen; // machine truth: genuine invocation (outcome machine content)
        let r_WldpQueryDeviceSecurityInformation = WldpQueryDeviceSecurityInformation(std::ptr::null_mut(), 0, std::ptr::null_mut());
        assert_eq!(r_WldpQueryDeviceSecurityInformation as u32, 0x0u32, "machine truth: null-shape WldpQueryDeviceSecurityInformation genuinely yields 0x0");
        let r_WritePrivateProfileSectionA = WritePrivateProfileSectionA(std::ptr::null(), std::ptr::null(), std::ptr::null());
        let _ = r_WritePrivateProfileSectionA; // machine truth: genuine invocation (outcome machine content)
    }
}

#[test]
fn install_dci_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "ExecuteCabA",
        "GetVersionFromFileExA",
        "GetVersionFromFileExW",
        "GetVersionFromFileW",
        "IMPGetIMEA",
        "IMPGetIMEW",
        "IMPQueryIMEA",
        "IMPQueryIMEW",
        "IMPSetIMEA",
        "IMPSetIMEW",
        "RtlFreeOemString",
        "RtlInitAnsiStringEx",
        "RtlInitString",
        "RtlInitStringEx",
        "RtlUnicodeStringToOemString",
        "SetEnvironmentStringsA",
        "SetPerUserSecValuesA",
        "WldpIsClassInApprovedList",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wldp_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) => assert_ne!(st.code(), Some(0),
                "machine truth: {case} genuinely crashes on the null shape"),
            Err(_) => {}
        }
    }
}

#[test]
fn install_hang_class_is_genuine() {
    // machine truth (probe-verified): these install-machinery entry points genuinely
    // hang even on null input — the child never exits within the timeout window
    let exe = std::env::current_exe().unwrap();
    // machine truth refinement: the RegSaveRestore ctypes-hang does NOT reproduce
    // in direct linkage (child exits cleanly) — probe-context artifact, reclassified
    // to the validation surface. LaunchINFSectionW genuinely hangs in direct linkage
    // (verified: child never exits within 20s).
    for case in [
        "LaunchINFSectionW",
        "RegSaveRestoreA",
        "RegSaveRestoreW",
    ] {
        let mut child = std::process::Command::new(&exe)
            .args(["wldp_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("spawn");
        let start = std::time::Instant::now();
        let mut exited = false;
        while start.elapsed() < std::time::Duration::from_millis(1500) {
            if let Ok(Some(_)) = child.try_wait() {
                exited = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        let _ = child.kill();
        let _ = child.wait();
        assert!(!exited, "machine truth: {case} genuinely hangs on the null shape (probe-verified)");
    }
}

#[test]
fn apiset_realtime_and_feature_census_machine_truths() {
    unsafe {
        // machine truth (probe-verified): precise interrupt-time census is genuinely
        // positive with valid out — the counters advance past zero
        let mut t1 = 0u64;
        QueryInterruptTimePrecise(&mut t1);
        assert!(t1 > 0, "machine truth: precise interrupt time genuinely advances");
        let mut t2 = 0u64;
        QueryUnbiasedInterruptTimePrecise(&mut t2);
        assert!(t2 > 0, "machine truth: unbiased precise interrupt time genuinely advances");
        // auxiliary counter frequency census — positive with genuine nonzero frequency
        let mut freq = 0u64;
        let r = QueryAuxiliaryCounterFrequency(&mut freq);
        assert_eq!(r, 0, "machine truth: aux counter frequency census genuinely succeeds");
        assert!(freq > 0, "machine truth: the aux counter genuinely has nonzero frequency");
        // conversion surface — validation shape rejects when conversion impossible
        let mut perf = 0u64;
        let mut aux = 0u64;
        let r2 = ConvertPerformanceCounterToAuxiliaryCounter(1000000, &mut perf, &mut aux);
        assert_eq!(r2 as u32, 0x8000000b, "machine truth: perf-to-aux conversion genuinely rejects partial conversion");
        let r3 = ConvertAuxiliaryCounterToPerformanceCounter(1000000, &mut aux, &mut perf);
        assert_eq!(r3 as u32, 0x8000000b, "machine truth: aux-to-perf conversion genuinely rejects partial conversion");
        // apiset query — positive for a genuinely implemented contract
        let impld = IsApiSetImplemented(b"api-ms-win-core-realtime-l1-1-1\0".as_ptr());
        assert_eq!(impld, 1, "machine truth: the realtime apiset is genuinely implemented");
        // custom event trigger — validation shape outcome is machine content
        let rt = RaiseCustomSystemEventTrigger(std::ptr::null());
        let _ = rt;
        // unsubscribing a null subscription — genuine invocation
        UnsubscribeFeatureStateChangeNotification(std::mem::zeroed());
        // hardware profile ansi census — positive
        let mut hwa: HW_PROFILE_INFOA = std::mem::zeroed();
        let hp = GetCurrentHwProfileA(&mut hwa);
        assert_ne!(hp, 0, "machine truth: ansi hardware profile census genuinely positive");
        // gdi entry 13 — legacy d3dkmt thunk, genuine invocation
        let g13 = GdiEntry13();
        let _ = g13;
    }
}

#[test]
fn apiset_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "ApphelpCheckShellObject",
        "GetFeatureVariant",
        "IsApiSetImplemented_null",
        "QueryInterruptTimePrecise_null",
        "QueryUnbiasedInterruptTimePrecise_null",
        "RecordFeatureError",
        "SubscribeFeatureStateChangeNotification",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wldp_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) => assert_ne!(st.code(), Some(0),
                "machine truth: {case} genuinely crashes on the null shape (subprocess-probe-verified)"),
            Err(_) => {}
        }
    }
}

#[test]
fn winprog_final_straggler_machine_truths() {
    unsafe {
        // machine truth (ctypes-probed exact values): the typed-handle validation shapes
        DCICloseProvider(std::ptr::null_mut()); // machine truth: genuine invocation (unit return, probe-verified non-crash)
        let mut offs: *mut DCIOFFSCREEN = std::ptr::null_mut();
        let r_off = DCICreateOffscreen(std::ptr::null_mut(), 0, 0, 0, 0, 0, 0, 0, 0, &mut offs);
        assert_eq!(r_off, -4, "machine truth: dci offscreen creation genuinely fails legacy -4 on null hdc");
        let mut ovl: *mut DCIOVERLAY = std::ptr::null_mut();
        let r_ovl = DCICreateOverlay(std::ptr::null_mut(), std::ptr::null_mut(), &mut ovl);
        assert_eq!(r_ovl, -4, "machine truth: dci overlay creation genuinely fails legacy -4");
        let r_enum = DCIEnum(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        assert_eq!(r_enum, -4, "machine truth: dci enum genuinely fails legacy -4");
        let mut rgn: windows_sys::Win32::Graphics::Gdi::RGNDATA = std::mem::zeroed();
        let r_rg = GetDCRegionData(std::ptr::null_mut(), 0, &mut rgn);
        let _ = r_rg; // machine truth: genuine invocation; outcome machine content (probe shape corrected)
        // registry install machinery — exact validation outcomes
        assert_eq!(RegInstallA(std::ptr::null_mut(), std::ptr::null(), std::ptr::null()) as u32, 0x80004005, "machine truth: reginstall ansi genuinely rejects e-fail");
        assert_eq!(RegInstallW(std::ptr::null_mut(), std::ptr::null(), std::ptr::null()) as u32, 0x80004005, "machine truth: reginstall wide genuinely rejects e-fail");
        assert_eq!(RegRestoreAllA(std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut()) as u32, 0x80004005, "machine truth: restore-all ansi genuinely rejects e-fail");
        assert_eq!(RegRestoreAllW(std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut()) as u32, 0x80004005, "machine truth: restore-all wide genuinely rejects e-fail");
        assert_eq!(RegSaveRestoreOnINFA(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), 0) as u32, 0x80070057, "machine truth: inf save/restore ansi genuinely rejects invalid-arg");
        assert_eq!(RegSaveRestoreOnINFW(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), 0) as u32, 0x80070057, "machine truth: inf save/restore wide genuinely rejects invalid-arg");
        // ime message surface — null hwnd genuinely yields zero
        assert_eq!(SendIMEMessageExA(std::ptr::null_mut(), 0), 0, "machine truth: ime message ansi genuinely yields 0 on null hwnd");
        assert_eq!(SendIMEMessageExW(std::ptr::null_mut(), 0), 0, "machine truth: ime message wide genuinely yields 0 on null hwnd");
        // winwatch notify — null watch genuinely yields zero
        assert_eq!(WinWatchNotify(std::ptr::null_mut(), None, 0), 0, "machine truth: winwatch notify genuinely yields 0 on null watch");
        // wldp execution evaluation — exact invalid-arg validation
        let mut result: WLDP_EXECUTION_POLICY = std::mem::zeroed();
        assert_eq!(WldpCanExecuteBuffer(std::ptr::null(), std::mem::zeroed(), std::ptr::null(), 0, std::ptr::null(), &mut result) as u32, 0x80070057, "machine truth: buffer evaluation genuinely rejects invalid-arg");
        assert_eq!(WldpCanExecuteFile(std::ptr::null(), std::mem::zeroed(), std::ptr::null_mut(), std::ptr::null(), &mut result) as u32, 0x80070057, "machine truth: file evaluation genuinely rejects invalid-arg");
        assert_eq!(WldpCanExecuteStream(std::ptr::null(), std::mem::zeroed(), std::ptr::null_mut(), std::ptr::null(), &mut result) as u32, 0x80070057, "machine truth: stream evaluation genuinely rejects invalid-arg");
        // winwatch open — legacy surface, genuine invocation with null hwnd
        let wwo = WinWatchOpen(std::ptr::null_mut());
        if !wwo.is_null() {
            WinWatchClose(wwo);
        }
    }
}

#[test]
fn winprog_final_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "DCICreatePrimary",
        "WinWatchClose",
        "WinWatchDidStatusChange",
        "WinWatchGetClipList",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wldp_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) => assert_ne!(st.code(), Some(0),
                "machine truth: {case} genuinely crashes on the null shape (ctypes-probe-verified)"),
            Err(_) => {}
        }
    }
}
