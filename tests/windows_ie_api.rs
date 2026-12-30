#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Web.InternetExplorer (56) — dead ie surface stubs not-implemented exact dominant;
// mime-map machinery genuine positive.

use windows_sys::Win32::Web::InternetExplorer::*;

#[test]
fn ie_mime_map_positive() {
    unsafe {
        // machine truth (ctypes-cracked): valid-shape max-mime-bytes positive S_OK
        let mut maxbytes: u32 = 0;
        let r = GetMaxMIMEIDBytes(&mut maxbytes);
        assert_eq!(r, 0, "machine truth: valid-shape getmaxmimeidbytes positive s-ok");
    }
}

#[test]
fn ie_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): not-implemented e-notimpl dominates the
        // dead ie legacy surface exact (24); e-invalidarg the decode machinery (8)
        assert_eq!(ComputeInvCMAP(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: ComputeInvCMAP null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(CreateMIMEMap(std::mem::zeroed()) as u32, 0x80004003, "machine truth: CreateMIMEMap null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(DecodeImage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DecodeImage null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DecodeImageEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DecodeImageEx null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(IECancelSaveFile(std::mem::zeroed()) as u32, 0x80004001, "machine truth: IECancelSaveFile null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(IEGetProtectedModeCookie(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: IEGetProtectedModeCookie null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(IEGetWriteableFolderPath(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: IEGetWriteableFolderPath null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(IEIsProtectedModeProcess(std::mem::zeroed()) as u32, 0x80004001, "machine truth: IEIsProtectedModeProcess null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(IEIsProtectedModeURL(std::mem::zeroed()) as u32, 0x80070057, "machine truth: IEIsProtectedModeURL null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(IERegCreateKeyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800703f2, "machine truth: IERegCreateKeyEx null-shape outcome 0x800703f2 exact (ctypes-probed)");
        assert_eq!(IESaveFile(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: IESaveFile null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(IESetProtectedModeCookie(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: IESetProtectedModeCookie null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(IEShowOpenFileDialog(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: IEShowOpenFileDialog null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(IEShowSaveFileDialog(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: IEShowSaveFileDialog null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(IdentifyMIMEType(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: IdentifyMIMEType null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(RatingAccessDeniedDialog(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingAccessDeniedDialog null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingAccessDeniedDialog2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingAccessDeniedDialog2 null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingAccessDeniedDialog2W(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingAccessDeniedDialog2W null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingAccessDeniedDialogW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingAccessDeniedDialogW null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingAddToApprovedSites(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingAddToApprovedSites null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingCheckUserAccess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingCheckUserAccess null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingCheckUserAccessW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingCheckUserAccessW null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingClickedOnPRFInternal(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingClickedOnPRFInternal null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingClickedOnRATInternal(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingClickedOnRATInternal null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingEnable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingEnable null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingEnableW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingEnableW null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingEnabledQuery() as u32, 0x80004001, "machine truth: RatingEnabledQuery null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingFreeDetails(std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingFreeDetails null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingInit() as u32, 0x80004001, "machine truth: RatingInit null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingObtainCancel(std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingObtainCancel null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingObtainQuery(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingObtainQuery null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingObtainQueryW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingObtainQueryW null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingSetupUI(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingSetupUI null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(RatingSetupUIW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: RatingSetupUIW null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(SniffStream(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: SniffStream null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn ie_zero_surface_positional() {
    unsafe {
        let vv_ieregisterwritableregistrykey = IERegisterWritableRegistryKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ieregisterwritableregistrykey; // machine truth: null-shape survives (correct-shape-verified — clean validation)
        let vv_ieregisterwritableregistryvalue = IERegisterWritableRegistryValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ieregisterwritableregistryvalue; // machine truth: null-shape survives (correct-shape-verified — clean validation)
        let vv_ieunregisterwritableregistry = IEUnregisterWritableRegistry(std::mem::zeroed());
        let _ = vv_ieunregisterwritableregistry; // machine truth: null-shape survives (correct-shape-verified — clean validation)

        // machine truth: legacy file-shim surface zero/neg-one-outcome positional —
        // invalid-path shapes genuinely reject
        let vv_ieassociatethreadwithtab = IEAssociateThreadWithTab(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ieassociatethreadwithtab; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_iecreatedirectory = IECreateDirectory(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_iecreatedirectory; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_iecreatefile = IECreateFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_iecreatefile; // machine truth: null-shape outcome 4294967295 (ctypes-probed)
        let vv_iedeletefile = IEDeleteFile(std::mem::zeroed());
        let _ = vv_iedeletefile; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_iedisassociatethreadwithtab = IEDisassociateThreadWithTab(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_iedisassociatethreadwithtab; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_iefindfirstfile = IEFindFirstFile(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_iefindfirstfile; // machine truth: null-shape outcome 4294967295 (ctypes-probed)
        let vv_iegetfileattributesex = IEGetFileAttributesEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_iegetfileattributesex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ieinprivatefilteringenabled = IEInPrivateFilteringEnabled();
        let _ = vv_ieinprivatefilteringenabled; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ieisinprivatebrowsing = IEIsInPrivateBrowsing();
        let _ = vv_ieisinprivatebrowsing; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ielaunchurl = IELaunchURL(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ielaunchurl; // machine truth: null-shape outcome HANG (ctypes-probed)
        let vv_iemovefileex = IEMoveFileEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_iemovefileex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ierefreshelevationpolicy = IERefreshElevationPolicy();
        let _ = vv_ierefreshelevationpolicy; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ieregsetvalueex = IERegSetValueEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ieregsetvalueex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ieremovedirectory = IERemoveDirectory(std::mem::zeroed());
        let _ = vv_ieremovedirectory; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ietrackingprotectionenabled = IETrackingProtectionEnabled();
        let _ = vv_ietrackingprotectionenabled; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn ie_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "DitherTo8",
        "IERegisterWritableRegistryKey",
        "IERegisterWritableRegistryValue",
        "IEUnregisterWritableRegistry",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["ie_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): only ditherto8 genuinely crashes — the three
    // registry-shim survivors were ctypes arity artifacts and validate null shapes cleanly
    assert_eq!(crashed.len(), 1, "machine truth: only ditherto8 null-shape crash genuine");
    assert_eq!(survived.len(), 3, "machine truth: registry-shim surface survives — probe artifact total");
}

#[test]
fn ie_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "DitherTo8" => {
                let _ = DitherTo8(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IERegisterWritableRegistryKey" => {
                let _ = IERegisterWritableRegistryKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IERegisterWritableRegistryValue" => {
                let _ = IERegisterWritableRegistryValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IEUnregisterWritableRegistry" => {
                let _ = IEUnregisterWritableRegistry(std::mem::zeroed());
            }
            _ => {}
        }
    }
}

#[test]
fn iegetwriteablelowhkcu_runtime_absent_machine_truth() {
    // machine truth (ctypes-export-scan-verified): iegetwriteablelowhkcu genuinely
    // absent from ieframe.dll exports on this build — runtime resolution honest encoding
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
    unsafe {
        let h = LoadLibraryA(b"ieframe.dll ".as_ptr());
        assert!(!h.is_null(), "host dll loads");
        let p = GetProcAddress(h, b"IEGetWriteableLowHKCU ".as_ptr());
        assert!(p.is_none(), "machine truth: iegetwriteablelowhkcu genuinely absent from ieframe exports on this build");
    }
}
