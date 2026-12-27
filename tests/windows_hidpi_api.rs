#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::HMONITOR;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn test_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

unsafe fn create_test_window() -> HWND {
    unsafe {
        let class_name = wide_string("KikizakeHiDpiTestWindow");
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(test_wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: ptr::null_mut(),
            hIcon: ptr::null_mut(),
            hCursor: ptr::null_mut(),
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        let _ = RegisterClassW(&wc);
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            class_name.as_ptr(),
            WS_OVERLAPPED,
            0,
            0,
            100,
            100,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(!hwnd.is_null(), "failed to create test window");
        hwnd
    }
}

#[test]
fn dpi_awareness_context_queries_and_thread_override_execute() {
    unsafe {
        assert_ne!(IsValidDpiAwarenessContext(DPI_AWARENESS_CONTEXT_UNAWARE), 0);
        assert_ne!(
            IsValidDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE),
            0
        );
        assert_ne!(
            IsValidDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2),
            0
        );
        assert_eq!(IsValidDpiAwarenessContext(1usize as _), 0);

        let process_context = GetDpiAwarenessContextForProcess(ptr::null_mut());
        assert_ne!(IsValidDpiAwarenessContext(process_context), 0);

        let thread_context = GetThreadDpiAwarenessContext();
        assert_ne!(IsValidDpiAwarenessContext(thread_context), 0);

        assert_ne!(
            AreDpiAwarenessContextsEqual(
                DPI_AWARENESS_CONTEXT_UNAWARE,
                DPI_AWARENESS_CONTEXT_UNAWARE
            ),
            0
        );
        assert_eq!(
            AreDpiAwarenessContextsEqual(
                DPI_AWARENESS_CONTEXT_UNAWARE,
                DPI_AWARENESS_CONTEXT_SYSTEM_AWARE
            ),
            0
        );

        assert_eq!(
            GetAwarenessFromDpiAwarenessContext(DPI_AWARENESS_CONTEXT_UNAWARE),
            DPI_AWARENESS_UNAWARE
        );
        assert_eq!(
            GetAwarenessFromDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE),
            DPI_AWARENESS_SYSTEM_AWARE
        );
        assert_eq!(
            GetAwarenessFromDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2),
            DPI_AWARENESS_PER_MONITOR_AWARE
        );

        assert_eq!(
            GetDpiFromDpiAwarenessContext(DPI_AWARENESS_CONTEXT_UNAWARE),
            96
        );
        let system_dpi = GetDpiFromDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        assert!(system_dpi >= 96);

        let hosting = GetThreadDpiHostingBehavior();
        assert!(hosting == DPI_HOSTING_BEHAVIOR_DEFAULT || hosting == DPI_HOSTING_BEHAVIOR_MIXED);

        let previous_hosting = SetThreadDpiHostingBehavior(DPI_HOSTING_BEHAVIOR_MIXED);
        assert_ne!(previous_hosting, DPI_HOSTING_BEHAVIOR_INVALID);
        assert_eq!(GetThreadDpiHostingBehavior(), DPI_HOSTING_BEHAVIOR_MIXED);
        let restore_hosting = SetThreadDpiHostingBehavior(previous_hosting);
        assert_ne!(restore_hosting, DPI_HOSTING_BEHAVIOR_INVALID);
        assert_eq!(GetThreadDpiHostingBehavior(), previous_hosting);

        let previous_context = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_UNAWARE);
        assert!(!previous_context.is_null());
        assert_eq!(
            AreDpiAwarenessContextsEqual(
                GetThreadDpiAwarenessContext(),
                DPI_AWARENESS_CONTEXT_UNAWARE
            ),
            1
        );
        SetThreadDpiAwarenessContext(previous_context);
    }
}

