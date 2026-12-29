#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::System::WinRT::AllJoyn::*;
use windows_core::{implement, ComObject, Interface};

#[implement(
    IWindowsDevicesAllJoynBusAttachmentFactoryInterop,
    IWindowsDevicesAllJoynBusAttachmentInterop,
    IWindowsDevicesAllJoynBusObjectFactoryInterop,
    IWindowsDevicesAllJoynBusObjectInterop
)]
#[derive(Default)]
struct AllJoynMock {
    invocations: AtomicUsize,
}

impl AllJoynMock_Impl {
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

impl IWindowsDevicesAllJoynBusAttachmentFactoryInterop_Impl for AllJoynMock_Impl {
    fn CreateFromWin32Handle(
        &self,
        win32handle: u64,
        enableaboutdata: u8,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWindowsDevicesAllJoynBusAttachmentInterop_Impl for AllJoynMock_Impl {
    fn Win32Handle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IWindowsDevicesAllJoynBusObjectFactoryInterop_Impl for AllJoynMock_Impl {
    fn CreateFromWin32Handle(
        &self,
        win32handle: u64,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWindowsDevicesAllJoynBusObjectInterop_Impl for AllJoynMock_Impl {
    fn AddPropertyGetHandler(
        &self,
        context: *const core::ffi::c_void,
        interfacename: &windows_core::HSTRING,
        callback: isize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn AddPropertySetHandler(
        &self,
        context: *const core::ffi::c_void,
        interfacename: &windows_core::HSTRING,
        callback: isize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn Win32Handle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

#[test]
fn winrt_alljoyn_vtables_dispatch_all_methods() {
    let object = ComObject::new(AllJoynMock::default());
    unsafe {
        {
            let interface =
                object.as_interface::<IWindowsDevicesAllJoynBusAttachmentFactoryInterop>();
            let mut output = ptr::null_mut();
            let _ = (interface.vtable().CreateFromWin32Handle)(
                interface.as_raw(),
                0,
                0,
                &windows_core::IUnknown::IID,
                &mut output,
            );
        }
        {
            let interface = object.as_interface::<IWindowsDevicesAllJoynBusAttachmentInterop>();
            let mut handle = 0;
            let _ = (interface.vtable().Win32Handle)(interface.as_raw(), &mut handle);
        }
        {
            let interface = object.as_interface::<IWindowsDevicesAllJoynBusObjectFactoryInterop>();
            let mut output = ptr::null_mut();
            let _ = (interface.vtable().CreateFromWin32Handle)(
                interface.as_raw(),
                0,
                &windows_core::IUnknown::IID,
                &mut output,
            );
        }
        {
            let interface = object.as_interface::<IWindowsDevicesAllJoynBusObjectInterop>();
            for handler in [
                interface.vtable().AddPropertyGetHandler,
                interface.vtable().AddPropertySetHandler,
            ] {
                let _ = handler(interface.as_raw(), ptr::null(), ptr::null_mut(), 0);
            }
            let mut handle = 0;
            let _ = (interface.vtable().Win32Handle)(interface.as_raw(), &mut handle);
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        6,
        "every WinRT AllJoyn catalog method vtable slot was dispatched"
    );
}
