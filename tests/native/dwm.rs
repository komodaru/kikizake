#![cfg(windows)]
#![allow(dead_code)]

use std::ffi::{c_char, c_void};
use std::mem::transmute_copy;
use std::ptr;

use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::HRESULT;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: *mut c_void,
        menu: *mut c_void,
        instance: *mut c_void,
        param: *mut c_void,
    ) -> *mut c_void;
    fn DestroyWindow(window: *mut c_void) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateBitmap(
        width: i32,
        height: i32,
        planes: u32,
        bit_count: u32,
        bits: *const c_void,
    ) -> *mut c_void;
    fn DeleteObject(object: *mut c_void) -> i32;
}

pub type HWND = *mut c_void;
pub type HTHUMBNAIL = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type BOOL = i32;
pub type DWORD = u32;
pub type UINT = u32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Size {
    pub cx: i32,
    pub cy: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Margins {
    pub left_width: i32,
    pub right_width: i32,
    pub top_height: i32,
    pub bottom_height: i32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct DwmBlurBehind {
    pub dw_flags: DWORD,
    pub enable: BOOL,
    pub region_blur: *mut c_void,
    pub transition_on_maximized: BOOL,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct DwmThumbnailProperties {
    pub dw_flags: DWORD,
    pub destination: Rect,
    pub source: Rect,
    pub opacity: u8,
    pub visible: BOOL,
    pub source_client_area_only: BOOL,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct UnsignedRatio {
    pub numerator: u32,
    pub denominator: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct DwmTimingInfo {
    pub cb_size: u32,
    pub rate_refresh: UnsignedRatio,
    pub qpc_refresh_period: u64,
    pub rate_compose: UnsignedRatio,
    pub qpc_vblank: u64,
    pub c_refresh: u64,
    pub c_dx_refresh: u32,
    pub qpc_compose: u64,
    pub c_frame: u64,
    pub c_dx_present: u32,
    pub c_refresh_frame: u64,
    pub c_frame_submitted: u64,
    pub c_dx_present_submitted: u32,
    pub c_frame_confirmed: u64,
    pub c_dx_present_confirmed: u32,
    pub c_refresh_confirmed: u64,
    pub c_dx_refresh_confirmed: u32,
    pub c_frames_late: u64,
    pub c_frames_outstanding: u32,
    pub c_frame_displayed: u64,
    pub qpc_frame_displayed: u64,
    pub c_refresh_frame_displayed: u64,
    pub c_frame_complete: u64,
    pub qpc_frame_complete: u64,
    pub c_frame_pending: u64,
    pub qpc_frame_pending: u64,
    pub c_frames_displayed: u64,
    pub c_frames_complete: u64,
    pub c_frames_pending: u64,
    pub c_frames_available: u64,
    pub c_frames_dropped: u64,
    pub c_frames_missed: u64,
    pub c_refresh_next_displayed: u64,
    pub c_refresh_next_presented: u64,
    pub c_refreshes_displayed: u64,
    pub c_refreshes_presented: u64,
    pub c_refresh_started: u64,
    pub c_pixels_received: u64,
    pub c_pixels_drawn: u64,
    pub c_buffers_empty: u64,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct DwmPresentParameters {
    pub cb_size: u32,
    pub queue: BOOL,
    pub refresh_start: u64,
    pub buffer_count: u32,
    pub use_source_rate: BOOL,
    pub rate_source: UnsignedRatio,
    pub refreshes_per_frame: u32,
    pub sampling: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct MilMatrix3x2D {
    pub s_11: f64,
    pub s_12: f64,
    pub s_21: f64,
    pub s_22: f64,
    pub dx: f64,
    pub dy: f64,
}

pub struct DwmApi {
    pub attach_mil_content: unsafe extern "system" fn(HWND) -> HRESULT,
    pub def_window_proc:
        unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM, *mut LRESULT) -> BOOL,
    pub detach_mil_content: unsafe extern "system" fn(HWND) -> HRESULT,
    pub enable_blur_behind_window: unsafe extern "system" fn(HWND, *const DwmBlurBehind) -> HRESULT,
    pub enable_composition: unsafe extern "system" fn(UINT) -> HRESULT,
    pub enable_mmcss: unsafe extern "system" fn(BOOL) -> HRESULT,
    pub extend_frame_into_client_area: unsafe extern "system" fn(HWND, *const Margins) -> HRESULT,
    pub flush: unsafe extern "system" fn() -> HRESULT,
    pub get_colorization_color: unsafe extern "system" fn(*mut DWORD, *mut BOOL) -> HRESULT,
    pub get_composition_timing_info: unsafe extern "system" fn(HWND, *mut DwmTimingInfo) -> HRESULT,
    pub get_graphics_stream_client: unsafe extern "system" fn(UINT, *mut GUID) -> HRESULT,
    pub get_graphics_stream_transform_hint:
        unsafe extern "system" fn(UINT, *mut MilMatrix3x2D) -> HRESULT,
    pub get_transport_attributes:
        unsafe extern "system" fn(*mut BOOL, *mut BOOL, *mut DWORD) -> HRESULT,
    pub get_unmet_tab_requirements: unsafe extern "system" fn(HWND, *mut u32) -> HRESULT,
    pub get_window_attribute: unsafe extern "system" fn(HWND, DWORD, *mut c_void, DWORD) -> HRESULT,
    pub invalidate_iconic_bitmaps: unsafe extern "system" fn(HWND) -> HRESULT,
    pub is_composition_enabled: unsafe extern "system" fn(*mut BOOL) -> HRESULT,
    pub modify_previous_dx_frame_duration: unsafe extern "system" fn(HWND, i32, BOOL) -> HRESULT,
    pub query_thumbnail_source_size: unsafe extern "system" fn(HTHUMBNAIL, *mut Size) -> HRESULT,
    pub register_thumbnail: unsafe extern "system" fn(HWND, HWND, *mut HTHUMBNAIL) -> HRESULT,
    pub render_gesture: unsafe extern "system" fn(u32, UINT, *const DWORD, *const Point) -> HRESULT,
    pub set_dx_frame_duration: unsafe extern "system" fn(HWND, i32) -> HRESULT,
    pub set_iconic_live_preview_bitmap:
        unsafe extern "system" fn(HWND, HBITMAP, *mut Point, DWORD) -> HRESULT,
    pub set_iconic_thumbnail: unsafe extern "system" fn(HWND, HBITMAP, DWORD) -> HRESULT,
    pub set_present_parameters:
        unsafe extern "system" fn(HWND, *mut DwmPresentParameters) -> HRESULT,
    pub set_window_attribute:
        unsafe extern "system" fn(HWND, DWORD, *const c_void, DWORD) -> HRESULT,
    pub show_contact: unsafe extern "system" fn(DWORD, u32) -> HRESULT,
    pub tether_contact: unsafe extern "system" fn(DWORD, BOOL, Point) -> HRESULT,
    pub transition_owned_window: unsafe extern "system" fn(HWND, i32) -> HRESULT,
    pub unregister_thumbnail: unsafe extern "system" fn(HTHUMBNAIL) -> HRESULT,
    pub update_thumbnail_properties:
        unsafe extern "system" fn(HTHUMBNAIL, *const DwmThumbnailProperties) -> HRESULT,
}

macro_rules! load_symbol {
    ($module:expr, $name:literal) => {{
        let address = unsafe { GetProcAddress($module, concat!($name, "\0").as_ptr().cast()) };
        if address.is_null() {
            return None;
        }
        unsafe { transmute_copy(&address) }
    }};
}

pub unsafe fn load_dwm() -> Option<DwmApi> {
    let name = [
        b'd' as u16,
        b'w' as u16,
        b'm' as u16,
        b'a' as u16,
        b'p' as u16,
        b'i' as u16,
        b'.' as u16,
        b'd' as u16,
        b'l' as u16,
        b'l' as u16,
        0,
    ];
    let module = unsafe { LoadLibraryW(name.as_ptr()) };
    if module.is_null() {
        return None;
    }
    Some(DwmApi {
        attach_mil_content: load_symbol!(module, "DwmAttachMilContent"),
        def_window_proc: load_symbol!(module, "DwmDefWindowProc"),
        detach_mil_content: load_symbol!(module, "DwmDetachMilContent"),
        enable_blur_behind_window: load_symbol!(module, "DwmEnableBlurBehindWindow"),
        enable_composition: load_symbol!(module, "DwmEnableComposition"),
        enable_mmcss: load_symbol!(module, "DwmEnableMMCSS"),
        extend_frame_into_client_area: load_symbol!(module, "DwmExtendFrameIntoClientArea"),
        flush: load_symbol!(module, "DwmFlush"),
        get_colorization_color: load_symbol!(module, "DwmGetColorizationColor"),
        get_composition_timing_info: load_symbol!(module, "DwmGetCompositionTimingInfo"),
        get_graphics_stream_client: load_symbol!(module, "DwmGetGraphicsStreamClient"),
        get_graphics_stream_transform_hint: load_symbol!(
            module,
            "DwmGetGraphicsStreamTransformHint"
        ),
        get_transport_attributes: load_symbol!(module, "DwmGetTransportAttributes"),
        get_unmet_tab_requirements: load_symbol!(module, "DwmGetUnmetTabRequirements"),
        get_window_attribute: load_symbol!(module, "DwmGetWindowAttribute"),
        invalidate_iconic_bitmaps: load_symbol!(module, "DwmInvalidateIconicBitmaps"),
        is_composition_enabled: load_symbol!(module, "DwmIsCompositionEnabled"),
        modify_previous_dx_frame_duration: load_symbol!(module, "DwmModifyPreviousDxFrameDuration"),
        query_thumbnail_source_size: load_symbol!(module, "DwmQueryThumbnailSourceSize"),
        register_thumbnail: load_symbol!(module, "DwmRegisterThumbnail"),
        render_gesture: load_symbol!(module, "DwmRenderGesture"),
        set_dx_frame_duration: load_symbol!(module, "DwmSetDxFrameDuration"),
        set_iconic_live_preview_bitmap: load_symbol!(module, "DwmSetIconicLivePreviewBitmap"),
        set_iconic_thumbnail: load_symbol!(module, "DwmSetIconicThumbnail"),
        set_present_parameters: load_symbol!(module, "DwmSetPresentParameters"),
        set_window_attribute: load_symbol!(module, "DwmSetWindowAttribute"),
        show_contact: load_symbol!(module, "DwmShowContact"),
        tether_contact: load_symbol!(module, "DwmTetherContact"),
        transition_owned_window: load_symbol!(module, "DwmTransitionOwnedWindow"),
        unregister_thumbnail: load_symbol!(module, "DwmUnregisterThumbnail"),
        update_thumbnail_properties: load_symbol!(module, "DwmUpdateThumbnailProperties"),
    })
}

pub struct HiddenWindow(HWND);

impl HiddenWindow {
    pub fn create(width: i32, height: i32) -> Option<Self> {
        Self::create_with_owner(0, ptr::null_mut(), width, height)
    }

    pub fn create_owned_tool(owner: HWND, width: i32, height: i32) -> Option<Self> {
        const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
        Self::create_with_owner(WS_EX_TOOLWINDOW, owner, width, height)
    }

    fn create_with_owner(ex_style: u32, owner: HWND, width: i32, height: i32) -> Option<Self> {
        const WS_POPUP: u32 = 0x8000_0000;
        const WS_DISABLED: u32 = 0x0800_0000;
        let class = [
            b'S' as u16,
            b't' as u16,
            b'a' as u16,
            b't' as u16,
            b'i' as u16,
            b'c' as u16,
            0,
        ];
        let title = [
            b'k' as u16,
            b'z' as u16,
            b'd' as u16,
            b'w' as u16,
            b'm' as u16,
            0,
        ];
        let instance = unsafe { GetModuleHandleW(ptr::null()) };
        let window = unsafe {
            CreateWindowExW(
                ex_style,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_DISABLED,
                0,
                0,
                width,
                height,
                owner,
                ptr::null_mut(),
                instance,
                ptr::null_mut(),
            )
        };
        (!window.is_null()).then_some(Self(window))
    }

    pub fn hwnd(&self) -> HWND {
        self.0
    }
}

impl Drop for HiddenWindow {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                DestroyWindow(self.0);
            }
        }
    }
}

pub struct Bitmap(HBITMAP);

impl Bitmap {
    pub fn create(width: i32, height: i32) -> Option<Self> {
        let bitmap = unsafe { CreateBitmap(width, height, 1, 32, ptr::null()) };
        (!bitmap.is_null()).then_some(Self(bitmap))
    }

    pub fn handle(&self) -> HBITMAP {
        self.0
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                DeleteObject(self.0);
            }
        }
    }
}
