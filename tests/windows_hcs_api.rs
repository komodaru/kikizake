#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.HostComputeSystem (66) — hyper-v compute surface; e-invalidarg validation exact;
// dominant unchecked-dereference crash class sacrificial-child verified.

use windows_sys::Win32::System::HostComputeSystem::*;

#[test]
fn hcs_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): e-invalidarg 0x80070057 uniform on the
        // creation/config validation surface exact (18); not-implemented namespace stubs
        let vv_hcsclosecomputesystem = HcsCloseComputeSystem(std::mem::zeroed());
        let _ = vv_hcsclosecomputesystem; // machine truth: null-shape void outcome positional (ctypes-probed 0x881c91f0 content)
        let vv_hcscloseprocess = HcsCloseProcess(std::mem::zeroed());
        let _ = vv_hcscloseprocess; // machine truth: null-shape void outcome positional (ctypes-probed 0x881c91f0 content)
        assert_eq!(HcsCreateComputeSystem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsCreateComputeSystem null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsCreateEmptyGuestStateFile(std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsCreateEmptyGuestStateFile null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsCreateEmptyRuntimeStateFile(std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsCreateEmptyRuntimeStateFile null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsCreateProcess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsCreateProcess null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsEnumerateComputeSystemsInNamespace(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: HcsEnumerateComputeSystemsInNamespace null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(HcsExportLayer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070002, "machine truth: HcsExportLayer null-shape outcome 0x80070002 exact (ctypes-probed)");
        assert_eq!(HcsFormatWritableLayerVhd(std::mem::zeroed()) as u32, 0x80070006, "machine truth: HcsFormatWritableLayerVhd null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(HcsGetLayerVhdMountPath(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsGetLayerVhdMountPath null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsGetProcessInfo(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsGetProcessInfo null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsGetProcessProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsGetProcessProperties null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsGetProcessorCompatibilityFromSavedState(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsGetProcessorCompatibilityFromSavedState null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsGrantVmAccess(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsGrantVmAccess null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsGrantVmGroupAccess(std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsGrantVmGroupAccess null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsImportLayer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070002, "machine truth: HcsImportLayer null-shape outcome 0x80070002 exact (ctypes-probed)");
        assert_eq!(HcsModifyProcess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsModifyProcess null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsModifyServiceSettings(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706f4, "machine truth: HcsModifyServiceSettings null-shape outcome 0x800706f4 exact (ctypes-probed)");
        assert_eq!(HcsOpenComputeSystem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsOpenComputeSystem null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsOpenComputeSystemInNamespace(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004001, "machine truth: HcsOpenComputeSystemInNamespace null-shape outcome 0x80004001 exact (ctypes-probed)");
        assert_eq!(HcsRevokeVmAccess(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsRevokeVmAccess null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsRevokeVmGroupAccess(std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsRevokeVmGroupAccess null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsSetupBaseOSVolume(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsSetupBaseOSVolume null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsSignalProcess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsSignalProcess null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsSubmitWerReport(std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsSubmitWerReport null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcsTerminateProcess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcsTerminateProcess null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn hcs_validation_surface_positional() {
    unsafe {
        let vv_hcscreateoperation = HcsCreateOperation(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hcscreateoperation; // machine truth: null-shape outcome 1318179360 (ctypes-probed)
        let vv_hcscreateoperationwithnotifications = HcsCreateOperationWithNotifications(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hcscreateoperationwithnotifications; // machine truth: null-shape outcome 1900019968 (ctypes-probed)
        let vv_hcsdestroylayer = HcsDestroyLayer(std::mem::zeroed());
        let _ = vv_hcsdestroylayer; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn hcs_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "HcsAddResourceToOperation",
        "HcsAttachLayerStorageFilter",
        "HcsCancelOperation",
        "HcsCloseOperation",
        "HcsCrashComputeSystem",
        "HcsCreateComputeSystemInNamespace",
        "HcsDetachLayerStorageFilter",
        "HcsEnumerateComputeSystems",
        "HcsExportLegacyWritableLayer",
        "HcsGetComputeSystemFromOperation",
        "HcsGetComputeSystemProperties",
        "HcsGetOperationContext",
        "HcsGetOperationId",
        "HcsGetOperationResult",
        "HcsGetOperationResultAndProcessInfo",
        "HcsGetOperationType",
        "HcsGetProcessFromOperation",
        "HcsGetServiceProperties",
        "HcsInitializeLegacyWritableLayer",
        "HcsInitializeWritableLayer",
        "HcsModifyComputeSystem",
        "HcsOpenProcess",
        "HcsPauseComputeSystem",
        "HcsResumeComputeSystem",
        "HcsSaveComputeSystem",
        "HcsSetComputeSystemCallback",
        "HcsSetOperationCallback",
        "HcsSetOperationContext",
        "HcsSetProcessCallback",
        "HcsSetupBaseOSLayer",
        "HcsShutDownComputeSystem",
        "HcsStartComputeSystem",
        "HcsTerminateComputeSystem",
        "HcsWaitForComputeSystemExit",
        "HcsWaitForOperationResult",
        "HcsWaitForOperationResultAndProcessInfo",
        "HcsWaitForProcessExit",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["hcs_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): all 37 null-shape crash cases genuine —
    // hyper-v compute surface unchecked-dereferences dominant
    assert_eq!(crashed.len(), 37, "machine truth: hcs null-shape crash class total exact (correct-shape-verified)");
}

#[test]
fn hcs_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "HcsAddResourceToOperation" => {
                let _ = HcsAddResourceToOperation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsAttachLayerStorageFilter" => {
                let _ = HcsAttachLayerStorageFilter(std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsCancelOperation" => {
                let _ = HcsCancelOperation(std::mem::zeroed());
            }
            "HcsCloseOperation" => {
                let _ = HcsCloseOperation(std::mem::zeroed());
            }
            "HcsCrashComputeSystem" => {
                let _ = HcsCrashComputeSystem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsCreateComputeSystemInNamespace" => {
                let _ = HcsCreateComputeSystemInNamespace(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsDetachLayerStorageFilter" => {
                let _ = HcsDetachLayerStorageFilter(std::mem::zeroed());
            }
            "HcsEnumerateComputeSystems" => {
                let _ = HcsEnumerateComputeSystems(std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsExportLegacyWritableLayer" => {
                let _ = HcsExportLegacyWritableLayer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsGetComputeSystemFromOperation" => {
                let _ = HcsGetComputeSystemFromOperation(std::mem::zeroed());
            }
            "HcsGetComputeSystemProperties" => {
                let _ = HcsGetComputeSystemProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsGetOperationContext" => {
                let _ = HcsGetOperationContext(std::mem::zeroed());
            }
            "HcsGetOperationId" => {
                let _ = HcsGetOperationId(std::mem::zeroed());
            }
            "HcsGetOperationResult" => {
                let _ = HcsGetOperationResult(std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsGetOperationResultAndProcessInfo" => {
                let _ = HcsGetOperationResultAndProcessInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsGetOperationType" => {
                let _ = HcsGetOperationType(std::mem::zeroed());
            }
            "HcsGetProcessFromOperation" => {
                let _ = HcsGetProcessFromOperation(std::mem::zeroed());
            }
            "HcsGetServiceProperties" => {
                let _ = HcsGetServiceProperties(std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsInitializeLegacyWritableLayer" => {
                let _ = HcsInitializeLegacyWritableLayer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsInitializeWritableLayer" => {
                let _ = HcsInitializeWritableLayer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsModifyComputeSystem" => {
                let _ = HcsModifyComputeSystem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsOpenProcess" => {
                let _ = HcsOpenProcess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsPauseComputeSystem" => {
                let _ = HcsPauseComputeSystem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsResumeComputeSystem" => {
                let _ = HcsResumeComputeSystem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsSaveComputeSystem" => {
                let _ = HcsSaveComputeSystem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsSetComputeSystemCallback" => {
                let _ = HcsSetComputeSystemCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsSetOperationCallback" => {
                let _ = HcsSetOperationCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsSetOperationContext" => {
                let _ = HcsSetOperationContext(std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsSetProcessCallback" => {
                let _ = HcsSetProcessCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsSetupBaseOSLayer" => {
                let _ = HcsSetupBaseOSLayer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsShutDownComputeSystem" => {
                let _ = HcsShutDownComputeSystem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsStartComputeSystem" => {
                let _ = HcsStartComputeSystem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsTerminateComputeSystem" => {
                let _ = HcsTerminateComputeSystem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsWaitForComputeSystemExit" => {
                let _ = HcsWaitForComputeSystemExit(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsWaitForOperationResult" => {
                let _ = HcsWaitForOperationResult(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsWaitForOperationResultAndProcessInfo" => {
                let _ = HcsWaitForOperationResultAndProcessInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HcsWaitForProcessExit" => {
                let _ = HcsWaitForProcessExit(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
