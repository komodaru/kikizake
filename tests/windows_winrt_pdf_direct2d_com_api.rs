#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Direct2D as D2D;
use windows::Win32::Graphics::Dxgi::IDXGISurface;
use windows::Win32::System::WinRT::Graphics::Direct2D::*;
use windows::Win32::System::WinRT::Pdf::*;
use windows_core::{implement, ComObject, Interface};

#[implement(
    IGeometrySource2DInterop,
    IGraphicsEffectD2D1Interop,
    IPdfRendererNative
)]
#[derive(Default)]
struct WinrtPdfDirect2DMock {
    invocations: AtomicUsize,
}

impl WinrtPdfDirect2DMock_Impl {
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

impl IGeometrySource2DInterop_Impl for WinrtPdfDirect2DMock_Impl {
    fn GetGeometry(&self) -> windows_core::Result<D2D::ID2D1Geometry> {
        self.not_implemented()
    }

    fn TryGetGeometryUsingFactory(
        &self,
        factory: windows_core::Ref<'_, D2D::ID2D1Factory>,
    ) -> windows_core::Result<D2D::ID2D1Geometry> {
        self.not_implemented()
    }
}

impl IGraphicsEffectD2D1Interop_Impl for WinrtPdfDirect2DMock_Impl {
    fn GetEffectId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }

    fn GetNamedPropertyMapping(
        &self,
        name: &windows_core::PCWSTR,
        index: *mut u32,
        mapping: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn GetPropertyCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }

    fn GetProperty(&self, index: u32) -> windows_core::Result<windows::Foundation::IPropertyValue> {
        self.not_implemented()
    }

    fn GetSource(
        &self,
        index: u32,
    ) -> windows_core::Result<windows::Graphics::Effects::IGraphicsEffectSource> {
        self.not_implemented()
    }

    fn GetSourceCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IPdfRendererNative_Impl for WinrtPdfDirect2DMock_Impl {
    fn RenderPageToSurface(
        &self,
        pdfpage: windows_core::Ref<'_, windows_core::IUnknown>,
        psurface: windows_core::Ref<'_, IDXGISurface>,
        offset: &POINT,
        prenderparams: *const PDF_RENDER_PARAMS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn RenderPageToDeviceContext(
        &self,
        pdfpage: windows_core::Ref<'_, windows_core::IUnknown>,
        pd2ddevicecontext: windows_core::Ref<'_, D2D::ID2D1DeviceContext>,
        prenderparams: *const PDF_RENDER_PARAMS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

// PdfCreateRenderer needs a live DXGI device. Keep the factory reference-only
// here; the renderer contract itself is dispatched through the mock below.
#[test]
fn winrt_pdf_and_direct2d_vtables_dispatch_all_methods() {
    let object = ComObject::new(WinrtPdfDirect2DMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IGeometrySource2DInterop>();
            let mut geometry = ptr::null_mut();
            let _ = (interface.vtable().GetGeometry)(interface.as_raw(), &mut geometry);
            let _ = (interface.vtable().TryGetGeometryUsingFactory)(
                interface.as_raw(),
                ptr::null_mut(),
                &mut geometry,
            );
        }
        {
            let interface = object.as_interface::<IGraphicsEffectD2D1Interop>();
            let mut id = windows_core::GUID::zeroed();
            let _ = (interface.vtable().GetEffectId)(interface.as_raw(), &mut id);
            let mut index = 0;
            let mut mapping = GRAPHICS_EFFECT_PROPERTY_MAPPING_UNKNOWN;
            let _ = (interface.vtable().GetNamedPropertyMapping)(
                interface.as_raw(),
                windows_core::PCWSTR::null(),
                &mut index,
                &mut mapping,
            );
            let mut count = 0;
            let _ = (interface.vtable().GetPropertyCount)(interface.as_raw(), &mut count);
            let mut value = ptr::null_mut();
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), 0, &mut value);
            let mut source = ptr::null_mut();
            let _ = (interface.vtable().GetSource)(interface.as_raw(), 0, &mut source);
            let _ = (interface.vtable().GetSourceCount)(interface.as_raw(), &mut count);
        }
        {
            let interface = object.as_interface::<IPdfRendererNative>();
            let point = POINT::default();
            let _ = (interface.vtable().RenderPageToSurface)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null_mut(),
                point,
                ptr::null(),
            );
            let _ = (interface.vtable().RenderPageToDeviceContext)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        10,
        "every WinRT PDF and Direct2D catalog method vtable slot was dispatched"
    );
}
