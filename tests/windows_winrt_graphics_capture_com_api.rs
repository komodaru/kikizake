#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::System::WinRT::Graphics::Capture::*;
use windows_core::{implement, ComObject, Interface};

#[implement(IGraphicsCaptureItemInterop)]
#[derive(Default)]
struct CaptureFactoryMock {
    invocations: AtomicUsize,
}

impl CaptureFactoryMock_Impl {
    fn note(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }

    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.note();
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IGraphicsCaptureItemInterop_Impl for CaptureFactoryMock_Impl {
    fn CreateForWindow(
        &self,
        window: windows::Win32::Foundation::HWND,
        riid: *const windows_core::GUID,
        result: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn CreateForMonitor(
        &self,
        monitor: windows::Win32::Graphics::Gdi::HMONITOR,
        riid: *const windows_core::GUID,
        result: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

type QueryInterface = unsafe extern "system" fn(
    *mut core::ffi::c_void,
    *const windows_core::GUID,
    *mut *mut core::ffi::c_void,
) -> windows_core::HRESULT;
type AddRefRelease = unsafe extern "system" fn(*mut core::ffi::c_void) -> u32;
type GetHandle<T> =
    unsafe extern "system" fn(*mut core::ffi::c_void, *mut T) -> windows_core::HRESULT;

#[repr(C)]
struct WindowGraphicsCaptureItemInteropVtable {
    query_interface: QueryInterface,
    add_ref: AddRefRelease,
    release: AddRefRelease,
    get_window: GetHandle<windows::Win32::Foundation::HWND>,
}

#[repr(C)]
struct MonitorGraphicsCaptureItemInteropVtable {
    query_interface: QueryInterface,
    add_ref: AddRefRelease,
    release: AddRefRelease,
    get_monitor: GetHandle<windows::Win32::Graphics::Gdi::HMONITOR>,
}

#[repr(C)]
struct ManualCaptureItem<T> {
    vtable: *const T,
    invocations: usize,
}

unsafe extern "system" fn query_interface(
    _this: *mut core::ffi::c_void,
    _riid: *const windows_core::GUID,
    output: *mut *mut core::ffi::c_void,
) -> windows_core::HRESULT {
    unsafe {
        *output = ptr::null_mut();
    }
    windows_core::HRESULT(-2147467262)
}

unsafe extern "system" fn add_ref(_this: *mut core::ffi::c_void) -> u32 {
    1
}

unsafe extern "system" fn release(_this: *mut core::ffi::c_void) -> u32 {
    1
}

unsafe extern "system" fn window_graphics_capture_item_interop_get_window(
    this: *mut core::ffi::c_void,
    _window: *mut windows::Win32::Foundation::HWND,
) -> windows_core::HRESULT {
    unsafe {
        (*(this as *mut ManualCaptureItem<WindowGraphicsCaptureItemInteropVtable>)).invocations +=
            1;
    }
    windows_core::HRESULT(-2147467263)
}

unsafe extern "system" fn monitor_graphics_capture_item_interop_get_monitor(
    this: *mut core::ffi::c_void,
    _monitor: *mut windows::Win32::Graphics::Gdi::HMONITOR,
) -> windows_core::HRESULT {
    unsafe {
        (*(this as *mut ManualCaptureItem<MonitorGraphicsCaptureItemInteropVtable>)).invocations +=
            1;
    }
    windows_core::HRESULT(-2147467263)
}

static WINDOW_VTABLE: WindowGraphicsCaptureItemInteropVtable =
    WindowGraphicsCaptureItemInteropVtable {
        query_interface,
        add_ref,
        release,
        get_window: window_graphics_capture_item_interop_get_window,
    };
static MONITOR_VTABLE: MonitorGraphicsCaptureItemInteropVtable =
    MonitorGraphicsCaptureItemInteropVtable {
        query_interface,
        add_ref,
        release,
        get_monitor: monitor_graphics_capture_item_interop_get_monitor,
    };

#[test]
fn graphics_capture_vtables_dispatch_all_methods() {
    let object = ComObject::new(CaptureFactoryMock::default());
    unsafe {
        let interface = object.as_interface::<IGraphicsCaptureItemInterop>();
        let mut result = ptr::null_mut();
        let _ = (interface.vtable().CreateForWindow)(
            interface.as_raw(),
            windows::Win32::Foundation::HWND(ptr::null_mut()),
            &windows_core::IUnknown::IID,
            &mut result,
        );
        let _ = (interface.vtable().CreateForMonitor)(
            interface.as_raw(),
            windows::Win32::Graphics::Gdi::HMONITOR(ptr::null_mut()),
            &windows_core::IUnknown::IID,
            &mut result,
        );

        let mut window_item = ManualCaptureItem {
            vtable: &WINDOW_VTABLE,
            invocations: 0,
        };
        let raw = &mut window_item as *mut _ as *mut core::ffi::c_void;
        let mut window = windows::Win32::Foundation::HWND(ptr::null_mut());
        let _ = ((*window_item.vtable).get_window)(raw, &mut window);

        let mut monitor_item = ManualCaptureItem {
            vtable: &MONITOR_VTABLE,
            invocations: 0,
        };
        let raw = &mut monitor_item as *mut _ as *mut core::ffi::c_void;
        let mut monitor = windows::Win32::Graphics::Gdi::HMONITOR(ptr::null_mut());
        let _ = ((*monitor_item.vtable).get_monitor)(raw, &mut monitor);

        assert_eq!(window_item.invocations, 1);
        assert_eq!(monitor_item.invocations, 1);
    }
    assert_eq!(object.invocations.load(Ordering::Relaxed), 2);
}
