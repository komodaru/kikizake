#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Media::Multimedia::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IAVIEditStream,
    IAVIFile,
    IAVIPersistFile,
    IPersistFile,
    IPersist,
    IAVIStream,
    IAVIStreaming,
    IGetFrame
)]
#[derive(Default)]
struct MultimediaContractMock {
    invocations: AtomicUsize,
}

impl MultimediaContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IAVIEditStream_Impl for MultimediaContractMock_Impl {
    fn Cut(&self, plstart: *mut i32, pllength: *mut i32, ppresult: windows_core::OutRef<'_, IAVIStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Copy(&self, plstart: *mut i32, pllength: *mut i32, ppresult: windows_core::OutRef<'_, IAVIStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Paste(&self, plpos: *mut i32, pllength: *mut i32, pstream: windows_core::Ref<'_, IAVIStream>, lstart: i32, lend: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IAVIStream> {
        self.not_implemented()
    }
    fn SetInfo(&self, lpinfo: *const AVISTREAMINFOW, cbinfo: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAVIFile_Impl for MultimediaContractMock_Impl {
    fn Info(&self, pfi: *mut AVIFILEINFOW, lsize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStream(&self, ppstream: windows_core::OutRef<'_, IAVIStream>, fcctype: u32, lparam: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateStream(&self, ppstream: windows_core::OutRef<'_, IAVIStream>, psi: *const AVISTREAMINFOW) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteData(&self, ckid: u32, lpdata: *const core::ffi::c_void, cbdata: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadData(&self, ckid: u32, lpdata: *mut core::ffi::c_void, lpcbdata: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndRecord(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteStream(&self, fcctype: u32, lparam: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAVIPersistFile_Impl for MultimediaContractMock_Impl {
    fn Reserved1(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPersistFile_Impl for MultimediaContractMock_Impl {
    fn IsDirty(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Load(&self, pszfilename: &windows_core::PCWSTR, dwmode: STGM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self, pszfilename: &windows_core::PCWSTR, fremember: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveCompleted(&self, pszfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurFile(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IPersist_Impl for MultimediaContractMock_Impl {
    fn GetClassID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IAVIStream_Impl for MultimediaContractMock_Impl {
    fn Create(&self, lparam1: windows::Win32::Foundation::LPARAM, lparam2: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Info(&self, psi: *mut AVISTREAMINFOW, lsize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSample(&self, lpos: i32, lflags: i32) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn ReadFormat(&self, lpos: i32, lpformat: *mut core::ffi::c_void, lpcbformat: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFormat(&self, lpos: i32, lpformat: *const core::ffi::c_void, cbformat: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Read(&self, lstart: i32, lsamples: i32, lpbuffer: *mut core::ffi::c_void, cbbuffer: i32, plbytes: *mut i32, plsamples: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Write(&self, lstart: i32, lsamples: i32, lpbuffer: *const core::ffi::c_void, cbbuffer: i32, dwflags: u32, plsampwritten: *mut i32, plbyteswritten: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self, lstart: i32, lsamples: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadData(&self, fcc: u32, lp: *mut core::ffi::c_void, lpcb: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteData(&self, fcc: u32, lp: *const core::ffi::c_void, cb: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInfo(&self, lpinfo: *const AVISTREAMINFOW, cbinfo: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAVIStreaming_Impl for MultimediaContractMock_Impl {
    fn Begin(&self, lstart: i32, lend: i32, lrate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn End(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGetFrame_Impl for MultimediaContractMock_Impl {
    fn GetFrame(&self, lpos: i32) -> *mut core::ffi::c_void {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Begin(&self, lstart: i32, lend: i32, lrate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn End(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFormat(&self, lpbi: *const windows::Win32::Graphics::Gdi::BITMAPINFOHEADER, lpbits: *const core::ffi::c_void, x: i32, y: i32, dx: i32, dy: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn multimedia_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(MultimediaContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAVIEditStream>();
            let _ = (interface.vtable().Cut)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Copy)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Paste)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAVIFile>();
            let _ = (interface.vtable().Info)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndRecord)(interface.as_raw());
            let _ = (interface.vtable().DeleteStream)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAVIPersistFile>();
            let _ = (interface.vtable().Reserved1)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPersistFile>();
            let _ = (interface.vtable().IsDirty)(interface.as_raw());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurFile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersist>();
            let _ = (interface.vtable().GetClassID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAVIStream>();
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Info)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSample)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadFormat)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFormat)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAVIStreaming>();
            let _ = (interface.vtable().Begin)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().End)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IGetFrame>();
            let _ = (interface.vtable().GetFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Begin)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().End)(interface.as_raw());
            let _ = (interface.vtable().SetFormat)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        36,
        "every cataloged Windows.Win32.Media.Multimedia COM method and required base vtable slot was dispatched"
    );
}
