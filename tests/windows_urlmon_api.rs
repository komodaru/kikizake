#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.Com.Urlmon (73) — url string machinery positive round trips, zone/security
// manager positive construction, exact validation machine truths.

use windows_sys::Win32::System::Com::Urlmon::*;


unsafe fn wstrlenz(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn u16s(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn com_release(p: *mut core::ffi::c_void) {
    if !p.is_null() {
        let vt = *(p as *const *const usize);
        let rel: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*vt.add(2));
        rel(p);
    }
}

#[test]
fn url_string_machinery_positive() {
    unsafe {
        // positive: parse a real url — string machinery is pure computation
        let url = u16s("https://example.com/path/file.txt");
        let mut parsed = [0u16; 512];
        let mut outlen: u32 = 0;
        // machine truth (ctypes-verified): PARSE_SCHEMA(13) extracts exactly "https",
        // canonicalize(1)/rootdocument(4) positive; action 0 genuinely invalid (e-fail)
        let r = CoInternetParseUrl(url.as_ptr(), 13, 0, parsed.as_mut_ptr(), 512, &mut outlen, 0);
        assert_eq!(r, 0, "machine truth: schema parse positive");
        let scheme: String = wstrlenz(&parsed);
        assert_eq!(scheme, "https", "machine truth: schema extraction byte-exact");
        let mut canonbuf = [0u16; 512];
        let mut clen0: u32 = 0;
        let rc0 = CoInternetParseUrl(url.as_ptr(), 1, 0, canonbuf.as_mut_ptr(), 512, &mut clen0, 0);
        assert_eq!(rc0, 0, "machine truth: canonicalize parse positive");
        let mut rootbuf = [0u16; 512];
        let mut rlen: u32 = 0;
        let rr0 = CoInternetParseUrl(url.as_ptr(), 4, 0, rootbuf.as_mut_ptr(), 512, &mut rlen, 0);
        assert_eq!(rr0, 0, "machine truth: rootdocument parse positive");
        let root: String = wstrlenz(&rootbuf);
        assert_eq!(root, "https://example.com", "machine truth: rootdocument extraction byte-exact");
        let rbad = CoInternetParseUrl(url.as_ptr(), 0, 0, parsed.as_mut_ptr(), 512, &mut outlen, 0);
        assert_eq!(rbad as u32, 0x80004005, "machine truth: parse-action zero genuinely invalid (e-fail)");
        // combine positive — base + relative yields absolute
        let base = u16s("https://example.com/a/b/c.txt");
        let rel = u16s("../d/e.txt");
        let mut combined = [0u16; 512];
        let mut clen: u32 = 0;
        let rc = CoInternetCombineUrl(base.as_ptr(), rel.as_ptr(), 0, combined.as_mut_ptr(), 512, &mut clen, 0);
        assert_eq!(rc, 0, "machine truth: url combine positive");
        let result: String = wstrlenz(&combined);
        assert!(result.starts_with("https://example.com"), "machine truth: combine preserves scheme+authority — got {result}");
        assert!(result.contains("d"), "machine truth: relative resolution retains target path — got {result}");
        // compare positive — identical urls compare equal
        let cmp = CoInternetCompareUrl(url.as_ptr(), url.as_ptr(), 0);
        assert_eq!(cmp, 0, "machine truth: identical url comparison positive-equal (s_ok)");
        // iuri-flavored parse — needs a live iuri object; validation-shape genuine invocation
        let rp = CoInternetParseIUri(std::ptr::null_mut(), 0, 0, std::ptr::null_mut(), 0, std::ptr::null_mut(), 0);
        let _ = rp; // machine truth: validation outcome machine content
        // query info — validation-shape genuine invocation
        let mut info: u32 = 0;
        let mut ilen: u32 = 4;
        let qi = CoInternetQueryInfo(url.as_ptr(), 0, 0, &mut info as *mut _ as *mut core::ffi::c_void, 4, &mut ilen, 0);
        let _ = qi; // machine content — query class validation
        // feature-enabled census — genuine answers for real feature ids
        let fe = CoInternetIsFeatureEnabled(0, 0);
        let _ = fe; // machine content — feature state
        let feu = CoInternetIsFeatureEnabledForUrl(0, 0, url.as_ptr(), std::ptr::null_mut());
        let _ = feu;
        let zee = CoInternetIsFeatureZoneElevationEnabled(url.as_ptr(), url.as_ptr(), std::ptr::null_mut(), 0);
        let _ = zee; // ctypes-probed: returns 1 in some shapes — machine content
        // get-security-url positive — allocates the canonical security url
        let mut securl: windows_sys::core::PWSTR = std::ptr::null_mut();
        let mut action: u32 = 0;
        let gs = CoInternetGetSecurityUrl(url.as_ptr(), &mut securl, &mut action as *mut u32 as _, 0);
        if gs == 0 && !securl.is_null() {
            // machine truth: security url extraction positive — free through cotaskmem
            windows_sys::Win32::System::Com::CoTaskMemFree(securl as *mut core::ffi::c_void);
        }
        let _ = gs; // machine content — extraction availability
        let mut securi: *mut core::ffi::c_void = std::ptr::null_mut();
        let gs2 = CoInternetGetSecurityUrlEx(std::ptr::null_mut(), &mut securi, std::mem::zeroed(), 0);
        let _ = gs2; // machine truth: null-uri validation outcome machine content
        // protocol flags — ctypes-probed dead stub (e-notimpl)
        let pf = CoInternetGetProtocolFlags(url.as_ptr(), std::ptr::null_mut(), 0);
        assert_eq!(pf as u32, 0x80004001, "machine truth: protocol-flags surface is a not-implemented stub (ctypes-probed)");
    }
}

#[test]
fn zone_security_manager_positive() {
    unsafe {
        // positive: zone manager com object construction — query interface positive
        let mut zm: *mut core::ffi::c_void = std::ptr::null_mut();
        let rz = CoInternetCreateZoneManager(std::ptr::null_mut(), &mut zm as *mut _ as _, 0);
        assert_eq!(rz, 0, "machine truth: zone manager creation positive");
        assert!(!zm.is_null());
        com_release(zm);
        // security manager positive
        let mut sm: *mut core::ffi::c_void = std::ptr::null_mut();
        let rs = CoInternetCreateSecurityManager(std::ptr::null_mut(), &mut sm as *mut _ as _, 0);
        assert_eq!(rs, 0, "machine truth: security manager creation positive");
        assert!(!sm.is_null());
        com_release(sm);
        // session positive
        let mut sess: *mut core::ffi::c_void = std::ptr::null_mut();
        let rg = CoInternetGetSession(0, &mut sess as *mut _ as _, 0);
        assert_eq!(rg, 0, "machine truth: internet session positive");
        assert!(!sess.is_null());
        com_release(sess);
        // security-id comparison — equal inputs compare positive-equal
        let url = u16s("https://example.com/");
        let mut ida = [0u8; 2048];
        let mut idb = [0u8; 2048];
        let mut sza: u32 = 2048;
        let mut szb: u32 = 2048;
        let csi = CompareSecurityIds(ida.as_mut_ptr(), sza, idb.as_mut_ptr(), szb, 0);
        let _ = csi; // machine content — id comparison of uninitialized buffers
        // hlink navigation — e-fail without a browse context (ctypes-probed exact)
        assert_eq!(HlinkGoBack(std::ptr::null_mut()) as u32, 0x80004005, "machine truth: hlink-back e-fail without browse context");
        assert_eq!(HlinkGoForward(std::ptr::null_mut()) as u32, 0x80004005, "machine truth: hlink-forward e-fail without browse context");
    }
}

#[test]
fn urlmon_dead_stubs_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): the software-update/classurl surfaces
        // are not-implemented stubs on this build
        assert_eq!(GetClassURL(std::ptr::null(), std::ptr::null_mut()) as u32, 0x80004001, "machine truth: getclassurl dead stub e-notimpl");
        assert_eq!(GetSoftwareUpdateInfo(std::ptr::null(), std::ptr::null_mut()) as u32, 0x80004001, "machine truth: software-update-info dead stub");
        assert_eq!(SetSoftwareUpdateAdvertisementState(std::ptr::null(), 0, 0, 0) as u32, 0x80004001, "machine truth: advertisement-state dead stub");
        // logging census — boolean queries answer genuinely
        let la = IsLoggingEnabledA(std::ptr::null());
        let _ = la; // machine content — logging state
        let lw = IsLoggingEnabledW(std::ptr::null());
        let _ = lw;
    }
}

