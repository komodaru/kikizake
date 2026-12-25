//! Shared Win32 GDI native-test support.

#![cfg(windows)]
#![allow(dead_code)]

use std::path::PathBuf;
use std::ptr;
use winapi::ctypes::c_void;
use winapi::shared::minwindef::{HINSTANCE, LPARAM, UINT, WPARAM};
use winapi::shared::windef::{HBITMAP, HDC, HGDIOBJ, HWND, RECT};
use winapi::um::wingdi::{
    CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, SelectObject,
};
use winapi::um::winuser::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowRect, RegisterClassW, SW_SHOWNA,
    ShowWindow, WNDCLASSW, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

pub fn ansi(text: &str) -> Vec<u8> {
    text.bytes().chain(Some(0)).collect()
}

pub struct Module(*mut c_void);

impl Module {
    pub fn load(name: &str) -> Option<Self> {
        let wide_name = wide(name);
        let module = unsafe { LoadLibraryW(wide_name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    pub fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

pub fn resolve<T: Copy>(address: *mut c_void) -> T {
    assert_eq!(std::mem::size_of::<T>(), std::mem::size_of_val(&address));
    unsafe { std::mem::transmute_copy(&address) }
}

pub fn temp_file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("kikizake-gdi-{}-{name}", std::process::id()))
}

pub unsafe fn delete_object(object: HGDIOBJ) {
    if !object.is_null() {
        unsafe { DeleteObject(object) };
    }
}

unsafe extern "system" fn test_wndproc(
    window: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> isize {
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

pub struct TestWindow(pub HWND);

impl TestWindow {
    pub fn create(width: i32, height: i32) -> Option<Self> {
        let class_name = wide("KikizakeGdiTestWindow");
        let window_name = wide("KikizakeGdiTestWindow");
        let instance = unsafe { GetModuleHandleW(ptr::null()) };
        let class = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(test_wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: ptr::null_mut(),
            hCursor: ptr::null_mut(),
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        unsafe { RegisterClassW(&raw const class) };
        let window = unsafe {
            CreateWindowExW(
                0,
                class_name.as_ptr(),
                window_name.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                80,
                80,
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
        unsafe { ShowWindow(window, SW_SHOWNA) };
        Some(Self(window))
    }

    pub fn hwnd(&self) -> HWND {
        self.0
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
            unsafe { DestroyWindow(self.0) };
        }
    }
}

pub struct MemoryDc {
    pub dc: HDC,
    bitmap: HBITMAP,
    old_bitmap: HGDIOBJ,
}

impl MemoryDc {
    pub fn new(width: i32, height: i32) -> Option<Self> {
        let dc = unsafe { CreateCompatibleDC(ptr::null_mut()) };
        if dc.is_null() {
            return None;
        }
        let bitmap = unsafe { CreateCompatibleBitmap(dc, width, height) };
        if bitmap.is_null() {
            unsafe { DeleteDC(dc) };
            return None;
        }
        let old_bitmap = unsafe { SelectObject(dc, bitmap.cast()) };
        if old_bitmap.is_null() {
            unsafe {
                DeleteObject(bitmap.cast());
                DeleteDC(dc);
            }
            return None;
        }
        Some(Self {
            dc,
            bitmap,
            old_bitmap,
        })
    }
}

impl Drop for MemoryDc {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old_bitmap);
            DeleteObject(self.bitmap.cast());
            DeleteDC(self.dc);
        }
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
}
