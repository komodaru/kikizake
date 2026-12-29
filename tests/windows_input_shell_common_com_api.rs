#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::UI::Input::Radial::*;
use windows::Win32::UI::Shell::Common::*;
use windows_core::{implement, ComObject, Interface};

#[implement(
    IRadialControllerConfigurationInterop,
    IRadialControllerIndependentInputSourceInterop,
    IRadialControllerInterop,
    IObjectArray,
    IObjectCollection
)]
#[derive(Default)]
struct InputShellMock {
    invocations: AtomicUsize,
}

impl InputShellMock_Impl {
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

impl IRadialControllerConfigurationInterop_Impl for InputShellMock_Impl {
    fn GetForWindow(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRadialControllerIndependentInputSourceInterop_Impl for InputShellMock_Impl {
    fn CreateForWindow(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRadialControllerInterop_Impl for InputShellMock_Impl {
    fn CreateForWindow(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectArray_Impl for InputShellMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }

    fn GetAt(
        &self,
        uiindex: u32,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectCollection_Impl for InputShellMock_Impl {
    fn AddObject(
        &self,
        punk: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn AddFromArray(
        &self,
        poasource: windows_core::Ref<'_, IObjectArray>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn RemoveObjectAt(&self, uiindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn radial_input_and_shell_object_collection_vtables_dispatch_all_methods() {
    let object = ComObject::new(InputShellMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IRadialControllerConfigurationInterop>();
            let mut output = ptr::null_mut();
            let _ = (interface.vtable().GetForWindow)(
                interface.as_raw(),
                windows::Win32::Foundation::HWND(ptr::null_mut()),
                &windows_core::IUnknown::IID,
                &mut output,
            );
        }
        {
            let interface = object.as_interface::<IRadialControllerIndependentInputSourceInterop>();
            let mut output = ptr::null_mut();
            let _ = (interface.vtable().CreateForWindow)(
                interface.as_raw(),
                windows::Win32::Foundation::HWND(ptr::null_mut()),
                &windows_core::IUnknown::IID,
                &mut output,
            );
        }
        {
            let interface = object.as_interface::<IRadialControllerInterop>();
            let mut output = ptr::null_mut();
            let _ = (interface.vtable().CreateForWindow)(
                interface.as_raw(),
                windows::Win32::Foundation::HWND(ptr::null_mut()),
                &windows_core::IUnknown::IID,
                &mut output,
            );
        }
        {
            let interface = object.as_interface::<IObjectArray>();
            let mut count = 0;
            let _ = (interface.vtable().GetCount)(interface.as_raw(), &mut count);
            let mut item = ptr::null_mut();
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                0,
                &windows_core::IUnknown::IID,
                &mut item,
            );
        }
        {
            let interface = object.as_interface::<IObjectCollection>();
            let _ = (interface.vtable().AddObject)(interface.as_raw(), ptr::null_mut());
            let _ = (interface.vtable().AddFromArray)(interface.as_raw(), ptr::null_mut());
            let _ = (interface.vtable().RemoveObjectAt)(interface.as_raw(), 0);
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        9,
        "every radial-input and shell-common catalog method vtable slot was dispatched"
    );
}
