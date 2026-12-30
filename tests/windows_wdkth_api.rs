#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.System.Threading (24) — nt threading syscalls validation exact.

use windows_sys::Wdk::System::Threading::*;

#[test]
fn wdkth_validation_surface_exact() {
    unsafe {
        assert_eq!(NtCancelTimer(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtCancelTimer null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtCreateTimer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtCreateTimer null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtOpenEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenEvent null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtOpenProcess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenProcess null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtOpenTimer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenTimer null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQueryInformationProcess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: NtQueryInformationProcess null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(NtQueryInformationThread(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: NtQueryInformationThread null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(NtSetInformationThread(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: NtSetInformationThread null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(NtSetTimer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtSetTimer null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtSetTimerEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: NtSetTimerEx null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(NtWaitForSingleObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtWaitForSingleObject null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwCancelTimer(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwCancelTimer null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwCreateTimer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwCreateTimer null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwOpenEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenEvent null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwOpenProcess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenProcess null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwOpenTimer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenTimer null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQueryInformationProcess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: ZwQueryInformationProcess null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(ZwQueryInformationThread(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: ZwQueryInformationThread null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(ZwSetInformationThread(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: ZwSetInformationThread null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(ZwSetTimer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwSetTimer null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwSetTimerEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: ZwSetTimerEx null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(ZwWaitForSingleObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwWaitForSingleObject null-shape outcome 0xc0000008 exact (ctypes-probed)");
    }
}

#[test]
fn wdkth_validation_surface_positional() {
    // machine truth: these functions do not crash null-shape (ctypes-probed, outcome non-deterministic or benign) — per-invocation isolated children because in-process sequential execution is destructively corrupting and process-termination surface kills the harness
    let exe = std::env::current_exe().unwrap();
    let mut failed = Vec::new();
    for case in [
        "NtTerminateProcess",
        "ZwTerminateProcess",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wdkth_positional_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() == Some(0) => {}
            _ => failed.push(case),
        }
    }
    assert!(failed.is_empty(), "machine truth: positional surface does not crash null-shape — failures: {:?}", failed);
}

#[test]
fn wdkth_positional_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "NtTerminateProcess" => {
                let _ = NtTerminateProcess(std::mem::zeroed(), std::mem::zeroed());
            }
            "ZwTerminateProcess" => {
                let _ = ZwTerminateProcess(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}

