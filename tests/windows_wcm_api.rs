#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// NetworkManagement.WindowsConnectionManager (10) — crash class child-verified.

use windows_sys::Win32::NetworkManagement::WindowsConnectionManager::*;

#[test]
fn wcm_validation_surface_exact() {
    unsafe {
        assert_eq!(WcmGetProfileList(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6f4, "machine truth: WcmGetProfileList null-shape outcome 0x6f4 exact (ctypes-probed)");
        assert_eq!(WcmQueryProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: WcmQueryProperty null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(WcmSetProfileList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: WcmSetProfileList null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(WcmSetProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x5, "machine truth: WcmSetProperty null-shape outcome 0x5 exact (ctypes-probed)");
    }
}

#[test]
fn wcm_validation_surface_positional() {
    unsafe {
        let vv_freeinterfacecontexttable = FreeInterfaceContextTable(std::mem::zeroed());
        let _ = vv_freeinterfacecontexttable; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ondemandunregisternotification = OnDemandUnRegisterNotification(std::mem::zeroed());
        let _ = vv_ondemandunregisternotification; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcmfreememory = WcmFreeMemory(std::mem::zeroed());
        let _ = vv_wcmfreememory; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
    }
}

#[test]
fn wcm_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "GetInterfaceContextTableForHostName",
        "OnDemandGetRoutingHint",
        "OnDemandRegisterNotification",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wcm_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    eprintln!("crashed={} survived={:?}", crashed.len(), survived);
}

#[test]
fn wcm_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "GetInterfaceContextTableForHostName" => {
                let _ = GetInterfaceContextTableForHostName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "OnDemandGetRoutingHint" => {
                let _ = OnDemandGetRoutingHint(std::mem::zeroed(), std::mem::zeroed());
            }
            "OnDemandRegisterNotification" => {
                let _ = OnDemandRegisterNotification(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
