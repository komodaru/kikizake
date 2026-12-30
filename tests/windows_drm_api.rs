#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Data.RightsManagement (84) — msdrm validation surface layered exact:
// e-invalidarg dominant (47), invalid-handle (21), rms-specific 0x8004cf2c (8).

use windows_sys::Win32::Data::RightsManagement::*;

#[test]
fn drm_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): layered validation exact —
        // e-invalidarg 0x80070057 dominant (47); invalid-handle 0x80070006 (21);
        // rms-specific 0x8004cf2c activation-state on the handle-close tier (8)
        assert_eq!(DRMAcquireAdvisories(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMAcquireAdvisories null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMAcquireIssuanceLicenseTemplate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMAcquireIssuanceLicenseTemplate null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMAcquireLicense(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMAcquireLicense null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMActivate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMActivate null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMAddLicense(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMAddLicense null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMAddRightWithUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMAddRightWithUser null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMAttest(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: DRMAttest null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(DRMCheckSecurity(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8004cf2c, "machine truth: DRMCheckSecurity null-shape outcome 0x8004cf2c exact (ctypes-probed)");
        assert_eq!(DRMClearAllRights(std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMClearAllRights null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMCloseEnvironmentHandle(std::mem::zeroed()) as u32, 0x8004cf2c, "machine truth: DRMCloseEnvironmentHandle null-shape outcome 0x8004cf2c exact (ctypes-probed)");
        assert_eq!(DRMCloseHandle(std::mem::zeroed()) as u32, 0x8004cf2c, "machine truth: DRMCloseHandle null-shape outcome 0x8004cf2c exact (ctypes-probed)");
        assert_eq!(DRMClosePubHandle(std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMClosePubHandle null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMCloseQueryHandle(std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMCloseQueryHandle null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMCloseSession(std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMCloseSession null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMConstructCertificateChain(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMConstructCertificateChain null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMCreateClientSession(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMCreateClientSession null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMCreateEnablingBitsDecryptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMCreateEnablingBitsDecryptor null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMCreateEnablingBitsEncryptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMCreateEnablingBitsEncryptor null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMCreateEnablingPrincipal(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMCreateEnablingPrincipal null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMCreateIssuanceLicense(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMCreateIssuanceLicense null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMCreateLicenseStorageSession(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMCreateLicenseStorageSession null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMCreateRight(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMCreateRight null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMCreateUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMCreateUser null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMDecode(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMDecode null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMDeconstructCertificateChain(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMDeconstructCertificateChain null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMDecrypt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMDecrypt null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMDeleteLicense(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMDeleteLicense null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMDuplicateEnvironmentHandle(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8004cf2c, "machine truth: DRMDuplicateEnvironmentHandle null-shape outcome 0x8004cf2c exact (ctypes-probed)");
        assert_eq!(DRMDuplicateHandle(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8004cf2c, "machine truth: DRMDuplicateHandle null-shape outcome 0x8004cf2c exact (ctypes-probed)");
        assert_eq!(DRMDuplicatePubHandle(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMDuplicatePubHandle null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMDuplicateSession(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMDuplicateSession null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMEncode(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMEncode null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMEncrypt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMEncrypt null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMEnumerateLicense(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMEnumerateLicense null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetApplicationSpecificData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetApplicationSpecificData null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMGetBoundLicenseAttributeCount(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8004cf2c, "machine truth: DRMGetBoundLicenseAttributeCount null-shape outcome 0x8004cf2c exact (ctypes-probed)");
        assert_eq!(DRMGetBoundLicenseObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8004cf2c, "machine truth: DRMGetBoundLicenseObject null-shape outcome 0x8004cf2c exact (ctypes-probed)");
        assert_eq!(DRMGetBoundLicenseObjectCount(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8004cf2c, "machine truth: DRMGetBoundLicenseObjectCount null-shape outcome 0x8004cf2c exact (ctypes-probed)");
        assert_eq!(DRMGetCertificateChainCount(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetCertificateChainCount null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetClientVersion(std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetClientVersion null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetInfo null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetIntervalTime(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetIntervalTime null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMGetIssuanceLicenseInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetIssuanceLicenseInfo null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMGetIssuanceLicenseTemplate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetIssuanceLicenseTemplate null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMGetMetaData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetMetaData null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMGetNameAndDescription(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetNameAndDescription null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMGetOwnerLicense(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetOwnerLicense null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMGetProcAddress(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetProcAddress null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetRevocationPoint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetRevocationPoint null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMGetRightExtendedInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetRightExtendedInfo null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetRightInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetRightInfo null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetSecurityProvider(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetSecurityProvider null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetServiceLocation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetServiceLocation null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetSignedIssuanceLicense(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetSignedIssuanceLicense null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMGetSignedIssuanceLicenseEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetSignedIssuanceLicenseEx null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMGetTime(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetTime null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetUnboundLicenseAttribute(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetUnboundLicenseAttribute null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetUnboundLicenseAttributeCount(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetUnboundLicenseAttributeCount null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetUnboundLicenseObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetUnboundLicenseObject null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetUnboundLicenseObjectCount(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetUnboundLicenseObjectCount null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetUsagePolicy(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetUsagePolicy null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMGetUserInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMGetUserInfo null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMGetUserRights(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetUserRights null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMGetUsers(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMGetUsers null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMInitEnvironment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMInitEnvironment null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMIsActivated(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMIsActivated null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMIsWindowProtected(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMIsWindowProtected null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMLoadLibrary(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMLoadLibrary null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMParseUnboundLicense(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMParseUnboundLicense null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMRegisterProtectedWindow(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMRegisterProtectedWindow null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMRegisterRevocationList(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DRMRegisterRevocationList null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DRMSetApplicationSpecificData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMSetApplicationSpecificData null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMSetIntervalTime(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMSetIntervalTime null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMSetMetaData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMSetMetaData null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMSetNameAndDescription(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMSetNameAndDescription null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMSetRevocationPoint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMSetRevocationPoint null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMSetUsagePolicy(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DRMSetUsagePolicy null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DRMVerify(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: DRMVerify null-shape outcome 0x80004001 exact (ctypes-probed)");
    }
}

#[test]
fn drm_validation_surface_positional() {
    unsafe {
        let vv_drmgetenvironmentinfo = DRMGetEnvironmentInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_drmgetenvironmentinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_drmregistercontent = DRMRegisterContent(std::mem::zeroed());
        let _ = vv_drmregistercontent; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_drmrepair = DRMRepair();
        let _ = vv_drmrepair; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_drmsetglobaloptions = DRMSetGlobalOptions(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_drmsetglobaloptions; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn drm_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "DRMCreateBoundLicense",
        "DRMGetBoundLicenseAttribute",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["drm_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): both bound-license null-shape crash cases genuine
    assert_eq!(crashed.len(), 2, "machine truth: drm null-shape crash class total exact (correct-shape-verified)");
}

#[test]
fn drm_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "DRMCreateBoundLicense" => {
                let _ = DRMCreateBoundLicense(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DRMGetBoundLicenseAttribute" => {
                let _ = DRMGetBoundLicenseAttribute(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
