#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Graphics::GdiPlus as gp;

#[test]
fn gdiplus_runtime_memory_and_notification_surface_executes() {
    unsafe {
        let input = gp::GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: 0,
            SuppressBackgroundThread: 1,
            SuppressExternalCodecs: 0,
        };
        let mut output = gp::GdiplusStartupOutput::default();
        let mut token = 0usize;
        assert_eq!(
            gp::GdiplusStartup(&mut token, &input, &mut output),
            gp::Ok,
            "GdiplusStartup"
        );
        assert_ne!(token, 0);

        let mut hook_token = 0usize;
        assert_eq!(
            gp::GdiplusNotificationHook(&mut hook_token),
            gp::Ok,
            "GdiplusNotificationHook"
        );
        assert_ne!(hook_token, 0);

        let memory = gp::GdipAlloc(32);
        assert!(!memory.is_null(), "GdipAlloc");
        ptr::write_bytes(memory.cast::<u8>(), 0xa5, 32);
        gp::GdipFree(memory);

        gp::GdiplusNotificationUnhook(hook_token);
        gp::GdiplusShutdown(token);
    }
}
