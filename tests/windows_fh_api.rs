#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Storage.FileHistory (7).

use windows_sys::Win32::Storage::FileHistory::*;

#[test]
fn fh_validation_surface_exact() {
    unsafe {
        assert_eq!(FhServiceBlockBackup(std::mem::zeroed()) as u32, 0x80070057, "machine truth: FhServiceBlockBackup null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(FhServiceClosePipe(std::mem::zeroed()) as u32, 0x80070057, "machine truth: FhServiceClosePipe null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(FhServiceReloadConfiguration(std::mem::zeroed()) as u32, 0x80070057, "machine truth: FhServiceReloadConfiguration null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(FhServiceStartBackup(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: FhServiceStartBackup null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(FhServiceStopBackup(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: FhServiceStopBackup null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(FhServiceUnblockBackup(std::mem::zeroed()) as u32, 0x80070057, "machine truth: FhServiceUnblockBackup null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn fh_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "FhServiceOpenPipe",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["fh_shape_child", case])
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
fn fh_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "FhServiceOpenPipe" => {
                let _ = FhServiceOpenPipe(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
