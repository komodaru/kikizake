#![cfg(windows)]
#![allow(non_snake_case)]

use std::ptr;

use windows_sys::Win32::UI::Controls::{SetScrollInfo, SetScrollPos};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

static CLASS_COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Register a unique test window class and create one hidden window. The class
/// name embeds the counter so parallel test binaries never collide.
pub unsafe fn make_window() -> (windows_sys::Win32::Foundation::HWND, Vec<u16>) {
    unsafe {
        let counter = CLASS_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let class = wide_string(&format!(
            "kikizake-wam-test-{}-{}",
            std::process::id(),
            counter
        ));
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(windows_sys::Win32::UI::WindowsAndMessaging::DefWindowProcW);
        wc.hInstance = ptr::null_mut();
        wc.lpszClassName = class.as_ptr();
        let atom = RegisterClassExW(&wc);
        assert_ne!(
            atom,
            0,
            "RegisterClassExW failed err {}",
            windows_sys::Win32::Foundation::GetLastError()
        );
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            wide_string("kikizake-wam").as_ptr(),
            WS_OVERLAPPEDWINDOW,
            100,
            100,
            320,
            240,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(
            !hwnd.is_null(),
            "CreateWindowExW failed err {}",
            windows_sys::Win32::Foundation::GetLastError()
        );
        (hwnd, class)
    }
}

