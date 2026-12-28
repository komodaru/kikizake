#![cfg(windows)]

mod native {
    pub mod dynamic;
}

use std::mem::transmute;
use std::ptr;

use native::dynamic::Module;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::NetworkManagement::WindowsNetworkVirtualization::WNV_NOTIFICATION_PARAM;
use windows_sys::Win32::System::IO::OVERLAPPED;

type WnvOpenFn = unsafe extern "system" fn() -> HANDLE;
type WnvRequestNotificationFn = unsafe extern "system" fn(
    HANDLE,
    *mut WNV_NOTIFICATION_PARAM,
    *mut OVERLAPPED,
    *mut u32,
) -> u32;

#[test]
fn wnv_open_and_invalid_notification_request_execute() {
    let Some(module) = Module::load(b"wnvapi.dll\0") else {
        eprintln!("skip: wnvapi.dll is not installed");
        return;
    };
    let (Some(open), Some(request)) = (
        module.proc(b"WnvOpen\0"),
        module.proc(b"WnvRequestNotification\0"),
    ) else {
        eprintln!("skip: wnvapi.dll lacks the expected exports");
        return;
    };
    let open: WnvOpenFn = unsafe { transmute(open) };
    let request: WnvRequestNotificationFn = unsafe { transmute(request) };

    unsafe {
        let handle = open();
        if !handle.is_null() {
            assert_ne!(CloseHandle(handle), 0);
        }

        let mut notification = WNV_NOTIFICATION_PARAM::default();
        let mut transferred = 0;
        assert_ne!(
            request(
                ptr::null_mut(),
                &raw mut notification,
                ptr::null_mut(),
                &raw mut transferred,
            ),
            0
        );
    }
}
