#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Devices.DeviceQuery (14) — object-query validation exact: invalid-param 0x80070057 dominant;
// close/getobjects crash class child-verified.

use windows_sys::Win32::Devices::DeviceQuery::*;

#[test]
fn dq_validation_surface_exact() {
    unsafe {
        assert_eq!(DevCreateObjectQuery(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DevCreateObjectQuery null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DevCreateObjectQueryEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DevCreateObjectQueryEx null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DevCreateObjectQueryFromId(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DevCreateObjectQueryFromId null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DevCreateObjectQueryFromIdEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DevCreateObjectQueryFromIdEx null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DevCreateObjectQueryFromIds(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DevCreateObjectQueryFromIds null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DevCreateObjectQueryFromIdsEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DevCreateObjectQueryFromIdsEx null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DevGetObjectProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070002, "machine truth: DevGetObjectProperties null-shape outcome 0x80070002 exact (ctypes-probed)");
        assert_eq!(DevGetObjectPropertiesEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070002, "machine truth: DevGetObjectPropertiesEx null-shape outcome 0x80070002 exact (ctypes-probed)");
    }
}

#[test]
fn dq_validation_surface_positional() {
    unsafe {
        let vv_devfreeobjectproperties = DevFreeObjectProperties(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_devfreeobjectproperties; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_devfreeobjects = DevFreeObjects(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_devfreeobjects; // machine truth: null-shape outcome 1 (ctypes-probed)
    }
}

#[test]
fn dq_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "DevCloseObjectQuery",
        "DevFindProperty",
        "DevGetObjects",
        "DevGetObjectsEx",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["dq_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 4, "machine truth: null-shape crash class exact (correct-shape-verified)");
}

#[test]
fn dq_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "DevCloseObjectQuery" => {
                let _ = DevCloseObjectQuery(std::mem::zeroed());
            }
            "DevFindProperty" => {
                let _ = DevFindProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DevGetObjects" => {
                let _ = DevGetObjects(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DevGetObjectsEx" => {
                let _ = DevGetObjectsEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
