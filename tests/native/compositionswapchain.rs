//! Shared CompositionSwapchain native-test support.
//!
//! The presentation and DirectComposition interfaces used here are not exposed by the
//! pinned winapi crate, so calls go through explicit COM vtable slots. Runtime DLLs are
//! deliberately left loaded, matching the other native COM tests.

#![cfg(windows)]
#![allow(dead_code)]

use std::sync::OnceLock;
use winapi::ctypes::c_void;

use winapi::shared::guiddef::GUID;
use winapi::shared::ntdef::LUID;
use winapi::shared::winerror::{HRESULT, S_OK};

use super::d3d11_util::{Com, Module, resolve, vtable};

pub const fn guid(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> GUID {
    GUID {
        Data1: data1,
        Data2: data2,
        Data3: data3,
        Data4: data4,
    }
}

pub const IID_PRESENTATION_FACTORY: GUID = guid(
    0x8fb37b58,
    0x1d74,
    0x4f64,
    [0xa4, 0x9c, 0x1f, 0x97, 0xa8, 0x0a, 0x2e, 0xc0],
);
pub const IID_PRESENTATION_SURFACE2: GUID = guid(
    0x95609569,
    0xc5f0,
    0x47f9,
    [0x88, 0x04, 0x53, 0x45, 0xf2, 0xe2, 0x76, 0x7e],
);
pub const IID_PRESENT_STATUS_PRESENT_STATISTICS: GUID = guid(
    0xc9ed2a41,
    0x79cb,
    0x435e,
    [0x96, 0x4e, 0xc8, 0x55, 0x30, 0x55, 0x42, 0x0c],
);
pub const IID_COMPOSITION_FRAME_PRESENT_STATISTICS: GUID = guid(
    0xab41d127,
    0xc101,
    0x4c0a,
    [0x91, 0x1d, 0xf9, 0xf2, 0xe9, 0xd0, 0x8e, 0x64],
);
pub const IID_INDEPENDENT_FLIP_FRAME_PRESENT_STATISTICS: GUID = guid(
    0x8c93be27,
    0xad94,
    0x4da0,
    [0x8f, 0xd4, 0x24, 0x13, 0x13, 0x2d, 0x12, 0x4e],
);
pub const IID_DXGI_OUTPUT6: GUID = guid(
    0x068346e8,
    0xaaec,
    0x4b84,
    [0xad, 0xd7, 0x13, 0x7f, 0x51, 0x3f, 0x77, 0xa1],
);
pub const IID_DCOMPOSITION_DEVICE: GUID = guid(
    0xc37ea93a,
    0xe7aa,
    0x450d,
    [0xb1, 0x6f, 0x97, 0x46, 0xcb, 0x04, 0x07, 0xf3],
);
pub const IID_D3D11_FENCE: GUID = guid(
    0xaffde9d1,
    0x1df7,
    0x4bb7,
    [0x8a, 0x34, 0x0f, 0x46, 0x25, 0x1d, 0xab, 0x80],
);

pub type CreatePresentationFactoryFn =
    unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
pub type DCompositionCreateSurfaceHandleFn =
    unsafe extern "system" fn(u32, *const c_void, *mut *mut c_void) -> HRESULT;
pub type DCompositionCreateDeviceFn =
    unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
type QueryInterruptTimeFn = unsafe extern "system" fn(*mut u64) -> i32;

pub struct CompositionSwapchainApi {
    pub create_presentation_factory: CreatePresentationFactoryFn,
    pub create_surface_handle: DCompositionCreateSurfaceHandleFn,
    pub create_dcomposition_device: DCompositionCreateDeviceFn,
}

pub fn load_composition_swapchain() -> Option<CompositionSwapchainApi> {
    let dcomp = Module::load("dcomp.dll")?;
    Some(CompositionSwapchainApi {
        create_presentation_factory: resolve(dcomp.proc(b"CreatePresentationFactory\0")?),
        create_surface_handle: resolve(dcomp.proc(b"DCompositionCreateSurfaceHandle\0")?),
        create_dcomposition_device: resolve(dcomp.proc(b"DCompositionCreateDevice\0")?),
    })
}

pub fn interrupt_time() -> u64 {
    let Some(kernelbase) = Module::load("kernelbase.dll") else {
        return 0;
    };
    for name in [
        b"QueryInterruptTimePrecise\0".as_slice(),
        b"QueryInterruptTime\0".as_slice(),
    ] {
        if let Some(address) = kernelbase.proc(name) {
            let query: QueryInterruptTimeFn = resolve(address);
            let mut value = 0;
            if unsafe { query(&raw mut value) } != 0 {
                return value;
            }
        }
    }
    0
}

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
pub struct PresentationTransform {
    pub m11: f32,
    pub m12: f32,
    pub m21: f32,
    pub m22: f32,
    pub m31: f32,
    pub m32: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SystemInterruptTime {
    pub value: u64,
}

pub struct OwnedHandle(pub *mut c_void);

impl OwnedHandle {
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CloseHandle(self.0) };
        }
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
}

