#![cfg(windows)]
#![allow(non_snake_case)]

use std::ptr;

use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

// A minimal DLGTEMPLATE (extended=false layout) for a tiny dialog with no controls.
// The structure is aligned and sized per the win32 documentation.
#[repr(C, align(4))]
struct DialogTemplateBytes {
    bytes: [u8; 64],
}

unsafe fn build_empty_template() -> DialogTemplateBytes {
    let mut t = DialogTemplateBytes { bytes: [0; 64] };
    unsafe {
        let p = t.bytes.as_mut_ptr();
        // DLGTEMPLATE: style u32, exstyle u32, cdit u16, x i16, y i16, cx i16, cy i16
        (p as *mut u32).write(WS_CAPTION | WS_SYSMENU);
        (p.add(4) as *mut u32).write(0);
        (p.add(8) as *mut u16).write(0); // no controls
        (p.add(10) as *mut i16).write(0);
        (p.add(12) as *mut i16).write(0);
        (p.add(14) as *mut i16).write(40);
        (p.add(16) as *mut i16).write(30);
        // menu: 0x0000, class: 0x0000, title: empty wide string
        (p.add(18) as *mut u16).write(0);
        (p.add(20) as *mut u16).write(0);
        (p.add(22) as *mut u16).write(0);
    }
    t
}

unsafe extern "system" fn test_dlg_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    unsafe {
        if msg == WM_INITDIALOG {
            // exercise dlg-item surface inside a genuine dialog context
            let text = wide_string("42");
            let s1 = SetDlgItemTextW(hwnd, 0, text.as_ptr());
            eprintln!("in-dialog SetDlgItemTextW result {s1}");
            let txt_a: Vec<u8> = b"42\0".to_vec();
            let s2 = SetDlgItemTextA(hwnd, 0, txt_a.as_ptr());
            eprintln!("in-dialog SetDlgItemTextA result {s2}");
            let s3 = SetDlgItemInt(hwnd, 0, 42, 0);
            eprintln!("in-dialog SetDlgItemInt result {s3}");

            let mut buf = [0u16; 32];
            let glen = GetDlgItemTextW(hwnd, 0, buf.as_mut_ptr(), 32);
            eprintln!("in-dialog GetDlgItemTextW len {glen}");
            let mut abuf = [0u8; 32];
            let alen = GetDlgItemTextA(hwnd, 0, abuf.as_mut_ptr(), 32);
            eprintln!("in-dialog GetDlgItemTextA len {alen}");
            let mut translated = 0i32;
            let gint = GetDlgItemInt(hwnd, 0, &mut translated, 0);
            eprintln!("in-dialog GetDlgItemInt {gint}");

            let item = GetDlgItem(hwnd, 0);
            eprintln!("in-dialog GetDlgItem null={}", item.is_null());
            let ctrl_id = GetDlgCtrlID(hwnd);
            eprintln!("in-dialog GetDlgCtrlID {ctrl_id}");

            let next_group = GetNextDlgGroupItem(hwnd, ptr::null_mut(), 0);
            eprintln!(
                "in-dialog GetNextDlgGroupItem null={}",
                next_group.is_null()
            );
            let next_tab = GetNextDlgTabItem(hwnd, ptr::null_mut(), 0);
            eprintln!("in-dialog GetNextDlgTabItem null={}", next_tab.is_null());

            let mut rect: windows_sys::Win32::Foundation::RECT =
                windows_sys::Win32::Foundation::RECT {
                    left: 0,
                    top: 0,
                    right: 40,
                    bottom: 30,
                };
            let mapped = MapDialogRect(hwnd, &mut rect);
            eprintln!(
                "in-dialog MapDialogRect result {mapped} right {}",
                rect.right
            );

            let sd = SendDlgItemMessageW(hwnd, 0, WM_GETTEXTLENGTH, 0, 0);
            eprintln!("in-dialog SendDlgItemMessageW result {sd}");
            let sda = SendDlgItemMessageA(hwnd, 0, WM_GETTEXTLENGTH, 0, 0);
            eprintln!("in-dialog SendDlgItemMessageA result {sda}");

            return 1;
        }
        let _ = (wparam, lparam);
        0
    }
}

