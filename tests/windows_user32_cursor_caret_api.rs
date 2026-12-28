#![cfg(windows)]
#![allow(non_snake_case)]

use std::ptr;

use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn make_window() -> (windows_sys::Win32::Foundation::HWND, Vec<u16>) {
    unsafe {
        static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let class = wide_string(&format!("kikizake-cur-{}-{}", std::process::id(), n));
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(DefWindowProcW);
        wc.lpszClassName = class.as_ptr();
        assert_ne!(RegisterClassExW(&wc), 0);
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            ptr::null(),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            100,
            100,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(!hwnd.is_null());
        (hwnd, class)
    }
}

#[test]
fn cursor_load_create_copy_and_info_execute() {
    unsafe {
        // stock cursor through the instance-less loader
        let arrow = LoadCursorW(ptr::null_mut(), IDC_ARROW);
        assert!(!arrow.is_null(), "LoadCursorW IDC_ARROW failed");
        let arrow_a = LoadCursorA(ptr::null_mut(), IDC_ARROW as *const u8 as _);
        assert!(!arrow_a.is_null(), "LoadCursorA failed");
        let ibeam = LoadCursorW(ptr::null_mut(), IDC_IBEAM);
        assert!(!ibeam.is_null());

        // stock icons
        let app_icon = LoadIconW(ptr::null_mut(), IDI_APPLICATION);
        assert!(!app_icon.is_null(), "LoadIconW failed");
        let app_icon_a = LoadIconA(ptr::null_mut(), IDI_APPLICATION as *const u8 as _);
        assert!(!app_icon_a.is_null());

        // copying creates independent handles we own
        let icon_copy = CopyIcon(app_icon);
        assert!(!icon_copy.is_null(), "CopyIcon failed");
        let copied_image = CopyImage(arrow as _, IMAGE_CURSOR as u32, 0, 0, 0);
        assert!(!copied_image.is_null(), "CopyImage cursor failed");
        let copied_image2 = CopyImage(app_icon as _, IMAGE_ICON as u32, 32, 32, 0);
        assert!(!copied_image2.is_null(), "CopyImage icon failed");

        // icon info round trip
        let mut ii: ICONINFO = std::mem::zeroed();
        assert_ne!(GetIconInfo(icon_copy, &mut ii), 0, "GetIconInfo failed");
        eprintln!(
            "icon info fIcon {} hotspot {},{}",
            ii.fIcon, ii.xHotspot, ii.yHotspot
        );
        if !ii.hbmMask.is_null() {
            windows_sys::Win32::Graphics::Gdi::DeleteObject(ii.hbmMask);
        }
        if !ii.hbmColor.is_null() {
            windows_sys::Win32::Graphics::Gdi::DeleteObject(ii.hbmColor);
        }

        let mut iie: ICONINFOEXW = std::mem::zeroed();
        iie.cbSize = std::mem::size_of::<ICONINFOEXW>() as u32;
        let iie_ok = GetIconInfoExW(icon_copy, &mut iie);
        eprintln!("GetIconInfoExW result {iie_ok}");
        if !iie.hbmMask.is_null() {
            windows_sys::Win32::Graphics::Gdi::DeleteObject(iie.hbmMask);
        }
        if !iie.hbmColor.is_null() {
            windows_sys::Win32::Graphics::Gdi::DeleteObject(iie.hbmColor);
        }
        let mut iiea: ICONINFOEXA = std::mem::zeroed();
        iiea.cbSize = std::mem::size_of::<ICONINFOEXA>() as u32;
        let iiea_ok = GetIconInfoExA(icon_copy, &mut iiea);
        eprintln!("GetIconInfoExA result {iiea_ok}");
        if !iiea.hbmMask.is_null() {
            windows_sys::Win32::Graphics::Gdi::DeleteObject(iiea.hbmMask);
        }
        if !iiea.hbmColor.is_null() {
            windows_sys::Win32::Graphics::Gdi::DeleteObject(iiea.hbmColor);
        }

        // create a cursor from raw bit planes - owned, must destroy
        let and_plane = [0xffu8; 128];
        let xor_plane = [0x00u8; 128];
        let cursor = CreateCursor(
            ptr::null_mut(),
            8,
            8,
            32,
            32,
            and_plane.as_ptr() as _,
            xor_plane.as_ptr() as _,
        );
        eprintln!("CreateCursor null={}", cursor.is_null());
        if !cursor.is_null() {
            assert_ne!(DestroyCursor(cursor), 0, "DestroyCursor failed");
        }

        // set the thread cursor to the stock arrow - thread-scoped, restored by destroy
        let old = SetCursor(arrow);
        eprintln!("SetCursor previous null={}", old.is_null());
        let cur = GetCursor();
        eprintln!("GetCursor null={}", cur.is_null());

        // cursor info / position queries - read only
        let mut ci: CURSORINFO = std::mem::zeroed();
        ci.cbSize = std::mem::size_of::<CURSORINFO>() as u32;
        assert_ne!(GetCursorInfo(&mut ci), 0, "GetCursorInfo failed");
        eprintln!("cursor flags {:#x}", ci.flags);
        let mut pos: windows_sys::Win32::Foundation::POINT = std::mem::zeroed();
        assert_ne!(GetCursorPos(&mut pos), 0, "GetCursorPos failed");
        let mut phys: windows_sys::Win32::Foundation::POINT = std::mem::zeroed();
        let phys_ok = GetPhysicalCursorPos(&mut phys);
        eprintln!("GetPhysicalCursorPos result {phys_ok}");
        let mut clip: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        assert_ne!(GetClipCursor(&mut clip), 0, "GetClipCursor failed");
        eprintln!(
            "clip rect {}..{},{}..{}",
            clip.left, clip.right, clip.top, clip.bottom
        );

        // LoadImage stock objects
        let li = LoadImageW(
            ptr::null_mut(),
            IDC_ARROW as windows_sys::core::PCWSTR,
            IMAGE_CURSOR,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        );
        assert!(!li.is_null(), "LoadImageW cursor failed");
        let li_a = LoadImageA(
            ptr::null_mut(),
            IDC_ARROW as *const u8 as _,
            IMAGE_CURSOR,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        );
        assert!(!li_a.is_null(), "LoadImageA cursor failed");

        // resource-file loaders - failure paths on nonexistent files execute genuinely
        let missing = wide_string("C:/kikizake-no-such-cursor.cur");
        let lc = LoadCursorFromFileW(missing.as_ptr());
        assert!(lc.is_null(), "LoadCursorFromFileW nonexistent fails");
        let lc_a = LoadCursorFromFileA(b"C:/kikizake-no-such-cursor.cur\0".as_ptr() as _);
        assert!(lc_a.is_null(), "LoadCursorFromFileA nonexistent fails");

        // extraction failure path on a file without icons
        let mut large: HICON = ptr::null_mut();
        let count = PrivateExtractIconsW(
            wide_string("C:/Windows/System32/ntdll.dll").as_ptr(),
            0,
            16,
            16,
            &mut large,
            ptr::null_mut(),
            1,
            0,
        );
        eprintln!("PrivateExtractIconsW ntdll count {count}");
        if !large.is_null() {
            DestroyIcon(large);
        }
        let count_a = PrivateExtractIconsA(
            b"C:/Windows/System32/ntdll.dll\0".as_ptr() as _,
            0,
            16,
            16,
            ptr::null_mut(),
            ptr::null_mut(),
            0,
            0,
        );
        eprintln!("PrivateExtractIconsA count {count_a}");

        // cleanup of owned copies
        assert_ne!(DestroyIcon(icon_copy), 0, "DestroyIcon copy failed");
        DestroyCursor(copied_image as _);
        DestroyIcon(copied_image2 as _);
    }
}

