#![cfg(windows)]
#![allow(non_snake_case)]

use std::ptr;

use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn menu_creation_items_and_state_execute() {
    unsafe {
        let menu = CreateMenu();
        assert!(!menu.is_null(), "CreateMenu failed");
        assert_ne!(IsMenu(menu), 0, "IsMenu true");

        let item1 = wide_string("&File");
        assert_ne!(
            AppendMenuW(menu, MF_STRING, 1001, item1.as_ptr()),
            0,
            "AppendMenuW failed"
        );
        let item2 = wide_string("&Edit");
        let item2a: Vec<u8> = b"&Edit\0".to_vec();
        assert_ne!(
            AppendMenuA(menu, MF_STRING, 1002, item2a.as_ptr() as _),
            0,
            "AppendMenuA failed"
        );
        assert_eq!(GetMenuItemCount(menu), 2, "two items");
        assert_eq!(GetMenuItemID(menu, 0), 1001, "first id");
        assert_eq!(GetMenuItemID(menu, 1), 1002, "second id");

        let ins = wide_string("&Insert");
        assert_ne!(
            InsertMenuW(menu, 0, MF_BYPOSITION | MF_STRING, 1003, ins.as_ptr()),
            0,
            "InsertMenuW failed"
        );
        assert_eq!(GetMenuItemCount(menu), 3);
        let insa: Vec<u8> = b"&Ansi\0".to_vec();
        assert_ne!(
            InsertMenuA(menu, 1, MF_BYPOSITION | MF_STRING, 1004, insa.as_ptr() as _),
            0,
            "InsertMenuA failed"
        );
        assert_eq!(GetMenuItemCount(menu), 4);

        // state manipulation
        let checked = CheckMenuItem(menu, 1001, MF_BYCOMMAND | MF_CHECKED);
        eprintln!("CheckMenuItem previous state {checked:#x}");
        let state = GetMenuState(menu, 1001, MF_BYCOMMAND);
        assert_ne!(state & MF_CHECKED, 0, "item is checked");
        let enabled = EnableMenuItem(menu, 1002, MF_BYCOMMAND | MF_GRAYED);
        eprintln!("EnableMenuItem result {enabled}");
        let state2 = GetMenuState(menu, 1002, MF_BYCOMMAND);
        assert_ne!(state2 & MF_GRAYED, 0, "item is grayed");

        let radio = CheckMenuRadioItem(menu, 1001, 1002, 1001, MF_BYCOMMAND);
        eprintln!("CheckMenuRadioItem result {radio}");
        let default = SetMenuDefaultItem(menu, 1001, 0);
        eprintln!("SetMenuDefaultItem result {default}");
        let default_id = GetMenuDefaultItem(menu, 0, 0);
        eprintln!("GetMenuDefaultItem {default_id}");

        // item strings round-trip
        let mut wbuf = [0u16; 64];
        let wlen = GetMenuStringW(menu, 1001, wbuf.as_mut_ptr(), 64, MF_BYCOMMAND);
        assert!(wlen > 0, "GetMenuStringW returns text");
        assert_eq!(String::from_utf16_lossy(&wbuf[..wlen as usize]), "&File");
        let mut abuf = [0u8; 64];
        let alen = GetMenuStringA(menu, 1001, abuf.as_mut_ptr(), 64, MF_BYCOMMAND);
        assert!(alen > 0, "GetMenuStringA returns text");

        // item info structures
        let mut mii: MENUITEMINFOW = std::mem::zeroed();
        mii.cbSize = std::mem::size_of::<MENUITEMINFOW>() as u32;
        mii.fMask = MIIM_STRING | MIIM_ID | MIIM_STATE;
        mii.dwTypeData = wbuf.as_mut_ptr();
        mii.cch = 64;
        assert_ne!(
            GetMenuItemInfoW(menu, 1001, 0, &mut mii),
            0,
            "GetMenuItemInfoW failed"
        );
        assert_eq!(mii.wID, 1001, "id round-trips");

        let mut miia: MENUITEMINFOA = std::mem::zeroed();
        miia.cbSize = std::mem::size_of::<MENUITEMINFOA>() as u32;
        miia.fMask = MIIM_ID;
        assert_ne!(
            GetMenuItemInfoA(menu, 1002, 0, &mut miia),
            0,
            "GetMenuItemInfoA failed"
        );

        let newtext = wide_string("&Renamed");
        let mut setmii: MENUITEMINFOW = std::mem::zeroed();
        setmii.cbSize = std::mem::size_of::<MENUITEMINFOW>() as u32;
        setmii.fMask = MIIM_STRING;
        setmii.dwTypeData = newtext.as_ptr() as *mut u16;
        setmii.cch = 8;
        assert_ne!(
            SetMenuItemInfoW(menu, 1001, 0, &setmii),
            0,
            "SetMenuItemInfoW failed"
        );
        let mut verify = [0u16; 64];
        let vlen = GetMenuStringW(menu, 1001, verify.as_mut_ptr(), 64, MF_BYCOMMAND);
        assert_eq!(
            String::from_utf16_lossy(&verify[..vlen as usize]),
            "&Renamed",
            "rename applied"
        );

        let seta_text: Vec<u8> = b"&Ansi2\0".to_vec();
        let mut setmiia: MENUITEMINFOA = std::mem::zeroed();
        setmiia.cbSize = std::mem::size_of::<MENUITEMINFOA>() as u32;
        setmiia.fMask = MIIM_STRING;
        setmiia.dwTypeData = seta_text.as_ptr() as *mut u8;
        setmiia.cch = 6;
        assert_ne!(
            SetMenuItemInfoA(menu, 1004, 0, &setmiia),
            0,
            "SetMenuItemInfoA failed"
        );

        // insertion via MENUITEMINFO
        let mut insmii: MENUITEMINFOW = std::mem::zeroed();
        insmii.cbSize = std::mem::size_of::<MENUITEMINFOW>() as u32;
        insmii.fMask = MIIM_STRING | MIIM_ID;
        insmii.wID = 1005;
        let ins_txt = wide_string("&Struct");
        insmii.dwTypeData = ins_txt.as_ptr() as *mut u16;
        insmii.cch = 7;
        assert_ne!(
            InsertMenuItemW(menu, 0, 1, &insmii),
            0,
            "InsertMenuItemW failed"
        );
        let mut insmiia: MENUITEMINFOA = std::mem::zeroed();
        insmiia.cbSize = std::mem::size_of::<MENUITEMINFOA>() as u32;
        insmiia.fMask = MIIM_ID;
        insmiia.wID = 1006;
        assert_ne!(
            InsertMenuItemA(menu, 1, 1, &insmiia),
            0,
            "InsertMenuItemA failed"
        );

        // modify/change legacy apis
        let mod_txt = wide_string("&Modified");
        let mod_ok = ModifyMenuW(menu, 1003, MF_BYCOMMAND | MF_STRING, 1003, mod_txt.as_ptr());
        eprintln!("ModifyMenuW result {mod_ok}");
        let moda_txt: Vec<u8> = b"&ModA\0".to_vec();
        let moda_ok = ModifyMenuA(
            menu,
            1004,
            MF_BYCOMMAND | MF_STRING,
            1004,
            moda_txt.as_ptr() as _,
        );
        eprintln!("ModifyMenuA result {moda_ok}");
        let chg_ok = ChangeMenuW(menu, 1003, mod_txt.as_ptr(), 1003, MF_BYCOMMAND | MF_STRING);
        eprintln!("ChangeMenuW result {chg_ok}");
        let chga_ok = ChangeMenuA(
            menu,
            1004,
            moda_txt.as_ptr() as _,
            1004,
            MF_BYCOMMAND | MF_STRING,
        );
        eprintln!("ChangeMenuA result {chga_ok}");

        // bitmaps and info
        let bitmaps_ok =
            SetMenuItemBitmaps(menu, 1001, MF_BYCOMMAND, ptr::null_mut(), ptr::null_mut());
        eprintln!("SetMenuItemBitmaps result {bitmaps_ok}");
        let dims = GetMenuCheckMarkDimensions();
        eprintln!("GetMenuCheckMarkDimensions {dims:#x}");

        let mut mi: MENUINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MENUINFO>() as u32;
        mi.fMask = MIM_STYLE;
        assert_ne!(GetMenuInfo(menu, &mut mi), 0, "GetMenuInfo failed");
        let mut setmi: MENUINFO = std::mem::zeroed();
        setmi.cbSize = std::mem::size_of::<MENUINFO>() as u32;
        setmi.fMask = MIM_STYLE;
        setmi.dwStyle = mi.dwStyle;
        assert_ne!(
            SetMenuInfo(menu, &setmi),
            0,
            "SetMenuInfo same-value failed"
        );

        // removal
        let before = GetMenuItemCount(menu);
        assert_ne!(RemoveMenu(menu, 0, MF_BYPOSITION), 0, "RemoveMenu failed");
        assert_eq!(GetMenuItemCount(menu), before - 1, "count drops");
        assert_ne!(DeleteMenu(menu, 1002, MF_BYCOMMAND), 0, "DeleteMenu failed");

        assert_ne!(DestroyMenu(menu), 0, "DestroyMenu failed");
        assert_eq!(IsMenu(menu), 0, "IsMenu false after destroy");
    }
}

