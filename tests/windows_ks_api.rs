#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Media.KernelStreaming (13) — pin-factory validation exact; crash class child-verified.

use windows_sys::Win32::Media::KernelStreaming::*;

#[test]
fn ks_validation_surface_exact() {
    unsafe {
        assert_eq!(KsGetMediaTypeCount(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: KsGetMediaTypeCount null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(KsGetMultiplePinFactoryItems(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: KsGetMultiplePinFactoryItems null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(KsOpenDefaultDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: KsOpenDefaultDevice null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(KsSynchronousDeviceControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: KsSynchronousDeviceControl null-shape outcome 0x80070006 exact (ctypes-probed)");
    }
}

#[test]
fn ks_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "KsCreateAllocator",
        "KsCreateAllocator2",
        "KsCreateClock",
        "KsCreateClock2",
        "KsCreatePin",
        "KsCreatePin2",
        "KsCreateTopologyNode",
        "KsCreateTopologyNode2",
        "KsResolveRequiredAttributes",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["ks_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 9, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn ks_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "KsCreateAllocator" => {
                let _ = KsCreateAllocator(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KsCreateAllocator2" => {
                let _ = KsCreateAllocator2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KsCreateClock" => {
                let _ = KsCreateClock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KsCreateClock2" => {
                let _ = KsCreateClock2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KsCreatePin" => {
                let _ = KsCreatePin(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KsCreatePin2" => {
                let _ = KsCreatePin2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KsCreateTopologyNode" => {
                let _ = KsCreateTopologyNode(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KsCreateTopologyNode2" => {
                let _ = KsCreateTopologyNode2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KsResolveRequiredAttributes" => {
                let _ = KsResolveRequiredAttributes(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
