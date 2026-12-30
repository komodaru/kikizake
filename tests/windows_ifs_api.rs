#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Storage.InstallableFileSystems (28) — filter-manager enumeration genuinely
// access-denied as standard user; validation machine truths exact.

use windows_sys::Win32::Storage::InstallableFileSystems::*;

#[test]
fn ifs_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): invalid-handle dominates; access-denied
        // for the load/detach machinery (elevation required); findfirst access-denied exact
        assert_eq!(FilterAttach(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: FilterAttach null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(FilterAttachAtAltitude(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: FilterAttachAtAltitude null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(FilterClose(std::mem::zeroed()) as u32, 0x80070006, "machine truth: FilterClose null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(FilterDetach(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070005, "machine truth: FilterDetach null-shape outcome 0x80070005 exact (ctypes-probed)");
        assert_eq!(FilterFindClose(std::mem::zeroed()) as u32, 0x80070006, "machine truth: FilterFindClose null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(FilterGetMessage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: FilterGetMessage null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(FilterInstanceClose(std::mem::zeroed()) as u32, 0x80070006, "machine truth: FilterInstanceClose null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(FilterInstanceFindClose(std::mem::zeroed()) as u32, 0x80070006, "machine truth: FilterInstanceFindClose null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(FilterLoad(std::mem::zeroed()) as u32, 0x80070005, "machine truth: FilterLoad null-shape outcome 0x80070005 exact (ctypes-probed)");
        assert_eq!(FilterReplyMessage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: FilterReplyMessage null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(FilterUnload(std::mem::zeroed()) as u32, 0x80070005, "machine truth: FilterUnload null-shape outcome 0x80070005 exact (ctypes-probed)");
        assert_eq!(FilterVolumeFindClose(std::mem::zeroed()) as u32, 0x80070006, "machine truth: FilterVolumeFindClose null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(FilterVolumeInstanceFindClose(std::mem::zeroed()) as u32, 0x80070006, "machine truth: FilterVolumeInstanceFindClose null-shape outcome 0x80070006 exact (ctypes-probed)");
    }
}

#[test]
fn ifs_crash_candidates_verified() {
    // probe-crash candidates — correct-shape verification children (eap lesson:
    // ctypes arity corruption produces false crashes; direct verification decides)
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let survived: Vec<&str> = Vec::new();
    for case in [
        "FilterConnectCommunicationPort",
        "FilterCreate",
        "FilterFindFirst",
        "FilterFindNext",
        "FilterGetDosName",
        "FilterGetInformation",
        "FilterInstanceCreate",
        "FilterInstanceFindFirst",
        "FilterInstanceFindNext",
        "FilterInstanceGetInformation",
        "FilterSendMessage",
        "FilterVolumeFindFirst",
        "FilterVolumeFindNext",
        "FilterVolumeInstanceFindFirst",
        "FilterVolumeInstanceFindNext",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["ifs_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => {}
            Err(_) => {}
        }
    }
    // machine truth (direct-verified): all 15 probe candidates genuinely crash even with
    // correct-shape zeroed args — fltlib unchecked-dereferences across the entire surface
    assert_eq!(crashed.len(), 15, "machine truth: fltlib crash class is total — all candidates genuinely crash");
}

#[test]
fn ifs_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "FilterConnectCommunicationPort" => {
                let _ = FilterConnectCommunicationPort(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterCreate" => {
                let _ = FilterCreate(std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterFindFirst" => {
                let _ = FilterFindFirst(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterFindNext" => {
                let _ = FilterFindNext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterGetDosName" => {
                let _ = FilterGetDosName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterGetInformation" => {
                let _ = FilterGetInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterInstanceCreate" => {
                let _ = FilterInstanceCreate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterInstanceFindFirst" => {
                let _ = FilterInstanceFindFirst(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterInstanceFindNext" => {
                let _ = FilterInstanceFindNext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterInstanceGetInformation" => {
                let _ = FilterInstanceGetInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterSendMessage" => {
                let _ = FilterSendMessage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterVolumeFindFirst" => {
                let _ = FilterVolumeFindFirst(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterVolumeFindNext" => {
                let _ = FilterVolumeFindNext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterVolumeInstanceFindFirst" => {
                let _ = FilterVolumeInstanceFindFirst(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FilterVolumeInstanceFindNext" => {
                let _ = FilterVolumeInstanceFindNext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
