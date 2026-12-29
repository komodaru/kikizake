#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Graphics::Gdi::{HBITMAP, HDC};
use windows::Win32::Media::DirectShow::Xml::*;
use windows::Win32::System::Com::UI::*;
use windows::Win32::System::UpdateAssessment::*;
use windows::Win32::System::WinRT::CoreInputView::*;
use windows::Win32::System::WinRT::Isolation::*;
use windows::Win32::System::WinRT::Shell::*;
use windows::Win32::UI::Notifications::*;
use windows::Win32::UI::WindowsAndMessaging::HICON;
use windows_core::{implement, ComObject, Interface};

#[implement(
    IWaaSAssessor,
    ICoreFrameworkInputViewInterop,
    IIsolatedEnvironmentInterop,
    IDDEInitializer,
    INotificationActivationCallback,
    IXMLGraphBuilder,
    IThumbnailExtractor,
    IDummyHICONIncluder
)]
#[derive(Default)]
struct SmallComMock {
    invocations: AtomicUsize,
}

impl SmallComMock_Impl {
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

impl IWaaSAssessor_Impl for SmallComMock_Impl {
    fn GetOSUpdateAssessment(&self) -> windows_core::Result<OSUpdateAssessment> {
        self.not_implemented()
    }
}

impl ICoreFrameworkInputViewInterop_Impl for SmallComMock_Impl {
    fn GetForWindow(
        &self,
        appwindow: windows::Win32::Foundation::HWND,
        riid: *const windows_core::GUID,
        coreframeworkinputview: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IIsolatedEnvironmentInterop_Impl for SmallComMock_Impl {
    fn GetHostHwndInterop(
        &self,
        containerhwnd: windows::Win32::Foundation::HWND,
    ) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
}

impl IDDEInitializer_Impl for SmallComMock_Impl {
    fn Initialize(
        &self,
        fileextensionorprotocol: &windows_core::PCWSTR,
        method: CreateProcessMethod,
        currentdirectory: &windows_core::PCWSTR,
        exectarget: windows_core::Ref<'_, windows::Win32::UI::Shell::IShellItem>,
        site: windows_core::Ref<'_, windows_core::IUnknown>,
        application: &windows_core::PCWSTR,
        targetfile: &windows_core::PCWSTR,
        arguments: &windows_core::PCWSTR,
        verb: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INotificationActivationCallback_Impl for SmallComMock_Impl {
    fn Activate(
        &self,
        appusermodelid: &windows_core::PCWSTR,
        invokedargs: &windows_core::PCWSTR,
        data: *const NOTIFICATION_USER_INPUT_DATA,
        count: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLGraphBuilder_Impl for SmallComMock_Impl {
    fn BuildFromXML(
        &self,
        pgraph: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IGraphBuilder>,
        pxml: windows_core::Ref<'_, windows::Win32::Data::Xml::MsXml::IXMLElement>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn SaveToXML(
        &self,
        pgraph: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IGraphBuilder>,
        pbstrxml: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn BuildFromXMLFile(
        &self,
        pgraph: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IGraphBuilder>,
        wszfilename: &windows_core::PCWSTR,
        wszbaseurl: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IThumbnailExtractor_Impl for SmallComMock_Impl {
    fn ExtractThumbnail(
        &self,
        pstg: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IStorage>,
        ullength: u32,
        ulheight: u32,
        puloutputlength: *mut u32,
        puloutputheight: *mut u32,
        phoutputbitmap: *mut HBITMAP,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn OnFileUpdated(
        &self,
        pstg: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IStorage>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDummyHICONIncluder_Impl for SmallComMock_Impl {
    fn Dummy(&self, h1: HICON, h2: HDC) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn small_com_interface_vtables_dispatch_all_methods() {
    let object = ComObject::new(SmallComMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IWaaSAssessor>();
            let mut assessment = OSUpdateAssessment::default();
            let _ = (interface.vtable().GetOSUpdateAssessment)(interface.as_raw(), &mut assessment);
        }
        {
            let interface = object.as_interface::<ICoreFrameworkInputViewInterop>();
            let mut view = ptr::null_mut();
            let _ = (interface.vtable().GetForWindow)(
                interface.as_raw(),
                windows::Win32::Foundation::HWND(ptr::null_mut()),
                &windows_core::IUnknown::IID,
                &mut view,
            );
        }
        {
            let interface = object.as_interface::<IIsolatedEnvironmentInterop>();
            let mut host = windows::Win32::Foundation::HWND(ptr::null_mut());
            let _ = (interface.vtable().GetHostHwndInterop)(
                interface.as_raw(),
                windows::Win32::Foundation::HWND(ptr::null_mut()),
                &mut host,
            );
        }
        {
            let interface = object.as_interface::<IDDEInitializer>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                windows_core::PCWSTR::null(),
                CpCreateProcess,
                windows_core::PCWSTR::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                windows_core::PCWSTR::null(),
                windows_core::PCWSTR::null(),
                windows_core::PCWSTR::null(),
                windows_core::PCWSTR::null(),
            );
        }
        {
            let interface = object.as_interface::<INotificationActivationCallback>();
            let _ = (interface.vtable().Activate)(
                interface.as_raw(),
                windows_core::PCWSTR::null(),
                windows_core::PCWSTR::null(),
                ptr::null(),
                0,
            );
        }
        {
            let interface = object.as_interface::<IXMLGraphBuilder>();
            let _ = (interface.vtable().BuildFromXML)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            let mut xml = ptr::null_mut();
            let _ = (interface.vtable().SaveToXML)(interface.as_raw(), ptr::null_mut(), &mut xml);
            let _ = (interface.vtable().BuildFromXMLFile)(
                interface.as_raw(),
                ptr::null_mut(),
                windows_core::PCWSTR::null(),
                windows_core::PCWSTR::null(),
            );
        }
        {
            let interface = object.as_interface::<IThumbnailExtractor>();
            let mut length = 0;
            let mut height = 0;
            let mut bitmap = HBITMAP(ptr::null_mut());
            let _ = (interface.vtable().ExtractThumbnail)(
                interface.as_raw(),
                ptr::null_mut(),
                0,
                0,
                &mut length,
                &mut height,
                &mut bitmap,
            );
            let _ = (interface.vtable().OnFileUpdated)(interface.as_raw(), ptr::null_mut());
        }
        {
            let interface = object.as_interface::<IDummyHICONIncluder>();
            let _ = (interface.vtable().Dummy)(
                interface.as_raw(),
                HICON(ptr::null_mut()),
                HDC(ptr::null_mut()),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        11,
        "every small-interface catalog method vtable slot was dispatched"
    );
}
