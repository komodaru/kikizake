#![cfg(windows)]

mod native {
    pub mod dwm;
}

use std::mem::size_of;
use std::ptr;

use native::dwm::{
    Bitmap, DwmBlurBehind, DwmPresentParameters, DwmThumbnailProperties, DwmTimingInfo,
    HiddenWindow, Margins, MilMatrix3x2D, Point, Rect, Size, load_dwm,
};
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::{DWM_E_COMPOSITIONDISABLED, E_INVALIDARG, E_NOTIMPL, S_OK};

const DWMWA_TRANSITIONS_FORCEDISABLED: u32 = 3;
const DWMWA_FORCE_ICONIC_REPRESENTATION: u32 = 7;
const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
const DWMWA_HAS_ICONIC_BITMAP: u32 = 10;
const DWM_BB_ENABLE: u32 = 0x1;
const DWM_TNP_RECTDESTINATION: u32 = 0x1;
const DWM_TNP_RECTSOURCE: u32 = 0x2;
const DWM_TNP_OPACITY: u32 = 0x4;
const DWM_TNP_VISIBLE: u32 = 0x8;
const DWM_FRAME_DURATION_DEFAULT: i32 = -1;
const DWMTRANSITION_OWNEDWINDOW_REPOSITION: i32 = 0;
const GT_TOUCH_TAP: u32 = 5;
const DWMSC_NONE: u32 = 0;

fn hidden_window(width: i32, height: i32) -> HiddenWindow {
    HiddenWindow::create(width, height).expect("hidden DWM test window")
}

#[test]
fn dwm_composition_window_attributes_and_timing_execute() {
    unsafe {
        let Some(api) = load_dwm() else {
            eprintln!("skipping DWM composition test: dwmapi.dll is unavailable");
            return;
        };
        let window = hidden_window(64, 64);
        let hwnd = window.hwnd();

        let mut enabled = 0;
        let hr = (api.is_composition_enabled)(&raw mut enabled);
        assert_eq!(hr, S_OK, "DwmIsCompositionEnabled returned {hr:#010x}");
        if enabled == 0 {
            eprintln!("skipping DWM composition test: composition is disabled");
            return;
        }

        let mut colorization = 0u32;
        let mut opaque = 0;
        let hr = (api.get_colorization_color)(&raw mut colorization, &raw mut opaque);
        assert_eq!(hr, S_OK, "DwmGetColorizationColor returned {hr:#010x}");

        let mut timing = DwmTimingInfo::default();
        timing.cb_size = size_of::<DwmTimingInfo>() as u32;
        let hr = (api.get_composition_timing_info)(ptr::null_mut(), &raw mut timing);
        assert_eq!(hr, S_OK, "DwmGetCompositionTimingInfo returned {hr:#010x}");

        let mut remoting = 0;
        let mut connected = 0;
        let mut generation = 0u32;
        let hr = (api.get_transport_attributes)(
            &raw mut remoting,
            &raw mut connected,
            &raw mut generation,
        );
        assert_eq!(hr, S_OK, "DwmGetTransportAttributes returned {hr:#010x}");

        let hr = (api.flush)();
        assert_eq!(hr, S_OK, "DwmFlush returned {hr:#010x}");

        let mut result = 0isize;
        let _handled = (api.def_window_proc)(hwnd, 0, 0, 0, &raw mut result);

        let transitions_disabled = 0;
        let hr = (api.set_window_attribute)(
            hwnd,
            DWMWA_TRANSITIONS_FORCEDISABLED,
            (&raw const transitions_disabled).cast(),
            size_of::<i32>() as u32,
        );
        assert_eq!(
            hr, S_OK,
            "DwmSetWindowAttribute(TRANSITIONS_FORCEDISABLED) returned {hr:#010x}"
        );

        let mut bounds = Rect::default();
        let hr = (api.get_window_attribute)(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut bounds).cast(),
            size_of::<Rect>() as u32,
        );
        assert_eq!(
            hr, S_OK,
            "DwmGetWindowAttribute(EXTENDED_FRAME_BOUNDS) returned {hr:#010x}"
        );
        assert!(bounds.right >= bounds.left && bounds.bottom >= bounds.top);

        let blur_on = DwmBlurBehind {
            dw_flags: DWM_BB_ENABLE,
            enable: 1,
            region_blur: ptr::null_mut(),
            transition_on_maximized: 0,
        };
        let blur_off = DwmBlurBehind {
            enable: 0,
            ..blur_on
        };
        let hr = (api.enable_blur_behind_window)(hwnd, &raw const blur_on);
        assert_eq!(
            hr, S_OK,
            "DwmEnableBlurBehindWindow(on) returned {hr:#010x}"
        );
        let hr = (api.enable_blur_behind_window)(hwnd, &raw const blur_off);
        assert_eq!(
            hr, S_OK,
            "DwmEnableBlurBehindWindow(off) returned {hr:#010x}"
        );

        let margins = Margins {
            left_width: 1,
            right_width: 1,
            top_height: 1,
            bottom_height: 1,
        };
        let reset = Margins::default();
        let hr = (api.extend_frame_into_client_area)(hwnd, &raw const margins);
        assert_eq!(hr, S_OK, "DwmExtendFrameIntoClientArea returned {hr:#010x}");
        let hr = (api.extend_frame_into_client_area)(hwnd, &raw const reset);
        assert_eq!(
            hr, S_OK,
            "DwmExtendFrameIntoClientArea(reset) returned {hr:#010x}"
        );

        let hr = (api.enable_composition)(1);
        assert_eq!(hr, S_OK, "DwmEnableComposition returned {hr:#010x}");

        let enable_hr = (api.enable_mmcss)(1);
        let disable_hr = (api.enable_mmcss)(0);
        assert_eq!(
            enable_hr, S_OK,
            "DwmEnableMMCSS(true) returned {enable_hr:#010x}"
        );
        assert_eq!(
            disable_hr, S_OK,
            "DwmEnableMMCSS(false) returned {disable_hr:#010x}"
        );

        let mut requirements = u32::MAX;
        let hr = (api.get_unmet_tab_requirements)(hwnd, &raw mut requirements);
        assert_eq!(hr, S_OK, "DwmGetUnmetTabRequirements returned {hr:#010x}");

        let owner = hidden_window(64, 64);
        let owned = HiddenWindow::create_owned_tool(owner.hwnd(), 32, 32)
            .expect("owned hidden DWM tool window");
        let hr = (api.transition_owned_window)(owned.hwnd(), DWMTRANSITION_OWNEDWINDOW_REPOSITION);
        assert_eq!(hr, S_OK, "DwmTransitionOwnedWindow returned {hr:#010x}");
    }
}

