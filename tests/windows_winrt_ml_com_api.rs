#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Graphics::Direct3D12 as D12;
use windows::Win32::System::WinRT::ML::*;
use windows::Win32::AI::MachineLearning::WinML::IMLOperatorRegistry;
use windows_core::{implement, ComObject, Interface};

#[implement(
    ILearningModelDeviceFactoryNative,
    ILearningModelOperatorProviderNative,
    ILearningModelSessionOptionsNative,
    ILearningModelSessionOptionsNative1,
    ITensorNative,
    ITensorStaticsNative
)]
#[derive(Default)]
struct WinrtMlMock {
    invocations: AtomicUsize,
}

impl WinrtMlMock_Impl {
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

impl ILearningModelDeviceFactoryNative_Impl for WinrtMlMock_Impl {
    fn CreateFromD3D12CommandQueue(
        &self,
        value: windows_core::Ref<'_, D12::ID3D12CommandQueue>,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ILearningModelOperatorProviderNative_Impl for WinrtMlMock_Impl {
    fn GetRegistry(&self) -> windows_core::Result<IMLOperatorRegistry> {
        self.not_implemented()
    }
}

impl ILearningModelSessionOptionsNative_Impl for WinrtMlMock_Impl {
    fn SetIntraOpNumThreadsOverride(&self, intraopnumthreads: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ILearningModelSessionOptionsNative1_Impl for WinrtMlMock_Impl {
    fn SetIntraOpThreadSpinning(&self, allowspinning: u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITensorNative_Impl for WinrtMlMock_Impl {
    fn GetBuffer(&self, value: *mut *mut u8, capacity: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }

    fn GetD3D12Resource(&self) -> windows_core::Result<D12::ID3D12Resource> {
        self.not_implemented()
    }
}

impl ITensorStaticsNative_Impl for WinrtMlMock_Impl {
    fn CreateFromD3D12Resource(
        &self,
        value: windows_core::Ref<'_, D12::ID3D12Resource>,
        shape: *mut i64,
        shapecount: i32,
        result: windows_core::OutRef<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn winrt_ml_vtables_dispatch_all_methods() {
    let object = ComObject::new(WinrtMlMock::default());
    unsafe {
        {
            let interface = object.as_interface::<ILearningModelDeviceFactoryNative>();
            let mut output = ptr::null_mut();
            let _ = (interface.vtable().CreateFromD3D12CommandQueue)(
                interface.as_raw(),
                ptr::null_mut(),
                &mut output,
            );
        }
        {
            let interface = object.as_interface::<ILearningModelOperatorProviderNative>();
            let mut registry = ptr::null_mut();
            let _ = (interface.vtable().GetRegistry)(interface.as_raw(), &mut registry);
        }
        {
            let interface = object.as_interface::<ILearningModelSessionOptionsNative>();
            let _ = (interface.vtable().SetIntraOpNumThreadsOverride)(interface.as_raw(), 0);
        }
        {
            let interface = object.as_interface::<ILearningModelSessionOptionsNative1>();
            let _ = (interface.vtable().SetIntraOpThreadSpinning)(interface.as_raw(), 0);
        }
        {
            let interface = object.as_interface::<ITensorNative>();
            let mut buffer = ptr::null_mut();
            let mut capacity = 0;
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), &mut buffer, &mut capacity);
            let mut resource = ptr::null_mut();
            let _ = (interface.vtable().GetD3D12Resource)(interface.as_raw(), &mut resource);
        }
        {
            let interface = object.as_interface::<ITensorStaticsNative>();
            let mut output = ptr::null_mut();
            let _ = (interface.vtable().CreateFromD3D12Resource)(
                interface.as_raw(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
                &mut output,
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        7,
        "every WinRT ML catalog method vtable slot was dispatched"
    );
}
