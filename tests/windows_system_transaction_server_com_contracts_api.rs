#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::TransactionServer::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    ICatalog,
    IDispatch,
    IComponentUtil,
    IPackageUtil,
    IRemoteComponentUtil,
    IRoleAssociationUtil
)]
#[derive(Default)]
struct TransactionServerContractMock {
    invocations: AtomicUsize,
}

impl TransactionServerContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(TransactionServerContractMock_Impl);

impl ICatalog_Impl for TransactionServerContractMock_Impl {
    fn GetCollection(
        &self,
        bstrcollname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Connect(
        &self,
        bstrconnectstring: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn MajorVersion(&self, retval: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MinorVersion(&self, retval: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComponentUtil_Impl for TransactionServerContractMock_Impl {
    fn InstallComponent(
        &self,
        bstrdllfile: &windows_core::BSTR,
        bstrtypelibfile: &windows_core::BSTR,
        bstrproxystubdllfile: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImportComponent(&self, bstrclsid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImportComponentByName(&self, bstrprogid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCLSIDs(
        &self,
        bstrdllfile: &windows_core::BSTR,
        bstrtypelibfile: &windows_core::BSTR,
        aclsids: *mut *mut windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPackageUtil_Impl for TransactionServerContractMock_Impl {
    fn InstallPackage(
        &self,
        bstrpackagefile: &windows_core::BSTR,
        bstrinstallpath: &windows_core::BSTR,
        loptions: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExportPackage(
        &self,
        bstrpackageid: &windows_core::BSTR,
        bstrpackagefile: &windows_core::BSTR,
        loptions: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShutdownPackage(&self, bstrpackageid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRemoteComponentUtil_Impl for TransactionServerContractMock_Impl {
    fn InstallRemoteComponent(
        &self,
        bstrserver: &windows_core::BSTR,
        bstrpackageid: &windows_core::BSTR,
        bstrclsid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InstallRemoteComponentByName(
        &self,
        bstrserver: &windows_core::BSTR,
        bstrpackagename: &windows_core::BSTR,
        bstrprogid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRoleAssociationUtil_Impl for TransactionServerContractMock_Impl {
    fn AssociateRole(&self, bstrroleid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssociateRoleByName(&self, bstrrolename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn transaction_server_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(TransactionServerContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<ICatalog>();
            let _ = (interface.vtable().GetCollection)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Connect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MajorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinorVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIDsOfNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Invoke)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComponentUtil>();
            let _ = (interface.vtable().InstallComponent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportComponent)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ImportComponentByName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCLSIDs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPackageUtil>();
            let _ = (interface.vtable().InstallPackage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExportPackage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ShutdownPackage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRemoteComponentUtil>();
            let _ = (interface.vtable().InstallRemoteComponent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InstallRemoteComponentByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRoleAssociationUtil>();
            let _ = (interface.vtable().AssociateRole)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AssociateRoleByName)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        19,
        "every cataloged Windows.Win32.System.TransactionServer COM method and required base vtable slot was dispatched"
    );
}
