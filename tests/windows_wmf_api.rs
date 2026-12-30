#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Media.WindowsMediaFormat (11) — e-pointer validation dominant; crash class child-verified.

use windows_sys::Win32::Media::WindowsMediaFormat::*;

#[test]
fn wmf_validation_surface_exact() {
    unsafe {
        assert_eq!(WMCreateBackupRestorer(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00d271d, "machine truth: WMCreateBackupRestorer null-shape outcome 0xc00d271d exact (ctypes-probed)");
        assert_eq!(WMCreateEditor(std::mem::zeroed()) as u32, 0x80004003, "machine truth: WMCreateEditor null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WMCreateIndexer(std::mem::zeroed()) as u32, 0x80004003, "machine truth: WMCreateIndexer null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WMCreateProfileManager(std::mem::zeroed()) as u32, 0x80070057, "machine truth: WMCreateProfileManager null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WMCreateReader(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WMCreateReader null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WMCreateWriterFileSink(std::mem::zeroed()) as u32, 0x8000ffff, "machine truth: WMCreateWriterFileSink null-shape outcome 0x8000ffff exact (ctypes-probed)");
        assert_eq!(WMCreateWriterNetworkSink(std::mem::zeroed()) as u32, 0x80004003, "machine truth: WMCreateWriterNetworkSink null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WMCreateWriterPushSink(std::mem::zeroed()) as u32, 0x80004003, "machine truth: WMCreateWriterPushSink null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WMIsContentProtected(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WMIsContentProtected null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn wmf_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "WMCreateSyncReader",
        "WMCreateWriter",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wmf_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 2, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn wmf_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "WMCreateSyncReader" => {
                let _ = WMCreateSyncReader(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WMCreateWriter" => {
                let _ = WMCreateWriter(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