#[test]
fn dwm_thumbnails_and_iconic_bitmaps_execute() {
    unsafe {
        let Some(api) = load_dwm() else {
            eprintln!("skipping DWM thumbnail test: dwmapi.dll is unavailable");
            return;
        };
        let destination = hidden_window(64, 64);
        let source = hidden_window(32, 32);

        let mut thumbnail = ptr::null_mut();
        let hr = (api.register_thumbnail)(destination.hwnd(), source.hwnd(), &raw mut thumbnail);
        assert_eq!(hr, S_OK, "DwmRegisterThumbnail returned {hr:#010x}");
        assert!(
            !thumbnail.is_null(),
            "DwmRegisterThumbnail returned a null thumbnail"
        );

        let mut source_size = Size::default();
        let hr = (api.query_thumbnail_source_size)(thumbnail, &raw mut source_size);
        assert_eq!(hr, S_OK, "DwmQueryThumbnailSourceSize returned {hr:#010x}");
        assert!(source_size.cx >= 0 && source_size.cy >= 0);

        let properties = DwmThumbnailProperties {
            dw_flags: DWM_TNP_RECTDESTINATION
                | DWM_TNP_RECTSOURCE
                | DWM_TNP_OPACITY
                | DWM_TNP_VISIBLE,
            destination: Rect {
                left: 0,
                top: 0,
                right: 16,
                bottom: 16,
            },
            source: Rect {
                left: 0,
                top: 0,
                right: 16,
                bottom: 16,
            },
            opacity: 255,
            visible: 0,
            source_client_area_only: 1,
        };
        let hr = (api.update_thumbnail_properties)(thumbnail, &raw const properties);
        assert_eq!(hr, S_OK, "DwmUpdateThumbnailProperties returned {hr:#010x}");

        let hr = (api.unregister_thumbnail)(thumbnail);
        assert_eq!(hr, S_OK, "DwmUnregisterThumbnail returned {hr:#010x}");

        let iconic = hidden_window(64, 64);
        let enabled = 1i32;
        for attribute in [DWMWA_FORCE_ICONIC_REPRESENTATION, DWMWA_HAS_ICONIC_BITMAP] {
            let hr = (api.set_window_attribute)(
                iconic.hwnd(),
                attribute,
                (&raw const enabled).cast(),
                size_of::<i32>() as u32,
            );
            assert_eq!(
                hr, S_OK,
                "DwmSetWindowAttribute({attribute}) returned {hr:#010x}"
            );
        }
        let bitmap = Bitmap::create(32, 32).expect("32-bit iconic test bitmap");
        let thumbnail_hr = (api.set_iconic_thumbnail)(iconic.hwnd(), bitmap.handle(), 0);
        assert!(
            thumbnail_hr == S_OK || thumbnail_hr == E_INVALIDARG,
            "DwmSetIconicThumbnail returned {thumbnail_hr:#010x}"
        );
        let live_hr = (api.set_iconic_live_preview_bitmap)(
            iconic.hwnd(),
            bitmap.handle(),
            ptr::null_mut(),
            0,
        );
        assert!(
            live_hr == S_OK || live_hr == E_INVALIDARG,
            "DwmSetIconicLivePreviewBitmap returned {live_hr:#010x}"
        );
        let hr = (api.invalidate_iconic_bitmaps)(iconic.hwnd());
        assert_eq!(hr, S_OK, "DwmInvalidateIconicBitmaps returned {hr:#010x}");
    }
}

