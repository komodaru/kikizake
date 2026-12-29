#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::System::RemoteAssistance::*;
use windows::Win32::System::ServerBackup::*;
use windows_core::{implement, ComObject, Interface};

#[implement(
    IRendezvousApplication,
    IRendezvousSession,
    IWsbApplicationAsync,
    IWsbApplicationBackupSupport,
    IWsbApplicationRestoreSupport
)]
#[derive(Default)]
struct RemoteBackupMock {
    invocations: AtomicUsize,
}

impl RemoteBackupMock_Impl {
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

impl IRendezvousApplication_Impl for RemoteBackupMock_Impl {
    fn SetRendezvousSession(
        &self,
        prendezvoussession: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRendezvousSession_Impl for RemoteBackupMock_Impl {
    fn State(&self) -> windows_core::Result<RENDEZVOUS_SESSION_STATE> {
        self.not_implemented()
    }
    fn RemoteUser(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Flags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SendContextData(&self, bstrdata: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Terminate(
        &self,
        hr: windows_core::HRESULT,
        bstrappdata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWsbApplicationAsync_Impl for RemoteBackupMock_Impl {
    fn QueryStatus(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn Abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWsbApplicationBackupSupport_Impl for RemoteBackupMock_Impl {
    fn CheckConsistency(
        &self,
        wszwritermetadata: &windows_core::PCWSTR,
        wszcomponentname: &windows_core::PCWSTR,
        wszcomponentlogicalpath: &windows_core::PCWSTR,
        cvolumes: u32,
        rgwszsourcevolumepath: *const windows_core::PCWSTR,
        rgwszsnapshotvolumepath: *const windows_core::PCWSTR,
    ) -> windows_core::Result<IWsbApplicationAsync> {
        self.not_implemented()
    }
}

impl IWsbApplicationRestoreSupport_Impl for RemoteBackupMock_Impl {
    fn PreRestore(
        &self,
        wszwritermetadata: &windows_core::PCWSTR,
        wszcomponentname: &windows_core::PCWSTR,
        wszcomponentlogicalpath: &windows_core::PCWSTR,
        bnorollforward: bool,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostRestore(
        &self,
        wszwritermetadata: &windows_core::PCWSTR,
        wszcomponentname: &windows_core::PCWSTR,
        wszcomponentlogicalpath: &windows_core::PCWSTR,
        bnorollforward: bool,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OrderComponents(
        &self,
        ccomponents: u32,
        rgcomponentname: *const windows_core::PCWSTR,
        rgcomponentlogicalpaths: *const windows_core::PCWSTR,
        prgcomponentname: *mut *mut windows_core::PWSTR,
        prgcomponentlogicalpath: *mut *mut windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRollForwardSupported(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
}

#[test]
fn remote_assistance_and_server_backup_vtables_dispatch_all_methods() {
    let object = ComObject::new(RemoteBackupMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IRendezvousApplication>();
            let _ = (interface.vtable().SetRendezvousSession)(interface.as_raw(), ptr::null_mut());
        }
        {
            let interface = object.as_interface::<IRendezvousSession>();
            let mut state = RENDEZVOUS_SESSION_STATE::default();
            let _ = (interface.vtable().State)(interface.as_raw(), &mut state);
            let mut user = ptr::null_mut();
            let _ = (interface.vtable().RemoteUser)(interface.as_raw(), &mut user);
            let mut flags = 0;
            let _ = (interface.vtable().Flags)(interface.as_raw(), &mut flags);
            let _ = (interface.vtable().SendContextData)(interface.as_raw(), ptr::null_mut());
            let _ = (interface.vtable().Terminate)(
                interface.as_raw(),
                windows_core::HRESULT(0),
                ptr::null_mut(),
            );
        }
        {
            let interface = object.as_interface::<IWsbApplicationAsync>();
            let mut status = windows_core::HRESULT(0);
            let _ = (interface.vtable().QueryStatus)(interface.as_raw(), &mut status);
            let _ = (interface.vtable().Abort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWsbApplicationBackupSupport>();
            let mut async_object = ptr::null_mut();
            let _ = (interface.vtable().CheckConsistency)(
                interface.as_raw(),
                windows_core::PCWSTR::null(),
                windows_core::PCWSTR::null(),
                windows_core::PCWSTR::null(),
                0,
                ptr::null(),
                ptr::null(),
                &mut async_object,
            );
        }
        {
            let interface = object.as_interface::<IWsbApplicationRestoreSupport>();
            for restore in [
                interface.vtable().PreRestore,
                interface.vtable().PostRestore,
            ] {
                let _ = restore(
                    interface.as_raw(),
                    windows_core::PCWSTR::null(),
                    windows_core::PCWSTR::null(),
                    windows_core::PCWSTR::null(),
                    false,
                );
            }
            let mut names = ptr::null_mut();
            let mut paths = ptr::null_mut();
            let _ = (interface.vtable().OrderComponents)(
                interface.as_raw(),
                0,
                ptr::null(),
                ptr::null(),
                &mut names,
                &mut paths,
            );
            let mut supported = 0;
            let _ = (interface.vtable().IsRollForwardSupported)(interface.as_raw(), &mut supported);
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        13,
        "every remote-assistance and server-backup catalog method vtable slot was dispatched"
    );
}
