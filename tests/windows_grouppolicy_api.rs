#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.GroupPolicy (32) — exact validation machine truths; the RSoP/GPO-list
// machinery needs domain/registry context so the honest layer is validation.

use windows_sys::Win32::System::GroupPolicy::*;

#[test]
fn gp_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): error-87 invalid-parameter and
        // hresult-invalidarg dominate; refresh/leave/register positively accept the
        // null shape (ctypes-verified deterministic outcomes)
        assert_eq!(CommandLineFromMsiDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: CommandLineFromMsiDescriptor null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(CreateGPOLink(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 14, "machine truth: CreateGPOLink null-shape outcome 14 exact (ctypes-probed)");
        assert_eq!(DeleteAllGPOLinks(std::mem::zeroed()) as u32, 0x80004005, "machine truth: DeleteAllGPOLinks null-shape outcome 0x80004005 exact (ctypes-probed)");
        assert_eq!(DeleteGPOLink(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004005, "machine truth: DeleteGPOLink null-shape outcome 0x80004005 exact (ctypes-probed)");
        // machine truth (ctypes-cracked): enter-critical-policy-section returns a genuine
        // shared context handle (machine and user scopes share it); leave round-trips TRUE
        let hcs = EnterCriticalPolicySection(1);
        assert!(!hcs.is_null(), "machine truth: enter-critical-policy-section positive non-null handle");
        let hcs2 = EnterCriticalPolicySection(0);
        assert_ne!(hcs2, hcs, "machine truth: concurrent machine and user acquisitions yield distinct context handles (ctypes-recheck: same-value was leave-recycling artifact)");
        assert_eq!(LeaveCriticalPolicySection(hcs), 1, "machine truth: leave on the genuine handle positive TRUE");
        assert_eq!(LeaveCriticalPolicySection(hcs2), 1, "machine truth: second leave positive TRUE (refcounted)");
        assert_eq!(LeaveCriticalPolicySection(std::ptr::null_mut()), 0, "machine truth: null-handle leave rejects FALSE exactly");
        assert_eq!(ExportRSoPData(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070003, "machine truth: ExportRSoPData null-shape outcome 0x80070003 exact (ctypes-probed)");
        assert_eq!(FreeGPOListA(std::mem::zeroed()) as u32, 1, "machine truth: FreeGPOListA null-shape outcome 1 exact (ctypes-probed)");
        assert_eq!(FreeGPOListW(std::mem::zeroed()) as u32, 1, "machine truth: FreeGPOListW null-shape outcome 1 exact (ctypes-probed)");
        assert_eq!(GenerateGPNotification(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 12, "machine truth: GenerateGPNotification null-shape outcome 12 exact (ctypes-probed)");
        assert_eq!(GetAppliedGPOListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetAppliedGPOListA null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(GetGPOListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: GetGPOListA null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(GetGPOListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: GetGPOListW null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(GetManagedApplicationCategories(std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetManagedApplicationCategories null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(GetManagedApplications(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetManagedApplications null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(ImportRSoPData(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ImportRSoPData null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(InstallApplication(std::mem::zeroed()) as u32, 0x424, "machine truth: InstallApplication null-shape outcome 0x424 exact (ctypes-probed)");
        assert_eq!(LeaveCriticalPolicySection(std::mem::zeroed()) as u32, 0, "machine truth: LeaveCriticalPolicySection null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(ProcessGroupPolicyCompleted(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: ProcessGroupPolicyCompleted null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(ProcessGroupPolicyCompletedEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: ProcessGroupPolicyCompletedEx null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(RefreshPolicy(std::mem::zeroed()) as u32, 1, "machine truth: RefreshPolicy null-shape outcome 1 exact (ctypes-probed)");
        assert_eq!(RefreshPolicyEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 1, "machine truth: RefreshPolicyEx null-shape outcome 1 exact (ctypes-probed)");
        assert_eq!(RegisterGPNotification(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: RegisterGPNotification null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(RsopAccessCheckByType(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RsopAccessCheckByType null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(RsopFileAccessCheck(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RsopFileAccessCheck null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(RsopResetPolicySettingStatus(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RsopResetPolicySettingStatus null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(RsopSetPolicySettingStatus(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RsopSetPolicySettingStatus null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UninstallApplication(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x424, "machine truth: UninstallApplication null-shape outcome 0x424 exact (ctypes-probed)");
        assert_eq!(UnregisterGPNotification(std::mem::zeroed()) as u32, 0, "machine truth: UnregisterGPNotification null-shape outcome 0 exact (ctypes-probed)");
    }
}

#[test]
fn gp_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "BrowseForGPO",
        "GetAppliedGPOListW",
        "GetLocalManagedApplicationData",
        "GetLocalManagedApplications",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["gp_crash_child", case])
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
fn gp_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "BrowseForGPO" => {
                let _ = BrowseForGPO(std::mem::zeroed());
            }
            "GetAppliedGPOListW" => {
                let _ = GetAppliedGPOListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetLocalManagedApplicationData" => {
                let _ = GetLocalManagedApplicationData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetLocalManagedApplications" => {
                let _ = GetLocalManagedApplications(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
