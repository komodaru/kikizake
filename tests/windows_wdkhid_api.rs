#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.Devices.HumanInterfaceDevice (5) — vhf.sys loads full-path crash class.

use windows_sys::Wdk::Devices::HumanInterfaceDevice::*;

#[test]
fn wdkhid_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "VhfAsyncOperationComplete",
        "VhfCreate",
        "VhfDelete",
        "VhfReadReportSubmit",
        "VhfStart",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wdkhid_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 5, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn wdkhid_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "VhfAsyncOperationComplete" => {
                let _ = VhfAsyncOperationComplete(std::mem::zeroed(), std::mem::zeroed());
            }
            "VhfCreate" => {
                let _ = VhfCreate(std::mem::zeroed(), std::mem::zeroed());
            }
            "VhfDelete" => {
                let _ = VhfDelete(std::mem::zeroed(), std::mem::zeroed());
            }
            "VhfReadReportSubmit" => {
                let _ = VhfReadReportSubmit(std::mem::zeroed(), std::mem::zeroed());
            }
            "VhfStart" => {
                let _ = VhfStart(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
