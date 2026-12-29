#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Security::ConfigurationSnapin::*;
use windows_core::{implement, ComObject, Interface};

#[implement(ISceSvcAttachmentData, ISceSvcAttachmentPersistInfo)]
#[derive(Default)]
struct ConfigurationSnapinMock {
    invocations: AtomicUsize,
}

impl ConfigurationSnapinMock_Impl {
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

impl ISceSvcAttachmentData_Impl for ConfigurationSnapinMock_Impl {
    fn GetData(
        &self,
        scesvchandle: *mut core::ffi::c_void,
        scetype: SCESVC_INFO_TYPE,
        ppvdata: *mut *mut core::ffi::c_void,
        psceenumhandle: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn Initialize(
        &self,
        lpservicename: *mut i8,
        lptemplatename: *mut i8,
        lpscesvcpersistinfo: windows_core::Ref<'_, ISceSvcAttachmentPersistInfo>,
        pscesvchandle: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn FreeBuffer(&self, pvdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn CloseHandle(&self, scesvchandle: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISceSvcAttachmentPersistInfo_Impl for ConfigurationSnapinMock_Impl {
    fn Save(
        &self,
        lptemplatename: *mut i8,
        scesvchandle: *mut *mut core::ffi::c_void,
        ppvdata: *mut *mut core::ffi::c_void,
        pboverwriteall: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn IsDirty(&self, lptemplatename: *mut i8) -> windows_core::HRESULT {
        self.note();
        windows_core::HRESULT(-2147467263)
    }

    fn FreeBuffer(&self, pvdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn configuration_snapin_vtables_dispatch_all_methods() {
    let object = ComObject::new(ConfigurationSnapinMock::default());
    unsafe {
        {
            let interface = object.as_interface::<ISceSvcAttachmentData>();
            let mut data = ptr::null_mut();
            let mut enum_handle = 0;
            let _ = (interface.vtable().GetData)(
                interface.as_raw(),
                ptr::null_mut(),
                SCESVC_INFO_TYPE(0),
                &mut data,
                &mut enum_handle,
            );
            let mut service_handle = ptr::null_mut();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                &mut service_handle,
            );
            let _ = (interface.vtable().FreeBuffer)(interface.as_raw(), ptr::null_mut());
            let _ = (interface.vtable().CloseHandle)(interface.as_raw(), ptr::null_mut());
        }
        {
            let interface = object.as_interface::<ISceSvcAttachmentPersistInfo>();
            let mut service_handle = ptr::null_mut();
            let mut data = ptr::null_mut();
            let mut overwrite = windows_core::BOOL(0);
            let _ = (interface.vtable().Save)(
                interface.as_raw(),
                ptr::null_mut(),
                &mut service_handle,
                &mut data,
                &mut overwrite,
            );
            let _ = (interface.vtable().IsDirty)(interface.as_raw(), ptr::null_mut());
            let _ = (interface.vtable().FreeBuffer)(interface.as_raw(), ptr::null_mut());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        7,
        "every configuration-snapin catalog method vtable slot was dispatched"
    );
}