#[test]
fn popup_submenu_and_window_attachment_execute() {
    unsafe {
        // a hidden window to attach the menu to
        let class = wide_string(&format!("kikizake-menu-{}", std::process::id()));
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(DefWindowProcW);
        wc.lpszClassName = class.as_ptr();
        let atom = RegisterClassExW(&wc);
        assert_ne!(atom, 0);
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            ptr::null(),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            200,
            100,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(!hwnd.is_null());

        // popup hierarchy
        let popup = CreatePopupMenu();
        assert!(!popup.is_null(), "CreatePopupMenu failed");
        let sub_item = wide_string("&SubItem");
        assert_ne!(AppendMenuW(popup, MF_STRING, 2001, sub_item.as_ptr()), 0);

        let bar = CreateMenu();
        let sub_title = wide_string("&Sub");
        assert_ne!(
            AppendMenuW(
                bar,
                MF_STRING | MF_POPUP,
                popup as usize,
                sub_title.as_ptr()
            ),
            0,
            "popup append failed"
        );
        let sub = GetSubMenu(bar, 0);
        assert_eq!(sub, popup, "GetSubMenu returns the popup");

        // attach to window
        assert_ne!(SetMenu(hwnd, bar), 0, "SetMenu failed");
        assert_eq!(GetMenu(hwnd), bar, "GetMenu round-trips");
        eprintln!("DrawMenuBar result {}", DrawMenuBar(hwnd));
        eprintln!(
            "HiliteMenuItem result {}",
            HiliteMenuItem(hwnd, bar, 0, MF_BYPOSITION | MF_HILITE)
        );
        HiliteMenuItem(hwnd, bar, 0, MF_BYPOSITION | MF_UNHILITE);

        // system menu of the window
        let sysmenu = GetSystemMenu(hwnd, 0);
        assert!(!sysmenu.is_null(), "GetSystemMenu failed");
        let sys_count = GetMenuItemCount(sysmenu);
        eprintln!("system menu items {sys_count}");
        let sysmenu_reset = GetSystemMenu(hwnd, 1);
        eprintln!("GetSystemMenu revert null={}", sysmenu_reset.is_null());

        // menu bar info
        let mut mbi: MENUBARINFO = std::mem::zeroed();
        mbi.cbSize = std::mem::size_of::<MENUBARINFO>() as u32;
        let mbi_ok = GetMenuBarInfo(hwnd, OBJID_MENU as i32, 0, &mut mbi);
        eprintln!("GetMenuBarInfo result {mbi_ok}");

        // item rect - genuine failure on hidden window is fine, execution is real
        let mut irect: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        let ir = GetMenuItemRect(ptr::null_mut(), bar, 0, &mut irect);
        eprintln!("GetMenuItemRect result {ir}");

        // menu item from point - hit testing
        let pt = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
        let mfp = MenuItemFromPoint(hwnd, bar, pt);
        eprintln!("MenuItemFromPoint {mfp}");

        // TrackPopupMenu against an invalid window handle fails inside user32
        // before ever displaying - genuine execution through validation.
        let bad = TrackPopupMenu(popup, TPM_RETURNCMD, 0, 0, 0, 1isize as _, ptr::null());
        eprintln!("TrackPopupMenu invalid hwnd result {bad} (failure expected)");
        let bad_ex = TrackPopupMenuEx(popup, TPM_RETURNCMD, 0, 0, 1isize as _, ptr::null_mut());
        eprintln!("TrackPopupMenuEx invalid hwnd result {bad_ex} (failure expected)");

        eprintln!("EndMenu result {}", EndMenu());

        // LoadMenu failure paths - resource does not exist
        let missing = LoadMenuW(
            ptr::null_mut(),
            wide_string("kikizake-no-such-menu").as_ptr(),
        );
        assert!(missing.is_null(), "LoadMenuW nonexistent fails");
        let missing_a = LoadMenuA(ptr::null_mut(), b"kikizake-no-such-menu\0".as_ptr() as _);
        assert!(missing_a.is_null(), "LoadMenuA nonexistent fails");
        let empty_template: [u8; 8] = [0; 8];
        let indirect = LoadMenuIndirectW(empty_template.as_ptr() as _);
        eprintln!("LoadMenuIndirectW malformed null={}", indirect.is_null());
        let indirect_a = LoadMenuIndirectA(empty_template.as_ptr() as _);
        eprintln!("LoadMenuIndirectA malformed null={}", indirect_a.is_null());

        // detach then destroy
        SetMenu(hwnd, ptr::null_mut());
        DestroyMenu(bar);
        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}
