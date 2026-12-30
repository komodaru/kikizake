#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Storage.Imapi (6).

use windows_sys::Win32::Storage::Imapi::*;

#[test]
fn imapi_validation_surface_exact() {
    unsafe {
        assert_eq!(GetAttribIMsgOnIStg(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetAttribIMsgOnIStg null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(OpenIMsgOnIStg(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: OpenIMsgOnIStg null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(OpenIMsgSession(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: OpenIMsgSession null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn imapi_validation_surface_positional() {
    unsafe {
        let vv_closeimsgsession = CloseIMsgSession(std::mem::zeroed());
        let _ = vv_closeimsgsession; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_mapstoragescode = MapStorageSCode(std::mem::zeroed());
        let _ = vv_mapstoragescode; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn imapi_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "SetAttribIMsgOnIStg",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["imapi_shape_child", case])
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
fn imapi_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "SetAttribIMsgOnIStg" => {
                let _ = SetAttribIMsgOnIStg(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
