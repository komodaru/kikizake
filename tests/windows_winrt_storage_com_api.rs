#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::System::WinRT::Storage::*;
use windows_core::{implement, ComObject, Interface};

#[implement(
    IOplockBreakingHandler,
    IRandomAccessStreamFileAccessMode,
    IStorageFolderHandleAccess,
    IStorageItemHandleAccess,
    IUnbufferedFileHandleOplockCallback,
    IUnbufferedFileHandleProvider
)]
#[derive(Default)]
struct WinrtStorageMock {
    invocations: AtomicUsize,
}

impl WinrtStorageMock_Impl {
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

impl IOplockBreakingHandler_Impl for WinrtStorageMock_Impl {
    fn OplockBreaking(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRandomAccessStreamFileAccessMode_Impl for WinrtStorageMock_Impl {
    fn GetMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IStorageFolderHandleAccess_Impl for WinrtStorageMock_Impl {
    fn Create(
        &self,
        filename: &windows_core::PCWSTR,
        creationoptions: HANDLE_CREATION_OPTIONS,
        accessoptions: HANDLE_ACCESS_OPTIONS,
        sharingoptions: HANDLE_SHARING_OPTIONS,
        options: HANDLE_OPTIONS,
        oplockbreakinghandler: windows_core::Ref<'_, IOplockBreakingHandler>,
    ) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
}

impl IStorageItemHandleAccess_Impl for WinrtStorageMock_Impl {
    fn Create(
        &self,
        accessoptions: HANDLE_ACCESS_OPTIONS,
        sharingoptions: HANDLE_SHARING_OPTIONS,
        options: HANDLE_OPTIONS,
        oplockbreakinghandler: windows_core::Ref<'_, IOplockBreakingHandler>,
    ) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
}

impl IUnbufferedFileHandleOplockCallback_Impl for WinrtStorageMock_Impl {
    fn OnBrokenCallback(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUnbufferedFileHandleProvider_Impl for WinrtStorageMock_Impl {
    fn OpenUnbufferedFileHandle(
        &self,
        oplockbreakcallback: windows_core::Ref<'_, IUnbufferedFileHandleOplockCallback>,
    ) -> windows_core::Result<usize> {
        self.not_implemented()
    }

    fn CloseUnbufferedFileHandle(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn winrt_storage_vtables_dispatch_all_methods() {
    let object = ComObject::new(WinrtStorageMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IOplockBreakingHandler>();
            let _ = (interface.vtable().OplockBreaking)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRandomAccessStreamFileAccessMode>();
            let mut mode = 0;
            let _ = (interface.vtable().GetMode)(interface.as_raw(), &mut mode);
        }
        {
            let interface = object.as_interface::<IStorageFolderHandleAccess>();
            let mut handle = windows::Win32::Foundation::HANDLE(ptr::null_mut());
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                windows_core::PCWSTR::null(),
                HANDLE_CREATION_OPTIONS(0),
                HANDLE_ACCESS_OPTIONS(0),
                HANDLE_SHARING_OPTIONS(0),
                HANDLE_OPTIONS(0),
                ptr::null_mut(),
                &mut handle,
            );
        }
        {
            let interface = object.as_interface::<IStorageItemHandleAccess>();
            let mut handle = windows::Win32::Foundation::HANDLE(ptr::null_mut());
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                HANDLE_ACCESS_OPTIONS(0),
                HANDLE_SHARING_OPTIONS(0),
                HANDLE_OPTIONS(0),
                ptr::null_mut(),
                &mut handle,
            );
        }
        {
            let interface = object.as_interface::<IUnbufferedFileHandleOplockCallback>();
            let _ = (interface.vtable().OnBrokenCallback)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUnbufferedFileHandleProvider>();
            let mut handle = 0usize;
            let _ = (interface.vtable().OpenUnbufferedFileHandle)(
                interface.as_raw(),
                ptr::null_mut(),
                &mut handle,
            );
            let _ = (interface.vtable().CloseUnbufferedFileHandle)(interface.as_raw());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        7,
        "every WinRT storage catalog method vtable slot was dispatched"
    );
}
