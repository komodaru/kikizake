//! Shared DirectManipulation native-test support.
//!
//! DirectManipulation is not exposed by the pinned winapi crate. The bindings below use
//! the documented COM vtable order and keep the small amount of window/input plumbing
//! needed to drive the real compositor-backed manipulation pipeline.

#![cfg(windows)]
#![allow(dead_code)]

use std::cell::Cell;
use std::ptr;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};
use winapi::ctypes::c_void;
use winapi::shared::guiddef::GUID;
use winapi::shared::minwindef::{BOOL, DWORD, HINSTANCE, LPARAM, UINT, WPARAM};
use winapi::shared::windef::{HWND, POINT, RECT};
use winapi::shared::winerror::{E_NOINTERFACE, E_POINTER, HRESULT, S_OK};
use winapi::um::winuser::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA,
    GetWindowLongPtrW, GetWindowRect, InitializeTouchInjection, InjectTouchInput, MSG,
    POINTER_FLAG_DOWN, POINTER_FLAG_INCONTACT, POINTER_FLAG_INRANGE, POINTER_FLAG_UP,
    POINTER_FLAG_UPDATE, POINTER_TOUCH_INFO, PT_TOUCH, PeekMessageW, RegisterClassW,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, TOUCH_FEEDBACK_NONE, TOUCH_MASK_CONTACTAREA,
    TOUCH_MASK_ORIENTATION, TOUCH_MASK_PRESSURE, TranslateMessage, WM_POINTERDOWN, WM_POINTERUP,
    WM_POINTERUPDATE, WNDCLASSW,
};

use super::d3d11_util::{Com, Module, resolve, vtable, wide};

#[cfg(target_pointer_width = "32")]
type WindowLongPtrValue = i32;
#[cfg(target_pointer_width = "64")]
type WindowLongPtrValue = isize;

