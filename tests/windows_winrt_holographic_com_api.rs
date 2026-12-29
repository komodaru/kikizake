#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Graphics::Direct3D12 as D12;
use windows::Win32::System::WinRT::Holographic::*;
use windows_core::{implement, ComObject, Interface};

type DeviceRef<'a> = windows_core::Ref<'a, D12::ID3D12Device>;
type ResourceRef<'a> = windows_core::Ref<'a, D12::ID3D12Resource>;
type QueueRef<'a> = windows_core::Ref<'a, D12::ID3D12CommandQueue>;
type FenceRef<'a> = windows_core::Ref<'a, D12::ID3D12Fence>;
type SessionRef<'a> = windows_core::Ref<'a, D12::ID3D12ProtectedResourceSession>;

#[implement(
    IHolographicCameraInterop,
    IHolographicCameraRenderingParametersInterop,
    IHolographicQuadLayerInterop,
    IHolographicQuadLayerUpdateParametersInterop
)]
#[derive(Default)]
struct HolographicMock {
    invocations: AtomicUsize,
}

impl HolographicMock_Impl {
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

impl IHolographicCameraInterop_Impl for HolographicMock_Impl {
    fn CreateDirect3D12BackBufferResource(
        &self,
        pdevice: DeviceRef<'_>,
        ptexture2ddesc: *const D12::D3D12_RESOURCE_DESC,
    ) -> windows_core::Result<D12::ID3D12Resource> {
        self.not_implemented()
    }
    fn CreateDirect3D12HardwareProtectedBackBufferResource(
        &self,
        pdevice: DeviceRef<'_>,
        ptexture2ddesc: *const D12::D3D12_RESOURCE_DESC,
        pprotectedresourcesession: SessionRef<'_>,
    ) -> windows_core::Result<D12::ID3D12Resource> {
        self.not_implemented()
    }
    fn AcquireDirect3D12BufferResource(
        &self,
        presourcetoacquire: ResourceRef<'_>,
        pcommandqueue: QueueRef<'_>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AcquireDirect3D12BufferResourceWithTimeout(
        &self,
        presourcetoacquire: ResourceRef<'_>,
        pcommandqueue: QueueRef<'_>,
        duration: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnacquireDirect3D12BufferResource(
        &self,
        presourcetounacquire: ResourceRef<'_>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHolographicCameraRenderingParametersInterop_Impl for HolographicMock_Impl {
    fn CommitDirect3D12Resource(
        &self,
        pcolorresourcetocommit: ResourceRef<'_>,
        pcolorresourcefence: FenceRef<'_>,
        colorresourcefencesignalvalue: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitDirect3D12ResourceWithDepthData(
        &self,
        pcolorresourcetocommit: ResourceRef<'_>,
        pcolorresourcefence: FenceRef<'_>,
        colorresourcefencesignalvalue: u64,
        pdepthresourcetocommit: ResourceRef<'_>,
        pdepthresourcefence: FenceRef<'_>,
        depthresourcefencesignalvalue: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHolographicQuadLayerInterop_Impl for HolographicMock_Impl {
    fn CreateDirect3D12ContentBufferResource(
        &self,
        pdevice: DeviceRef<'_>,
        ptexture2ddesc: *const D12::D3D12_RESOURCE_DESC,
    ) -> windows_core::Result<D12::ID3D12Resource> {
        self.not_implemented()
    }
    fn CreateDirect3D12HardwareProtectedContentBufferResource(
        &self,
        pdevice: DeviceRef<'_>,
        ptexture2ddesc: *const D12::D3D12_RESOURCE_DESC,
        pprotectedresourcesession: SessionRef<'_>,
    ) -> windows_core::Result<D12::ID3D12Resource> {
        self.not_implemented()
    }
    fn AcquireDirect3D12BufferResource(
        &self,
        presourcetoacquire: ResourceRef<'_>,
        pcommandqueue: QueueRef<'_>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AcquireDirect3D12BufferResourceWithTimeout(
        &self,
        presourcetoacquire: ResourceRef<'_>,
        pcommandqueue: QueueRef<'_>,
        duration: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnacquireDirect3D12BufferResource(
        &self,
        presourcetounacquire: ResourceRef<'_>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHolographicQuadLayerUpdateParametersInterop_Impl for HolographicMock_Impl {
    fn CommitDirect3D12Resource(
        &self,
        pcolorresourcetocommit: ResourceRef<'_>,
        pcolorresourcefence: FenceRef<'_>,
        colorresourcefencesignalvalue: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn winrt_holographic_vtables_dispatch_all_methods() {
    let object = ComObject::new(HolographicMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IHolographicCameraInterop>();
            let mut resource = ptr::null_mut();
            let _ = (interface.vtable().CreateDirect3D12BackBufferResource)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null(),
                &mut resource,
            );
            let _ = (interface
                .vtable()
                .CreateDirect3D12HardwareProtectedBackBufferResource)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null(),
                ptr::null_mut(),
                &mut resource,
            );
            let _ = (interface.vtable().AcquireDirect3D12BufferResource)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            let _ = (interface
                .vtable()
                .AcquireDirect3D12BufferResourceWithTimeout)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
            );
            let _ = (interface.vtable().UnacquireDirect3D12BufferResource)(
                interface.as_raw(),
                ptr::null_mut(),
            );
        }
        {
            let interface = object.as_interface::<IHolographicCameraRenderingParametersInterop>();
            let _ = (interface.vtable().CommitDirect3D12Resource)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
            );
            let _ = (interface.vtable().CommitDirect3D12ResourceWithDepthData)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                0,
            );
        }
        {
            let interface = object.as_interface::<IHolographicQuadLayerInterop>();
            let mut resource = ptr::null_mut();
            let _ = (interface.vtable().CreateDirect3D12ContentBufferResource)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null(),
                &mut resource,
            );
            let _ = (interface
                .vtable()
                .CreateDirect3D12HardwareProtectedContentBufferResource)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null(),
                ptr::null_mut(),
                &mut resource,
            );
            let _ = (interface.vtable().AcquireDirect3D12BufferResource)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            let _ = (interface
                .vtable()
                .AcquireDirect3D12BufferResourceWithTimeout)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
            );
            let _ = (interface.vtable().UnacquireDirect3D12BufferResource)(
                interface.as_raw(),
                ptr::null_mut(),
            );
        }
        {
            let interface = object.as_interface::<IHolographicQuadLayerUpdateParametersInterop>();
            let _ = (interface.vtable().CommitDirect3D12Resource)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        13,
        "every WinRT holographic catalog method vtable slot was dispatched"
    );
}
