#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.Diagnostics.Debug.Extensions (5).

use windows_sys::Win32::System::Diagnostics::Debug::Extensions::*;

#[test]
fn dbgext_validation_surface_exact() {
    unsafe {
        assert_eq!(DebugConnect(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8007053d, "machine truth: DebugConnect null-shape outcome 0x8007053d exact (ctypes-probed)");
        assert_eq!(DebugConnectWide(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8007053d, "machine truth: DebugConnectWide null-shape outcome 0x8007053d exact (ctypes-probed)");
    }
}

#[test]
fn dbgext_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "CreateDataModelManager",
        "DebugCreate",
        "DebugCreateEx",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["dbgext_shape_child", case])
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
fn dbgext_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CreateDataModelManager" => {
                let _ = CreateDataModelManager(std::mem::zeroed(), std::mem::zeroed());
            }
            "DebugCreate" => {
                let _ = DebugCreate(std::mem::zeroed(), std::mem::zeroed());
            }
            "DebugCreateEx" => {
                let _ = DebugCreateEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