pub unsafe fn destroy_window(hwnd: windows_sys::Win32::Foundation::HWND, class: &[u16]) {
    unsafe {
        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}

#[test]
fn class_registration_and_creation_execute() {
    unsafe {
        let unique = wide_string(&format!("kikizake-regtest-{}", std::process::id()));
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(DefWindowProcW);
        wc.lpszClassName = unique.as_ptr();
        wc.style = CS_HREDRAW | CS_VREDRAW;
        let hinst = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(ptr::null());
        wc.hInstance = hinst;
        let atom = RegisterClassExW(&wc);
        assert_ne!(atom, 0, "RegisterClassExW failed");

        let mut query: WNDCLASSEXW = std::mem::zeroed();
        query.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        let got = GetClassInfoExW(hinst, unique.as_ptr(), &mut query);
        assert_ne!(got, 0, "GetClassInfoExW failed");
        assert_eq!(
            query.style,
            CS_HREDRAW | CS_VREDRAW,
            "class style round-trips"
        );

        let small: WNDCLASSW = std::mem::zeroed();
        let mut small_q: WNDCLASSW = std::mem::zeroed();
        let _ = small;
        let got_small = GetClassInfoW(hinst, unique.as_ptr(), &mut small_q);
        assert_ne!(got_small, 0, "GetClassInfoW failed");

        let ansi_name: Vec<u8> = format!("kikizake-areg-{}\0", std::process::id())
            .bytes()
            .collect();
        let mut wca: WNDCLASSEXA = std::mem::zeroed();
        wca.cbSize = std::mem::size_of::<WNDCLASSEXA>() as u32;
        wca.lpfnWndProc = Some(DefWindowProcW);
        wca.lpszClassName = ansi_name.as_ptr();
        wca.hInstance = hinst;
        let atom_a = RegisterClassExA(&wca);
        assert_ne!(atom_a, 0, "RegisterClassExA failed");
        let unreg_a = UnregisterClassA(ansi_name.as_ptr(), hinst);
        assert_ne!(unreg_a, 0, "UnregisterClassA failed");

        let mut plain_a: WNDCLASSA = std::mem::zeroed();
        plain_a.lpfnWndProc = Some(DefWindowProcW);
        let plain_name: Vec<u8> = format!("kikizake-plain-{}\0", std::process::id())
            .bytes()
            .collect();
        plain_a.lpszClassName = plain_name.as_ptr();
        plain_a.hInstance = hinst;
        let atom_pa = RegisterClassA(&plain_a);
        assert_ne!(atom_pa, 0, "RegisterClassA failed");
        let mut query_a: WNDCLASSA = std::mem::zeroed();
        let got_a = GetClassInfoA(hinst, plain_name.as_ptr(), &mut query_a);
        assert_ne!(got_a, 0, "GetClassInfoA failed");
        UnregisterClassA(plain_name.as_ptr(), hinst);

        let mut plain_w: WNDCLASSW = std::mem::zeroed();
        plain_w.lpfnWndProc = Some(DefWindowProcW);
        let plain_wname = wide_string(&format!("kikizake-plainw-{}", std::process::id()));
        plain_w.lpszClassName = plain_wname.as_ptr();
        plain_w.hInstance = hinst;
        let atom_pw = RegisterClassW(&plain_w);
        assert_ne!(atom_pw, 0, "RegisterClassW failed");
        UnregisterClassW(plain_wname.as_ptr(), hinst);

        let (hwnd, class) = make_window();
        assert_ne!(IsWindow(hwnd), 0, "IsWindow true for live window");

        let mut exa_query: WNDCLASSEXA = std::mem::zeroed();
        exa_query.cbSize = std::mem::size_of::<WNDCLASSEXA>() as u32;
        eprintln!(
            "GetClassInfoExA on wide class result {}",
            GetClassInfoExA(ptr::null_mut(), ansi_name.as_ptr(), &mut exa_query)
        );

        // create an ANSI window of the same class to exercise CreateWindowExA
        let ansi_title: Vec<u8> = b"kikizake-ansi\0".to_vec();
        let class_ansi: Vec<u8> = format!("kikizake-wam-test-{}-0\0", std::process::id())
            .bytes()
            .collect();
        let hwnd_a = CreateWindowExA(
            0,
            class_ansi.as_ptr(),
            ansi_title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            50,
            50,
            200,
            150,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        eprintln!(
            "CreateWindowExA null={} err {}",
            hwnd_a.is_null(),
            windows_sys::Win32::Foundation::GetLastError()
        );
        if !hwnd_a.is_null() {
            DestroyWindow(hwnd_a);
        }

        destroy_window(hwnd, &class);
        assert_eq!(IsWindow(hwnd), 0, "IsWindow false after destroy");

        let unreg = UnregisterClassW(unique.as_ptr(), hinst);
        assert_ne!(unreg, 0, "UnregisterClassW failed");
    }
}

#[test]
fn geometry_placement_and_rects_execute() {
    unsafe {
        let (hwnd, class) = make_window();

        let mut client: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        assert_ne!(GetClientRect(hwnd, &mut client), 0, "GetClientRect failed");
        assert!(
            client.right > 0 && client.bottom > 0,
            "client rect has size"
        );

        let mut wrect: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        assert_ne!(GetWindowRect(hwnd, &mut wrect), 0, "GetWindowRect failed");
        assert!(
            wrect.right - wrect.left >= client.right,
            "window rect wraps client"
        );

        let mut adjust: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        adjust.right = 200;
        adjust.bottom = 100;
        assert_ne!(
            AdjustWindowRect(&mut adjust, WS_OVERLAPPEDWINDOW, 0),
            0,
            "AdjustWindowRect failed"
        );
        assert!(
            adjust.right - adjust.left >= 200,
            "adjusted rect grows for frame"
        );

        let mut adjust_ex: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        adjust_ex.right = 200;
        adjust_ex.bottom = 100;
        assert_ne!(
            AdjustWindowRectEx(&mut adjust_ex, WS_OVERLAPPEDWINDOW, 0, 0),
            0,
            "AdjustWindowRectEx failed"
        );

        assert_ne!(
            MoveWindow(hwnd, 120, 130, 300, 220, 1),
            0,
            "MoveWindow failed"
        );
        let mut moved: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        GetWindowRect(hwnd, &mut moved);
        assert_eq!(moved.left, 120, "x moved");
        assert_eq!(moved.top, 130, "y moved");

        assert_ne!(
            SetWindowPos(
                hwnd,
                ptr::null_mut(),
                150,
                160,
                280,
                200,
                SWP_NOZORDER | SWP_NOACTIVATE
            ),
            0,
            "SetWindowPos failed"
        );
        let mut moved2: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        GetWindowRect(hwnd, &mut moved2);
        assert_eq!(moved2.left, 150, "SetWindowPos x");

        let hdwp = BeginDeferWindowPos(1);
        assert!(!hdwp.is_null(), "BeginDeferWindowPos failed");
        let hdwp2 = DeferWindowPos(
            hdwp,
            hwnd,
            ptr::null_mut(),
            170,
            180,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        assert!(!hdwp2.is_null(), "DeferWindowPos failed");
        assert_ne!(EndDeferWindowPos(hdwp2), 0, "EndDeferWindowPos failed");
        let mut moved3: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        GetWindowRect(hwnd, &mut moved3);
        assert_eq!(moved3.left, 170, "deferred x applied");

        let mut placement: WINDOWPLACEMENT = std::mem::zeroed();
        placement.length = std::mem::size_of::<WINDOWPLACEMENT>() as u32;
        assert_ne!(
            GetWindowPlacement(hwnd, &mut placement),
            0,
            "GetWindowPlacement failed"
        );
        assert_ne!(
            SetWindowPlacement(hwnd, &placement),
            0,
            "SetWindowPlacement same failed"
        );

        eprintln!("BringWindowToTop result {}", BringWindowToTop(hwnd));

        let cascade = CascadeWindows(hwnd, 0, ptr::null(), 0, ptr::null());
        eprintln!("CascadeWindows result {cascade}");
        let tile = TileWindows(hwnd, 0, ptr::null(), 0, ptr::null());
        eprintln!("TileWindows result {tile}");
        let arrange = ArrangeIconicWindows(hwnd);
        eprintln!("ArrangeIconicWindows result {arrange}");

        CloseWindow(hwnd);
        eprintln!(
            "CloseWindow iconic={} err {}",
            IsIconic(hwnd),
            windows_sys::Win32::Foundation::GetLastError()
        );
        if IsIconic(hwnd) != 0 {
            OpenIcon(hwnd);
            eprintln!("OpenIcon restored iconic={}", IsIconic(hwnd));
        }
        eprintln!("IsZoomed {}", IsZoomed(hwnd));

        let show = ShowWindow(hwnd, SW_HIDE);
        eprintln!(
            "ShowWindow hide result {show} visible={}",
            IsWindowVisible(hwnd)
        );
        ShowWindowAsync(hwnd, SW_HIDE);
        eprintln!("ShowWindowAsync executed");

        let mut fw_copy = FLASHWINFO {
            cbSize: std::mem::size_of::<FLASHWINFO>() as u32,
            hwnd,
            dwFlags: FLASHW_ALL,
            uCount: 1,
            dwTimeout: 0,
        };
        eprintln!("FlashWindow result {}", FlashWindow(hwnd, 0));
        eprintln!("FlashWindowEx result {}", FlashWindowEx(&mut fw_copy));

        destroy_window(hwnd, &class);
    }
}

#[test]
fn hierarchy_enumeration_and_hit_testing_execute() {
    unsafe {
        let (parent, pclass) = make_window();
        let child = CreateWindowExW(
            0,
            pclass.as_ptr(),
            ptr::null(),
            WS_CHILD,
            0,
            0,
            50,
            50,
            parent,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(!child.is_null(), "child creation failed");

        assert_eq!(GetParent(child), parent, "child parent round-trips");
        assert_ne!(IsChild(parent, child), 0, "IsChild true");

        let ancestor = GetAncestor(child, GA_PARENT);
        assert_eq!(ancestor, parent, "GA_PARENT");
        let root = GetAncestor(child, GA_ROOT);
        eprintln!("GA_ROOT null={}", root.is_null());
        let rootowner = GetAncestor(child, GA_ROOTOWNER);
        eprintln!("GA_ROOTOWNER null={}", rootowner.is_null());

        let top = GetTopWindow(parent);
        eprintln!("GetTopWindow null={}", top.is_null());
        let gw_child = GetWindow(parent, GW_CHILD);
        assert_eq!(gw_child, child, "GW_CHILD");
        let gw_owner = GetWindow(child, GW_OWNER);
        eprintln!("GW_OWNER null={}", gw_owner.is_null());

        let last_popup = GetLastActivePopup(parent);
        eprintln!("GetLastActivePopup null={}", last_popup.is_null());
        let popup = AnyPopup();
        eprintln!("AnyPopup result {popup}");

        let old_parent = SetParent(child, ptr::null_mut());
        eprintln!("SetParent null old null={}", old_parent.is_null());
        let back = SetParent(child, parent);
        eprintln!("SetParent back null={}", back.is_null());
        assert_ne!(IsChild(parent, child), 0, "child back in hierarchy");

        static FOUND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
        unsafe extern "system" fn enum_child_cb(
            hwnd: windows_sys::Win32::Foundation::HWND,
            lparam: isize,
        ) -> i32 {
            if hwnd as isize == lparam {
                FOUND.store(1, std::sync::atomic::Ordering::SeqCst);
            }
            1
        }
        FOUND.store(0, std::sync::atomic::Ordering::SeqCst);
        let en = EnumChildWindows(parent, Some(enum_child_cb), child as isize);
        eprintln!("EnumChildWindows result {en}");
        assert_eq!(
            FOUND.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "child not enumerated"
        );

        static TOP_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        unsafe extern "system" fn enum_top_cb(
            _hwnd: windows_sys::Win32::Foundation::HWND,
            _lparam: isize,
        ) -> i32 {
            TOP_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            1
        }
        TOP_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
        EnumWindows(Some(enum_top_cb), 0);
        let count = TOP_COUNT.load(std::sync::atomic::Ordering::SeqCst);
        assert!(count > 0, "no top-level windows on the system?");
        eprintln!("EnumWindows counted {count}");

        let found = FindWindowW(pclass.as_ptr(), ptr::null());
        eprintln!("FindWindowW null={}", found.is_null());
        let found_exw = FindWindowExW(parent, ptr::null_mut(), pclass.as_ptr(), ptr::null());
        assert_eq!(found_exw, child, "FindWindowExW locates the child");
        let found_exa = FindWindowExA(parent, ptr::null_mut(), std::ptr::null(), std::ptr::null());
        eprintln!("FindWindowExA null={}", found_exa.is_null());
        let found_fwa = FindWindowA(std::ptr::null(), std::ptr::null());
        eprintln!(
            "FindWindowA null={} err {}",
            found_fwa.is_null(),
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut wrect: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        GetWindowRect(parent, &mut wrect);
        let center = windows_sys::Win32::Foundation::POINT {
            x: (wrect.left + wrect.right) / 2,
            y: (wrect.top + wrect.bottom) / 2,
        };
        let hit = WindowFromPoint(center);
        eprintln!("WindowFromPoint hit null={}", hit.is_null());
        let client_hit = ChildWindowFromPoint(
            parent,
            windows_sys::Win32::Foundation::POINT { x: 10, y: 10 },
        );
        eprintln!("ChildWindowFromPoint null={}", client_hit.is_null());
        let ex_hit = ChildWindowFromPointEx(
            parent,
            windows_sys::Win32::Foundation::POINT { x: 10, y: 10 },
            CWP_ALL,
        );
        eprintln!("ChildWindowFromPointEx null={}", ex_hit.is_null());

        let id = GetDlgCtrlID(child);
        eprintln!("GetDlgCtrlID {id}");
        let item = GetDlgItem(parent, id);
        eprintln!("GetDlgItem null={}", item.is_null());
        let mut translated = 0i32;
        let item_int = GetDlgItemInt(parent, id, &mut translated, 0);
        eprintln!("GetDlgItemInt {item_int}");
        let mut buf = [0u16; 32];
        let item_text = GetDlgItemTextW(parent, id, buf.as_mut_ptr(), 32);
        eprintln!("GetDlgItemTextW len {item_text}");
        let mut bufa = [0u8; 32];
        let item_texta = GetDlgItemTextA(parent, id, bufa.as_mut_ptr(), 32);
        eprintln!("GetDlgItemTextA len {item_texta}");

        destroy_window(parent, &pclass);
    }
}

#[test]
fn properties_text_and_info_execute() {
    unsafe {
        let (hwnd, class) = make_window();

        let prop_name = wide_string("kikizake-prop");
        let prop_name_a: Vec<u8> = b"kikizake-propa\0".to_vec();
        assert_ne!(
            SetPropW(hwnd, prop_name.as_ptr(), 0x1234isize as _),
            0,
            "SetPropW failed"
        );
        let got = GetPropW(hwnd, prop_name.as_ptr());
        assert_eq!(got as usize, 0x1234, "GetPropW round-trips");
        assert_ne!(
            SetPropA(hwnd, prop_name_a.as_ptr(), 0x4321isize as _),
            0,
            "SetPropA failed"
        );
        let got_a = GetPropA(hwnd, prop_name_a.as_ptr());
        assert_eq!(got_a as usize, 0x4321, "GetPropA round-trips");

        static PROP_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        unsafe extern "system" fn prop_cb(
            _hwnd: windows_sys::Win32::Foundation::HWND,
            _str: windows_sys::core::PCWSTR,
            _data: windows_sys::Win32::Foundation::HANDLE,
        ) -> i32 {
            PROP_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            1
        }
        PROP_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
        EnumPropsW(hwnd, Some(prop_cb));
        let count = PROP_COUNT.load(std::sync::atomic::Ordering::SeqCst);
        assert!(count >= 1, "props enumerated ({count})");

        unsafe extern "system" fn prop_ex_cb(
            _hwnd: windows_sys::Win32::Foundation::HWND,
            _str: windows_sys::core::PCWSTR,
            _data: windows_sys::Win32::Foundation::HANDLE,
            _lp: usize,
        ) -> i32 {
            1
        }
        let ex_result = EnumPropsExW(hwnd, Some(prop_ex_cb), 0);
        eprintln!("EnumPropsExW result {ex_result}");
        unsafe extern "system" fn prop_ex_a_cb(
            _hwnd: windows_sys::Win32::Foundation::HWND,
            _str: windows_sys::core::PCSTR,
            _data: windows_sys::Win32::Foundation::HANDLE,
            _lp: usize,
        ) -> i32 {
            1
        }
        let exa_result = EnumPropsExA(hwnd, Some(prop_ex_a_cb), 0);
        eprintln!("EnumPropsExA result {exa_result}");
        unsafe extern "system" fn prop_a_cb(
            _hwnd: windows_sys::Win32::Foundation::HWND,
            _str: windows_sys::core::PCSTR,
            _data: windows_sys::Win32::Foundation::HANDLE,
        ) -> i32 {
            1
        }
        EnumPropsA(hwnd, Some(prop_a_cb));

        let removed = RemovePropW(hwnd, prop_name.as_ptr());
        assert_eq!(removed as usize, 0x1234, "RemovePropW returns the data");
        let removed_a = RemovePropA(hwnd, prop_name_a.as_ptr());
        assert_eq!(removed_a as usize, 0x4321, "RemovePropA returns the data");
        assert!(GetPropW(hwnd, prop_name.as_ptr()).is_null(), "prop removed");

        let title = wide_string("kikizake-title");
        assert_ne!(
            SetWindowTextW(hwnd, title.as_ptr()),
            0,
            "SetWindowTextW failed"
        );
        assert_eq!(GetWindowTextLengthW(hwnd), 14, "wide text length");
        let mut wbuf = [0u16; 32];
        let copied = GetWindowTextW(hwnd, wbuf.as_mut_ptr(), 32);
        assert_eq!(copied, 14);
        assert_eq!(String::from_utf16_lossy(&wbuf[..14]), "kikizake-title");

        let title_a: Vec<u8> = b"ansi-title\0".to_vec();
        assert_ne!(
            SetWindowTextA(hwnd, title_a.as_ptr()),
            0,
            "SetWindowTextA failed"
        );
        assert_eq!(GetWindowTextLengthA(hwnd), 10, "ansi text length");
        let mut abuf = [0u8; 32];
        let copied_a = GetWindowTextA(hwnd, abuf.as_mut_ptr(), 32);
        assert_eq!(copied_a, 10);

        let mut modbuf = [0u16; 260];
        let modlen = GetWindowModuleFileNameW(hwnd, modbuf.as_mut_ptr(), 260);
        eprintln!("GetWindowModuleFileNameW len {modlen}");
        let mut modbufa = [0u8; 260];
        let modlena = GetWindowModuleFileNameA(hwnd, modbufa.as_mut_ptr(), 260);
        eprintln!("GetWindowModuleFileNameA len {modlena}");

        let mut pid = 0u32;
        let tid = GetWindowThreadProcessId(hwnd, &mut pid);
        assert_ne!(tid, 0, "thread id nonzero");
        assert_eq!(pid, std::process::id(), "process id is ours");

        destroy_window(hwnd, &class);
    }
}

#[test]
fn class_window_longs_and_info_structs_execute() {
    unsafe {
        let (hwnd, class) = make_window();

        let class_long = GetClassLongW(hwnd, GCW_ATOM);
        assert_ne!(class_long, 0, "class atom nonzero");
        let class_long_a = GetClassLongA(hwnd, GCW_ATOM);
        assert_eq!(class_long_a, class_long, "ansi twin agrees");
        // windows-sys only exposes the LongPtr class accessors on 64-bit; the real
        // user32 exports them on x86 too, so resolve dynamically there.
        #[cfg(target_arch = "x86_64")]
        {
            eprintln!("GetClassLongPtrW {:#x}", GetClassLongPtrW(hwnd, GCW_ATOM));
            eprintln!("GetClassLongPtrA {:#x}", GetClassLongPtrA(hwnd, GCW_ATOM));
        }
        #[cfg(target_arch = "x86")]
        {
            type ClsPtrFn =
                unsafe extern "system" fn(windows_sys::Win32::Foundation::HWND, i32) -> usize;
            let user32 = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(
                wide_string("user32.dll").as_ptr(),
            );
            let fw = windows_sys::Win32::System::LibraryLoader::GetProcAddress(
                user32,
                windows_sys::core::s!("GetClassLongPtrW"),
            );
            let fa = windows_sys::Win32::System::LibraryLoader::GetProcAddress(
                user32,
                windows_sys::core::s!("GetClassLongPtrA"),
            );
            if let (Some(fw), Some(fa)) = (fw, fa) {
                let fw: ClsPtrFn = std::mem::transmute(fw);
                let fa: ClsPtrFn = std::mem::transmute(fa);
                eprintln!("GetClassLongPtrW {:#x}", fw(hwnd, GCW_ATOM));
                eprintln!("GetClassLongPtrA {:#x}", fa(hwnd, GCW_ATOM));
            }
        }
        let mut cname = [0u16; 64];
        let cnlen = GetClassNameW(hwnd, cname.as_mut_ptr(), 64);
        assert!(cnlen > 0, "GetClassNameW returns the class name");
        eprintln!(
            "class name {}",
            String::from_utf16_lossy(&cname[..cnlen as usize])
        );
        let mut cnamea = [0u8; 64];
        let cnlena = GetClassNameA(hwnd, cnamea.as_mut_ptr(), 64);
        assert!(cnlena > 0, "GetClassNameA returns the class name");
        eprintln!("GetClassWord atom {:#x}", GetClassWord(hwnd, GCW_ATOM));

        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        assert_ne!(style & WS_OVERLAPPEDWINDOW, 0, "window style round-trips");
        let style_a = GetWindowLongA(hwnd, GWL_STYLE) as u32;
        assert_eq!(style_a, style, "ansi twin agrees");
        let old_style = SetWindowLongW(hwnd, GWL_STYLE, style as i32);
        eprintln!("SetWindowLongW same result {old_style:#x}");
        let old_style_a = SetWindowLongA(hwnd, GWL_STYLE, style as i32);
        eprintln!("SetWindowLongA same result {old_style_a:#x}");
        eprintln!("SetWindowWord result {}", SetWindowWord(hwnd, GWL_ID, 7));
        eprintln!("GetWindowWord {}", GetWindowWord(hwnd, GWL_ID));

        let lptr = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
        assert_ne!(lptr, 0, "window proc nonzero");
        eprintln!(
            "GetWindowLongPtrA {:#x}",
            GetWindowLongPtrA(hwnd, GWLP_WNDPROC)
        );
        let user_data = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0x5150);
        assert_eq!(
            GetWindowLongPtrW(hwnd, GWLP_USERDATA),
            0x5150,
            "user data round-trips"
        );
        eprintln!(
            "SetWindowLongPtrA {}",
            SetWindowLongPtrA(hwnd, GWLP_USERDATA, 0x5150)
        );
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, user_data);

        let mut wi: WINDOWINFO = std::mem::zeroed();
        wi.cbSize = std::mem::size_of::<WINDOWINFO>() as u32;
        assert_ne!(GetWindowInfo(hwnd, &mut wi), 0, "GetWindowInfo failed");

        let mut tbi: TITLEBARINFO = std::mem::zeroed();
        tbi.cbSize = std::mem::size_of::<TITLEBARINFO>() as u32;
        assert_ne!(GetTitleBarInfo(hwnd, &mut tbi), 0, "GetTitleBarInfo failed");

        let mut gui: GUITHREADINFO = std::mem::zeroed();
        gui.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
        eprintln!("GetGUIThreadInfo result {}", GetGUIThreadInfo(0, &mut gui));

        let mut sbi: SCROLLBARINFO = std::mem::zeroed();
        sbi.cbSize = std::mem::size_of::<SCROLLBARINFO>() as u32;
        eprintln!(
            "GetScrollBarInfo result {}",
            GetScrollBarInfo(hwnd, OBJID_HSCROLL as i32, &mut sbi)
        );

        let mut si: SCROLLINFO = std::mem::zeroed();
        si.cbSize = std::mem::size_of::<SCROLLINFO>() as u32;
        si.fMask = SIF_ALL;
        eprintln!(
            "GetScrollInfo result {}",
            GetScrollInfo(hwnd, SB_HORZ as i32, &mut si)
        );
        eprintln!("GetScrollPos {}", GetScrollPos(hwnd, SB_HORZ as i32));
        let mut range_min = 0i32;
        let mut range_max = 0i32;
        eprintln!(
            "GetScrollRange result {}",
            GetScrollRange(hwnd, SB_HORZ as i32, &mut range_min, &mut range_max)
        );
        eprintln!(
            "SetScrollPos result {}",
            SetScrollPos(hwnd, SB_HORZ as i32, 0, 1)
        );
        let mut set_si: SCROLLINFO = std::mem::zeroed();
        set_si.cbSize = std::mem::size_of::<SCROLLINFO>() as u32;
        set_si.fMask = SIF_RANGE | SIF_PAGE;
        set_si.nMin = 0;
        set_si.nMax = 100;
        set_si.nPage = 10;
        eprintln!(
            "SetScrollInfo result {}",
            SetScrollInfo(hwnd, SB_HORZ as i32, &set_si, 1)
        );

        eprintln!("IsWindowUnicode {}", IsWindowUnicode(hwnd));
        eprintln!("IsWindowArranged {}", IsWindowArranged(hwnd));
        let metrics = GetSystemMetrics(SM_CXSCREEN);
        assert!(metrics > 0, "screen width positive");

        let mut affinity = 0u32;
        let aff_ok = GetWindowDisplayAffinity(hwnd, &mut affinity);
        eprintln!("GetWindowDisplayAffinity result {aff_ok} affinity {affinity}");
        eprintln!(
            "SetWindowDisplayAffinity same result {}",
            SetWindowDisplayAffinity(hwnd, affinity)
        );

        let anchor_point = windows_sys::Win32::Foundation::POINT { x: 100, y: 100 };
        let size = windows_sys::Win32::Foundation::SIZE { cx: 50, cy: 50 };
        let mut popup_rect: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        let calc = CalculatePopupWindowPosition(
            &anchor_point,
            &size,
            TPM_CENTERALIGN,
            ptr::null(),
            &mut popup_rect,
        );
        eprintln!(
            "CalculatePopupWindowPosition result {calc} at {},{}",
            popup_rect.left, popup_rect.top
        );

        destroy_window(hwnd, &class);
    }
}

#[test]
fn thread_scoped_hooks_execute_and_unhook() {
    unsafe {
        unsafe extern "system" fn hook_proc(code: i32, wparam: usize, lparam: isize) -> isize {
            CallNextHookEx(ptr::null_mut(), code, wparam, lparam)
        }

        let tid = windows_sys::Win32::System::Threading::GetCurrentThreadId();
        let hook = SetWindowsHookExW(WH_CALLWNDPROC as i32, Some(hook_proc), ptr::null_mut(), tid);
        assert!(
            !hook.is_null(),
            "thread-scoped hook installs (err {})",
            windows_sys::Win32::Foundation::GetLastError()
        );
        assert_ne!(UnhookWindowsHookEx(hook), 0, "unhook succeeds");

        let hook_a =
            SetWindowsHookExA(WH_CALLWNDPROC as i32, Some(hook_proc), ptr::null_mut(), tid);
        assert!(!hook_a.is_null(), "ansi thread-scoped hook installs");
        assert_ne!(UnhookWindowsHookEx(hook_a), 0);

        // legacy hook install/remove pair (obsolete but still exported)
        let legacy = SetWindowsHookW(WH_MSGFILTER as i32, Some(hook_proc));
        eprintln!("SetWindowsHookW null={}", legacy.is_null());
        if !legacy.is_null() {
            let un = UnhookWindowsHook(WH_MSGFILTER as i32, Some(hook_proc));
            eprintln!("UnhookWindowsHook result {un}");
        }
        let legacy_a = SetWindowsHookA(WH_MSGFILTER as i32, Some(hook_proc));
        eprintln!("SetWindowsHookA null={}", legacy_a.is_null());
        if !legacy_a.is_null() {
            UnhookWindowsHook(WH_MSGFILTER as i32, Some(hook_proc));
        }

        // CallNextHookEx and CallMsgFilter without an active hook - genuine entry execution
        let cnh = CallNextHookEx(ptr::null_mut(), 0, 0, 0);
        eprintln!("CallNextHookEx no-hook result {cnh}");
        let msg = MSG {
            hwnd: ptr::null_mut(),
            message: 0,
            wParam: 0,
            lParam: 0,
            time: 0,
            pt: windows_sys::Win32::Foundation::POINT { x: 0, y: 0 },
        };
        let cmf = CallMsgFilterW(&msg as *const _ as *mut _, 0);
        eprintln!("CallMsgFilterW result {cmf}");
        let cmfa = CallMsgFilterA(&msg as *const _ as *mut _, 0);
        eprintln!("CallMsgFilterA result {cmfa}");
    }
}
