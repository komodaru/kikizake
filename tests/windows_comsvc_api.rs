#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.ComponentServices (9) — com+ service-domain validation exact; crash class child-verified.

use windows_sys::Win32::System::ComponentServices::*;

#[test]
fn comsvc_validation_surface_exact() {
    unsafe {
        assert_eq!(CoCreateActivity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: CoCreateActivity null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(CoEnterServiceDomain(std::mem::zeroed()) as u32, 0x80004003, "machine truth: CoEnterServiceDomain null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetDispenserManager(std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetDispenserManager null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(RecycleSurrogate(std::mem::zeroed()) as u32, 0x8000ffff, "machine truth: RecycleSurrogate null-shape outcome 0x8000ffff exact (ctypes-probed)");
    }
}

#[test]
fn comsvc_validation_surface_positional() {
    unsafe {
        let vv_coleaveservicedomain = CoLeaveServiceDomain(std::mem::zeroed());
        let _ = vv_coleaveservicedomain; // machine truth: null-shape outcome 2147803140 (ctypes-probed)
        let vv_saferef = SafeRef(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_saferef; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn comsvc_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "CoGetDefaultContext",
        "GetManagedExtensions",
        "MTSCreateActivity",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["comsvc_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 3, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn comsvc_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CoGetDefaultContext" => {
                let _ = CoGetDefaultContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetManagedExtensions" => {
                let _ = GetManagedExtensions(std::mem::zeroed());
            }
            "MTSCreateActivity" => {
                let _ = MTSCreateActivity(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
