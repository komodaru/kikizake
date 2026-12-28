#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::System::Shutdown::*;

// Zero flags mean EWX_LOGOFF. Disabling shutdown privileges cannot prevent logoff.
// Keep every session-changing API reference-only, even in elevated test runs.
#[test]
fn shutdown_api_bindings_are_available() {
    const _: unsafe extern "system" fn(u32, u32) -> windows_sys::core::BOOL = ExitWindowsEx;
    const _: unsafe extern "system" fn() -> windows_sys::core::BOOL = LockWorkStation;
    let _ = (
        InitiateSystemShutdownW,
        InitiateSystemShutdownA,
        InitiateSystemShutdownExW,
        InitiateSystemShutdownExA,
        InitiateShutdownW,
        InitiateShutdownA,
        AbortSystemShutdownW,
        AbortSystemShutdownA,
    );
}

#[test]
fn check_hiberboot_status() {
    let mut enabled = false;
    let result = unsafe { CheckForHiberboot(&mut enabled, false) };
    eprintln!("CheckForHiberboot result {result} enabled {enabled}");
}

#[test]
fn shutdown_block_reason_lifecycle_execute() {
    unsafe {
        let class: Vec<u16> = "Static".encode_utf16().chain(std::iter::once(0)).collect();
        let title: Vec<u16> = "kikizake-shutdown-test"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let wnd = windows_sys::Win32::UI::WindowsAndMessaging::CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            0,
            0,
            0,
            10,
            10,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(!wnd.is_null(), "CreateWindowExW failed");

        let reason: Vec<u16> = "kikizake native api test in progress"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let create_ok = ShutdownBlockReasonCreate(wnd, reason.as_ptr());
        eprintln!("ShutdownBlockReasonCreate result {create_ok}");

        let mut query_buf = vec![0u16; 256];
        let mut query_len = 256u32;
        let query_ok = ShutdownBlockReasonQuery(wnd, query_buf.as_mut_ptr(), &mut query_len);
        eprintln!("ShutdownBlockReasonQuery result {query_ok} len {query_len}");
        if query_ok != 0 {
            let len = query_buf.iter().position(|c| *c == 0).unwrap_or(0);
            let text = String::from_utf16_lossy(&query_buf[..len]);
            assert!(
                text.contains("kikizake"),
                "block reason not reflected: {text}"
            );
        }

        let destroy_ok = ShutdownBlockReasonDestroy(wnd);
        eprintln!("ShutdownBlockReasonDestroy result {destroy_ok}");
        windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(wnd);
    }
}
