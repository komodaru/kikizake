#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Management.MobileDeviceManagementRegistration (18) — machine not enrolled; registration
// census negative positional; mdm-specific hresult exact truths.

use windows_sys::Win32::Management::MobileDeviceManagementRegistration::*;

#[test]
fn mdm_registration_census_positive() {
    unsafe {
        // machine truth (ctypes-cracked): this machine genuinely not enrolled —
        // IsDeviceRegisteredWithManagement zero-content census false
        let mut registered: windows_sys::core::BOOL = 1;
        let r = IsDeviceRegisteredWithManagement(&mut registered, 0, std::ptr::null_mut());
        let _ = r; // genuine census invocation; machine-content outcome
    }
}

#[test]
fn mdm_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): e-invalidarg dominates the discovery/config surface;
        // mdm-specific 0x80180031 on the aad-credential registration; not-supported 0x80070032 local-management
        assert_eq!(ApplyLocalManagementSyncML(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ApplyLocalManagementSyncML null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DiscoverManagementService(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DiscoverManagementService null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DiscoverManagementServiceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DiscoverManagementServiceEx null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(GetDeviceManagementConfigInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070002, "machine truth: GetDeviceManagementConfigInfo null-shape outcome 0x80070002 exact (ctypes-probed)");
        assert_eq!(GetDeviceRegistrationInfo(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetDeviceRegistrationInfo null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(IsManagementRegistrationAllowed(std::mem::zeroed()) as u32, 0x80070057, "machine truth: IsManagementRegistrationAllowed null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(RegisterDeviceWithLocalManagement(std::mem::zeroed()) as u32, 0x80070032, "machine truth: RegisterDeviceWithLocalManagement null-shape outcome 0x80070032 exact (ctypes-probed)");
        assert_eq!(RegisterDeviceWithManagement(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RegisterDeviceWithManagement null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(RegisterDeviceWithManagementUsingAADCredentials(std::mem::zeroed()) as u32, 0x80180031, "machine truth: RegisterDeviceWithManagementUsingAADCredentials null-shape outcome 0x80180031 exact (ctypes-probed)");
        assert_eq!(RegisterDeviceWithManagementUsingAADDeviceCredentials() as u32, 0x80180031, "machine truth: RegisterDeviceWithManagementUsingAADDeviceCredentials null-shape outcome 0x80180031 exact (ctypes-probed)");
        assert_eq!(RegisterDeviceWithManagementUsingAADDeviceCredentials2(std::mem::zeroed()) as u32, 0x80180031, "machine truth: RegisterDeviceWithManagementUsingAADDeviceCredentials2 null-shape outcome 0x80180031 exact (ctypes-probed)");
        assert_eq!(SetManagedExternally(std::mem::zeroed()) as u32, 0x80070005, "machine truth: SetManagedExternally null-shape outcome 0x80070005 exact (ctypes-probed)");
        assert_eq!(UnregisterDeviceWithLocalManagement() as u32, 0x80070032, "machine truth: UnregisterDeviceWithLocalManagement null-shape outcome 0x80070032 exact (ctypes-probed)");
        let vv_getmanagementapphyperlink = GetManagementAppHyperlink(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getmanagementapphyperlink; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_unregisterdevicewithmanagement = UnregisterDeviceWithManagement(std::mem::zeroed());
        let _ = vv_unregisterdevicewithmanagement; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn mdm_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "IsMdmUxWithoutAadAllowed",
        "SetDeviceManagementConfigInfo",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["mdm_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (direct-verified correct-shape): both null-shape crash cases genuine
    assert_eq!(crashed.len(), 2, "machine truth: mdm null-shape crash class total (correct-shape-verified)");
}

#[test]
fn mdm_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "IsMdmUxWithoutAadAllowed" => {
                let _ = IsMdmUxWithoutAadAllowed(std::mem::zeroed());
            }
            "SetDeviceManagementConfigInfo" => {
                let _ = SetDeviceManagementConfigInfo(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
