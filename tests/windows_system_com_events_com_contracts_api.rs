#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::Events::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IEnumEventObject,
    IEventClass,
    IDispatch,
    IEventClass2,
    IEventControl,
    IEventObjectChange,
    IEventObjectChange2,
    IEventObjectCollection,
    IEventProperty,
    IEventPublisher,
    IEventSubscription,
    IEventSystem,
    IFiringControl,
    IMultiInterfaceEventControl,
    IMultiInterfacePublisherFilter,
    IPublisherFilter
)]
#[derive(Default)]
struct ComEventsContractMock {
    invocations: AtomicUsize,
}

impl ComEventsContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(ComEventsContractMock_Impl);

impl IEnumEventObject_Impl for ComEventsContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumEventObject> {
        self.not_implemented()
    }
    fn Next(
        &self,
        creqelem: u32,
        ppinterface: *mut Option<windows_core::IUnknown>,
        cretelem: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, cskipelem: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEventClass_Impl for ComEventsContractMock_Impl {
    fn EventClassID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetEventClassID(&self, bstreventclassid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventClassName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetEventClassName(
        &self,
        bstreventclassname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OwnerSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOwnerSID(&self, bstrownersid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FiringInterfaceID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFiringInterfaceID(
        &self,
        bstrfiringinterfaceid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CustomConfigCLSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCustomConfigCLSID(
        &self,
        bstrcustomconfigclsid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TypeLib(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTypeLib(&self, bstrtypelib: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEventClass2_Impl for ComEventsContractMock_Impl {
    fn PublisherID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPublisherID(&self, bstrpublisherid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MultiInterfacePublisherFilterCLSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMultiInterfacePublisherFilterCLSID(
        &self,
        bstrpubfilclsid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowInprocActivation(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetAllowInprocActivation(
        &self,
        fallowinprocactivation: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FireInParallel(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetFireInParallel(&self, ffireinparallel: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEventControl_Impl for ComEventsContractMock_Impl {
    fn SetPublisherFilter(
        &self,
        methodname: &windows_core::BSTR,
        ppublisherfilter: windows_core::Ref<'_, IPublisherFilter>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowInprocActivation(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetAllowInprocActivation(
        &self,
        fallowinprocactivation: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubscriptions(
        &self,
        methodname: &windows_core::BSTR,
        optionalcriteria: &windows_core::BSTR,
        optionalerrorindex: *const i32,
    ) -> windows_core::Result<IEventObjectCollection> {
        self.not_implemented()
    }
    fn SetDefaultQuery(
        &self,
        methodname: &windows_core::BSTR,
        criteria: &windows_core::BSTR,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IEventObjectChange_Impl for ComEventsContractMock_Impl {
    fn ChangedSubscription(
        &self,
        changetype: EOC_ChangeType,
        bstrsubscriptionid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangedEventClass(
        &self,
        changetype: EOC_ChangeType,
        bstreventclassid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangedPublisher(
        &self,
        changetype: EOC_ChangeType,
        bstrpublisherid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEventObjectChange2_Impl for ComEventsContractMock_Impl {
    fn ChangedSubscription(&self, pinfo: *const COMEVENTSYSCHANGEINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangedEventClass(&self, pinfo: *const COMEVENTSYSCHANGEINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEventObjectCollection_Impl for ComEventsContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        objectid: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn NewEnum(&self) -> windows_core::Result<IEnumEventObject> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(
        &self,
        item: *const windows::Win32::System::Variant::VARIANT,
        objectid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, objectid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEventProperty_Impl for ComEventsContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, propertyname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        propertyvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEventPublisher_Impl for ComEventsContractMock_Impl {
    fn PublisherID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPublisherID(&self, bstrpublisherid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PublisherName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPublisherName(&self, bstrpublishername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PublisherType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPublisherType(&self, bstrpublishertype: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OwnerSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOwnerSID(&self, bstrownersid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultProperty(
        &self,
        bstrpropertyname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PutDefaultProperty(
        &self,
        bstrpropertyname: &windows_core::BSTR,
        propertyvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveDefaultProperty(
        &self,
        bstrpropertyname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultPropertyCollection(&self) -> windows_core::Result<IEventObjectCollection> {
        self.not_implemented()
    }
}

impl IEventSubscription_Impl for ComEventsContractMock_Impl {
    fn SubscriptionID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSubscriptionID(
        &self,
        bstrsubscriptionid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SubscriptionName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSubscriptionName(
        &self,
        bstrsubscriptionname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PublisherID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPublisherID(&self, bstrpublisherid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventClassID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetEventClassID(&self, bstreventclassid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MethodName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMethodName(&self, bstrmethodname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SubscriberCLSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSubscriberCLSID(
        &self,
        bstrsubscriberclsid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SubscriberInterface(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn SetSubscriberInterface(
        &self,
        psubscriberinterface: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PerUser(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetPerUser(&self, fperuser: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OwnerSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOwnerSID(&self, bstrownersid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(&self, fenabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MachineName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMachineName(&self, bstrmachinename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPublisherProperty(
        &self,
        bstrpropertyname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PutPublisherProperty(
        &self,
        bstrpropertyname: &windows_core::BSTR,
        propertyvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemovePublisherProperty(
        &self,
        bstrpropertyname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPublisherPropertyCollection(&self) -> windows_core::Result<IEventObjectCollection> {
        self.not_implemented()
    }
    fn GetSubscriberProperty(
        &self,
        bstrpropertyname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PutSubscriberProperty(
        &self,
        bstrpropertyname: &windows_core::BSTR,
        propertyvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSubscriberProperty(
        &self,
        bstrpropertyname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubscriberPropertyCollection(&self) -> windows_core::Result<IEventObjectCollection> {
        self.not_implemented()
    }
    fn InterfaceID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetInterfaceID(&self, bstrinterfaceid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEventSystem_Impl for ComEventsContractMock_Impl {
    fn Query(
        &self,
        progid: &windows_core::BSTR,
        querycriteria: &windows_core::BSTR,
        errorindex: *mut i32,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Store(
        &self,
        progid: &windows_core::BSTR,
        pinterface: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(
        &self,
        progid: &windows_core::BSTR,
        querycriteria: &windows_core::BSTR,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn EventObjectChangeEventClassID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn QueryS(
        &self,
        progid: &windows_core::BSTR,
        querycriteria: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn RemoveS(
        &self,
        progid: &windows_core::BSTR,
        querycriteria: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFiringControl_Impl for ComEventsContractMock_Impl {
    fn FireSubscription(
        &self,
        subscription: windows_core::Ref<'_, IEventSubscription>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMultiInterfaceEventControl_Impl for ComEventsContractMock_Impl {
    fn SetMultiInterfacePublisherFilter(
        &self,
        classfilter: windows_core::Ref<'_, IMultiInterfacePublisherFilter>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubscriptions(
        &self,
        eventiid: *const windows_core::GUID,
        bstrmethodname: &windows_core::BSTR,
        optionalcriteria: &windows_core::BSTR,
        optionalerrorindex: *const i32,
    ) -> windows_core::Result<IEventObjectCollection> {
        self.not_implemented()
    }
    fn SetDefaultQuery(
        &self,
        eventiid: *const windows_core::GUID,
        bstrmethodname: &windows_core::BSTR,
        bstrcriteria: &windows_core::BSTR,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AllowInprocActivation(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetAllowInprocActivation(
        &self,
        fallowinprocactivation: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FireInParallel(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetFireInParallel(&self, ffireinparallel: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMultiInterfacePublisherFilter_Impl for ComEventsContractMock_Impl {
    fn Initialize(
        &self,
        peic: windows_core::Ref<'_, IMultiInterfaceEventControl>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrepareToFire(
        &self,
        iid: *const windows_core::GUID,
        methodname: &windows_core::BSTR,
        firingcontrol: windows_core::Ref<'_, IFiringControl>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPublisherFilter_Impl for ComEventsContractMock_Impl {
    fn Initialize(
        &self,
        methodname: &windows_core::BSTR,
        dispuserdefined: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrepareToFire(
        &self,
        methodname: &windows_core::BSTR,
        firingcontrol: windows_core::Ref<'_, IFiringControl>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn com_events_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(ComEventsContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IEnumEventObject>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEventClass>();
            let _ = (interface.vtable().EventClassID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventClassID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventClassName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventClassName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OwnerSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOwnerSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FiringInterfaceID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetFiringInterfaceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CustomConfigCLSID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetCustomConfigCLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TypeLib)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTypeLib)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IEventClass2>();
            let _ = (interface.vtable().PublisherID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPublisherID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MultiInterfacePublisherFilterCLSID)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetMultiInterfacePublisherFilterCLSID)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().AllowInprocActivation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllowInprocActivation)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().FireInParallel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFireInParallel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEventControl>();
            let _ = (interface.vtable().SetPublisherFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().AllowInprocActivation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllowInprocActivation)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSubscriptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDefaultQuery)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IEventObjectChange>();
            let _ = (interface.vtable().ChangedSubscription)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ChangedEventClass)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ChangedPublisher)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IEventObjectChange2>();
            let _ =
                (interface.vtable().ChangedSubscription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangedEventClass)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEventObjectCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEventProperty>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEventPublisher>();
            let _ = (interface.vtable().PublisherID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPublisherID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PublisherName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPublisherName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PublisherType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPublisherType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OwnerSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOwnerSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutDefaultProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().RemoveDefaultProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultPropertyCollection)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IEventSubscription>();
            let _ = (interface.vtable().SubscriptionID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubscriptionID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubscriptionName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSubscriptionName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PublisherID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPublisherID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventClassID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventClassID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MethodName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMethodName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubscriberCLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubscriberCLSID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SubscriberInterface)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSubscriberInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PerUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPerUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OwnerSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOwnerSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MachineName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMachineName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPublisherProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutPublisherProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemovePublisherProperty)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPublisherPropertyCollection)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSubscriberProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutSubscriberProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveSubscriberProperty)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSubscriberPropertyCollection)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().InterfaceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterfaceID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEventSystem>();
            let _ = (interface.vtable().Query)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Store)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EventObjectChangeEventClassID)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryS)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveS)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFiringControl>();
            let _ = (interface.vtable().FireSubscription)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultiInterfaceEventControl>();
            let _ = (interface.vtable().SetMultiInterfacePublisherFilter)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSubscriptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDefaultQuery)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().AllowInprocActivation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllowInprocActivation)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().FireInParallel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFireInParallel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultiInterfacePublisherFilter>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrepareToFire)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPublisherFilter>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PrepareToFire)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        116,
        "every cataloged Windows.Win32.System.Com.Events COM method and required base vtable slot was dispatched"
    );
}