pub const fn guid(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> GUID {
    GUID {
        Data1: data1,
        Data2: data2,
        Data3: data3,
        Data4: data4,
    }
}

pub fn guid_eq(left: &GUID, right: &GUID) -> bool {
    left.Data1 == right.Data1
        && left.Data2 == right.Data2
        && left.Data3 == right.Data3
        && left.Data4 == right.Data4
}

pub const IID_IUNKNOWN: GUID = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
pub const IID_DCOMPOSITION_DEVICE: GUID = guid(
    0xc37ea93a,
    0xe7aa,
    0x450d,
    [0xb1, 0x6f, 0x97, 0x46, 0xcb, 0x04, 0x07, 0xf3],
);

pub const CLSID_DIRECT_MANIPULATION_MANAGER: GUID = guid(
    0x54e211b6,
    0x3650,
    0x4f75,
    [0x83, 0x34, 0xfa, 0x35, 0x95, 0x98, 0xe1, 0xc5],
);
pub const CLSID_DCOMP_MANIPULATION_COMPOSITOR: GUID = guid(
    0x79dea627,
    0xa08a,
    0x43ac,
    [0x8e, 0xf5, 0x69, 0x00, 0xb9, 0x29, 0x91, 0x26],
);
pub const CLSID_VERTICAL_INDICATOR_CONTENT: GUID = guid(
    0xa10b5f17,
    0xafe0,
    0x4aa2,
    [0x91, 0xe9, 0x3e, 0x70, 0x01, 0xd2, 0xe6, 0xb4],
);
pub const CLSID_HORIZONTAL_INDICATOR_CONTENT: GUID = guid(
    0xe7d18cf5,
    0x3ec7,
    0x44d5,
    [0xa7, 0x6b, 0x37, 0x70, 0xf3, 0xcf, 0x90, 0x3d],
);
pub const CLSID_VIRTUAL_VIEWPORT_CONTENT: GUID = guid(
    0x3206a19a,
    0x86f0,
    0x4cb4,
    [0xa7, 0xf3, 0x16, 0xe3, 0xb7, 0xe2, 0xd8, 0x52],
);
pub const CLSID_DRAG_DROP_CONFIGURATION_BEHAVIOR: GUID = guid(
    0x09b01b3e,
    0xba6c,
    0x454d,
    [0x82, 0xe8, 0x95, 0xe3, 0x52, 0x32, 0x9f, 0x23],
);
pub const CLSID_AUTO_SCROLL_BEHAVIOR: GUID = guid(
    0x26126a51,
    0x3c70,
    0x4c9a,
    [0xae, 0xc2, 0x94, 0x88, 0x49, 0xee, 0xb0, 0x93],
);
pub const CLSID_DEFER_CONTACT_SERVICE: GUID = guid(
    0xd7b67cf4,
    0x84bb,
    0x434e,
    [0x86, 0xae, 0x65, 0x92, 0xbb, 0xc9, 0xab, 0xd9],
);

pub const IID_DIRECT_MANIPULATION_MANAGER: GUID = guid(
    0xfbf5d3b4,
    0x70c7,
    0x4163,
    [0x93, 0x22, 0x5a, 0x6f, 0x66, 0x0d, 0x6f, 0xbc],
);
pub const IID_DIRECT_MANIPULATION_MANAGER2: GUID = guid(
    0xfa1005e9,
    0x3d16,
    0x484c,
    [0xbf, 0xc9, 0x62, 0xb6, 0x1e, 0x56, 0xec, 0x4e],
);
pub const IID_DIRECT_MANIPULATION_MANAGER3: GUID = guid(
    0x2cb6b33d,
    0xffe8,
    0x488c,
    [0xb7, 0x50, 0xfb, 0xdf, 0xe8, 0x8d, 0xca, 0x8c],
);
pub const IID_DIRECT_MANIPULATION_VIEWPORT: GUID = guid(
    0x28b85a3d,
    0x60a0,
    0x48bd,
    [0x9b, 0xa1, 0x5c, 0xe8, 0xd9, 0xea, 0x3a, 0x6d],
);
pub const IID_DIRECT_MANIPULATION_VIEWPORT2: GUID = guid(
    0x923ccaac,
    0x61e1,
    0x4385,
    [0xb7, 0x26, 0x01, 0x7a, 0xf1, 0x89, 0x88, 0x2a],
);
pub const IID_DIRECT_MANIPULATION_VIEWPORT_EVENT_HANDLER: GUID = guid(
    0x952121da,
    0xd69f,
    0x45f9,
    [0xb0, 0xf9, 0xf2, 0x39, 0x44, 0x32, 0x1a, 0x6d],
);
pub const IID_DIRECT_MANIPULATION_INTERACTION_EVENT_HANDLER: GUID = guid(
    0xe43f45b8,
    0x42b4,
    0x403e,
    [0xb1, 0xf2, 0x27, 0x3b, 0x8f, 0x51, 0x08, 0x30],
);
pub const IID_DIRECT_MANIPULATION_DRAG_DROP_EVENT_HANDLER: GUID = guid(
    0x1fa11b10,
    0x701b,
    0x41ae,
    [0xb5, 0xf2, 0x49, 0xe3, 0x6b, 0xd5, 0x95, 0xaa],
);
pub const IID_DIRECT_MANIPULATION_CONTENT: GUID = guid(
    0xb89962cb,
    0x3d89,
    0x442b,
    [0xbb, 0x58, 0x50, 0x98, 0xfa, 0x0f, 0x9f, 0x16],
);
pub const IID_DIRECT_MANIPULATION_PRIMARY_CONTENT: GUID = guid(
    0xc12851e4,
    0x1698,
    0x4625,
    [0xb9, 0xb1, 0x7c, 0xa3, 0xec, 0x18, 0x63, 0x0b],
);
pub const IID_DIRECT_MANIPULATION_UPDATE_MANAGER: GUID = guid(
    0xb0ae62fd,
    0xbe34,
    0x46e7,
    [0x9c, 0xaa, 0xd3, 0x61, 0xfa, 0xcb, 0xb9, 0xcc],
);
pub const IID_DIRECT_MANIPULATION_UPDATE_HANDLER: GUID = guid(
    0x790b6337,
    0x64f8,
    0x4ff5,
    [0xa2, 0x69, 0xb3, 0x2b, 0xc2, 0xaf, 0x27, 0xa7],
);
pub const IID_DIRECT_MANIPULATION_FRAME_INFO_PROVIDER: GUID = guid(
    0xfb759dba,
    0x6f4c,
    0x4c01,
    [0x87, 0x4e, 0x19, 0xc8, 0xa0, 0x59, 0x07, 0xf9],
);
pub const IID_DIRECT_MANIPULATION_COMPOSITOR: GUID = guid(
    0x537a0825,
    0x0387,
    0x4efa,
    [0xb6, 0x2f, 0x71, 0xeb, 0x1f, 0x08, 0x5a, 0x7e],
);
pub const IID_DIRECT_MANIPULATION_COMPOSITOR2: GUID = guid(
    0xd38c7822,
    0xf1cb,
    0x43cb,
    [0xb4, 0xb9, 0xac, 0x0c, 0x76, 0x7a, 0x41, 0x2e],
);
pub const IID_DIRECT_MANIPULATION_DRAG_DROP_BEHAVIOR: GUID = guid(
    0x814b5af5,
    0xc2c8,
    0x4270,
    [0xa9, 0xb7, 0xa1, 0x98, 0xce, 0x8d, 0x02, 0xfa],
);
pub const IID_DIRECT_MANIPULATION_AUTO_SCROLL_BEHAVIOR: GUID = guid(
    0x6d5954d4,
    0x2003,
    0x4356,
    [0x9b, 0x31, 0xd0, 0x51, 0xc9, 0xff, 0x0a, 0xf7],
);
pub const IID_DIRECT_MANIPULATION_DEFER_CONTACT_SERVICE: GUID = guid(
    0x652d5c71,
    0xfe60,
    0x4a98,
    [0xbe, 0x70, 0xe5, 0xf2, 0x12, 0x91, 0xe7, 0xf1],
);

pub const DIRECTMANIPULATION_MOUSEFOCUS: u32 = 0xffff_fffd;
pub const DIRECTMANIPULATION_KEYBOARDFOCUS: u32 = 0xffff_fffe;
pub const STATUS_ENABLED: i32 = 1;
pub const STATUS_INERTIA: i32 = 4;
pub const STATUS_READY: i32 = 5;

pub const CONFIGURATION_INTERACTION: i32 = 0x1;
pub const CONFIGURATION_TRANSLATION_X: i32 = 0x2;
pub const CONFIGURATION_TRANSLATION_Y: i32 = 0x4;
pub const CONFIGURATION_SCALING: i32 = 0x10;
pub const CONFIGURATION_TRANSLATION_INERTIA: i32 = 0x20;
pub const CONFIGURATION_SCALING_INERTIA: i32 = 0x80;
pub const CONFIGURATION_RAILS_X: i32 = 0x100;
pub const CONFIGURATION_RAILS_Y: i32 = 0x200;

pub const GESTURE_CROSS_SLIDE_VERTICAL: i32 = 0x8;
pub const GESTURE_CROSS_SLIDE_HORIZONTAL: i32 = 0x10;
pub const GESTURE_PINCH_ZOOM: i32 = 0x20;

pub const MOTION_TRANSLATEX: i32 = 0x1;
pub const MOTION_TRANSLATEY: i32 = 0x2;
pub const MOTION_ZOOM: i32 = 0x4;
pub const MOTION_CENTERX: i32 = 0x10;
pub const MOTION_CENTERY: i32 = 0x20;
pub const MOTION_ALL: i32 = 0x37;

pub const VIEWPORT_OPTIONS_AUTODISABLE: i32 = 0x1;
pub const VIEWPORT_OPTIONS_MANUALUPDATE: i32 = 0x2;
pub const VIEWPORT_OPTIONS_INPUT: i32 = 0x4;
pub const VIEWPORT_OPTIONS_EXPLICITHITTEST: i32 = 0x8;
pub const VIEWPORT_OPTIONS_DISABLEPIXELSNAPPING: i32 = 0x10;

pub const INPUT_MODE_AUTOMATIC: i32 = 0;
pub const INPUT_MODE_MANUAL: i32 = 1;
pub const SNAPPOINT_MANDATORY: i32 = 0;
pub const SNAPPOINT_OPTIONAL: i32 = 1;
pub const SNAPPOINT_MANDATORY_SINGLE: i32 = 2;
pub const SNAPPOINT_OPTIONAL_SINGLE: i32 = 3;
pub const COORDINATE_BOUNDARY: i32 = 0;
pub const COORDINATE_ORIGIN: i32 = 0x1;
pub const COORDINATE_MIRRORED: i32 = 0x10;
pub const HORIZONTAL_ALIGNMENT_CENTER: i32 = 0x2;
pub const HORIZONTAL_ALIGNMENT_UNLOCKCENTER: i32 = 0x8;
pub const VERTICAL_ALIGNMENT_CENTER: i32 = 0x2;
pub const VERTICAL_ALIGNMENT_UNLOCKCENTER: i32 = 0x8;

pub const DRAG_DROP_CONFIGURATION_VERTICAL: i32 = 0x1;
pub const DRAG_DROP_CONFIGURATION_HORIZONTAL: i32 = 0x2;
pub const DRAG_DROP_CONFIGURATION_SELECT_ONLY: i32 = 0x10;
pub const DRAG_DROP_CONFIGURATION_SELECT_DRAG: i32 = 0x20;
pub const DRAG_DROP_CONFIGURATION_HOLD_DRAG: i32 = 0x40;

pub const AUTOSCROLL_CONFIGURATION_STOP: i32 = 0;
pub const AUTOSCROLL_CONFIGURATION_FORWARD: i32 = 1;
pub const AUTOSCROLL_CONFIGURATION_REVERSE: i32 = 2;
pub const HITTEST_TYPE_ASYNCHRONOUS: i32 = 0;
pub const HITTEST_TYPE_SYNCHRONOUS: i32 = 0x1;
pub const HITTEST_TYPE_AUTO_SYNCHRONOUS: i32 = 0x2;

pub type DCompositionCreateDeviceFn =
    unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;

pub fn load_dcomposition_create_device() -> Option<DCompositionCreateDeviceFn> {
    let dcomp = Module::load("dcomp.dll")?;
    Some(resolve(dcomp.proc(b"DCompositionCreateDevice\0")?))
}

pub unsafe fn query_interface(object: *mut c_void, iid: &GUID) -> Com<c_void> {
    if object.is_null() {
        return Com::null();
    }
    type QueryInterface =
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
    let query: QueryInterface = unsafe { vtable(object, 0) };
    let mut result = Com::null();
    let hr = unsafe { query(object, iid, result.as_mut_ptr()) };
    if hr == S_OK && !result.is_null() {
        result
    } else {
        Com::null()
    }
}

type Hr0 = unsafe extern "system" fn(*mut c_void) -> HRESULT;
type HrPtr = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;
type HrU32 = unsafe extern "system" fn(*mut c_void, u32) -> HRESULT;
type HrI32 = unsafe extern "system" fn(*mut c_void, i32) -> HRESULT;
type HrGuidOut = unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;

pub unsafe fn manager_activate(manager: *mut c_void, window: HWND) -> HRESULT {
    let f: HrPtr = unsafe { vtable(manager, 3) };
    unsafe { f(manager, window.cast()) }
}
pub unsafe fn manager_deactivate(manager: *mut c_void, window: HWND) -> HRESULT {
    let f: HrPtr = unsafe { vtable(manager, 4) };
    unsafe { f(manager, window.cast()) }
}
pub unsafe fn manager_register_hit_test_target(
    manager: *mut c_void,
    window: HWND,
    hit_test_window: HWND,
    kind: i32,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, i32) -> HRESULT;
    let f: F = unsafe { vtable(manager, 5) };
    unsafe { f(manager, window.cast(), hit_test_window.cast(), kind) }
}
pub unsafe fn manager_process_input(
    manager: *mut c_void,
    message: *const MSG,
    handled: *mut BOOL,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *const MSG, *mut BOOL) -> HRESULT;
    let f: F = unsafe { vtable(manager, 6) };
    unsafe { f(manager, message, handled) }
}
pub unsafe fn manager_get_update_manager(
    manager: *mut c_void,
    iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    let f: HrGuidOut = unsafe { vtable(manager, 7) };
    unsafe { f(manager, iid, object) }
}
pub unsafe fn manager_create_viewport(
    manager: *mut c_void,
    frame_info: *mut c_void,
    window: HWND,
    iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    type F = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT;
    let f: F = unsafe { vtable(manager, 8) };
    unsafe { f(manager, frame_info, window.cast(), iid, object) }
}
pub unsafe fn manager_create_content(
    manager: *mut c_void,
    frame_info: *mut c_void,
    clsid: *const GUID,
    iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    type F = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *const GUID,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT;
    let f: F = unsafe { vtable(manager, 9) };
    unsafe { f(manager, frame_info, clsid, iid, object) }
}
pub unsafe fn manager2_create_behavior(
    manager: *mut c_void,
    clsid: *const GUID,
    iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    type F = unsafe extern "system" fn(
        *mut c_void,
        *const GUID,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT;
    let f: F = unsafe { vtable(manager, 10) };
    unsafe { f(manager, clsid, iid, object) }
}
pub unsafe fn manager3_get_service(
    manager: *mut c_void,
    clsid: *const GUID,
    iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    type F = unsafe extern "system" fn(
        *mut c_void,
        *const GUID,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT;
    let f: F = unsafe { vtable(manager, 11) };
    unsafe { f(manager, clsid, iid, object) }
}

pub unsafe fn viewport_enable(viewport: *mut c_void) -> HRESULT {
    let f: Hr0 = unsafe { vtable(viewport, 3) };
    unsafe { f(viewport) }
}
pub unsafe fn viewport_disable(viewport: *mut c_void) -> HRESULT {
    let f: Hr0 = unsafe { vtable(viewport, 4) };
    unsafe { f(viewport) }
}
pub unsafe fn viewport_set_contact(viewport: *mut c_void, pointer_id: u32) -> HRESULT {
    let f: HrU32 = unsafe { vtable(viewport, 5) };
    unsafe { f(viewport, pointer_id) }
}
pub unsafe fn viewport_release_contact(viewport: *mut c_void, pointer_id: u32) -> HRESULT {
    let f: HrU32 = unsafe { vtable(viewport, 6) };
    unsafe { f(viewport, pointer_id) }
}
pub unsafe fn viewport_release_all_contacts(viewport: *mut c_void) -> HRESULT {
    let f: Hr0 = unsafe { vtable(viewport, 7) };
    unsafe { f(viewport) }
}
pub unsafe fn viewport_get_status(viewport: *mut c_void, status: *mut i32) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut i32) -> HRESULT;
    let f: F = unsafe { vtable(viewport, 8) };
    unsafe { f(viewport, status) }
}
pub unsafe fn viewport_get_tag(
    viewport: *mut c_void,
    iid: *const GUID,
    object: *mut *mut c_void,
    id: *mut u32,
) -> HRESULT {
    type F =
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void, *mut u32) -> HRESULT;
    let f: F = unsafe { vtable(viewport, 9) };
    unsafe { f(viewport, iid, object, id) }
}
pub unsafe fn viewport_set_tag(viewport: *mut c_void, object: *mut c_void, id: u32) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut c_void, u32) -> HRESULT;
    let f: F = unsafe { vtable(viewport, 10) };
    unsafe { f(viewport, object, id) }
}
pub unsafe fn viewport_get_viewport_rect(viewport: *mut c_void, rect: *mut RECT) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut RECT) -> HRESULT;
    let f: F = unsafe { vtable(viewport, 11) };
    unsafe { f(viewport, rect) }
}
pub unsafe fn viewport_set_viewport_rect(viewport: *mut c_void, rect: *const RECT) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *const RECT) -> HRESULT;
    let f: F = unsafe { vtable(viewport, 12) };
    unsafe { f(viewport, rect) }
}
pub unsafe fn viewport_zoom_to_rect(
    viewport: *mut c_void,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    animate: BOOL,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, f32, f32, f32, f32, BOOL) -> HRESULT;
    let f: F = unsafe { vtable(viewport, 13) };
    unsafe { f(viewport, left, top, right, bottom, animate) }
}
pub unsafe fn viewport_set_viewport_transform(
    viewport: *mut c_void,
    matrix: *const f32,
    point_count: DWORD,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *const f32, DWORD) -> HRESULT;
    let f: F = unsafe { vtable(viewport, 14) };
    unsafe { f(viewport, matrix, point_count) }
}
pub unsafe fn viewport_sync_display_transform(
    viewport: *mut c_void,
    matrix: *const f32,
    point_count: DWORD,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *const f32, DWORD) -> HRESULT;
    let f: F = unsafe { vtable(viewport, 15) };
    unsafe { f(viewport, matrix, point_count) }
}
pub unsafe fn viewport_get_primary_content(
    viewport: *mut c_void,
    iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    let f: HrGuidOut = unsafe { vtable(viewport, 16) };
    unsafe { f(viewport, iid, object) }
}
pub unsafe fn viewport_add_content(viewport: *mut c_void, content: *mut c_void) -> HRESULT {
    let f: HrPtr = unsafe { vtable(viewport, 17) };
    unsafe { f(viewport, content) }
}
pub unsafe fn viewport_remove_content(viewport: *mut c_void, content: *mut c_void) -> HRESULT {
    let f: HrPtr = unsafe { vtable(viewport, 18) };
    unsafe { f(viewport, content) }
}
pub unsafe fn viewport_set_viewport_options(viewport: *mut c_void, options: i32) -> HRESULT {
    let f: HrI32 = unsafe { vtable(viewport, 19) };
    unsafe { f(viewport, options) }
}
pub unsafe fn viewport_add_configuration(viewport: *mut c_void, configuration: i32) -> HRESULT {
    let f: HrI32 = unsafe { vtable(viewport, 20) };
    unsafe { f(viewport, configuration) }
}
pub unsafe fn viewport_remove_configuration(viewport: *mut c_void, configuration: i32) -> HRESULT {
    let f: HrI32 = unsafe { vtable(viewport, 21) };
    unsafe { f(viewport, configuration) }
}
pub unsafe fn viewport_activate_configuration(
    viewport: *mut c_void,
    configuration: i32,
) -> HRESULT {
    let f: HrI32 = unsafe { vtable(viewport, 22) };
    unsafe { f(viewport, configuration) }
}
pub unsafe fn viewport_set_manual_gesture(viewport: *mut c_void, configuration: i32) -> HRESULT {
    let f: HrI32 = unsafe { vtable(viewport, 23) };
    unsafe { f(viewport, configuration) }
}
pub unsafe fn viewport_set_chaining(viewport: *mut c_void, enabled_types: i32) -> HRESULT {
    let f: HrI32 = unsafe { vtable(viewport, 24) };
    unsafe { f(viewport, enabled_types) }
}
pub unsafe fn viewport_add_event_handler(
    viewport: *mut c_void,
    window: HWND,
    event_handler: *mut c_void,
    cookie: *mut DWORD,
) -> HRESULT {
    type F =
        unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, *mut DWORD) -> HRESULT;
    let f: F = unsafe { vtable(viewport, 25) };
    unsafe { f(viewport, window.cast(), event_handler, cookie) }
}
pub unsafe fn viewport_remove_event_handler(viewport: *mut c_void, cookie: DWORD) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, DWORD) -> HRESULT;
    let f: F = unsafe { vtable(viewport, 26) };
    unsafe { f(viewport, cookie) }
}
pub unsafe fn viewport_set_input_mode(viewport: *mut c_void, mode: i32) -> HRESULT {
    let f: HrI32 = unsafe { vtable(viewport, 27) };
    unsafe { f(viewport, mode) }
}
pub unsafe fn viewport_set_update_mode(viewport: *mut c_void, mode: i32) -> HRESULT {
    let f: HrI32 = unsafe { vtable(viewport, 28) };
    unsafe { f(viewport, mode) }
}
pub unsafe fn viewport_stop(viewport: *mut c_void) -> HRESULT {
    let f: Hr0 = unsafe { vtable(viewport, 29) };
    unsafe { f(viewport) }
}
pub unsafe fn viewport_abandon(viewport: *mut c_void) -> HRESULT {
    let f: Hr0 = unsafe { vtable(viewport, 30) };
    unsafe { f(viewport) }
}
pub unsafe fn viewport2_add_behavior(
    viewport: *mut c_void,
    behavior: *mut c_void,
    cookie: *mut DWORD,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut DWORD) -> HRESULT;
    let f: F = unsafe { vtable(viewport, 31) };
    unsafe { f(viewport, behavior, cookie) }
}
pub unsafe fn viewport2_remove_behavior(viewport: *mut c_void, cookie: DWORD) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, DWORD) -> HRESULT;
    let f: F = unsafe { vtable(viewport, 32) };
    unsafe { f(viewport, cookie) }
}
pub unsafe fn viewport2_remove_all_behaviors(viewport: *mut c_void) -> HRESULT {
    let f: Hr0 = unsafe { vtable(viewport, 33) };
    unsafe { f(viewport) }
}

