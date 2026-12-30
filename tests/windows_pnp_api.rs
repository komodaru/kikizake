#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Devices.Enumeration.Pnp (9) — software-device surface crash dominant child-verified.

use windows_sys::Win32::Devices::Enumeration::Pnp::*;

#[test]
fn pnp_validation_surface_positional() {
    unsafe {
        let vv_swmemfree = SwMemFree(std::mem::zeroed());
        let _ = vv_swmemfree; // machine truth: null-shape outcome 1 (ctypes-probed)
    }
}

#[test]
fn pnp_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "SwDeviceClose",
        "SwDeviceCreate",
        "SwDeviceGetLifetime",
        "SwDeviceInterfacePropertySet",
        "SwDeviceInterfaceRegister",
        "SwDeviceInterfaceSetState",
        "SwDevicePropertySet",
        "SwDeviceSetLifetime",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["pnp_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 8, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn pnp_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "SwDeviceClose" => {
                let _ = SwDeviceClose(std::mem::zeroed());
            }
            "SwDeviceCreate" => {
                let _ = SwDeviceCreate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SwDeviceGetLifetime" => {
                let _ = SwDeviceGetLifetime(std::mem::zeroed(), std::mem::zeroed());
            }
            "SwDeviceInterfacePropertySet" => {
                let _ = SwDeviceInterfacePropertySet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SwDeviceInterfaceRegister" => {
                let _ = SwDeviceInterfaceRegister(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SwDeviceInterfaceSetState" => {
                let _ = SwDeviceInterfaceSetState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SwDevicePropertySet" => {
                let _ = SwDevicePropertySet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SwDeviceSetLifetime" => {
                let _ = SwDeviceSetLifetime(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
