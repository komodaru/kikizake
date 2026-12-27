#![cfg(windows)]

use std::mem::size_of;
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::{E_ACCESSDENIED, HWND, LPARAM, LRESULT, POINT, RECT, S_OK, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{LOGFONTW, MONITOR_DEFAULTTOPRIMARY, MonitorFromWindow};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentProcess;
use windows_sys::Win32::UI::Controls::CloseThemeData;
use windows_sys::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, AreDpiAwarenessContextsEqual, EnableNonClientDpiScaling,
    GetAwarenessFromDpiAwarenessContext, GetDialogControlDpiChangeBehavior,
    GetDialogDpiChangeBehavior, GetDpiAwarenessContextForProcess, GetDpiForMonitor,
    GetDpiForSystem, GetDpiForWindow, GetDpiFromDpiAwarenessContext, GetProcessDpiAwareness,
    GetSystemDpiForProcess, GetSystemMetricsForDpi, GetThreadDpiAwarenessContext,
    GetThreadDpiHostingBehavior, GetWindowDpiAwarenessContext, GetWindowDpiHostingBehavior,
    IsValidDpiAwarenessContext, LogicalToPhysicalPointForPerMonitorDPI, OpenThemeDataForDpi,
    PhysicalToLogicalPointForPerMonitorDPI, SetDialogControlDpiChangeBehavior,
    SetDialogDpiChangeBehavior, SetProcessDpiAwareness, SetProcessDpiAwarenessContext,
    SetThreadDpiAwarenessContext, SetThreadDpiHostingBehavior, SystemParametersInfoForDpi,
    DCDC_DISABLE_FONT_UPDATE, DDC_DISABLE_ALL, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    DPI_AWARENESS_CONTEXT_SYSTEM_AWARE, DPI_AWARENESS_CONTEXT_UNAWARE,
    DPI_AWARENESS_PER_MONITOR_AWARE, DPI_AWARENESS_SYSTEM_AWARE, DPI_HOSTING_BEHAVIOR_INVALID,
    DPI_HOSTING_BEHAVIOR_MIXED, MDT_EFFECTIVE_DPI, PROCESS_DPI_UNAWARE,
    PROCESS_PER_MONITOR_DPI_AWARE, PROCESS_SYSTEM_DPI_AWARE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateDialogIndirectParamW, CreateWindowExW, DLGTEMPLATE, DefWindowProcW, DestroyWindow,
    RegisterClassExW, SPI_GETICONTITLELOGFONT, SM_CXSCREEN, UnregisterClassW, WM_NCCREATE,
    WNDCLASSEXW, WS_CHILD, WS_OVERLAPPEDWINDOW,
};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

static NONCLIENT_DPI_SCALING: AtomicUsize = AtomicUsize::new(usize::MAX);

unsafe extern "system" fn dpi_probe_window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        if message == WM_NCCREATE {
            let result = EnableNonClientDpiScaling(window);
            NONCLIENT_DPI_SCALING.store(result as usize, Ordering::SeqCst);
        }
        DefWindowProcW(window, message, wparam, lparam)
    }
}

unsafe extern "system" fn empty_dialog_proc(
    _window: HWND,
    _message: u32,
    _wparam: WPARAM,
    _lparam: LPARAM,
) -> isize {
    0
}

fn empty_dialog_template() -> Vec<u32> {
    let mut storage = vec![0u32; 8];
    let template = DLGTEMPLATE {
        style: WS_OVERLAPPEDWINDOW,
        dwExtendedStyle: 0,
        cdit: 0,
        x: 0,
        y: 0,
        cx: 160,
        cy: 100,
    };
    unsafe {
        ptr::write_unaligned(storage.as_mut_ptr().cast::<DLGTEMPLATE>(), template);
    }
    storage
}