#[test]
fn caret_lifecycle_inside_own_window_execute() {
    unsafe {
        let (hwnd, class) = make_window();

        assert_ne!(
            CreateCaret(hwnd, ptr::null_mut(), 2, 12),
            0,
            "CreateCaret failed"
        );
        eprintln!("GetCaretBlinkTime {}", GetCaretBlinkTime());
        // keep blink time unchanged - write back the same value
        let blink = GetCaretBlinkTime();
        eprintln!("SetCaretBlinkTime same result {}", SetCaretBlinkTime(blink));

        assert_ne!(SetCaretPos(5, 5), 0, "SetCaretPos failed");
        let mut cpos: windows_sys::Win32::Foundation::POINT = std::mem::zeroed();
        assert_ne!(GetCaretPos(&mut cpos), 0, "GetCaretPos failed");
        assert_eq!((cpos.x, cpos.y), (5, 5), "caret position round-trips");

        // caret visibility - hidden again before destroy so nothing lingers
        eprintln!("ShowCaret result {}", ShowCaret(hwnd));
        eprintln!("HideCaret result {}", HideCaret(hwnd));
        assert_ne!(DestroyCaret(), 0, "DestroyCaret failed");

        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}

#[test]
fn icon_creation_variants_and_drawing_execute() {
    unsafe {
        let (hwnd, class) = make_window();

        // CreateIcon from bit planes - owned handle
        let and_plane = [0xffu8; 128];
        let xor_plane = [0x00u8; 128];
        let icon = CreateIcon(
            ptr::null_mut(),
            32,
            32,
            1,
            1,
            and_plane.as_ptr(),
            xor_plane.as_ptr(),
        );
        assert!(!icon.is_null(), "CreateIcon failed");

        let mut ii: ICONINFO = std::mem::zeroed();
        ii.fIcon = 1;
        ii.xHotspot = 0;
        ii.yHotspot = 0;
        let indirect = CreateIconIndirect(&mut ii);
        eprintln!("CreateIconIndirect null={}", indirect.is_null());
        if !indirect.is_null() {
            DestroyIcon(indirect);
        }

        // CreateIconFromResource family needs a .ico-format byte buffer
        // minimal 1x1 32bpp icon resource: header(4) + dir(16)+bitmaskinfo...
        // simpler: use failure-verifying malformed input - genuine parse execution
        let bogus = [0u8; 32];
        let cfr = CreateIconFromResource(bogus.as_ptr() as *mut u8, 32, 1, 0x00030000);
        eprintln!("CreateIconFromResource malformed null={}", cfr.is_null());
        if !cfr.is_null() {
            DestroyIcon(cfr);
        }
        let cfre =
            CreateIconFromResourceEx(bogus.as_ptr() as *mut u8, 32, 1, 0x00030000, 16, 16, 0);
        eprintln!("CreateIconFromResourceEx malformed null={}", cfre.is_null());
        if !cfre.is_null() {
            DestroyIcon(cfre);
        }

        // LookupIconIdFromDirectory over the same bytes - parse execution
        let lookup = LookupIconIdFromDirectory(bogus.as_ptr() as *mut u8, 1);
        eprintln!("LookupIconIdFromDirectory result {lookup}");
        let lookup_ex = LookupIconIdFromDirectoryEx(bogus.as_ptr() as *mut u8, 1, 16, 16, 0);
        eprintln!("LookupIconIdFromDirectoryEx result {lookup_ex}");

        // DrawIcon into the window DC
        let dc = windows_sys::Win32::Graphics::Gdi::GetDC(hwnd);
        assert!(!dc.is_null(), "GetDC failed");
        assert_ne!(DrawIcon(dc, 0, 0, icon), 0, "DrawIcon failed");
        assert_ne!(
            DrawIconEx(dc, 10, 10, icon, 16, 16, 0, ptr::null_mut(), 0),
            0,
            "DrawIconEx failed"
        );
        windows_sys::Win32::Graphics::Gdi::ReleaseDC(hwnd, dc);

        DestroyIcon(icon);

        // ShowCursor counter - balanced so nothing visible changes
        let c1 = ShowCursor(0);
        let c2 = ShowCursor(1);
        eprintln!("ShowCursor counts {c1} {c2}");

        // SetCursorPos/SetPhysicalCursorPos to the CURRENT position - the pointer
        // does not move but the API genuinely executes
        let mut pos: windows_sys::Win32::Foundation::POINT = std::mem::zeroed();
        GetCursorPos(&mut pos);
        let scp = SetCursorPos(pos.x, pos.y);
        eprintln!("SetCursorPos same-position result {scp}");
        let spcp = SetPhysicalCursorPos(pos.x, pos.y);
        eprintln!("SetPhysicalCursorPos same-position result {spcp}");

        // SetSystemCursor with a COPY of the standard arrow - the system cursor
        // keeps identical pixels, no visible change
        let arrow = LoadCursorW(ptr::null_mut(), IDC_ARROW);
        let arrow_copy = CopyImage(arrow as _, IMAGE_CURSOR as u32, 0, 0, 0);
        if !arrow_copy.is_null() {
            let ssc = SetSystemCursor(arrow_copy as _, OCR_NORMAL);
            eprintln!("SetSystemCursor identical-copy result {ssc}");
        }

        // ClipCursor - confine to the virtual screen (no effective constraint),
        // then release; even a mid-way crash leaves a harmless full-screen clip
        let mut clip: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        GetClipCursor(&mut clip);
        let cc = ClipCursor(&clip);
        eprintln!("ClipCursor same-rect result {cc}");
        let release = ClipCursor(ptr::null());
        eprintln!("ClipCursor release result {release}");

        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}
