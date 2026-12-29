#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::System::Com::ChannelCredentials::IChannelCredentials;
use windows::Win32::System::Com::{
    IDispatch_Impl, ITypeInfo, DISPATCH_FLAGS, DISPPARAMS, EXCEPINFO,
};
use windows::Win32::System::Variant::VARIANT;
use windows_core::{implement, ComObject, Interface, BSTR, GUID};

#[implement(IChannelCredentials)]
#[derive(Default)]
struct ChannelCredentialsMock {
    invocations: AtomicUsize,
}

impl ChannelCredentialsMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IDispatch_Impl for ChannelCredentialsMock_Impl {
    fn GetTypeInfoCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTypeInfo(&self, itinfo: u32, lcid: u32) -> windows_core::Result<ITypeInfo> {
        self.not_implemented()
    }
    fn GetIDsOfNames(
        &self,
        riid: *const GUID,
        rgsznames: *const windows_core::PCWSTR,
        cnames: u32,
        lcid: u32,
        rgdispid: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Invoke(
        &self,
        dispidmember: i32,
        riid: *const GUID,
        lcid: u32,
        wflags: DISPATCH_FLAGS,
        pdispparams: *const DISPPARAMS,
        pvarresult: *mut VARIANT,
        pexcepinfo: *mut EXCEPINFO,
        puargerr: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl windows::Win32::System::Com::ChannelCredentials::IChannelCredentials_Impl
    for ChannelCredentialsMock_Impl
{
    fn SetWindowsCredential(
        &self,
        domain: &BSTR,
        username: &BSTR,
        password: &BSTR,
        impersonationlevel: i32,
        allowntlm: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUserNameCredential(&self, username: &BSTR, password: &BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClientCertificateFromStore(
        &self,
        storelocation: &BSTR,
        storename: &BSTR,
        findyype: &BSTR,
        findvalue: &VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClientCertificateFromStoreByName(
        &self,
        subjectname: &BSTR,
        storelocation: &BSTR,
        storename: &BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClientCertificateFromFile(
        &self,
        filename: &BSTR,
        password: &BSTR,
        keystorageflags: &BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultServiceCertificateFromStore(
        &self,
        storelocation: &BSTR,
        storename: &BSTR,
        findtype: &BSTR,
        findvalue: &VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultServiceCertificateFromStoreByName(
        &self,
        subjectname: &BSTR,
        storelocation: &BSTR,
        storename: &BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultServiceCertificateFromFile(
        &self,
        filename: &BSTR,
        password: &BSTR,
        keystorageflags: &BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetServiceCertificateAuthentication(
        &self,
        storelocation: &BSTR,
        revocationmode: &BSTR,
        certificatevalidationmode: &BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIssuedToken(
        &self,
        localissueraddres: &BSTR,
        localissuerbindingtype: &BSTR,
        localissuerbinding: &BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn channel_credentials_vtable_dispatches_all_methods() {
    let object = ComObject::new(ChannelCredentialsMock::default());
    let interface = object.as_interface::<IChannelCredentials>();
    let null = ptr::null_mut();
    unsafe {
        let v = interface.vtable();
        let raw = interface.as_raw();
        let _ = (v.SetWindowsCredential)(raw, null, null, null, 0, windows_core::BOOL(0));
        let _ = (v.SetUserNameCredential)(raw, null, null);
        let _ =
            (v.SetClientCertificateFromStore)(raw, null, null, null, unsafe { std::mem::zeroed() });
        let _ = (v.SetClientCertificateFromStoreByName)(raw, null, null, null);
        let _ = (v.SetClientCertificateFromFile)(raw, null, null, null);
        let _ = (v.SetDefaultServiceCertificateFromStore)(raw, null, null, null, unsafe {
            std::mem::zeroed()
        });
        let _ = (v.SetDefaultServiceCertificateFromStoreByName)(raw, null, null, null);
        let _ = (v.SetDefaultServiceCertificateFromFile)(raw, null, null, null);
        let _ = (v.SetServiceCertificateAuthentication)(raw, null, null, null);
        let _ = (v.SetIssuedToken)(raw, null, null, null);
    }
    assert_eq!(object.invocations.load(Ordering::Relaxed), 10);
}
