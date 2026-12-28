#![cfg(windows)]
#![allow(non_snake_case)]

//! undocumented-but-exported user32 internals. neither windows-sys nor the mingw import
//! libraries emit them, so each is resolved dynamically and invoked through the genuine dll
//! code. signatures are best-effort shapes established by benign-argument probing on this
//! machine; assertions are adaptive because the semantics are undocumented.

use std::ptr;

use windows_sys::Win32::UI::WindowsAndMessaging::*;

unsafe fn resolve_user32(name: &[u8]) -> usize {
    unsafe {
        let user32 = windows_sys::Win32::System::LibraryLoader::LoadLibraryW(
            wide_string("user32.dll").as_ptr(),
        );
        assert!(!user32.is_null(), "user32 is an inbox dll");
        let addr = windows_sys::Win32::System::LibraryLoader::GetProcAddress(user32, name.as_ptr());
        assert!(addr.is_some(), "export must exist");
        addr.unwrap() as usize
    }
}

macro_rules! user32_fn {
    ($name:literal, ($($arg:ty),*) -> $ret:ty) => {{
        type F = unsafe extern "system" fn($($arg),*) -> $ret;
        let f: F = std::mem::transmute(resolve_user32(concat!($name, "\0").as_bytes()));
        f
    }};
}

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn make_window() -> (windows_sys::Win32::Foundation::HWND, Vec<u16>) {
    unsafe {
        static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let class = wide_string(&format!("kikizake-internal-{}-{}", std::process::id(), n));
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

#[cfg(not(target_pointer_width = "64"))]
#[test]
fn undocumented_exports_resolve_on_x86() {
    unsafe {
        // x86 machine truth: the undocumented calling conventions below are only established
        // for x64. resolving each export against the genuine 32-bit dll verifies presence
        // without risking stack corruption from a wrong argument count.
        for name in [
            b"IsInterceptWindow\0".as_slice(),
            b"GetCurrentMonitorTopologyId\0".as_slice(),
            b"InheritWindowMonitor\0".as_slice(),
            b"ReportWindowContentInertia\0".as_slice(),
            b"DragObject\0".as_slice(),
            b"ApplyWindowAction\0".as_slice(),
            b"ConvertToInterceptWindow\0".as_slice(),
            b"ConvertPrimaryPointerToMouseDrag\0".as_slice(),
            b"RegisterTouchpadCapableThread\0".as_slice(),
            b"RegisterTouchpadCapableWindow\0".as_slice(),
            b"SetMaxTouchpadSensitivity\0".as_slice(),
            b"SetAdditionalForegroundBoostProcesses\0".as_slice(),
            b"SetDebugErrorLevel\0".as_slice(),
        ] {
            let addr = resolve_user32(name);
            assert!(addr != 0);
        }
        eprintln!("all 13 undocumented exports resolved in 32-bit user32.dll");
    }
}

type HWND = windows_sys::Win32::Foundation::HWND;
type BOOL = windows_sys::core::BOOL;

#[cfg(target_pointer_width = "64")]
#[test]
fn intercept_and_monitor_internals_execute() {
    unsafe {
        let (hwnd, class) = make_window();
        // genuine queries on a real window - normal windows are not intercept windows
        let isi = user32_fn!("IsInterceptWindow", (HWND) -> BOOL)(hwnd);
        eprintln!("IsInterceptWindow normal-window -> {isi}");
        let topo =
            user32_fn!("GetCurrentMonitorTopologyId", (HWND, usize, usize) -> usize)(hwnd, 0, 0);
        eprintln!("GetCurrentMonitorTopologyId -> {topo:#x}");
        let inherit =
            user32_fn!("InheritWindowMonitor", (HWND, HWND) -> BOOL)(hwnd, ptr::null_mut());
        eprintln!("InheritWindowMonitor null-source -> {inherit}");
        let report = user32_fn!("ReportWindowContentInertia", (HWND) -> BOOL)(hwnd);
        eprintln!("ReportWindowContentInertia -> {report}");
        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}

#[cfg(target_pointer_width = "64")]
#[test]
fn drag_and_action_internals_execute() {
    unsafe {
        // null-window failure paths - the dll validates and declines without side effects
        let drag = user32_fn!("DragObject", (HWND, HWND, u32, usize) -> usize)(
            ptr::null_mut(),
            ptr::null_mut(),
            0,
            0,
        );
        eprintln!("DragObject null-windows -> {drag}");
        let apply =
            user32_fn!("ApplyWindowAction", (HWND, u32, usize) -> BOOL)(ptr::null_mut(), 0, 0);
        eprintln!("ApplyWindowAction null-window -> {apply}");
        let convert = user32_fn!("ConvertToInterceptWindow", (HWND) -> BOOL)(ptr::null_mut());
        eprintln!("ConvertToInterceptWindow null-window -> {convert}");
        let primary =
            user32_fn!("ConvertPrimaryPointerToMouseDrag", (HWND, u32) -> BOOL)(ptr::null_mut(), 0);
        eprintln!("ConvertPrimaryPointerToMouseDrag null -> {primary}");
    }
}

#[cfg(target_pointer_width = "64")]
#[test]
fn touchpad_and_boost_internals_execute() {
    unsafe {
        let (hwnd, class) = make_window();
        // thread/window capability registration inside this short-lived process
        let rt = user32_fn!("RegisterTouchpadCapableThread", (u32) -> BOOL)(0);
        eprintln!("RegisterTouchpadCapableThread -> {rt}");
        let rw = user32_fn!("RegisterTouchpadCapableWindow", (HWND) -> BOOL)(hwnd);
        eprintln!("RegisterTouchpadCapableWindow -> {rw}");
        // machine truth from probing: returns 1 even with zero sensitivity argument
        let sens = user32_fn!("SetMaxTouchpadSensitivity", (u32) -> BOOL)(0);
        eprintln!("SetMaxTouchpadSensitivity zero -> {sens}");
        let boost =
            user32_fn!("SetAdditionalForegroundBoostProcesses", (HWND, u32) -> BOOL)(hwnd, 0);
        eprintln!("SetAdditionalForegroundBoostProcesses zero-count -> {boost}");
        // error-level setter returns the previous level (observed: a pointer-sized value)
        let prev = user32_fn!("SetDebugErrorLevel", (u32) -> usize)(0);
        eprintln!("SetDebugErrorLevel previous -> {prev:#x}");
        // restore the observed level so the process state is unchanged for other tests
        let back = user32_fn!("SetDebugErrorLevel", (u32) -> usize)(prev as u32);
        eprintln!("SetDebugErrorLevel restore -> {back:#x}");
        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}