pub unsafe fn content_get_content_rect(content: *mut c_void, rect: *mut RECT) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut RECT) -> HRESULT;
    let f: F = unsafe { vtable(content, 3) };
    unsafe { f(content, rect) }
}
pub unsafe fn content_set_content_rect(content: *mut c_void, rect: *const RECT) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *const RECT) -> HRESULT;
    let f: F = unsafe { vtable(content, 4) };
    unsafe { f(content, rect) }
}
pub unsafe fn content_get_viewport(
    content: *mut c_void,
    iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    let f: HrGuidOut = unsafe { vtable(content, 5) };
    unsafe { f(content, iid, object) }
}
pub unsafe fn content_get_tag(
    content: *mut c_void,
    iid: *const GUID,
    object: *mut *mut c_void,
    id: *mut u32,
) -> HRESULT {
    type F =
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void, *mut u32) -> HRESULT;
    let f: F = unsafe { vtable(content, 6) };
    unsafe { f(content, iid, object, id) }
}
pub unsafe fn content_set_tag(content: *mut c_void, object: *mut c_void, id: u32) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut c_void, u32) -> HRESULT;
    let f: F = unsafe { vtable(content, 7) };
    unsafe { f(content, object, id) }
}
pub unsafe fn content_get_output_transform(
    content: *mut c_void,
    matrix: *mut f32,
    point_count: DWORD,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut f32, DWORD) -> HRESULT;
    let f: F = unsafe { vtable(content, 8) };
    unsafe { f(content, matrix, point_count) }
}
pub unsafe fn content_get_content_transform(
    content: *mut c_void,
    matrix: *mut f32,
    point_count: DWORD,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut f32, DWORD) -> HRESULT;
    let f: F = unsafe { vtable(content, 9) };
    unsafe { f(content, matrix, point_count) }
}
pub unsafe fn content_sync_content_transform(
    content: *mut c_void,
    matrix: *const f32,
    point_count: DWORD,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *const f32, DWORD) -> HRESULT;
    let f: F = unsafe { vtable(content, 10) };
    unsafe { f(content, matrix, point_count) }
}

