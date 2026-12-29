#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Security::Tpm::*;
use windows_core::{implement, ComObject, Interface};

type PCW = windows_core::PCWSTR;
type PW = windows_core::PWSTR;
type Bool = windows_core::BOOL;
type Callback = ITpmVirtualSmartCardManagerStatusCallback;
type CbRef<'a> = windows_core::Ref<'a, Callback>;

#[implement(
    ITpmVirtualSmartCardManager,
    ITpmVirtualSmartCardManager2,
    ITpmVirtualSmartCardManager3,
    ITpmVirtualSmartCardManagerStatusCallback
)]
#[derive(Default)]
struct TpmVirtualSmartCardMock {
    invocations: AtomicUsize,
}

impl TpmVirtualSmartCardMock_Impl {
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

impl ITpmVirtualSmartCardManager_Impl for TpmVirtualSmartCardMock_Impl {
    fn CreateVirtualSmartCard(
        &self,
        pszfriendlyname: &PCW,
        badminalgid: u8,
        pbadminkey: *const u8,
        cbadminkey: u32,
        pbadminkcv: *const u8,
        cbadminkcv: u32,
        pbpuk: *const u8,
        cbpuk: u32,
        pbpin: *const u8,
        cbpin: u32,
        fgenerate: Bool,
        pstatuscallback: CbRef<'_>,
        ppszinstanceid: *mut PW,
        pfneedreboot: *mut Bool,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn DestroyVirtualSmartCard(
        &self,
        pszinstanceid: &PCW,
        pstatuscallback: CbRef<'_>,
    ) -> windows_core::Result<Bool> {
        self.not_implemented()
    }
}

impl ITpmVirtualSmartCardManager2_Impl for TpmVirtualSmartCardMock_Impl {
    fn CreateVirtualSmartCardWithPinPolicy(
        &self,
        pszfriendlyname: &PCW,
        badminalgid: u8,
        pbadminkey: *const u8,
        cbadminkey: u32,
        pbadminkcv: *const u8,
        cbadminkcv: u32,
        pbpuk: *const u8,
        cbpuk: u32,
        pbpin: *const u8,
        cbpin: u32,
        pbpinpolicy: *const u8,
        cbpinpolicy: u32,
        fgenerate: Bool,
        pstatuscallback: CbRef<'_>,
        ppszinstanceid: *mut PW,
        pfneedreboot: *mut Bool,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITpmVirtualSmartCardManager3_Impl for TpmVirtualSmartCardMock_Impl {
    fn CreateVirtualSmartCardWithAttestation(
        &self,
        pszfriendlyname: &PCW,
        badminalgid: u8,
        pbadminkey: *const u8,
        cbadminkey: u32,
        pbadminkcv: *const u8,
        cbadminkcv: u32,
        pbpuk: *const u8,
        cbpuk: u32,
        pbpin: *const u8,
        cbpin: u32,
        pbpinpolicy: *const u8,
        cbpinpolicy: u32,
        attestationtype: TPMVSC_ATTESTATION_TYPE,
        fgenerate: Bool,
        pstatuscallback: CbRef<'_>,
    ) -> windows_core::Result<PW> {
        self.not_implemented()
    }
}

impl ITpmVirtualSmartCardManagerStatusCallback_Impl for TpmVirtualSmartCardMock_Impl {
    fn ReportProgress(&self, status: TPMVSCMGR_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn ReportError(&self, error: TPMVSCMGR_ERROR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn tpm_virtual_smartcard_vtables_dispatch_all_methods() {
    let object = ComObject::new(TpmVirtualSmartCardMock::default());
    unsafe {
        {
            let interface = object.as_interface::<ITpmVirtualSmartCardManagerStatusCallback>();
            let _ = (interface.vtable().ReportProgress)(
                interface.as_raw(),
                TPMVSCMGR_STATUS_VTPMSMARTCARD_INITIALIZING,
            );
            let _ =
                (interface.vtable().ReportError)(interface.as_raw(), TPMVSCMGR_ERROR_IMPERSONATION);
        }
        {
            let interface = object.as_interface::<ITpmVirtualSmartCardManager>();
            let mut instance = PW::null();
            let mut reboot = windows_core::BOOL(0);
            let _ = (interface.vtable().CreateVirtualSmartCard)(
                interface.as_raw(),
                PCW::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                windows_core::BOOL(0),
                ptr::null_mut(),
                &mut instance,
                &mut reboot,
            );
            let _ = (interface.vtable().DestroyVirtualSmartCard)(
                interface.as_raw(),
                PCW::null(),
                ptr::null_mut(),
                &mut reboot,
            );
        }
        {
            let interface = object.as_interface::<ITpmVirtualSmartCardManager2>();
            let mut instance = PW::null();
            let mut reboot = windows_core::BOOL(0);
            let _ = (interface.vtable().CreateVirtualSmartCardWithPinPolicy)(
                interface.as_raw(),
                PCW::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                windows_core::BOOL(0),
                ptr::null_mut(),
                &mut instance,
                &mut reboot,
            );
        }
        {
            let interface = object.as_interface::<ITpmVirtualSmartCardManager3>();
            let mut instance = PW::null();
            let _ = (interface.vtable().CreateVirtualSmartCardWithAttestation)(
                interface.as_raw(),
                PCW::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                TPMVSC_ATTESTATION_NONE,
                windows_core::BOOL(0),
                ptr::null_mut(),
                &mut instance,
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        6,
        "every TPM virtual-smartcard catalog method vtable slot was dispatched"
    );
}