#[test]
fn hi_dpi_process_thread_window_dialog_theme_and_monitor_queries_execute() {
    unsafe {
        let process = GetCurrentProcess();
        let context_was_set = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) != 0;
        let legacy_result = SetProcessDpiAwareness(PROCESS_PER_MONITOR_DPI_AWARE);
        assert!(context_was_set || legacy_result == S_OK);
        assert!(legacy_result == S_OK || legacy_result == E_ACCESSDENIED);

        let mut process_awareness = PROCESS_DPI_UNAWARE;
        assert_eq!(GetProcessDpiAwareness(process, &raw mut process_awareness), S_OK);
        assert!(matches!(
            process_awareness,
            PROCESS_DPI_UNAWARE | PROCESS_SYSTEM_DPI_AWARE | PROCESS_PER_MONITOR_DPI_AWARE
        ));
        let process_context = GetDpiAwarenessContextForProcess(process);
        assert_ne!(IsValidDpiAwarenessContext(process_context), 0);
        assert_ne!(GetDpiForSystem(), 0);
        assert_ne!(GetSystemDpiForProcess(process), 0);

        let original_context = GetThreadDpiAwarenessContext();
        assert_ne!(IsValidDpiAwarenessContext(original_context), 0);
        let previous_context = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        assert_ne!(IsValidDpiAwarenessContext(previous_context), 0);
        let system_context = GetThreadDpiAwarenessContext();
        assert_ne!(AreDpiAwarenessContextsEqual(system_context, DPI_AWARENESS_CONTEXT_SYSTEM_AWARE), 0);
        assert_eq!(AreDpiAwarenessContextsEqual(system_context, DPI_AWARENESS_CONTEXT_UNAWARE), 0);
        assert_eq!(GetAwarenessFromDpiAwarenessContext(system_context), DPI_AWARENESS_SYSTEM_AWARE);
        assert_ne!(GetDpiFromDpiAwarenessContext(system_context), 0);
        assert_ne!(IsValidDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2), 0);

        let original_hosting = GetThreadDpiHostingBehavior();
        assert_ne!(original_hosting, DPI_HOSTING_BEHAVIOR_INVALID);
        let previous_hosting = SetThreadDpiHostingBehavior(DPI_HOSTING_BEHAVIOR_MIXED);
        assert_ne!(previous_hosting, DPI_HOSTING_BEHAVIOR_INVALID);
        assert_eq!(GetThreadDpiHostingBehavior(), DPI_HOSTING_BEHAVIOR_MIXED);

        assert!(!SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).is_null());

        let class_name = wide("kikizake-hidpi-window");
        let title = wide("kikizake hidpi probe");
        let instance = GetModuleHandleW(ptr::null());
        assert!(!instance.is_null());
        let mut window_class = WNDCLASSEXW::default();
        window_class.cbSize = size_of::<WNDCLASSEXW>() as u32;
        window_class.lpfnWndProc = Some(dpi_probe_window_proc);
        window_class.hInstance = instance;
        window_class.lpszClassName = class_name.as_ptr();
        let class_atom = RegisterClassExW(&raw const window_class);
        assert_ne!(class_atom, 0);

        let window = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            240,
            160,
            ptr::null_mut(),
            ptr::null_mut(),
            instance,
            ptr::null(),
        );
        assert!(!window.is_null());
        assert_eq!(NONCLIENT_DPI_SCALING.load(Ordering::SeqCst), 1);

        let window_context = GetWindowDpiAwarenessContext(window);
        assert_ne!(IsValidDpiAwarenessContext(window_context), 0);
        assert_eq!(GetAwarenessFromDpiAwarenessContext(window_context), DPI_AWARENESS_PER_MONITOR_AWARE);
        let window_dpi = GetDpiForWindow(window);
        assert_ne!(window_dpi, 0);
        assert_ne!(GetWindowDpiHostingBehavior(window), DPI_HOSTING_BEHAVIOR_INVALID);

        let mut adjusted = RECT { left: 0, top: 0, right: 100, bottom: 80 };
        assert_ne!(AdjustWindowRectExForDpi(&raw mut adjusted, WS_OVERLAPPEDWINDOW, 0, 0, window_dpi), 0);
        assert!(adjusted.right - adjusted.left >= 100);
        assert!(GetSystemMetricsForDpi(SM_CXSCREEN, window_dpi) > 0);
        let mut font = LOGFONTW::default();
        assert_ne!(
            SystemParametersInfoForDpi(
                SPI_GETICONTITLELOGFONT,
                size_of::<LOGFONTW>() as u32,
                (&raw mut font).cast(),
                0,
                window_dpi,
            ),
            0
        );

        let mut point = POINT { x: 20, y: 20 };
        assert_ne!(LogicalToPhysicalPointForPerMonitorDPI(window, &raw mut point), 0);
        assert_ne!(PhysicalToLogicalPointForPerMonitorDPI(window, &raw mut point), 0);

        let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTOPRIMARY);
        assert!(!monitor.is_null());
        let mut monitor_xdpi = 0;
        let mut monitor_ydpi = 0;
        assert_eq!(
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &raw mut monitor_xdpi, &raw mut monitor_ydpi),
            S_OK
        );
        assert_ne!(monitor_xdpi, 0);
        assert_ne!(monitor_ydpi, 0);

        let button = wide("BUTTON");
        let theme = OpenThemeDataForDpi(window, button.as_ptr(), window_dpi);
        assert_ne!(theme, 0);
        assert_eq!(CloseThemeData(theme), S_OK);

        let dialog_template = empty_dialog_template();
        let dialog = CreateDialogIndirectParamW(
            instance,
            dialog_template.as_ptr().cast(),
            ptr::null_mut(),
            Some(empty_dialog_proc),
            0,
        );
        assert!(!dialog.is_null());
        assert_ne!(SetDialogDpiChangeBehavior(dialog, DDC_DISABLE_ALL, DDC_DISABLE_ALL), 0);
        assert_eq!(GetDialogDpiChangeBehavior(dialog) & DDC_DISABLE_ALL, DDC_DISABLE_ALL);

        let control = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_CHILD,
            0,
            0,
            20,
            20,
            dialog,
            ptr::null_mut(),
            instance,
            ptr::null(),
        );
        assert!(!control.is_null());
        assert_ne!(
            SetDialogControlDpiChangeBehavior(control, DCDC_DISABLE_FONT_UPDATE, DCDC_DISABLE_FONT_UPDATE),
            0
        );
        assert_eq!(
            GetDialogControlDpiChangeBehavior(control) & DCDC_DISABLE_FONT_UPDATE,
            DCDC_DISABLE_FONT_UPDATE
        );

        assert_ne!(DestroyWindow(dialog), 0);
        assert_ne!(DestroyWindow(window), 0);
        assert_ne!(UnregisterClassW(class_name.as_ptr(), instance), 0);
        assert_eq!(SetThreadDpiHostingBehavior(original_hosting), DPI_HOSTING_BEHAVIOR_MIXED);
        SetThreadDpiAwarenessContext(original_context);
    }
}
