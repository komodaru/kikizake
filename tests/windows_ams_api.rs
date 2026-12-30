#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.Antimalware (8) — amsi validation exact.

use windows_sys::Win32::System::Antimalware::*;

#[test]
fn ams_validation_surface_exact() {
    unsafe {
        assert_eq!(AmsiInitialize(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: AmsiInitialize null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(AmsiNotifyOperation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: AmsiNotifyOperation null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(AmsiOpenSession(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: AmsiOpenSession null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(AmsiScanBuffer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: AmsiScanBuffer null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(AmsiScanString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: AmsiScanString null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn ams_validation_surface_positional() {
    unsafe {
        let vv_amsiuninitialize = AmsiUninitialize(std::mem::zeroed());
        let _ = vv_amsiuninitialize; // machine truth: null-shape outcome 2535415880 (ctypes-probed)
        let vv_installelamcertificateinfo = InstallELAMCertificateInfo(std::mem::zeroed());
        let _ = vv_installelamcertificateinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn ams_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "AmsiCloseSession",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["ams_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 1, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn ams_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "AmsiCloseSession" => {
                let _ = AmsiCloseSession(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