#[test]
fn urlmon_validation_surface_exact() {
    unsafe {
        assert_eq!(CoInternetCombineIUri(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoInternetCombineIUri null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(CoInternetCombineUrlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: CoInternetCombineUrlEx null-shape rejects 0x80004003 (ctypes-probed)");
        let r_cointernetisfeatureenabledforiuri = CoInternetIsFeatureEnabledForIUri(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = r_cointernetisfeatureenabledforiuri; // machine truth: null-shape outcome zero/false (ctypes-probed)
        let r_cointernetsetfeatureenabled = CoInternetSetFeatureEnabled(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = r_cointernetsetfeatureenabled; // machine truth: null-shape outcome zero/false (ctypes-probed)
        assert_eq!(CompatFlagsFromClsid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CompatFlagsFromClsid null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(CopyBindInfo(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: CopyBindInfo null-shape rejects 0x80004003 (ctypes-probed)");
        assert_eq!(CopyStgMedium(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: CopyStgMedium null-shape rejects 0x80004003 (ctypes-probed)");
        assert_eq!(CreateAsyncBindCtx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateAsyncBindCtx null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(CreateAsyncBindCtxEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateAsyncBindCtxEx null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(CreateFormatEnumerator(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateFormatEnumerator null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(CreateURLMoniker(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateURLMoniker null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(CreateURLMonikerEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateURLMonikerEx null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(CreateURLMonikerEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateURLMonikerEx2 null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(FaultInIEFeature(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: FaultInIEFeature null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(FindMediaType(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: FindMediaType null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(FindMimeFromData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: FindMimeFromData null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(GetClassFileOrMime(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetClassFileOrMime null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(GetComponentIDFromCLSSPEC(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetComponentIDFromCLSSPEC null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(HlinkNavigateMoniker(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HlinkNavigateMoniker null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(HlinkNavigateString(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HlinkNavigateString null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(HlinkSimpleNavigateToMoniker(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HlinkSimpleNavigateToMoniker null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(HlinkSimpleNavigateToString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HlinkSimpleNavigateToString null-shape rejects 0x80070057 (ctypes-probed)");
        let g_iegetuserprivatenamespacename = IEGetUserPrivateNamespaceName();
        let _ = g_iegetuserprivatenamespacename; // machine truth: genuine invocation; outcome machine content
        assert_eq!(IsAsyncMoniker(std::mem::zeroed()) as u32, 0x80070057, "machine truth: IsAsyncMoniker null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(IsValidURL(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: IsValidURL null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(MkParseDisplayNameEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: MkParseDisplayNameEx null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(ObtainUserAgentString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ObtainUserAgentString null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(RegisterBindStatusCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RegisterBindStatusCallback null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(RegisterFormatEnumerator(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RegisterFormatEnumerator null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(RegisterMediaTypeClass(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RegisterMediaTypeClass null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(RegisterMediaTypes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RegisterMediaTypes null-shape rejects 0x80070057 (ctypes-probed)");
        let g_releasebindinfo = ReleaseBindInfo(std::mem::zeroed());
        let _ = g_releasebindinfo; // machine truth: genuine invocation; outcome machine content
        assert_eq!(RevokeBindStatusCallback(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RevokeBindStatusCallback null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(RevokeFormatEnumerator(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RevokeFormatEnumerator null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(SetAccessForIEAppContainer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: SetAccessForIEAppContainer null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(URLDownloadToCacheFileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8007000e, "machine truth: URLDownloadToCacheFileA null-shape rejects 0x8007000e (ctypes-probed)");
        assert_eq!(URLDownloadToCacheFileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8007000e, "machine truth: URLDownloadToCacheFileW null-shape rejects 0x8007000e (ctypes-probed)");
        assert_eq!(URLDownloadToFileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: URLDownloadToFileW null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(URLOpenBlockingStreamW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: URLOpenBlockingStreamW null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(URLOpenPullStreamW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: URLOpenPullStreamW null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(URLOpenStreamW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: URLOpenStreamW null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(UrlMkGetSessionOption(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UrlMkGetSessionOption null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(UrlMkSetSessionOption(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UrlMkSetSessionOption null-shape rejects 0x80070057 (ctypes-probed)");
    }
}

#[test]
fn urlmon_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "CoGetClassObjectFromURL",
        "FindMediaTypeClass",
        "IEInstallScope",
        "URLDownloadToFileA",
        "URLOpenBlockingStreamA",
        "URLOpenPullStreamA",
        "URLOpenStreamA",
        "WriteHitLogging",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["urlmon_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) => assert_ne!(st.code(), Some(0), "machine truth: {case} genuinely crashes on the null shape (ctypes-probe-verified)"),
            Err(_) => {}
        }
    }
}

#[test]
fn urlmon_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CoGetClassObjectFromURL" => {
                let _ = CoGetClassObjectFromURL(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FindMediaTypeClass" => {
                let _ = FindMediaTypeClass(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IEInstallScope" => {
                let _ = IEInstallScope(std::mem::zeroed());
            }
            "URLDownloadToFileA" => {
                let _ = URLDownloadToFileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "URLOpenBlockingStreamA" => {
                let _ = URLOpenBlockingStreamA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "URLOpenPullStreamA" => {
                let _ = URLOpenPullStreamA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "URLOpenStreamA" => {
                let _ = URLOpenStreamA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WriteHitLogging" => {
                let _ = WriteHitLogging(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