#[test]
fn dwm_legacy_streams_present_parameters_and_contacts_execute() {
    unsafe {
        let Some(api) = load_dwm() else {
            eprintln!("skipping DWM legacy test: dwmapi.dll is unavailable");
            return;
        };
        let window = hidden_window(64, 64);
        let hwnd = window.hwnd();

        let hr = (api.attach_mil_content)(hwnd);
        assert_eq!(
            hr, DWM_E_COMPOSITIONDISABLED,
            "DwmAttachMilContent returned {hr:#010x}"
        );
        let hr = (api.detach_mil_content)(hwnd);
        assert_eq!(
            hr, DWM_E_COMPOSITIONDISABLED,
            "DwmDetachMilContent returned {hr:#010x}"
        );

        let mut client = GUID {
            Data1: 0,
            Data2: 0,
            Data3: 0,
            Data4: [0; 8],
        };
        let hr = (api.get_graphics_stream_client)(0, &raw mut client);
        assert_eq!(
            hr, DWM_E_COMPOSITIONDISABLED,
            "DwmGetGraphicsStreamClient returned {hr:#010x}"
        );
        let mut transform = MilMatrix3x2D::default();
        let hr = (api.get_graphics_stream_transform_hint)(0, &raw mut transform);
        assert_eq!(
            hr, DWM_E_COMPOSITIONDISABLED,
            "DwmGetGraphicsStreamTransformHint returned {hr:#010x}"
        );

        let hr = (api.set_dx_frame_duration)(hwnd, DWM_FRAME_DURATION_DEFAULT);
        assert_eq!(hr, E_NOTIMPL, "DwmSetDxFrameDuration returned {hr:#010x}");
        let hr = (api.modify_previous_dx_frame_duration)(hwnd, 0, 0);
        assert_eq!(
            hr, E_NOTIMPL,
            "DwmModifyPreviousDxFrameDuration returned {hr:#010x}"
        );

        let mut present = DwmPresentParameters::default();
        present.cb_size = size_of::<DwmPresentParameters>() as u32;
        let hr = (api.set_present_parameters)(hwnd, &raw mut present);
        assert_eq!(hr, E_NOTIMPL, "DwmSetPresentParameters returned {hr:#010x}");

        let pointer_id = 12345u32;
        let point = Point { x: 10, y: 10 };
        let hr = (api.render_gesture)(GT_TOUCH_TAP, 1, &raw const pointer_id, &raw const point);
        assert_eq!(hr, S_OK, "DwmRenderGesture returned {hr:#010x}");
        let hr = (api.tether_contact)(pointer_id, 0, point);
        assert_eq!(hr, S_OK, "DwmTetherContact returned {hr:#010x}");
        let hr = (api.show_contact)(pointer_id, DWMSC_NONE);
        assert_eq!(hr, S_OK, "DwmShowContact returned {hr:#010x}");
    }
}
