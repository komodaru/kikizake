#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::Xps::Printing::*;
use windows_core::{implement, ComObject, Interface};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[implement(
    IPrintDocumentPackageStatusEvent,
    IPrintDocumentPackageTarget,
    IPrintDocumentPackageTarget2,
    IPrintDocumentPackageTargetFactory,
    IXpsPrintJob,
    IXpsPrintJobStream
)]
#[derive(Default)]
struct XpsPrintingContractMock {
    invocations: AtomicUsize,
}

impl XpsPrintingContractMock_Impl {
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

impl windows::Win32::System::Com::IDispatch_Impl for XpsPrintingContractMock_Impl {
    fn GetTypeInfoCount(&self) -> windows_core::Result<u32> {
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }

    fn GetTypeInfo(
        &self,
        itinfo: u32,
        lcid: u32,
    ) -> windows_core::Result<windows::Win32::System::Com::ITypeInfo> {
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }

    fn GetIDsOfNames(
        &self,
        riid: *const windows_core::GUID,
        rgsznames: *const windows_core::PCWSTR,
        cnames: u32,
        lcid: u32,
        rgdispid: *mut i32,
    ) -> windows_core::Result<()> {
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }

    fn Invoke(
        &self,
        dispidmember: i32,
        riid: *const windows_core::GUID,
        lcid: u32,
        wflags: windows::Win32::System::Com::DISPATCH_FLAGS,
        pdispparams: *const windows::Win32::System::Com::DISPPARAMS,
        pvarresult: *mut windows::Win32::System::Variant::VARIANT,
        pexcepinfo: *mut windows::Win32::System::Com::EXCEPINFO,
        puargerr: *mut u32,
    ) -> windows_core::Result<()> {
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl windows::Win32::System::Com::ISequentialStream_Impl for XpsPrintingContractMock_Impl {
    fn Read(&self, pv: *mut core::ffi::c_void, cb: u32, pcbread: *mut u32) -> windows_core::HRESULT {
        windows_core::HRESULT(-2147467263)
    }

    fn Write(
        &self,
        pv: *const core::ffi::c_void,
        cb: u32,
        pcbwritten: *mut u32,
    ) -> windows_core::HRESULT {
        windows_core::HRESULT(-2147467263)
    }
}

impl IPrintDocumentPackageStatusEvent_Impl for XpsPrintingContractMock_Impl {
    fn PackageStatusUpdated(
        &self,
        packagestatus: *const PrintDocumentPackageStatus,
    ) -> windows_core::Result<()> {
        self.note();
        Ok(())
    }
}

impl IPrintDocumentPackageTarget_Impl for XpsPrintingContractMock_Impl {
    fn GetPackageTargetTypes(
        &self,
        targetcount: *mut u32,
        targettypes: *mut *mut windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.note();
        unsafe {
            if !targetcount.is_null() {
                *targetcount = 0;
            }
            if !targettypes.is_null() {
                *targettypes = ptr::null_mut();
            }
        }
        Ok(())
    }

    fn GetPackageTarget(
        &self,
        guidtargettype: *const windows_core::GUID,
        riid: *const windows_core::GUID,
        ppvtarget: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn Cancel(&self) -> windows_core::Result<()> {
        self.note();
        Ok(())
    }
}

impl IPrintDocumentPackageTarget2_Impl for XpsPrintingContractMock_Impl {
    fn GetIsTargetIppPrinter(&self) -> windows_core::Result<windows_core::BOOL> {
        self.note();
        Ok(windows_core::BOOL(0))
    }

    fn GetTargetIppPrintDevice(
        &self,
        riid: *const windows_core::GUID,
        ppvtarget: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintDocumentPackageTargetFactory_Impl for XpsPrintingContractMock_Impl {
    fn CreateDocumentPackageTargetForPrintJob(
        &self,
        printername: &windows_core::PCWSTR,
        jobname: &windows_core::PCWSTR,
        joboutputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        jobprintticketstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<IPrintDocumentPackageTarget> {
        self.not_implemented()
    }
}

impl IXpsPrintJob_Impl for XpsPrintingContractMock_Impl {
    fn Cancel(&self) -> windows_core::Result<()> {
        self.note();
        Ok(())
    }

    fn GetJobStatus(&self, jobstatus: *mut XPS_JOB_STATUS) -> windows_core::Result<()> {
        self.note();
        unsafe {
            if !jobstatus.is_null() {
                *jobstatus = XPS_JOB_STATUS::default();
            }
        }
        Ok(())
    }
}

impl IXpsPrintJobStream_Impl for XpsPrintingContractMock_Impl {
    fn Close(&self) -> windows_core::Result<()> {
        self.note();
        Ok(())
    }
}

#[test]
fn xps_print_job_entry_points_reject_an_empty_printer_name() {
    let printer = wide("");
    let job = wide("kikizake xps print job probe");
    unsafe {
        let mut print_job = None;
        let mut document_stream = None;
        let mut print_ticket_stream = None;
        let result = StartXpsPrintJob(
            windows_core::PCWSTR(printer.as_ptr()),
            windows_core::PCWSTR(job.as_ptr()),
            windows_core::PCWSTR::null(),
            HANDLE(ptr::null_mut()),
            HANDLE(ptr::null_mut()),
            &[],
            &mut print_job,
            &mut document_stream,
            &mut print_ticket_stream,
        );
        assert!(result.is_err(), "an empty printer name must not create a print job");

        let mut print_job1 = None;
        let mut content_receiver = None;
        let result = StartXpsPrintJob1(
            windows_core::PCWSTR(printer.as_ptr()),
            windows_core::PCWSTR(job.as_ptr()),
            windows_core::PCWSTR::null(),
            HANDLE(ptr::null_mut()),
            HANDLE(ptr::null_mut()),
            &mut print_job1,
            &mut content_receiver,
        );
        assert!(result.is_err(), "an empty printer name must not create a print job");
    }
}

#[test]
fn xps_printing_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(XpsPrintingContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IPrintDocumentPackageStatusEvent>();
            let status = PrintDocumentPackageStatus::default();
            let _ = (interface.vtable().PackageStatusUpdated)(interface.as_raw(), &status);
        }
        {
            let interface = object.as_interface::<IPrintDocumentPackageTarget>();
            let mut count = 0u32;
            let mut types = ptr::null_mut();
            let _ = (interface.vtable().GetPackageTargetTypes)(
                interface.as_raw(),
                &mut count,
                &mut types,
            );
            let mut target = ptr::null_mut();
            let _ = (interface.vtable().GetPackageTarget)(
                interface.as_raw(),
                &ID_DOCUMENTPACKAGETARGET_OPENXPS,
                &IPrintDocumentPackageTarget::IID,
                &mut target,
            );
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrintDocumentPackageTarget2>();
            let mut ipp = windows_core::BOOL(1);
            let _ = (interface.vtable().GetIsTargetIppPrinter)(interface.as_raw(), &mut ipp);
            let mut device = ptr::null_mut();
            let _ = (interface.vtable().GetTargetIppPrintDevice)(
                interface.as_raw(),
                &windows_core::IUnknown::IID,
                &mut device,
            );
        }
        {
            let interface = object.as_interface::<IPrintDocumentPackageTargetFactory>();
            let mut target = ptr::null_mut();
            let _ = (interface.vtable().CreateDocumentPackageTargetForPrintJob)(
                interface.as_raw(),
                windows_core::PCWSTR::null(),
                windows_core::PCWSTR::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                &mut target,
            );
        }
        {
            let interface = object.as_interface::<IXpsPrintJob>();
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let mut status = XPS_JOB_STATUS::default();
            let _ = (interface.vtable().GetJobStatus)(interface.as_raw(), &mut status);
        }
        {
            let interface = object.as_interface::<IXpsPrintJobStream>();
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        10,
        "every cataloged XPS printing COM method vtable slot was dispatched"
    );
}
