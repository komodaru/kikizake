#![cfg(windows)]

use std::mem::size_of;
use std::ptr;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemServices::{GC_ROTATE, GC_ZOOM};
use windows_sys::Win32::UI::Input::Touch::{
    CloseGestureInfoHandle, CloseTouchInputHandle, GetGestureConfig, GetGestureExtraArgs,
    GetGestureInfo, GetTouchInputInfo, IsTouchWindow, RegisterTouchWindow, SetGestureConfig,
    UnregisterTouchWindow, GESTURECONFIG, GESTUREINFO, GID_ROTATE, GID_ZOOM, TOUCHINPUT,
    TWF_FINETOUCH, TWF_WANTPALM,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, UnregisterClassW, WNDCLASSW,
    WS_OVERLAPPEDWINDOW,
};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn touch_probe_window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

#[test]
fn touch_registration_gesture_configuration_and_invalid_input_handles_execute() {
    unsafe {
        let class_name = wide("KikizakeTouchProbe");
        let title = wide("touch probe");
        let module = GetModuleHandleW(ptr::null());
        assert!(!module.is_null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(touch_probe_window_proc),
            hInstance: module,
            lpszClassName: class_name.as_ptr(),
            ..WNDCLASSW::default()
        };
        assert_ne!(RegisterClassW(&raw const class), 0);

        let window = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            320,
            200,
            ptr::null_mut(),
            ptr::null_mut(),
            module,
            ptr::null(),
        );
        assert!(!window.is_null());

        assert_ne!(RegisterTouchWindow(window, TWF_FINETOUCH | TWF_WANTPALM), 0);
        let mut touch_flags = 0;
        assert_ne!(IsTouchWindow(window, &raw mut touch_flags), 0);

        let configs = [
            GESTURECONFIG {
                dwID: GID_ZOOM,
                dwWant: GC_ZOOM,
                dwBlock: 0,
            },
            GESTURECONFIG {
                dwID: GID_ROTATE,
                dwWant: GC_ROTATE,
                dwBlock: 0,
            },
        ];
        assert_ne!(
            SetGestureConfig(
                window,
                0,
                configs.len() as u32,
                configs.as_ptr(),
                size_of::<GESTURECONFIG>() as u32,
            ),
            0
        );
        let mut queried = [GESTURECONFIG::default(); 2];
        queried[0].dwID = GID_ZOOM;
        queried[1].dwID = GID_ROTATE;
        let count = queried.len() as u32;
        assert_ne!(
            GetGestureConfig(
                window,
                0,
                0,
                &raw const count,
                queried.as_mut_ptr(),
                size_of::<GESTURECONFIG>() as u32,
            ),
            0
        );
        assert!(queried
            .iter()
            .any(|config| config.dwID == GID_ZOOM && config.dwWant & GC_ZOOM != 0));
        assert!(queried
            .iter()
            .any(|config| config.dwID == GID_ROTATE && config.dwWant & GC_ROTATE != 0));

        assert_ne!(UnregisterTouchWindow(window), 0);
        assert_eq!(IsTouchWindow(window, ptr::null_mut()), 0);

        let mut touch_input = TOUCHINPUT::default();
        assert_eq!(
            GetTouchInputInfo(
                ptr::null_mut(),
                1,
                &raw mut touch_input,
                size_of::<TOUCHINPUT>() as i32
            ),
            0
        );
        assert_eq!(CloseTouchInputHandle(ptr::null_mut()), 0);
        let mut gesture_info = GESTUREINFO {
            cbSize: size_of::<GESTUREINFO>() as u32,
            ..GESTUREINFO::default()
        };
        assert_eq!(GetGestureInfo(ptr::null_mut(), &raw mut gesture_info), 0);
        let mut extra = [0u8; 1];
        assert_eq!(
            GetGestureExtraArgs(ptr::null_mut(), 1, extra.as_mut_ptr()),
            0
        );
        assert_eq!(CloseGestureInfoHandle(ptr::null_mut()), 0);

        assert_ne!(DestroyWindow(window), 0);
        assert_ne!(UnregisterClassW(class_name.as_ptr(), module), 0);
    }
}
