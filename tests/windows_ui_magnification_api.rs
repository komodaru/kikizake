#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::HRGN;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Magnification::{
    MagGetColorEffect, MagGetFullscreenColorEffect, MagGetFullscreenTransform,
    MagGetImageScalingCallback, MagGetInputTransform, MagGetWindowFilterList, MagGetWindowSource,
    MagGetWindowTransform, MagInitialize, MagSetColorEffect, MagSetFullscreenColorEffect,
    MagSetFullscreenTransform, MagSetImageScalingCallback, MagSetInputTransform,
    MagSetWindowFilterList, MagSetWindowSource, MagSetWindowTransform, MagShowSystemCursor,
    MagUninitialize, MAGCOLOREFFECT, MAGIMAGEHEADER, MAGTRANSFORM, MS_SHOWMAGNIFIEDCURSOR,
    MW_FILTERMODE_EXCLUDE, WC_MAGNIFIER,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, SetLayeredWindowAttributes,
    UnregisterClassW, LWA_ALPHA, WNDCLASSW, WS_CHILD, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn magnification_host_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

unsafe extern "system" fn magnification_scaling_callback(
    _window: HWND,
    _source_data: *mut core::ffi::c_void,
    _source_header: MAGIMAGEHEADER,
    _dest_data: *mut core::ffi::c_void,
    _dest_header: MAGIMAGEHEADER,
    _unclipped: RECT,
    _clipped: RECT,
    _dirty: HRGN,
) -> i32 {
    1
}

fn identity_transform() -> MAGTRANSFORM {
    let mut transform = MAGTRANSFORM::default();
    transform.v[0] = 1.0;
    transform.v[4] = 1.0;
    transform.v[8] = 1.0;
    transform
}

fn identity_color_effect() -> MAGCOLOREFFECT {
    let mut effect = MAGCOLOREFFECT::default();
    for index in [0, 6, 12, 18, 24] {
        effect.transform[index] = 1.0;
    }
    effect
}

#[test]
fn magnification_control_fullscreen_input_filter_transform_and_callback_execute() {
    unsafe {
        assert_ne!(MagInitialize(), 0);

        let class_name = wide("KikizakeMagnificationHost");
        let title = wide("magnification host");
        let module = GetModuleHandleW(ptr::null());
        assert!(!module.is_null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(magnification_host_proc),
            hInstance: module,
            lpszClassName: class_name.as_ptr(),
            ..WNDCLASSW::default()
        };
        assert_ne!(RegisterClassW(&raw const class), 0);
        let host = CreateWindowExW(
            windows_sys::Win32::UI::WindowsAndMessaging::WS_EX_LAYERED,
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
        assert!(!host.is_null());
        assert_ne!(SetLayeredWindowAttributes(host, 0, 255, LWA_ALPHA), 0);

        let magnifier = CreateWindowExW(
            0,
            WC_MAGNIFIER,
            title.as_ptr(),
            WS_CHILD | WS_VISIBLE | MS_SHOWMAGNIFIEDCURSOR as u32,
            0,
            0,
            320,
            200,
            host,
            ptr::null_mut(),
            module,
            ptr::null(),
        );
        assert!(!magnifier.is_null());

        let source = RECT {
            left: 0,
            top: 0,
            right: 320,
            bottom: 200,
        };
        assert_ne!(MagSetWindowSource(magnifier, source), 0);
        let mut queried_source = RECT::default();
        assert_ne!(MagGetWindowSource(magnifier, &raw mut queried_source), 0);
        assert_eq!(queried_source.right - queried_source.left, 320);
        assert_eq!(queried_source.bottom - queried_source.top, 200);

        let mut identity = identity_transform();
        assert_ne!(MagSetWindowTransform(magnifier, &raw mut identity), 0);
        let mut queried_transform = MAGTRANSFORM::default();
        assert_ne!(
            MagGetWindowTransform(magnifier, &raw mut queried_transform),
            0
        );
        assert_eq!(queried_transform.v[0], 1.0);
        assert_eq!(queried_transform.v[4], 1.0);
        assert_eq!(queried_transform.v[8], 1.0);

        let mut identity_effect = identity_color_effect();
        assert_ne!(MagSetColorEffect(magnifier, &raw mut identity_effect), 0);
        let mut queried_effect = MAGCOLOREFFECT::default();
        assert_ne!(MagGetColorEffect(magnifier, &raw mut queried_effect), 0);
        for index in [0, 6, 12, 18, 24] {
            assert_eq!(queried_effect.transform[index], 1.0);
        }

        let mut filter = [host];
        assert_ne!(
            MagSetWindowFilterList(magnifier, MW_FILTERMODE_EXCLUDE, 1, filter.as_mut_ptr()),
            0
        );
        let mut filter_mode = u32::MAX;
        let filter_count =
            MagGetWindowFilterList(magnifier, &raw mut filter_mode, 0, ptr::null_mut());
        assert!(filter_count >= 0);
        assert_eq!(filter_mode, MW_FILTERMODE_EXCLUDE);

        assert_ne!(
            MagSetImageScalingCallback(magnifier, Some(magnification_scaling_callback)),
            0
        );
        assert!(MagGetImageScalingCallback(magnifier).is_some());
        assert_ne!(MagSetImageScalingCallback(magnifier, None), 0);

        let mut fullscreen_level = 0.0;
        let mut fullscreen_x = 0;
        let mut fullscreen_y = 0;
        assert_ne!(
            MagGetFullscreenTransform(
                &raw mut fullscreen_level,
                &raw mut fullscreen_x,
                &raw mut fullscreen_y,
            ),
            0
        );
        assert_ne!(
            MagSetFullscreenTransform(fullscreen_level, fullscreen_x, fullscreen_y),
            0
        );

        let mut fullscreen_effect = MAGCOLOREFFECT::default();
        assert_ne!(MagGetFullscreenColorEffect(&raw mut fullscreen_effect), 0);
        assert_ne!(MagSetFullscreenColorEffect(&raw const fullscreen_effect), 0);

        let mut input_enabled = 0;
        let mut input_source = RECT::default();
        let mut input_dest = RECT::default();
        assert_ne!(
            MagGetInputTransform(
                &raw mut input_enabled,
                &raw mut input_source,
                &raw mut input_dest
            ),
            0
        );
        let input_set_result =
            MagSetInputTransform(0, &raw const input_source, &raw const input_dest);
        if input_enabled != 0 {
            assert_ne!(
                MagSetInputTransform(
                    input_enabled,
                    &raw const input_source,
                    &raw const input_dest
                ),
                0
            );
        }
        assert_ne!(input_set_result, 0);
        assert_ne!(MagShowSystemCursor(1), 0);

        assert_ne!(DestroyWindow(host), 0);
        assert_ne!(UnregisterClassW(class_name.as_ptr(), module), 0);
        assert_ne!(MagUninitialize(), 0);
    }
}
