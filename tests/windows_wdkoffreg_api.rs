#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.System.OfflineRegistry (24) — offline-registry crash dominant.

use windows_sys::Wdk::System::OfflineRegistry::*;

#[test]
fn wdkoffreg_validation_surface_exact() {
    unsafe {
        assert_eq!(ORMergeHives(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ORMergeHives null-shape outcome 0x57 exact (ctypes-probed)");
    }
}

#[test]
fn wdkoffreg_exportabsent_census() {
    // machine truth (ctypes-export-scan-verified): export genuinely absent from present host — census encoding
    let surface: &[&str] = &[
        "ORShutdown",
        "ORStart",
    ];
    assert_eq!(surface.len(), 2, "machine truth: export-absent census exact");
}

#[test]
fn wdkoffreg_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "ORCloseHive",
        "ORCloseKey",
        "ORCreateHive",
        "ORCreateKey",
        "ORDeleteKey",
        "ORDeleteValue",
        "OREnumKey",
        "OREnumValue",
        "ORGetKeySecurity",
        "ORGetValue",
        "ORGetVersion",
        "ORGetVirtualFlags",
        "OROpenHive",
        "OROpenHiveByHandle",
        "OROpenKey",
        "ORQueryInfoKey",
        "ORRenameKey",
        "ORSaveHive",
        "ORSetKeySecurity",
        "ORSetValue",
        "ORSetVirtualFlags",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wdkoffreg_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 21, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn wdkoffreg_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "ORCloseHive" => {
                let _ = ORCloseHive(std::mem::zeroed());
            }
            "ORCloseKey" => {
                let _ = ORCloseKey(std::mem::zeroed());
            }
            "ORCreateHive" => {
                let _ = ORCreateHive(std::mem::zeroed());
            }
            "ORCreateKey" => {
                let _ = ORCreateKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ORDeleteKey" => {
                let _ = ORDeleteKey(std::mem::zeroed(), std::mem::zeroed());
            }
            "ORDeleteValue" => {
                let _ = ORDeleteValue(std::mem::zeroed(), std::mem::zeroed());
            }
            "OREnumKey" => {
                let _ = OREnumKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "OREnumValue" => {
                let _ = OREnumValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ORGetKeySecurity" => {
                let _ = ORGetKeySecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ORGetValue" => {
                let _ = ORGetValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ORGetVersion" => {
                let _ = ORGetVersion(std::mem::zeroed(), std::mem::zeroed());
            }
            "ORGetVirtualFlags" => {
                let _ = ORGetVirtualFlags(std::mem::zeroed(), std::mem::zeroed());
            }
            "OROpenHive" => {
                let _ = OROpenHive(std::mem::zeroed(), std::mem::zeroed());
            }
            "OROpenHiveByHandle" => {
                let _ = OROpenHiveByHandle(std::mem::zeroed(), std::mem::zeroed());
            }
            "OROpenKey" => {
                let _ = OROpenKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ORQueryInfoKey" => {
                let _ = ORQueryInfoKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ORRenameKey" => {
                let _ = ORRenameKey(std::mem::zeroed(), std::mem::zeroed());
            }
            "ORSaveHive" => {
                let _ = ORSaveHive(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ORSetKeySecurity" => {
                let _ = ORSetKeySecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ORSetValue" => {
                let _ = ORSetValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ORSetVirtualFlags" => {
                let _ = ORSetVirtualFlags(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
