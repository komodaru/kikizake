#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::UI::Magnification::*;

// The fullscreen magnification APIs change what the interactive screen shows, so the
// test queries the current state first and only ever sets the SAME values back - the
// calls genuinely execute inside magnification.dll but produce no visible change.

#[test]
fn magnification_lifecycle_and_windowed_transform_execute() {
    unsafe {
        let init_ok = MagInitialize();
        assert_ne!(init_ok, 0, "MagInitialize failed");

        let class: Vec<u16> = "Static".encode_utf16().chain(std::iter::once(0)).collect();
        let title: Vec<u16> = "kikizake-mag-host"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let host = windows_sys::Win32::UI::WindowsAndMessaging::CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            0,
            0,
            0,
            100,
            100,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(!host.is_null(), "host window creation failed");

        let source_rect = windows_sys::Win32::Foundation::RECT {
            left: 0,
            top: 0,
            right: 100,
            bottom: 100,
        };
        let set_source = MagSetWindowSource(host, source_rect);
        eprintln!("MagSetWindowSource result {set_source}");
        let mut queried_rect: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        let get_source = MagGetWindowSource(host, &mut queried_rect);
        eprintln!(
            "MagGetWindowSource result {get_source} rect {}x{}",
            queried_rect.right - queried_rect.left,
            queried_rect.bottom - queried_rect.top
        );

        let mut identity = MAGTRANSFORM {
            v: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        };
        let set_transform = MagSetWindowTransform(host, &raw mut identity);
        eprintln!("MagSetWindowTransform result {set_transform}");
        let mut queried_transform: MAGTRANSFORM = std::mem::zeroed();
        let get_transform = MagGetWindowTransform(host, &mut queried_transform);
        eprintln!(
            "MagGetWindowTransform result {get_transform} v0 {}",
            queried_transform.v[0]
        );

        let filter_exclude: MW_FILTERMODE = 1;
        let set_filter = MagSetWindowFilterList(host, filter_exclude, 0, ptr::null_mut());
        eprintln!("MagSetWindowFilterList result {set_filter}");
        let mut filter_mode: MW_FILTERMODE = 0;
        let got = MagGetWindowFilterList(host, &mut filter_mode, 0, ptr::null_mut());
        eprintln!("MagGetWindowFilterList returned {got} mode {filter_mode}");

        let identity_color = MAGCOLOREFFECT {
            transform: [
                1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
        };
        let mut identity_color2 = identity_color;
        let set_color = MagSetColorEffect(host, &raw mut identity_color2);
        eprintln!("MagSetColorEffect result {set_color}");
        let mut queried_color: MAGCOLOREFFECT = std::mem::zeroed();
        let get_color = MagGetColorEffect(host, &mut queried_color);
        eprintln!(
            "MagGetColorEffect result {get_color} t0 {}",
            queried_color.transform[0]
        );

        let scaling_cb = MagGetImageScalingCallback(host);
        eprintln!("MagGetImageScalingCallback null={}", scaling_cb.is_none());
        let set_cb = MagSetImageScalingCallback(host, None);
        eprintln!("MagSetImageScalingCallback none result {set_cb}");

        windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(host);

        let uninit = MagUninitialize();
        eprintln!("MagUninitialize result {uninit}");
    }
}

#[test]
fn magnification_fullscreen_state_roundtrip_execute() {
    unsafe {
        let init_ok = MagInitialize();
        assert_ne!(init_ok, 0);

        let mut level = 0.0f32;
        let mut xoff = 0i32;
        let mut yoff = 0i32;
        let get_fs = MagGetFullscreenTransform(&mut level, &mut xoff, &mut yoff);
        eprintln!("MagGetFullscreenTransform result {get_fs} level {level} offset {xoff},{yoff}");
        if get_fs != 0 {
            let set_fs = MagSetFullscreenTransform(level, xoff, yoff);
            eprintln!("MagSetFullscreenTransform same-values result {set_fs}");
        } else {
            let set_fs = MagSetFullscreenTransform(1.0, 0, 0);
            eprintln!("MagSetFullscreenTransform identity result {set_fs}");
        }

        let mut color: MAGCOLOREFFECT = std::mem::zeroed();
        let get_fsc = MagGetFullscreenColorEffect(&mut color);
        eprintln!("MagGetFullscreenColorEffect result {get_fsc}");
        if get_fsc != 0 {
            let set_fsc = MagSetFullscreenColorEffect(&color);
            eprintln!("MagSetFullscreenColorEffect same-values result {set_fsc}");
        }

        let mut enabled = 0;
        let mut src: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        let mut dst: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        let get_input = MagGetInputTransform(&mut enabled, &mut src, &mut dst);
        eprintln!("MagGetInputTransform result {get_input} enabled {enabled}");
        if get_input != 0 {
            let set_input = MagSetInputTransform(enabled, &src, &dst);
            eprintln!("MagSetInputTransform same-values result {set_input}");
        }

        let cursor = MagShowSystemCursor(1);
        eprintln!("MagShowSystemCursor result {cursor}");

        MagUninitialize();
    }
}