pub unsafe fn primary_set_snap_interval(
    primary: *mut c_void,
    motion: i32,
    interval: f32,
    offset: f32,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, i32, f32, f32) -> HRESULT;
    let f: F = unsafe { vtable(primary, 3) };
    unsafe { f(primary, motion, interval, offset) }
}
pub unsafe fn primary_set_snap_points(
    primary: *mut c_void,
    motion: i32,
    points: *const f32,
    point_count: DWORD,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, i32, *const f32, DWORD) -> HRESULT;
    let f: F = unsafe { vtable(primary, 4) };
    unsafe { f(primary, motion, points, point_count) }
}
pub unsafe fn primary_set_snap_type(primary: *mut c_void, motion: i32, kind: i32) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, i32, i32) -> HRESULT;
    let f: F = unsafe { vtable(primary, 5) };
    unsafe { f(primary, motion, kind) }
}
pub unsafe fn primary_set_snap_coordinate(
    primary: *mut c_void,
    motion: i32,
    coordinate: i32,
    origin: f32,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, i32, i32, f32) -> HRESULT;
    let f: F = unsafe { vtable(primary, 6) };
    unsafe { f(primary, motion, coordinate, origin) }
}
pub unsafe fn primary_set_zoom_boundaries(
    primary: *mut c_void,
    zoom_minimum: f32,
    zoom_maximum: f32,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, f32, f32) -> HRESULT;
    let f: F = unsafe { vtable(primary, 7) };
    unsafe { f(primary, zoom_minimum, zoom_maximum) }
}
pub unsafe fn primary_set_horizontal_alignment(primary: *mut c_void, alignment: i32) -> HRESULT {
    let f: HrI32 = unsafe { vtable(primary, 8) };
    unsafe { f(primary, alignment) }
}
pub unsafe fn primary_set_vertical_alignment(primary: *mut c_void, alignment: i32) -> HRESULT {
    let f: HrI32 = unsafe { vtable(primary, 9) };
    unsafe { f(primary, alignment) }
}
pub unsafe fn primary_get_inertia_end_transform(
    primary: *mut c_void,
    matrix: *mut f32,
    point_count: DWORD,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut f32, DWORD) -> HRESULT;
    let f: F = unsafe { vtable(primary, 10) };
    unsafe { f(primary, matrix, point_count) }
}
pub unsafe fn primary_get_center_point(
    primary: *mut c_void,
    center_x: *mut f32,
    center_y: *mut f32,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut f32, *mut f32) -> HRESULT;
    let f: F = unsafe { vtable(primary, 11) };
    unsafe { f(primary, center_x, center_y) }
}

