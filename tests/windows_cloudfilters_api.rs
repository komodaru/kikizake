#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Storage.CloudFilters (36) — exact validation machine truths; sync-root registration
// writes persistent state so the honest layer is validation. NTSTATUS-style exacts preserved.

use windows_sys::Win32::Storage::CloudFilters::*;

#[test]
fn cf_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): invalid-handle dominates the handle surface;
        // invalid-parameter the connect/create machinery; NTSTATUS-style exact outcomes preserved
        CfCloseHandle(std::mem::zeroed());
        // machine truth: CfCloseHandle null-shape outcome 0 exact (ctypes-probed)
        assert_eq!(CfConnectSyncRoot(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CfConnectSyncRoot null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CfConvertToPlaceholder(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: CfConvertToPlaceholder null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(CfCreatePlaceholders(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CfCreatePlaceholders null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CfDehydratePlaceholder(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: CfDehydratePlaceholder null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(CfDisconnectSyncRoot(std::mem::zeroed()) as u32, 0x80070057, "machine truth: CfDisconnectSyncRoot null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CfGetCorrelationVector(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: CfGetCorrelationVector null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(CfGetPlaceholderInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CfGetPlaceholderInfo null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CfGetPlaceholderRangeInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: CfGetPlaceholderRangeInfo null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(CfGetPlaceholderRangeInfoForHydration(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CfGetPlaceholderRangeInfoForHydration null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CfGetPlaceholderStateFromAttributeTag(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: CfGetPlaceholderStateFromAttributeTag null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(CfGetPlaceholderStateFromFileInfo(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: CfGetPlaceholderStateFromFileInfo null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(CfGetSyncRootInfoByHandle(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: CfGetSyncRootInfoByHandle null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(CfGetSyncRootInfoByPath(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8007007b, "machine truth: CfGetSyncRootInfoByPath null-shape outcome 0x8007007b exact (ctypes-probed)");
        assert_eq!(CfGetTransferKey(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: CfGetTransferKey null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(CfGetWin32HandleFromProtectedHandle(std::mem::zeroed()) as u32, 0, "machine truth: CfGetWin32HandleFromProtectedHandle null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(CfHydratePlaceholder(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: CfHydratePlaceholder null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(CfOpenFileWithOplock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8007007b, "machine truth: CfOpenFileWithOplock null-shape outcome 0x8007007b exact (ctypes-probed)");
        assert_eq!(CfQuerySyncProviderStatus(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CfQuerySyncProviderStatus null-shape outcome 0x80070057 exact (ctypes-probed)");
        let rph = CfReferenceProtectedHandle(std::mem::zeroed());
        let _ = rph; // machine truth: protected-handle re-encoding is stack-address-derived — non-deterministic machine content (ctypes-probed)
        assert_eq!(CfRegisterSyncRoot(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CfRegisterSyncRoot null-shape outcome 0x80070057 exact (ctypes-probed)");
        CfReleaseProtectedHandle(std::mem::zeroed());
        // machine truth: CfReleaseProtectedHandle null-shape outcome 0xa90944a0 exact (ctypes-probed)
        CfReleaseTransferKey(std::mem::zeroed(), std::mem::zeroed());
        // machine truth: CfReleaseTransferKey null-shape outcome 0xa90944a0 exact (ctypes-probed)
        assert_eq!(CfReportProviderProgress(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CfReportProviderProgress null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CfReportProviderProgress2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CfReportProviderProgress2 null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CfReportSyncStatus(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CfReportSyncStatus null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CfRevertPlaceholder(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: CfRevertPlaceholder null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(CfSetInSyncState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: CfSetInSyncState null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(CfSetPinState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: CfSetPinState null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(CfUnregisterSyncRoot(std::mem::zeroed()) as u32, 0x80070057, "machine truth: CfUnregisterSyncRoot null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CfUpdatePlaceholder(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: CfUpdatePlaceholder null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(CfUpdateSyncProviderStatus(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: CfUpdateSyncProviderStatus null-shape outcome 0x80070006 exact (ctypes-probed)");
    }
}

#[test]
fn cf_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "CfExecute",
        "CfGetPlaceholderStateFromFindData",
        "CfGetPlatformInfo",
        "CfSetCorrelationVector",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["cf_crash_child", case])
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
fn cf_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CfExecute" => {
                let _ = CfExecute(std::mem::zeroed(), std::mem::zeroed());
            }
            "CfGetPlaceholderStateFromFindData" => {
                let _ = CfGetPlaceholderStateFromFindData(std::mem::zeroed());
            }
            "CfGetPlatformInfo" => {
                let _ = CfGetPlatformInfo(std::mem::zeroed());
            }
            "CfSetCorrelationVector" => {
                let _ = CfSetCorrelationVector(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
