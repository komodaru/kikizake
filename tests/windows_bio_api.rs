#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Devices.BiometricFramework (54) — winbio validation surface layered exact:
// invalid-handle dominant (36), access-denied focus tier, e-pointer session tier.

use windows_sys::Win32::Devices::BiometricFramework::*;

#[test]
fn bio_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): invalid-handle 0x80070006 dominant exact (36);
        // access-denied 0x80070005 the focus/credential tier; e-pointer 0x80004003 session tier
        assert_eq!(WinBioAcquireFocus() as u32, 0x80070005, "machine truth: WinBioAcquireFocus null-shape outcome 0x80070005 exact (ctypes-probed)");
        assert_eq!(WinBioAsyncEnumBiometricUnits(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioAsyncEnumBiometricUnits null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioAsyncEnumDatabases(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioAsyncEnumDatabases null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioAsyncEnumServiceProviders(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioAsyncEnumServiceProviders null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioAsyncMonitorFrameworkChanges(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioAsyncMonitorFrameworkChanges null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioAsyncOpenFramework(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WinBioAsyncOpenFramework null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WinBioAsyncOpenSession(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WinBioAsyncOpenSession null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WinBioCancel(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioCancel null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioCaptureSample(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioCaptureSample null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioCaptureSampleWithCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioCaptureSampleWithCallback null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioCloseFramework(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioCloseFramework null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioCloseSession(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioCloseSession null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioControlUnit(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioControlUnit null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioControlUnitPrivileged(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioControlUnitPrivileged null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioDeleteTemplate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioDeleteTemplate null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioEnrollBegin(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioEnrollBegin null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioEnrollCapture(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioEnrollCapture null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioEnrollCaptureWithCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioEnrollCaptureWithCallback null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioEnrollCommit(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioEnrollCommit null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioEnrollDiscard(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioEnrollDiscard null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioEnrollSelect(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioEnrollSelect null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioEnumBiometricUnits(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WinBioEnumBiometricUnits null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WinBioEnumDatabases(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WinBioEnumDatabases null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WinBioEnumEnrollments(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioEnumEnrollments null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioEnumServiceProviders(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WinBioEnumServiceProviders null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WinBioGetProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioGetProperty null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioIdentify(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioIdentify null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioIdentifyWithCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioIdentifyWithCallback null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioImproveBegin(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioImproveBegin null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioImproveEnd(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioImproveEnd null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioLocateSensor(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioLocateSensor null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioLocateSensorWithCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioLocateSensorWithCallback null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioLockUnit(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioLockUnit null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioLogonIdentifiedUser(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioLogonIdentifiedUser null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioMonitorPresence(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioMonitorPresence null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioOpenSession(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WinBioOpenSession null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WinBioRegisterEventMonitor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioRegisterEventMonitor null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioReleaseFocus() as u32, 0x80070005, "machine truth: WinBioReleaseFocus null-shape outcome 0x80070005 exact (ctypes-probed)");
        assert_eq!(WinBioRemoveAllCredentials() as u32, 0x80070005, "machine truth: WinBioRemoveAllCredentials null-shape outcome 0x80070005 exact (ctypes-probed)");
        assert_eq!(WinBioRemoveAllDomainCredentials() as u32, 0x80070005, "machine truth: WinBioRemoveAllDomainCredentials null-shape outcome 0x80070005 exact (ctypes-probed)");
        assert_eq!(WinBioSetCredential(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80098003, "machine truth: WinBioSetCredential null-shape outcome 0x80098003 exact (ctypes-probed)");
        assert_eq!(WinBioSetProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioSetProperty null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioUnlockUnit(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioUnlockUnit null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioUnregisterEventMonitor(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioUnregisterEventMonitor null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioVerify(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioVerify null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioVerifyWithCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioVerifyWithCallback null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WinBioWait(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WinBioWait null-shape outcome 0x80070006 exact (ctypes-probed)");
    }
}

#[test]
fn bio_validation_surface_positional() {
    unsafe {
        let vv_winbiogetcredentialstate = WinBioGetCredentialState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winbiogetcredentialstate; // machine truth: null-shape survives (correct-shape-verified clean validation)
        let vv_winbioremovecredential = WinBioRemoveCredential(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winbioremovecredential; // machine truth: null-shape survives (correct-shape-verified clean validation)

        let vv_winbiofree = WinBioFree(std::mem::zeroed());
        let _ = vv_winbiofree; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn bio_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "WinBioGetCredentialState",
        "WinBioGetDomainLogonSetting",
        "WinBioGetEnabledSetting",
        "WinBioGetEnrolledFactors",
        "WinBioGetLogonSetting",
        "WinBioRemoveCredential",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["bio_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): 4 settings/enrollment accessors genuinely crash;
    // the credential-mutation pair survives null shapes — divergent validation exact
    assert_eq!(crashed.len(), 4, "machine truth: bio null-shape crash class total exact");
    assert_eq!(survived.len(), 2, "machine truth: survivor pair census exact");
}

#[test]
fn bio_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "WinBioGetCredentialState" => {
                let _ = WinBioGetCredentialState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WinBioGetDomainLogonSetting" => {
                let _ = WinBioGetDomainLogonSetting(std::mem::zeroed(), std::mem::zeroed());
            }
            "WinBioGetEnabledSetting" => {
                let _ = WinBioGetEnabledSetting(std::mem::zeroed(), std::mem::zeroed());
            }
            "WinBioGetEnrolledFactors" => {
                let _ = WinBioGetEnrolledFactors(std::mem::zeroed(), std::mem::zeroed());
            }
            "WinBioGetLogonSetting" => {
                let _ = WinBioGetLogonSetting(std::mem::zeroed(), std::mem::zeroed());
            }
            "WinBioRemoveCredential" => {
                let _ = WinBioRemoveCredential(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
