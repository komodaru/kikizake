#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Devices::DeviceAccess::*;
use windows_core::{implement, ComObject, Interface};

#[implement(
    ICreateDeviceAccessAsync,
    IDeviceIoControl,
    IDeviceRequestCompletionCallback
)]
#[derive(Default)]
struct DeviceAccessMock {
    invocations: AtomicUsize,
}

impl DeviceAccessMock_Impl {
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

impl ICreateDeviceAccessAsync_Impl for DeviceAccessMock_Impl {
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Wait(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResult(
        &self,
        riid: *const windows_core::GUID,
        deviceaccess: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDeviceIoControl_Impl for DeviceAccessMock_Impl {
    fn DeviceIoControlSync(
        &self,
        iocontrolcode: u32,
        inputbuffer: *const u8,
        inputbuffersize: u32,
        outputbuffer: *mut u8,
        outputbuffersize: u32,
        bytesreturned: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn DeviceIoControlAsync(
        &self,
        iocontrolcode: u32,
        inputbuffer: *const u8,
        inputbuffersize: u32,
        outputbuffer: *mut u8,
        outputbuffersize: u32,
        requestcompletioncallback: windows_core::Ref<'_, IDeviceRequestCompletionCallback>,
        cancelcontext: *mut usize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn CancelOperation(&self, cancelcontext: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDeviceRequestCompletionCallback_Impl for DeviceAccessMock_Impl {
    fn Invoke(
        &self,
        requestresult: windows_core::HRESULT,
        bytesreturned: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn device_access_factory_accepts_an_invalid_interface_path() {
    let path = wide("__kikizake_nonexistent_device_access_interface__");
    unsafe {
        let _ = CreateDeviceAccessInstance(windows_core::PCWSTR(path.as_ptr()), 0);
    }
}

#[test]
fn device_access_vtables_dispatch_all_methods() {
    let object = ComObject::new(DeviceAccessMock::default());
    unsafe {
        {
            let interface = object.as_interface::<ICreateDeviceAccessAsync>();
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Wait)(interface.as_raw(), 0);
            let _ = (interface.vtable().Close)(interface.as_raw());
            let mut result = ptr::null_mut();
            let _ = (interface.vtable().GetResult)(
                interface.as_raw(),
                &windows_core::IUnknown::IID,
                &mut result,
            );
        }
        {
            let interface = object.as_interface::<IDeviceIoControl>();
            let mut returned = 0;
            let _ = (interface.vtable().DeviceIoControlSync)(
                interface.as_raw(),
                0,
                ptr::null(),
                0,
                ptr::null_mut(),
                0,
                &mut returned,
            );
            let mut cancel_context = 0usize;
            let _ = (interface.vtable().DeviceIoControlAsync)(
                interface.as_raw(),
                0,
                ptr::null(),
                0,
                ptr::null_mut(),
                0,
                ptr::null_mut(),
                &mut cancel_context,
            );
            let _ = (interface.vtable().CancelOperation)(interface.as_raw(), 0);
        }
        {
            let interface = object.as_interface::<IDeviceRequestCompletionCallback>();
            let _ = (interface.vtable().Invoke)(interface.as_raw(), windows_core::HRESULT(0), 0);
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        8,
        "every device-access COM catalog method vtable slot was dispatched"
    );
}
