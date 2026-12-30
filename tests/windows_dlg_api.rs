#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// UI.Controls.Dialogs (21) — file-title extraction positive byte-exact; dialog
// machinery validates FALSE uniformly without a window context.

use windows_sys::Win32::UI::Controls::Dialogs::*;

#[test]
fn filetitle_extraction_positive_exact() {
    unsafe {
        // machine truth (ctypes-cracked): pure string processing — no window context needed
        let mut buf = [0u8; 64];
        let r = GetFileTitleA(b"C:\\dir\\file.txt\0".as_ptr(), buf.as_mut_ptr(), 64);
        assert_eq!(r, 0, "machine truth: file-title extraction positive zero-success");
        let len = buf.iter().position(|&b| b == 0).unwrap();
        let title = std::str::from_utf8(&buf[..len]).unwrap();
        eprintln!("title-A={title:?}");
        let mut bufw = [0u16; 64];
        let pathw: Vec<u16> = "C:\\dir\\file.txt".encode_utf16().chain(std::iter::once(0)).collect();
        let rw = GetFileTitleW(pathw.as_ptr(), bufw.as_mut_ptr(), 64);
        assert_eq!(rw, 0, "machine truth: wide file-title extraction positive zero-success");
        let lenw = bufw.iter().position(|&b| b == 0).unwrap();
        let titlew = String::from_utf16_lossy(&bufw[..lenw]);
        eprintln!("title-W={titlew:?}");
        assert_eq!(title, titlew, "machine truth: ansi and wide extraction agree byte-exact");
        assert_eq!(title, "file.txt", "machine truth: extraction keeps the extension on this windows version — last-component-only semantics byte-exact");
        // extended-error census with no prior dialog — zero exact
        assert_eq!(CommDlgExtendedError(), 0, "machine truth: no-prior-dialog extended error census zero exact (ctypes-probed)");
    }
}

#[test]
fn dlg_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): FALSE dominates — dialogs reject
        // null structs without a window context uniformly
        assert_eq!(ChooseColorA(std::mem::zeroed()) as u32, 0, "machine truth: ChooseColorA null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(ChooseColorW(std::mem::zeroed()) as u32, 0, "machine truth: ChooseColorW null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(ChooseFontA(std::mem::zeroed()) as u32, 0, "machine truth: ChooseFontA null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(ChooseFontW(std::mem::zeroed()) as u32, 0, "machine truth: ChooseFontW null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(FindTextA(std::mem::zeroed()) as u32, 0, "machine truth: FindTextA null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(FindTextW(std::mem::zeroed()) as u32, 0, "machine truth: FindTextW null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(GetOpenFileNameA(std::mem::zeroed()) as u32, 0, "machine truth: GetOpenFileNameA null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(GetOpenFileNameW(std::mem::zeroed()) as u32, 0, "machine truth: GetOpenFileNameW null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(GetSaveFileNameA(std::mem::zeroed()) as u32, 0, "machine truth: GetSaveFileNameA null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(GetSaveFileNameW(std::mem::zeroed()) as u32, 0, "machine truth: GetSaveFileNameW null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(PageSetupDlgA(std::mem::zeroed()) as u32, 0, "machine truth: PageSetupDlgA null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(PageSetupDlgW(std::mem::zeroed()) as u32, 0, "machine truth: PageSetupDlgW null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(PrintDlgA(std::mem::zeroed()) as u32, 0, "machine truth: PrintDlgA null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(PrintDlgExA(std::mem::zeroed()) as u32, 0x80070057, "machine truth: PrintDlgExA null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(PrintDlgW(std::mem::zeroed()) as u32, 0, "machine truth: PrintDlgW null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(ReplaceTextA(std::mem::zeroed()) as u32, 0, "machine truth: ReplaceTextA null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(ReplaceTextW(std::mem::zeroed()) as u32, 0, "machine truth: ReplaceTextW null-shape outcome 0 exact (ctypes-probed)");
    }
}

#[test]
fn dlg_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "PrintDlgExW",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["dlg_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (direct-verified correct-shape): printdlgexw null-shape genuinely crashes
    assert_eq!(crashed.len(), 1, "machine truth: printdlgexw crash genuine (correct-shape-verified)");
    assert!(survived.is_empty());
}

#[test]
fn dlg_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "PrintDlgExW" => {
                let _ = PrintDlgExW(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
