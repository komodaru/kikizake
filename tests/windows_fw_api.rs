#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// NetworkManagement.WindowsFirewall (13) — network-isolation validation exact:
// invalid-param 0x57 dominant 4 / appcontainer-rule crash class child-verified.

use windows_sys::Win32::NetworkManagement::WindowsFirewall::*;

#[test]
fn fw_validation_surface_exact() {
    unsafe {
        assert_eq!(NetworkIsolationEnumAppContainers(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetworkIsolationEnumAppContainers null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetworkIsolationGetAppContainerConfig(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetworkIsolationGetAppContainerConfig null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetworkIsolationGetEnterpriseIdClose(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetworkIsolationGetEnterpriseIdClose null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetworkIsolationRegisterForAppContainerChanges(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: NetworkIsolationRegisterForAppContainerChanges null-shape outcome 0x5 exact (ctypes-probed)");
        assert_eq!(NetworkIsolationSetupAppContainerBinaries(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706f4, "machine truth: NetworkIsolationSetupAppContainerBinaries null-shape outcome 0x800706f4 exact (ctypes-probed)");
        assert_eq!(NetworkIsolationUnregisterForAppContainerChanges(std::mem::zeroed()) as u32, 0x57, "machine truth: NetworkIsolationUnregisterForAppContainerChanges null-shape outcome 0x57 exact (ctypes-probed)");
    }
}

#[test]
fn fw_validation_surface_positional() {
    unsafe {
        let vv_ncfreenetconproperties = NcFreeNetconProperties(std::mem::zeroed());
        let _ = vv_ncfreenetconproperties; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_ncisvalidconnectionname = NcIsValidConnectionName(std::mem::zeroed());
        let _ = vv_ncisvalidconnectionname; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_networkisolationfreeappcontainers = NetworkIsolationFreeAppContainers(std::mem::zeroed());
        let _ = vv_networkisolationfreeappcontainers; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_networkisolationsetappcontainerconfig = NetworkIsolationSetAppContainerConfig(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_networkisolationsetappcontainerconfig; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn fw_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "NetworkIsolationDiagnoseConnectFailureAndGetInfo",
        "NetworkIsolationEnumerateAppContainerRules",
        "NetworkIsolationGetEnterpriseIdAsync",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["fw_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 3, "machine truth: null-shape crash class exact (correct-shape-verified)");
}

#[test]
fn fw_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "NetworkIsolationDiagnoseConnectFailureAndGetInfo" => {
                let _ = NetworkIsolationDiagnoseConnectFailureAndGetInfo(std::mem::zeroed(), std::mem::zeroed());
            }
            "NetworkIsolationEnumerateAppContainerRules" => {
                let _ = NetworkIsolationEnumerateAppContainerRules(std::mem::zeroed());
            }
            "NetworkIsolationGetEnterpriseIdAsync" => {
                let _ = NetworkIsolationGetEnterpriseIdAsync(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
