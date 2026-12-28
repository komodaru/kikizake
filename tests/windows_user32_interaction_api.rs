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
        let class = wide_string(&format!("kikizake-int-{}-{}", std::process::id(), n));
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
fn system_parameters_info_get_actions_execute() {
    unsafe {
        // only GET actions are exercised - nothing on the machine is reconfigured
        let mut border = 0i32;
        let ok = SystemParametersInfoW(SPI_GETBORDER, 0, &mut border as *mut _ as *mut _, 0);
        assert_ne!(ok, 0, "SystemParametersInfoW GETBORDER failed");
        eprintln!("border {border}");

        let mut flatmenu = 0i32;
        let ok2 = SystemParametersInfoW(SPI_GETFLATMENU, 0, &mut flatmenu as *mut _ as *mut _, 0);
        eprintln!("SystemParametersInfoW flatmenu result {ok2}");

        let mut wv = windows_sys::Win32::Foundation::RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let ok3 = SystemParametersInfoA(SPI_GETWORKAREA, 0, &mut wv as *mut _ as *mut _, 0);
        assert_ne!(ok3, 0, "SystemParametersInfoA GETWORKAREA failed");
        eprintln!("work area {}x{}", wv.right - wv.left, wv.bottom - wv.top);
    }
}

#[test]
fn foreground_layered_and_scroll_execute() {
    unsafe {
        let (hwnd, class) = make_window();

        // hidden window cannot actually steal foreground - genuine execution, no effect
        let sfw = SetForegroundWindow(hwnd);
        eprintln!("SetForegroundWindow hidden result {sfw}");
        let asfw = AllowSetForegroundWindow(std::process::id());
        eprintln!("AllowSetForegroundWindow own-pid result {asfw}");
        // LSFW_UNLOCK is the resting state - restores nothing because nothing was locked
        let lock = LockSetForegroundWindow(LSFW_UNLOCK);
        eprintln!("LockSetForegroundWindow unlock result {lock}");
        SwitchToThisWindow(hwnd, 0);
        eprintln!("SwitchToThisWindow hidden executed");

        // layered attributes on a hidden window - nothing visible
        let mut key = 0u32;
        let mut alpha = 0u8;
        let mut flags = 0u32;
        let gl = GetLayeredWindowAttributes(
            hwnd,
            &mut key,
            &mut alpha,
            &mut flags as *mut u32 as *mut LAYERED_WINDOW_ATTRIBUTES_FLAGS,
        );
        eprintln!("GetLayeredWindowAttributes result {gl}");
        let sl =
            SetLayeredWindowAttributes(hwnd, key, alpha, flags as LAYERED_WINDOW_ATTRIBUTES_FLAGS);
        eprintln!("SetLayeredWindowAttributes same result {sl}");

        // scrolling inside the hidden window's own dc
        let dc = windows_sys::Win32::Graphics::Gdi::GetDC(hwnd);
        assert!(!dc.is_null());
        let mut uprect: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        let sd = ScrollDC(
            dc,
            4,
            4,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            &mut uprect,
        );
        eprintln!("ScrollDC result {sd}");
        windows_sys::Win32::Graphics::Gdi::ReleaseDC(hwnd, dc);
        let sw = ScrollWindow(hwnd, 4, 4, ptr::null(), ptr::null());
        eprintln!("ScrollWindow result {sw}");
        let swx = ScrollWindowEx(
            hwnd,
            2,
            2,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null_mut(),
            0,
        );
        eprintln!("ScrollWindowEx result {swx}");

        // visual-state calls on a hidden window are no-ops visually
        let aw = AnimateWindow(hwnd, 1, AW_HIDE);
        eprintln!("AnimateWindow hidden result {aw}");
        let sop = ShowOwnedPopups(hwnd, 1);
        eprintln!("ShowOwnedPopups result {sop}");

        // class long mutation - write back the same value immediately
        let cur = GetClassLongW(hwnd, GCL_STYLE);
        let old = SetClassLongW(hwnd, GCL_STYLE, cur as i32);
        eprintln!("SetClassLongW same result {old:#x}");
        let cur_a = GetClassLongA(hwnd, GCL_STYLE);
        let old_a = SetClassLongA(hwnd, GCL_STYLE, cur_a as i32);
        eprintln!("SetClassLongA same result {old_a:#x}");
        let curp = GetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND);
        let _ = curp;
        let word_old = SetClassWord(hwnd, GCW_ATOM, GetClassWord(hwnd, GCW_ATOM));
        eprintln!("SetClassWord same result {word_old}");

        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}

#[test]
fn device_notification_and_process_flags_execute() {
    unsafe {
        let (hwnd, class) = make_window();

        // device notification registration on our own window, removed before exit
        let mut filter: DEV_BROADCAST_DEVICEINTERFACE_W = std::mem::zeroed();
        filter.dbcc_size = std::mem::size_of::<DEV_BROADCAST_DEVICEINTERFACE_W>() as u32;
        filter.dbcc_devicetype = DBT_DEVTYP_DEVICEINTERFACE;
        let notif = RegisterDeviceNotificationW(
            hwnd as _,
            &filter as *const _ as *const _,
            DEVICE_NOTIFY_WINDOW_HANDLE,
        );
        eprintln!(
            "RegisterDeviceNotificationW null={} err {}",
            notif.is_null(),
            windows_sys::Win32::Foundation::GetLastError()
        );
        if !notif.is_null() {
            let un = UnregisterDeviceNotification(notif);
            eprintln!("UnregisterDeviceNotification result {un}");
        }
        let mut filter_a: DEV_BROADCAST_DEVICEINTERFACE_A = std::mem::zeroed();
        filter_a.dbcc_size = std::mem::size_of::<DEV_BROADCAST_DEVICEINTERFACE_A>() as u32;
        filter_a.dbcc_devicetype = DBT_DEVTYP_DEVICEINTERFACE;
        let notif_a = RegisterDeviceNotificationA(
            hwnd as _,
            &filter_a as *const _ as *const _,
            DEVICE_NOTIFY_WINDOW_HANDLE,
        );
        eprintln!("RegisterDeviceNotificationA null={}", notif_a.is_null());
        if !notif_a.is_null() {
            UnregisterDeviceNotification(notif_a);
        }

        // process-wide but benign settings inside this short-lived process
        DisableProcessWindowsGhosting();
        eprintln!("DisableProcessWindowsGhosting executed");
        let dpi = SetProcessDPIAware();
        eprintln!("SetProcessDPIAware result {dpi}");
        let mut layout = 0u32;
        let gl_out = GetProcessDefaultLayout(&mut layout);
        eprintln!("GetProcessDefaultLayout result {gl_out} layout {layout}");
        let sl_out = SetProcessDefaultLayout(layout);
        eprintln!("SetProcessDefaultLayout same result {sl_out}");

        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}