#[test]
fn window_monitor_and_system_dpi_queries_execute() {
    unsafe {
        let hwnd = create_test_window();

        assert_ne!(GetDpiForSystem(), 0);
        assert_ne!(GetDpiForWindow(hwnd), 0);
        assert_ne!(GetSystemDpiForProcess(ptr::null_mut()), 0);

        let window_context = GetWindowDpiAwarenessContext(hwnd);
        assert_ne!(IsValidDpiAwarenessContext(window_context), 0);
        let window_hosting = GetWindowDpiHostingBehavior(hwnd);
        assert_ne!(window_hosting, DPI_HOSTING_BEHAVIOR_INVALID);

        let monitor: HMONITOR = windows_sys::Win32::Graphics::Gdi::MonitorFromWindow(hwnd, 2);
        assert!(!monitor.is_null());
        let mut dpi_x = 0u32;
        let mut dpi_y = 0u32;
        let hr = GetDpiForMonitor(monitor, 0, &mut dpi_x, &mut dpi_y);
        assert_eq!(hr, 0, "GetDpiForMonitor failed with {hr:#x}");
        assert_ne!(dpi_x, 0);
        assert_eq!(dpi_x, dpi_y);

        let caption_height = GetSystemMetricsForDpi(SM_CYCAPTION, 96);
        assert!(caption_height > 0);
        let caption_height_hidpi = GetSystemMetricsForDpi(SM_CYCAPTION, 192);
        assert!(caption_height_hidpi >= caption_height);

        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 100,
            bottom: 100,
        };
        assert_ne!(
            AdjustWindowRectExForDpi(&mut rect, WS_OVERLAPPEDWINDOW as u32, 0, 0, 96),
            0
        );
        assert!(rect.right - rect.left >= 100);

        let mut nc_size = [0i32; 4];
        let spi_ok = SystemParametersInfoForDpi(
            SPI_GETNONCLIENTMETRICS,
            0,
            nc_size.as_mut_ptr().cast(),
            0,
            96,
        );
        eprintln!("SystemParametersInfoForDpi SPI_GETNONCLIENTMETRICS result {spi_ok}");

        let mut point = POINT { x: 10, y: 10 };
        let logical = LogicalToPhysicalPointForPerMonitorDPI(hwnd, &mut point);
        eprintln!(
            "LogicalToPhysicalPointForPerMonitorDPI result {logical} point {} {}",
            point.x, point.y
        );
        let physical = PhysicalToLogicalPointForPerMonitorDPI(hwnd, &mut point);
        eprintln!("PhysicalToLogicalPointForPerMonitorDPI result {physical}");

        let class = wide_string("Button");
        let theme = OpenThemeDataForDpi(hwnd, class.as_ptr(), 96);
        assert_ne!(theme, 0, "OpenThemeDataForDpi failed");
        let close_result = windows_sys::Win32::UI::Controls::CloseThemeData(theme);
        assert_eq!(close_result, 0);

        let nc_scaling = EnableNonClientDpiScaling(hwnd);
        eprintln!(
            "EnableNonClientDpiScaling result {nc_scaling} error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let control_behavior = GetDialogControlDpiChangeBehavior(hwnd);
        eprintln!("GetDialogControlDpiChangeBehavior on plain window {control_behavior}");
        let dialog_behavior = GetDialogDpiChangeBehavior(hwnd);
        eprintln!("GetDialogDpiChangeBehavior on plain window {dialog_behavior}");
        let set_control = SetDialogControlDpiChangeBehavior(hwnd, 0, 0);
        eprintln!("SetDialogControlDpiChangeBehavior on plain window {set_control}");
        let set_dialog = SetDialogDpiChangeBehavior(hwnd, 0, 0);
        eprintln!("SetDialogDpiChangeBehavior on plain window {set_dialog}");

        let mut awareness: i32 = -1;
        let hr = GetProcessDpiAwareness(ptr::null_mut(), &mut awareness);
        assert_eq!(hr, 0, "GetProcessDpiAwareness failed with {hr:#x}");
        assert!(awareness >= 0);

        let set_awareness_hr = SetProcessDpiAwareness(1);
        eprintln!(
            "SetProcessDpiAwareness result {set_awareness_hr:#x} (0 or access-denied expected)"
        );
        assert!(set_awareness_hr == 0 || set_awareness_hr == -2147024891);

        let set_context = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_UNAWARE);
        eprintln!("SetProcessDpiAwarenessContext result {set_context}");

        assert_ne!(
            windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd),
            0
        );
    }
}