type WndProc = unsafe extern "system" fn(*mut c_void, u32, usize, isize) -> isize;

#[repr(C)]
struct WndClassW {
    style: u32,
    wnd_proc: WndProc,
    cls_extra: i32,
    wnd_extra: i32,
    instance: *mut c_void,
    icon: *mut c_void,
    cursor: *mut c_void,
    background: *mut c_void,
    menu_name: *const u16,
    class_name: *const u16,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(class: *const WndClassW) -> u16;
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
    fn DefWindowProcW(window: *mut c_void, message: u32, wparam: usize, lparam: isize) -> isize;
    fn SetWindowPos(
        window: *mut c_void,
        insert_after: *mut c_void,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> i32;
    fn ShowWindow(window: *mut c_void, command: i32) -> i32;
}

unsafe extern "system" fn composition_test_wndproc(
    window: *mut c_void,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

const CLASS_NAME: &[u16] = &[
    b'K' as u16,
    b'i' as u16,
    b'k' as u16,
    b'i' as u16,
    b'z' as u16,
    b'a' as u16,
    b'k' as u16,
    b'e' as u16,
    b'C' as u16,
    b'o' as u16,
    b'm' as u16,
    b'p' as u16,
    b'S' as u16,
    b'w' as u16,
    b'a' as u16,
    b'p' as u16,
    0,
];
static CLASS_ATOM: OnceLock<u16> = OnceLock::new();

fn register_class() -> u16 {
    *CLASS_ATOM.get_or_init(|| {
        let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
        let class = WndClassW {
            style: 0,
            wnd_proc: composition_test_wndproc,
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: std::ptr::null_mut(),
            cursor: std::ptr::null_mut(),
            background: std::ptr::null_mut(),
            menu_name: std::ptr::null(),
            class_name: CLASS_NAME.as_ptr(),
        };
        unsafe { RegisterClassW(&raw const class) }
    })
}

pub struct VisibleWindow(*mut c_void);

impl VisibleWindow {
    pub fn create(width: i32, height: i32) -> Option<Self> {
        if register_class() == 0 {
            return None;
        }
        const WS_EX_TOPMOST: u32 = 0x8;
        const WS_EX_TOOLWINDOW: u32 = 0x80;
        const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
        const WS_POPUP: u32 = 0x8000_0000;
        const WS_VISIBLE: u32 = 0x1000_0000;
        const WS_DISABLED: u32 = 0x0800_0000;
        const SW_SHOWNA: i32 = 8;
        const SWP_NOMOVE: u32 = 0x2;
        const SWP_NOSIZE: u32 = 0x1;
        const SWP_NOACTIVATE: u32 = 0x10;
        let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
        let window = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                CLASS_NAME.as_ptr(),
                CLASS_NAME.as_ptr(),
                WS_POPUP | WS_VISIBLE | WS_DISABLED,
                24,
                24,
                width,
                height,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null_mut(),
            )
        };
        if window.is_null() {
            return None;
        }
        unsafe {
            SetWindowPos(
                window,
                (-1isize) as *mut c_void,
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

    pub fn hwnd(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for VisibleWindow {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { DestroyWindow(self.0) };
        }
    }
}

pub struct CompositionTree {
    pub device: Com<c_void>,
    pub target: Com<c_void>,
    pub visual: Com<c_void>,
    pub surface: Com<c_void>,
    pub window: VisibleWindow,
}

impl CompositionTree {
    pub fn create(
        api: &CompositionSwapchainApi,
        dxgi_device: *mut c_void,
        surface_handle: *mut c_void,
        width: i32,
        height: i32,
    ) -> Option<Self> {
        unsafe {
            let window = VisibleWindow::create(width, height)?;
            let mut device = Com::null();
            let hr = (api.create_dcomposition_device)(
                dxgi_device,
                &IID_DCOMPOSITION_DEVICE,
                device.as_mut_ptr(),
            );
            if hr < 0 || device.is_null() {
                return None;
            }

            type CreateTarget = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                i32,
                *mut *mut c_void,
            ) -> HRESULT;
            type CreateObject = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT;
            type CreateSurfaceFromHandle =
                unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> HRESULT;
            type ObjectResult = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;
            type NoArgResult = unsafe extern "system" fn(*mut c_void) -> HRESULT;

            let create_target: CreateTarget = vtable(device.0, 6);
            let mut target = Com::null();
            let hr = create_target(device.0, window.hwnd(), 1, target.as_mut_ptr());
            if hr < 0 || target.is_null() {
                return None;
            }

            let create_visual: CreateObject = vtable(device.0, 7);
            let mut visual = Com::null();
            let hr = create_visual(device.0, visual.as_mut_ptr());
            if hr < 0 || visual.is_null() {
                return None;
            }

            let create_surface: CreateSurfaceFromHandle = vtable(device.0, 10);
            let mut surface = Com::null();
            let hr = create_surface(device.0, surface_handle, surface.as_mut_ptr());
            if hr < 0 || surface.is_null() {
                return None;
            }

            let set_content: ObjectResult = vtable(visual.0, 15);
            if set_content(visual.0, surface.0) < 0 {
                return None;
            }
            let set_root: ObjectResult = vtable(target.0, 3);
            if set_root(target.0, visual.0) < 0 {
                return None;
            }
            let commit: NoArgResult = vtable(device.0, 3);
            if commit(device.0) < 0 {
                return None;
            }

            Some(Self {
                device,
                target,
                visual,
                surface,
                window,
            })
        }
    }
}

impl Drop for CompositionTree {
    fn drop(&mut self) {
        unsafe {
            if !self.target.is_null() {
                type ObjectResult = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;
                let set_root: ObjectResult = vtable(self.target.0, 3);
                set_root(self.target.0, std::ptr::null_mut());
            }
            if !self.device.is_null() {
                type NoArgResult = unsafe extern "system" fn(*mut c_void) -> HRESULT;
                let commit: NoArgResult = vtable(self.device.0, 3);
                commit(self.device.0);
            }
        }
    }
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

pub type IntResult = unsafe extern "system" fn(*mut c_void) -> HRESULT;
pub type VoidIntResult = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT;
pub type HandleIntResult = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;
pub type BoolReturn = unsafe extern "system" fn(*mut c_void) -> u8;
pub type U64Return = unsafe extern "system" fn(*mut c_void) -> u64;
pub type I32Return = unsafe extern "system" fn(*mut c_void) -> i32;
pub type UsizeReturn = unsafe extern "system" fn(*mut c_void) -> usize;
pub type LuidReturn = unsafe extern "system" fn(*mut c_void) -> LUID;
pub type InterruptTimeReturn = unsafe extern "system" fn(*mut c_void) -> SystemInterruptTime;
