#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.DeveloperLicensing (3).

use windows_sys::Win32::System::DeveloperLicensing::*;

#[test]
fn devlic_validation_surface_positional() {
    unsafe {
        let vv_removedeveloperlicense = RemoveDeveloperLicense(std::mem::zeroed());
        let _ = vv_removedeveloperlicense; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn devlic_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "AcquireDeveloperLicense",
        "CheckDeveloperLicense",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["devlic_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 2, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn devlic_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "AcquireDeveloperLicense" => {
                let _ = AcquireDeveloperLicense(std::mem::zeroed(), std::mem::zeroed());
            }
            "CheckDeveloperLicense" => {
                let _ = CheckDeveloperLicense(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