unsafe extern "system" fn modal_dlg_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    let _ = (wparam, lparam);
    unsafe {
        if msg == WM_INITDIALOG {
            // EndDialog is legal exactly here - the box is modal and never shows
            EndDialog(hwnd, 42);
            return 1;
        }
        0
    }
}

#[test]
fn dialog_template_creation_and_items_execute() {
    unsafe {
        let template = build_empty_template();
        let dlg = CreateDialogIndirectParamW(
            ptr::null_mut(),
            template.bytes.as_ptr() as *const DLGTEMPLATE,
            ptr::null_mut(),
            Some(test_dlg_proc),
            0,
        );
        eprintln!(
            "CreateDialogIndirectParamW null={} err {}",
            dlg.is_null(),
            windows_sys::Win32::Foundation::GetLastError()
        );
        if !dlg.is_null() {
            DestroyWindow(dlg);
        }

        let base_units = GetDialogBaseUnits();
        assert_ne!(base_units, 0, "GetDialogBaseUnits nonzero");
        eprintln!("dialog base units {base_units:#x}");

        // DefDlgProc on a non-dialog window - genuine entry execution
        let dd = DefDlgProcW(ptr::null_mut(), WM_NULL, 0, 0);
        eprintln!("DefDlgProcW null-hdlg result {dd}");
        let dda = DefDlgProcA(ptr::null_mut(), WM_NULL, 0, 0);
        eprintln!("DefDlgProcA null-hdlg result {dda}");

        // ansi indirect creation with the same template
        let dlg_a = CreateDialogIndirectParamA(
            ptr::null_mut(),
            template.bytes.as_ptr() as *const DLGTEMPLATE,
            ptr::null_mut(),
            Some(test_dlg_proc),
            0,
        );
        eprintln!("CreateDialogIndirectParamA null={}", dlg_a.is_null());
        if !dlg_a.is_null() {
            DestroyWindow(dlg_a);
        }

        // resource-based creation fails genuinely - no such resource exists
        let missing = wide_string("kikizake-no-such-dialog");
        let cd = CreateDialogParamW(
            ptr::null_mut(),
            missing.as_ptr(),
            ptr::null_mut(),
            Some(test_dlg_proc),
            0,
        );
        assert!(
            cd.is_null(),
            "CreateDialogParamW nonexistent resource fails"
        );
        let cd_a = CreateDialogParamA(
            ptr::null_mut(),
            b"kikizake-no-such-dialog\0".as_ptr() as _,
            ptr::null_mut(),
            Some(test_dlg_proc),
            0,
        );
        assert!(
            cd_a.is_null(),
            "CreateDialogParamA nonexistent resource fails"
        );

        // modal boxes with missing resources fail before any modal loop starts
        let db = DialogBoxParamW(
            ptr::null_mut(),
            missing.as_ptr(),
            ptr::null_mut(),
            Some(test_dlg_proc),
            0,
        );
        assert_eq!(db, -1, "DialogBoxParamW nonexistent resource fails ({db})");
        let db_a = DialogBoxParamA(
            ptr::null_mut(),
            b"kikizake-no-such-dialog\0".as_ptr() as _,
            ptr::null_mut(),
            Some(test_dlg_proc),
            0,
        );
        assert_eq!(db_a, -1, "DialogBoxParamA fails ({db_a})");
        let dbi = DialogBoxIndirectParamW(
            ptr::null_mut(),
            template.bytes.as_ptr() as *const DLGTEMPLATE,
            ptr::null_mut(),
            Some(modal_dlg_proc),
            0,
        );
        eprintln!("DialogBoxIndirectParamW valid-template result {dbi}");
        assert_eq!(dbi, 42, "the modal result round-trips");
        let dbi_a = DialogBoxIndirectParamA(
            ptr::null_mut(),
            template.bytes.as_ptr() as *const DLGTEMPLATE,
            ptr::null_mut(),
            Some(modal_dlg_proc),
            0,
        );
        eprintln!("DialogBoxIndirectParamA valid-template result {dbi_a}");
        assert_eq!(dbi_a, 42, "the ansi modal result round-trips");

        // EndDialog outside a modal dialog - genuine failure execution
        let ed = EndDialog(ptr::null_mut(), 0);
        eprintln!("EndDialog null-hdlg result {ed}");
    }
}
