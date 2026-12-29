#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Imaging::IWICBitmap;
use windows::Win32::Media::MediaFoundation as MF;
use windows::Win32::System::WinRT::Display::*;
use windows::Win32::System::WinRT::Graphics::Imaging::*;
use windows::Win32::System::WinRT::Media::*;
use windows_core::{implement, ComObject, Interface};

#[implement(
    IDisplayDeviceInterop,
    IDisplayPathInterop,
    ISoftwareBitmapNative,
    ISoftwareBitmapNativeFactory,
    IAudioFrameNative,
    IAudioFrameNativeFactory,
    IVideoFrameNative,
    IVideoFrameNativeFactory
)]
#[derive(Default)]
struct WinrtMediaDisplayMock {
    invocations: AtomicUsize,
}

impl WinrtMediaDisplayMock_Impl {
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

impl IDisplayDeviceInterop_Impl for WinrtMediaDisplayMock_Impl {
    fn CreateSharedHandle(
        &self,
        pobject: windows_core::Ref<'_, windows_core::IInspectable>,
        psecurityattributes: *const windows::Win32::Security::SECURITY_ATTRIBUTES,
        access: u32,
        name: &windows_core::HSTRING,
    ) -> windows_core::Result<HANDLE> {
        self.not_implemented()
    }

    fn OpenSharedHandle(
        &self,
        nthandle: HANDLE,
        riid: &windows_core::GUID,
    ) -> windows_core::Result<*mut core::ffi::c_void> {
        self.not_implemented()
    }
}

impl IDisplayPathInterop_Impl for WinrtMediaDisplayMock_Impl {
    fn CreateSourcePresentationHandle(&self) -> windows_core::Result<HANDLE> {
        self.not_implemented()
    }

    fn GetSourceId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ISoftwareBitmapNative_Impl for WinrtMediaDisplayMock_Impl {
    fn GetData(
        &self,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISoftwareBitmapNativeFactory_Impl for WinrtMediaDisplayMock_Impl {
    fn CreateFromWICBitmap(
        &self,
        data: windows_core::Ref<'_, IWICBitmap>,
        forcereadonly: windows_core::BOOL,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn CreateFromMF2DBuffer2(
        &self,
        data: windows_core::Ref<'_, MF::IMF2DBuffer2>,
        subtype: *const windows_core::GUID,
        width: u32,
        height: u32,
        forcereadonly: windows_core::BOOL,
        mindisplayaperture: *const MF::MFVideoArea,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioFrameNative_Impl for WinrtMediaDisplayMock_Impl {
    fn GetData(
        &self,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioFrameNativeFactory_Impl for WinrtMediaDisplayMock_Impl {
    fn CreateFromMFSample(
        &self,
        data: windows_core::Ref<'_, MF::IMFSample>,
        forcereadonly: windows_core::BOOL,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVideoFrameNative_Impl for WinrtMediaDisplayMock_Impl {
    fn GetData(
        &self,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn GetDevice(
        &self,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVideoFrameNativeFactory_Impl for WinrtMediaDisplayMock_Impl {
    fn CreateFromMFSample(
        &self,
        data: windows_core::Ref<'_, MF::IMFSample>,
        subtype: *const windows_core::GUID,
        width: u32,
        height: u32,
        forcereadonly: windows_core::BOOL,
        mindisplayaperture: *const MF::MFVideoArea,
        device: windows_core::Ref<'_, MF::IMFDXGIDeviceManager>,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn winrt_media_and_display_vtables_dispatch_all_methods() {
    let object = ComObject::new(WinrtMediaDisplayMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IDisplayDeviceInterop>();
            let mut handle = HANDLE(ptr::null_mut());
            let _ = (interface.vtable().CreateSharedHandle)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null(),
                0,
                ptr::null_mut(),
                &mut handle,
            );
            let mut shared = ptr::null_mut();
            let _ = (interface.vtable().OpenSharedHandle)(
                interface.as_raw(),
                HANDLE(ptr::null_mut()),
                windows_core::IUnknown::IID,
                &mut shared,
            );
        }
        {
            let interface = object.as_interface::<IDisplayPathInterop>();
            let mut handle = HANDLE(ptr::null_mut());
            let _ = (interface.vtable().CreateSourcePresentationHandle)(
                interface.as_raw(),
                &mut handle,
            );
            let mut source = 0;
            let _ = (interface.vtable().GetSourceId)(interface.as_raw(), &mut source);
        }
        {
            let interface = object.as_interface::<ISoftwareBitmapNative>();
            let mut data = ptr::null_mut();
            let _ = (interface.vtable().GetData)(
                interface.as_raw(),
                &windows_core::IUnknown::IID,
                &mut data,
            );
        }
        {
            let interface = object.as_interface::<ISoftwareBitmapNativeFactory>();
            let mut output = ptr::null_mut();
            let _ = (interface.vtable().CreateFromWICBitmap)(
                interface.as_raw(),
                ptr::null_mut(),
                windows_core::BOOL(0),
                &windows_core::IUnknown::IID,
                &mut output,
            );
            let _ = (interface.vtable().CreateFromMF2DBuffer2)(
                interface.as_raw(),
                ptr::null_mut(),
                &windows_core::IUnknown::IID,
                0,
                0,
                windows_core::BOOL(0),
                ptr::null(),
                &windows_core::IUnknown::IID,
                &mut output,
            );
        }
        {
            let interface = object.as_interface::<IAudioFrameNative>();
            let mut data = ptr::null_mut();
            let _ = (interface.vtable().GetData)(
                interface.as_raw(),
                &windows_core::IUnknown::IID,
                &mut data,
            );
        }
        {
            let interface = object.as_interface::<IAudioFrameNativeFactory>();
            let mut output = ptr::null_mut();
            let _ = (interface.vtable().CreateFromMFSample)(
                interface.as_raw(),
                ptr::null_mut(),
                windows_core::BOOL(0),
                &windows_core::IUnknown::IID,
                &mut output,
            );
        }
        {
            let interface = object.as_interface::<IVideoFrameNative>();
            let mut data = ptr::null_mut();
            let _ = (interface.vtable().GetData)(
                interface.as_raw(),
                &windows_core::IUnknown::IID,
                &mut data,
            );
            let _ = (interface.vtable().GetDevice)(
                interface.as_raw(),
                &windows_core::IUnknown::IID,
                &mut data,
            );
        }
        {
            let interface = object.as_interface::<IVideoFrameNativeFactory>();
            let mut output = ptr::null_mut();
            let _ = (interface.vtable().CreateFromMFSample)(
                interface.as_raw(),
                ptr::null_mut(),
                &windows_core::IUnknown::IID,
                0,
                0,
                windows_core::BOOL(0),
                ptr::null(),
                ptr::null_mut(),
                &windows_core::IUnknown::IID,
                &mut output,
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        12,
        "every WinRT media and display catalog method vtable slot was dispatched"
    );
}
