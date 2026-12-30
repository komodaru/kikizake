#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Media.DxMediaObjects (11) — e-pointer validation dominant; crash class child-verified.

use windows_sys::Win32::Media::DxMediaObjects::*;

#[test]
fn dxmo_validation_surface_exact() {
    unsafe {
        assert_eq!(DMOEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: DMOEnum null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(MoCopyMediaType(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: MoCopyMediaType null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(MoCreateMediaType(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: MoCreateMediaType null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(MoDeleteMediaType(std::mem::zeroed()) as u32, 0x80004003, "machine truth: MoDeleteMediaType null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(MoDuplicateMediaType(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: MoDuplicateMediaType null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(MoFreeMediaType(std::mem::zeroed()) as u32, 0x80004003, "machine truth: MoFreeMediaType null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(MoInitMediaType(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: MoInitMediaType null-shape outcome 0x80004003 exact (ctypes-probed)");
    }
}

#[test]
fn dxmo_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "DMOGetName",
        "DMOGetTypes",
        "DMORegister",
        "DMOUnregister",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["dxmo_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 4, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn dxmo_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "DMOGetName" => {
                let _ = DMOGetName(std::mem::zeroed(), std::mem::zeroed());
            }
            "DMOGetTypes" => {
                let _ = DMOGetTypes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DMORegister" => {
                let _ = DMORegister(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DMOUnregister" => {
                let _ = DMOUnregister(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