pub unsafe fn update_manager_register_wait_handle_callback(
    update_manager: *mut c_void,
    handle: *mut c_void,
    event_handler: *mut c_void,
    cookie: *mut DWORD,
) -> HRESULT {
    type F =
        unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, *mut DWORD) -> HRESULT;
    let f: F = unsafe { vtable(update_manager, 3) };
    unsafe { f(update_manager, handle, event_handler, cookie) }
}
pub unsafe fn update_manager_unregister_wait_handle_callback(
    update_manager: *mut c_void,
    cookie: DWORD,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, DWORD) -> HRESULT;
    let f: F = unsafe { vtable(update_manager, 4) };
    unsafe { f(update_manager, cookie) }
}
pub unsafe fn update_manager_update(
    update_manager: *mut c_void,
    frame_info: *mut c_void,
) -> HRESULT {
    let f: HrPtr = unsafe { vtable(update_manager, 5) };
    unsafe { f(update_manager, frame_info) }
}

pub unsafe fn frame_info_get_next_frame_info(
    frame_info: *mut c_void,
    time: *mut u64,
    process_time: *mut u64,
    composition_time: *mut u64,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut u64, *mut u64, *mut u64) -> HRESULT;
    let f: F = unsafe { vtable(frame_info, 3) };
    unsafe { f(frame_info, time, process_time, composition_time) }
}

pub unsafe fn compositor_add_content(
    compositor: *mut c_void,
    content: *mut c_void,
    device: *mut c_void,
    parent_visual: *mut c_void,
    child_visual: *mut c_void,
) -> HRESULT {
    type F = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *mut c_void,
    ) -> HRESULT;
    let f: F = unsafe { vtable(compositor, 3) };
    unsafe { f(compositor, content, device, parent_visual, child_visual) }
}
pub unsafe fn compositor_remove_content(compositor: *mut c_void, content: *mut c_void) -> HRESULT {
    let f: HrPtr = unsafe { vtable(compositor, 4) };
    unsafe { f(compositor, content) }
}
pub unsafe fn compositor_set_update_manager(
    compositor: *mut c_void,
    update_manager: *mut c_void,
) -> HRESULT {
    let f: HrPtr = unsafe { vtable(compositor, 5) };
    unsafe { f(compositor, update_manager) }
}
pub unsafe fn compositor_flush(compositor: *mut c_void) -> HRESULT {
    let f: Hr0 = unsafe { vtable(compositor, 6) };
    unsafe { f(compositor) }
}
pub unsafe fn compositor2_add_content_with_cross_process_chaining(
    compositor: *mut c_void,
    content: *mut c_void,
    device: *mut c_void,
    parent_visual: *mut c_void,
    child_visual: *mut c_void,
) -> HRESULT {
    type F = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *mut c_void,
    ) -> HRESULT;
    let f: F = unsafe { vtable(compositor, 7) };
    unsafe { f(compositor, content, device, parent_visual, child_visual) }
}

pub unsafe fn drag_drop_behavior_set_configuration(
    behavior: *mut c_void,
    configuration: i32,
) -> HRESULT {
    let f: HrI32 = unsafe { vtable(behavior, 3) };
    unsafe { f(behavior, configuration) }
}
pub unsafe fn drag_drop_behavior_get_status(behavior: *mut c_void, status: *mut i32) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, *mut i32) -> HRESULT;
    let f: F = unsafe { vtable(behavior, 4) };
    unsafe { f(behavior, status) }
}
pub unsafe fn auto_scroll_behavior_set_configuration(
    behavior: *mut c_void,
    motion_types: i32,
    scroll_motion: i32,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, i32, i32) -> HRESULT;
    let f: F = unsafe { vtable(behavior, 3) };
    unsafe { f(behavior, motion_types, scroll_motion) }
}
pub unsafe fn defer_contact_service_defer_contact(
    service: *mut c_void,
    pointer_id: u32,
    timeout: u32,
) -> HRESULT {
    type F = unsafe extern "system" fn(*mut c_void, u32, u32) -> HRESULT;
    let f: F = unsafe { vtable(service, 3) };
    unsafe { f(service, pointer_id, timeout) }
}
pub unsafe fn defer_contact_service_cancel_contact(
    service: *mut c_void,
    pointer_id: u32,
) -> HRESULT {
    let f: HrU32 = unsafe { vtable(service, 4) };
    unsafe { f(service, pointer_id) }
}
pub unsafe fn defer_contact_service_cancel_deferral(
    service: *mut c_void,
    pointer_id: u32,
) -> HRESULT {
    let f: HrU32 = unsafe { vtable(service, 5) };
    unsafe { f(service, pointer_id) }
}

// One object implements the viewport, interaction and drag-drop handler interfaces:
// DirectManipulation QueryInterfaces the object passed to AddEventHandler.
#[repr(C)]
struct ViewportEventVtbl {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    on_viewport_status_changed:
        unsafe extern "system" fn(*mut c_void, *mut c_void, i32, i32) -> HRESULT,
    on_viewport_updated: unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT,
    on_content_updated: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> HRESULT,
}
#[repr(C)]
struct InteractionEventVtbl {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    on_interaction: unsafe extern "system" fn(*mut c_void, *mut c_void, i32) -> HRESULT,
}
#[repr(C)]
struct DragDropEventVtbl {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    on_drag_drop_status_change:
        unsafe extern "system" fn(*mut c_void, *mut c_void, i32, i32) -> HRESULT,
}

const EVENT_POINTER_SIZE: usize = std::mem::size_of::<*const c_void>();

#[repr(C)]
pub struct DmEventHandler {
    viewport_vtbl: *const ViewportEventVtbl,
    interaction_vtbl: *const InteractionEventVtbl,
    dragdrop_vtbl: *const DragDropEventVtbl,
    refcount: AtomicUsize,
    pub status_changes: AtomicUsize,
    pub viewport_updates: AtomicUsize,
    pub content_updates: AtomicUsize,
    pub interaction_calls: AtomicUsize,
    pub dragdrop_calls: AtomicUsize,
    pub last_status_current: AtomicI32,
    pub last_status_previous: AtomicI32,
    pub last_interaction: AtomicI32,
    pub last_dragdrop_current: AtomicI32,
    pub last_dragdrop_previous: AtomicI32,
}

pub unsafe fn event_handler_interaction_interface(object: *mut DmEventHandler) -> *mut c_void {
    unsafe { (&raw mut (*object).interaction_vtbl).cast() }
}
pub unsafe fn event_handler_dragdrop_interface(object: *mut DmEventHandler) -> *mut c_void {
    unsafe { (&raw mut (*object).dragdrop_vtbl).cast() }
}
unsafe fn event_base_from_interaction(this: *mut c_void) -> *mut DmEventHandler {
    unsafe { (this as *mut u8).sub(EVENT_POINTER_SIZE).cast() }
}
unsafe fn event_base_from_dragdrop(this: *mut c_void) -> *mut DmEventHandler {
    unsafe { (this as *mut u8).sub(EVENT_POINTER_SIZE * 2).cast() }
}
unsafe fn event_add_ref_base(base: *mut DmEventHandler) -> u32 {
    unsafe { (*base).refcount.fetch_add(1, Ordering::SeqCst) as u32 + 1 }
}
unsafe fn event_release_base(base: *mut DmEventHandler) -> u32 {
    unsafe { (*base).refcount.fetch_sub(1, Ordering::SeqCst) as u32 - 1 }
}
unsafe fn event_query_base(
    base: *mut DmEventHandler,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    unsafe { *out = ptr::null_mut() };
    if iid.is_null() {
        return E_POINTER;
    }
    let iid = unsafe { &*iid };
    let interface = if guid_eq(iid, &IID_IUNKNOWN)
        || guid_eq(iid, &IID_DIRECT_MANIPULATION_VIEWPORT_EVENT_HANDLER)
    {
        base.cast()
    } else if guid_eq(iid, &IID_DIRECT_MANIPULATION_INTERACTION_EVENT_HANDLER) {
        unsafe { event_handler_interaction_interface(base) }
    } else if guid_eq(iid, &IID_DIRECT_MANIPULATION_DRAG_DROP_EVENT_HANDLER) {
        unsafe { event_handler_dragdrop_interface(base) }
    } else {
        return E_NOINTERFACE;
    };
    unsafe {
        *out = interface;
        event_add_ref_base(base);
    }
    S_OK
}

unsafe extern "system" fn event_viewport_query_interface(
    this: *mut c_void,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    unsafe { event_query_base(this.cast(), iid, out) }
}
unsafe extern "system" fn event_interaction_query_interface(
    this: *mut c_void,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    unsafe { event_query_base(event_base_from_interaction(this), iid, out) }
}
unsafe extern "system" fn event_dragdrop_query_interface(
    this: *mut c_void,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    unsafe { event_query_base(event_base_from_dragdrop(this), iid, out) }
}
unsafe extern "system" fn event_viewport_add_ref(this: *mut c_void) -> u32 {
    unsafe { event_add_ref_base(this.cast()) }
}
unsafe extern "system" fn event_interaction_add_ref(this: *mut c_void) -> u32 {
    unsafe { event_add_ref_base(event_base_from_interaction(this)) }
}
unsafe extern "system" fn event_dragdrop_add_ref(this: *mut c_void) -> u32 {
    unsafe { event_add_ref_base(event_base_from_dragdrop(this)) }
}
unsafe extern "system" fn event_viewport_release(this: *mut c_void) -> u32 {
    unsafe { event_release_base(this.cast()) }
}
unsafe extern "system" fn event_interaction_release(this: *mut c_void) -> u32 {
    unsafe { event_release_base(event_base_from_interaction(this)) }
}
unsafe extern "system" fn event_dragdrop_release(this: *mut c_void) -> u32 {
    unsafe { event_release_base(event_base_from_dragdrop(this)) }
}

unsafe extern "system" fn event_on_viewport_status_changed(
    this: *mut c_void,
    _viewport: *mut c_void,
    current: i32,
    previous: i32,
) -> HRESULT {
    let base = this.cast::<DmEventHandler>();
    unsafe {
        (*base).status_changes.fetch_add(1, Ordering::SeqCst);
        (*base).last_status_current.store(current, Ordering::SeqCst);
        (*base)
            .last_status_previous
            .store(previous, Ordering::SeqCst);
    }
    S_OK
}
unsafe extern "system" fn event_on_viewport_updated(
    this: *mut c_void,
    _viewport: *mut c_void,
) -> HRESULT {
    let base = this.cast::<DmEventHandler>();
    unsafe {
        (*base).viewport_updates.fetch_add(1, Ordering::SeqCst);
    }
    S_OK
}
unsafe extern "system" fn event_on_content_updated(
    this: *mut c_void,
    _viewport: *mut c_void,
    _content: *mut c_void,
) -> HRESULT {
    let base = this.cast::<DmEventHandler>();
    unsafe {
        (*base).content_updates.fetch_add(1, Ordering::SeqCst);
    }
    S_OK
}
unsafe extern "system" fn event_on_interaction(
    this: *mut c_void,
    _viewport: *mut c_void,
    interaction: i32,
) -> HRESULT {
    let base = unsafe { event_base_from_interaction(this) };
    unsafe {
        (*base).interaction_calls.fetch_add(1, Ordering::SeqCst);
        (*base)
            .last_interaction
            .store(interaction, Ordering::SeqCst);
    }
    S_OK
}
unsafe extern "system" fn event_on_drag_drop_status_change(
    this: *mut c_void,
    _viewport: *mut c_void,
    current: i32,
    previous: i32,
) -> HRESULT {
    let base = unsafe { event_base_from_dragdrop(this) };
    unsafe {
        (*base).dragdrop_calls.fetch_add(1, Ordering::SeqCst);
        (*base)
            .last_dragdrop_current
            .store(current, Ordering::SeqCst);
        (*base)
            .last_dragdrop_previous
            .store(previous, Ordering::SeqCst);
    }
    S_OK
}

static VIEWPORT_EVENT_VTABLE: ViewportEventVtbl = ViewportEventVtbl {
    query_interface: event_viewport_query_interface,
    add_ref: event_viewport_add_ref,
    release: event_viewport_release,
    on_viewport_status_changed: event_on_viewport_status_changed,
    on_viewport_updated: event_on_viewport_updated,
    on_content_updated: event_on_content_updated,
};
static INTERACTION_EVENT_VTABLE: InteractionEventVtbl = InteractionEventVtbl {
    query_interface: event_interaction_query_interface,
    add_ref: event_interaction_add_ref,
    release: event_interaction_release,
    on_interaction: event_on_interaction,
};
static DRAGDROP_EVENT_VTABLE: DragDropEventVtbl = DragDropEventVtbl {
    query_interface: event_dragdrop_query_interface,
    add_ref: event_dragdrop_add_ref,
    release: event_dragdrop_release,
    on_drag_drop_status_change: event_on_drag_drop_status_change,
};

pub fn new_event_handler() -> *mut DmEventHandler {
    Box::leak(Box::new(DmEventHandler {
        viewport_vtbl: &raw const VIEWPORT_EVENT_VTABLE,
        interaction_vtbl: &raw const INTERACTION_EVENT_VTABLE,
        dragdrop_vtbl: &raw const DRAGDROP_EVENT_VTABLE,
        refcount: AtomicUsize::new(1),
        status_changes: AtomicUsize::new(0),
        viewport_updates: AtomicUsize::new(0),
        content_updates: AtomicUsize::new(0),
        interaction_calls: AtomicUsize::new(0),
        dragdrop_calls: AtomicUsize::new(0),
        last_status_current: AtomicI32::new(-1),
        last_status_previous: AtomicI32::new(-1),
        last_interaction: AtomicI32::new(-1),
        last_dragdrop_current: AtomicI32::new(-1),
        last_dragdrop_previous: AtomicI32::new(-1),
    }))
}

#[repr(C)]
struct UpdateHandlerVtbl {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    update: unsafe extern "system" fn(*mut c_void) -> HRESULT,
}

#[repr(C)]
pub struct DmUpdateHandler {
    vtbl: *const UpdateHandlerVtbl,
    refcount: AtomicUsize,
    pub updates: AtomicUsize,
}

unsafe extern "system" fn update_handler_query_interface(
    this: *mut c_void,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    unsafe { *out = ptr::null_mut() };
    if iid.is_null() {
        return E_POINTER;
    }
    let iid = unsafe { &*iid };
    if !guid_eq(iid, &IID_IUNKNOWN) && !guid_eq(iid, &IID_DIRECT_MANIPULATION_UPDATE_HANDLER) {
        return E_NOINTERFACE;
    }
    unsafe {
        *out = this;
        update_handler_add_ref(this);
    }
    S_OK
}
unsafe extern "system" fn update_handler_add_ref(this: *mut c_void) -> u32 {
    let object = this.cast::<DmUpdateHandler>();
    unsafe { (*object).refcount.fetch_add(1, Ordering::SeqCst) as u32 + 1 }
}
unsafe extern "system" fn update_handler_release(this: *mut c_void) -> u32 {
    let object = this.cast::<DmUpdateHandler>();
    unsafe { (*object).refcount.fetch_sub(1, Ordering::SeqCst) as u32 - 1 }
}
unsafe extern "system" fn update_handler_update(this: *mut c_void) -> HRESULT {
    let object = this.cast::<DmUpdateHandler>();
    unsafe {
        (*object).updates.fetch_add(1, Ordering::SeqCst);
    }
    S_OK
}

static UPDATE_HANDLER_VTABLE: UpdateHandlerVtbl = UpdateHandlerVtbl {
    query_interface: update_handler_query_interface,
    add_ref: update_handler_add_ref,
    release: update_handler_release,
    update: update_handler_update,
};

pub fn new_update_handler() -> *mut DmUpdateHandler {
    Box::leak(Box::new(DmUpdateHandler {
        vtbl: &raw const UPDATE_HANDLER_VTABLE,
        refcount: AtomicUsize::new(1),
        updates: AtomicUsize::new(0),
    }))
}

pub const WINDOW_INPUT_NONE: u32 = 0;
pub const WINDOW_INPUT_DEFER_THEN_COMMIT: u32 = 1;
pub const WINDOW_INPUT_DEFER_THEN_CANCEL_CONTACT: u32 = 2;
pub const WINDOW_INPUT_DEFER_THEN_CANCEL_ONLY: u32 = 3;
pub const WINDOW_INPUT_DEFER_COMMIT_KEEP_CONTACT: u32 = 4;
pub const WINDOW_INPUT_SET_CONTACT_ONLY: u32 = 5;

pub struct WindowInputState {
    pub defer_service: Cell<usize>,
    pub viewport: Cell<usize>,
    pub mode: Cell<u32>,
    pub pointer_downs: Cell<u32>,
    pub pointer_updates: Cell<u32>,
    pub pointer_ups: Cell<u32>,
    pub last_pointer_id: Cell<u32>,
    pub defer_hr: Cell<HRESULT>,
    pub set_contact_hr: Cell<HRESULT>,
    pub cancel_contact_hr: Cell<HRESULT>,
    pub cancel_deferral_hr: Cell<HRESULT>,
    pub release_contact_hr: Cell<HRESULT>,
}

impl WindowInputState {
    pub fn new() -> Self {
        Self {
            defer_service: Cell::new(0),
            viewport: Cell::new(0),
            mode: Cell::new(WINDOW_INPUT_NONE),
            pointer_downs: Cell::new(0),
            pointer_updates: Cell::new(0),
            pointer_ups: Cell::new(0),
            last_pointer_id: Cell::new(0),
            defer_hr: Cell::new(E_POINTER),
            set_contact_hr: Cell::new(E_POINTER),
            cancel_contact_hr: Cell::new(E_POINTER),
            cancel_deferral_hr: Cell::new(E_POINTER),
            release_contact_hr: Cell::new(E_POINTER),
        }
    }
}

impl Default for WindowInputState {
    fn default() -> Self {
        Self::new()
    }
}

unsafe extern "system" fn directmanipulation_test_wndproc(
    window: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> isize {
    if message == WM_POINTERDOWN || message == WM_POINTERUP || message == WM_POINTERUPDATE {
        let userdata = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) };
        if userdata != 0 {
            let state = (userdata as usize) as *const WindowInputState;
            let pointer_id = (wparam & 0xffff) as u32;
            unsafe {
                if message == WM_POINTERDOWN {
                    (*state).pointer_downs.set((*state).pointer_downs.get() + 1);
                    (*state).last_pointer_id.set(pointer_id);
                    let mode = (*state).mode.get();
                    let viewport = (*state).viewport.get() as *mut c_void;
                    let service = (*state).defer_service.get() as *mut c_void;
                    if mode != WINDOW_INPUT_NONE && !viewport.is_null() {
                        if mode != WINDOW_INPUT_SET_CONTACT_ONLY && !service.is_null() {
                            let hr = defer_contact_service_defer_contact(service, pointer_id, 500);
                            (*state).defer_hr.set(hr);
                        }
                        match mode {
                            WINDOW_INPUT_DEFER_THEN_COMMIT => {
                                (*state)
                                    .set_contact_hr
                                    .set(viewport_set_contact(viewport, pointer_id));
                                (*state).cancel_deferral_hr.set(
                                    defer_contact_service_cancel_deferral(service, pointer_id),
                                );
                                (*state)
                                    .release_contact_hr
                                    .set(viewport_release_contact(viewport, pointer_id));
                            }
                            WINDOW_INPUT_DEFER_THEN_CANCEL_CONTACT => {
                                (*state)
                                    .set_contact_hr
                                    .set(viewport_set_contact(viewport, pointer_id));
                                (*state)
                                    .cancel_contact_hr
                                    .set(defer_contact_service_cancel_contact(service, pointer_id));
                                (*state).cancel_deferral_hr.set(
                                    defer_contact_service_cancel_deferral(service, pointer_id),
                                );
                                (*state)
                                    .release_contact_hr
                                    .set(viewport_release_contact(viewport, pointer_id));
                            }
                            WINDOW_INPUT_DEFER_THEN_CANCEL_ONLY => {
                                (*state)
                                    .cancel_contact_hr
                                    .set(defer_contact_service_cancel_contact(service, pointer_id));
                                (*state).cancel_deferral_hr.set(
                                    defer_contact_service_cancel_deferral(service, pointer_id),
                                );
                            }
                            WINDOW_INPUT_DEFER_COMMIT_KEEP_CONTACT => {
                                (*state)
                                    .set_contact_hr
                                    .set(viewport_set_contact(viewport, pointer_id));
                                (*state).cancel_deferral_hr.set(
                                    defer_contact_service_cancel_deferral(service, pointer_id),
                                );
                            }
                            WINDOW_INPUT_SET_CONTACT_ONLY => {
                                (*state)
                                    .set_contact_hr
                                    .set(viewport_set_contact(viewport, pointer_id));
                            }
                            _ => {}
                        }
                    }
                } else if message == WM_POINTERUPDATE {
                    (*state)
                        .pointer_updates
                        .set((*state).pointer_updates.get() + 1);
                } else {
                    (*state).pointer_ups.set((*state).pointer_ups.get() + 1);
                    (*state).last_pointer_id.set(pointer_id);
                    let mode = (*state).mode.get();
                    let viewport = (*state).viewport.get() as *mut c_void;
                    if matches!(
                        mode,
                        WINDOW_INPUT_DEFER_COMMIT_KEEP_CONTACT | WINDOW_INPUT_SET_CONTACT_ONLY
                    ) && !viewport.is_null()
                    {
                        (*state)
                            .release_contact_hr
                            .set(viewport_release_contact(viewport, pointer_id));
                    }
                }
            }
        }
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

static CLASS_ATOM: OnceLock<u16> = OnceLock::new();

fn register_input_class() -> u16 {
    *CLASS_ATOM.get_or_init(|| {
        let instance = unsafe { GetModuleHandleW(ptr::null()) };
        let class_name = wide("KikizakeDirectManipulationInput");
        let class = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(directmanipulation_test_wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: ptr::null_mut(),
            hCursor: ptr::null_mut(),
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        unsafe { RegisterClassW(&raw const class) }
    })
}

pub struct TestWindow(HWND);

impl TestWindow {
    pub fn create(width: i32, height: i32) -> Option<Self> {
        if register_input_class() == 0 {
            return None;
        }
        const WS_EX_TOPMOST: u32 = 0x8;
        const WS_EX_TOOLWINDOW: u32 = 0x80;
        const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
        const WS_POPUP: u32 = 0x8000_0000;
        const WS_VISIBLE: u32 = 0x1000_0000;
        const SW_SHOWNA: i32 = 8;
        const SWP_NOMOVE: u32 = 0x2;
        const SWP_NOSIZE: u32 = 0x1;
        const SWP_NOACTIVATE: u32 = 0x10;
        let class_name = wide("KikizakeDirectManipulationInput");
        let window_name = wide("KikizakeDirectManipulationInput");
        let instance = unsafe { GetModuleHandleW(ptr::null()) };
        let window = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class_name.as_ptr(),
                window_name.as_ptr(),
                WS_POPUP | WS_VISIBLE,
                24,
                24,
                width,
                height,
                ptr::null_mut(),
                ptr::null_mut(),
                instance,
                ptr::null_mut(),
            )
        };
        if window.is_null() {
            return None;
        }
        unsafe {
            SetWindowPos(
                window,
                (-1isize) as HWND,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            ShowWindow(window, SW_SHOWNA);
        }
        Some(Self(window))
    }

    pub fn hwnd(&self) -> HWND {
        self.0
    }

    pub fn set_input_state(&self, state: *mut WindowInputState) {
        unsafe {
            SetWindowLongPtrW(self.0, GWLP_USERDATA, state as WindowLongPtrValue);
        }
    }

    pub fn rect(&self) -> Option<RECT> {
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        (unsafe { GetWindowRect(self.0, &raw mut rect) } != 0).then_some(rect)
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                SetWindowLongPtrW(self.0, GWLP_USERDATA, 0);
                DestroyWindow(self.0);
            }
        }
    }
}

pub fn pump_messages(milliseconds: u64) {
    let end = Instant::now() + Duration::from_millis(milliseconds);
    let mut message: MSG = unsafe { std::mem::zeroed() };
    while Instant::now() < end {
        while unsafe { PeekMessageW(&raw mut message, ptr::null_mut(), 0, 0, 1) } != 0 {
            unsafe {
                TranslateMessage(&raw const message);
                DispatchMessageW(&raw const message);
            }
        }
        sleep(Duration::from_millis(1));
    }
}

pub fn touch_contact(x: i32, y: i32, flags: u32) -> POINTER_TOUCH_INFO {
    let mut contact: POINTER_TOUCH_INFO = unsafe { std::mem::zeroed() };
    contact.pointerInfo.pointerType = PT_TOUCH;
    contact.pointerInfo.pointerId = 0;
    contact.pointerInfo.pointerFlags = flags;
    contact.pointerInfo.ptPixelLocation = POINT { x, y };
    contact.touchMask = TOUCH_MASK_CONTACTAREA | TOUCH_MASK_ORIENTATION | TOUCH_MASK_PRESSURE;
    contact.orientation = 90;
    contact.pressure = 32000;
    contact.rcContact = RECT {
        left: x - 2,
        top: y - 2,
        right: x + 2,
        bottom: y + 2,
    };
    contact
}

pub fn initialize_touch_injection() -> bool {
    unsafe { InitializeTouchInjection(1, TOUCH_FEEDBACK_NONE) != 0 }
}

pub fn inject_touch(contact: &mut POINTER_TOUCH_INFO, x: i32, y: i32, flags: u32) -> bool {
    contact.pointerInfo.pointerFlags = flags;
    contact.pointerInfo.ptPixelLocation = POINT { x, y };
    contact.rcContact = RECT {
        left: x - 2,
        top: y - 2,
        right: x + 2,
        bottom: y + 2,
    };
    unsafe { InjectTouchInput(1, &raw const *contact) != 0 }
}

pub fn inject_touch_down(contact: &mut POINTER_TOUCH_INFO, x: i32, y: i32) -> bool {
    inject_touch(
        contact,
        x,
        y,
        POINTER_FLAG_DOWN | POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT,
    )
}
pub fn inject_touch_update(contact: &mut POINTER_TOUCH_INFO, x: i32, y: i32) -> bool {
    inject_touch(
        contact,
        x,
        y,
        POINTER_FLAG_UPDATE | POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT,
    )
}
pub fn inject_touch_up(contact: &mut POINTER_TOUCH_INFO, x: i32, y: i32) -> bool {
    inject_touch(contact, x, y, POINTER_FLAG_UP)
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn CreateEventW(
        attributes: *mut c_void,
        manual_reset: BOOL,
        initial_state: BOOL,
        name: *const u16,
    ) -> *mut c_void;
    fn SetEvent(handle: *mut c_void) -> BOOL;
    fn CloseHandle(handle: *mut c_void) -> BOOL;
}

pub struct OwnedEvent(*mut c_void);

impl OwnedEvent {
    pub fn create_auto_reset() -> Option<Self> {
        let handle = unsafe { CreateEventW(ptr::null_mut(), 0, 0, ptr::null()) };
        (!handle.is_null()).then_some(Self(handle))
    }
    pub fn set(&self) -> bool {
        unsafe { SetEvent(self.0) != 0 }
    }
    pub fn handle(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for OwnedEvent {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}
