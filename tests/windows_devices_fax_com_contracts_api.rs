#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Devices::Fax::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IFaxAccount,
    IDispatch,
    IFaxAccountFolders,
    IFaxAccountIncomingArchive,
    IFaxAccountIncomingQueue,
    IFaxAccountNotify,
    IFaxAccountOutgoingArchive,
    IFaxAccountOutgoingQueue,
    IFaxAccountSet,
    IFaxAccounts,
    IFaxActivity,
    IFaxActivityLogging,
    IFaxConfiguration,
    IFaxDevice,
    IFaxDeviceIds,
    IFaxDeviceProvider,
    IFaxDeviceProviders,
    IFaxDevices,
    IFaxDocument,
    IFaxDocument2,
    IFaxEventLogging,
    IFaxFolders,
    IFaxInboundRouting,
    IFaxInboundRoutingExtension,
    IFaxInboundRoutingExtensions,
    IFaxInboundRoutingMethod,
    IFaxInboundRoutingMethods,
    IFaxIncomingArchive,
    IFaxIncomingJob,
    IFaxIncomingJobs,
    IFaxIncomingMessage,
    IFaxIncomingMessage2,
    IFaxIncomingMessageIterator,
    IFaxIncomingQueue,
    IFaxJobStatus,
    IFaxLoggingOptions,
    IFaxOutboundRouting,
    IFaxOutboundRoutingGroup,
    IFaxOutboundRoutingGroups,
    IFaxOutboundRoutingRule,
    IFaxOutboundRoutingRules,
    IFaxOutgoingArchive,
    IFaxOutgoingJob,
    IFaxOutgoingJob2,
    IFaxOutgoingJobs,
    IFaxOutgoingMessage,
    IFaxOutgoingMessage2,
    IFaxOutgoingMessageIterator,
    IFaxOutgoingQueue,
    IFaxReceiptOptions,
    IFaxRecipient,
    IFaxRecipients,
    IFaxSecurity,
    IFaxSecurity2,
    IFaxSender,
    IFaxServer,
    IFaxServer2,
    IFaxServerNotify2,
    IStiDevice,
    IStiDeviceControl,
    IStiUSD,
    IStillImageW
)]
#[derive(Default)]
struct FaxContractMock {
    invocations: AtomicUsize,
}

impl FaxContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(FaxContractMock_Impl);

impl IFaxAccount_Impl for FaxContractMock_Impl {
    fn AccountName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Folders(&self) -> windows_core::Result<IFaxAccountFolders> {
        self.not_implemented()
    }
    fn ListenToAccountEvents(
        &self,
        eventtypes: FAX_ACCOUNT_EVENTS_TYPE_ENUM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisteredEvents(&self) -> windows_core::Result<FAX_ACCOUNT_EVENTS_TYPE_ENUM> {
        self.not_implemented()
    }
}

impl IFaxAccountFolders_Impl for FaxContractMock_Impl {
    fn OutgoingQueue(&self) -> windows_core::Result<IFaxAccountOutgoingQueue> {
        self.not_implemented()
    }
    fn IncomingQueue(&self) -> windows_core::Result<IFaxAccountIncomingQueue> {
        self.not_implemented()
    }
    fn IncomingArchive(&self) -> windows_core::Result<IFaxAccountIncomingArchive> {
        self.not_implemented()
    }
    fn OutgoingArchive(&self) -> windows_core::Result<IFaxAccountOutgoingArchive> {
        self.not_implemented()
    }
}

impl IFaxAccountIncomingArchive_Impl for FaxContractMock_Impl {
    fn SizeLow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SizeHigh(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMessages(&self, lprefetchsize: i32) -> windows_core::Result<IFaxIncomingMessageIterator> {
        self.not_implemented()
    }
    fn GetMessage(
        &self,
        bstrmessageid: &windows_core::BSTR,
    ) -> windows_core::Result<IFaxIncomingMessage> {
        self.not_implemented()
    }
}

impl IFaxAccountIncomingQueue_Impl for FaxContractMock_Impl {
    fn GetJobs(&self) -> windows_core::Result<IFaxIncomingJobs> {
        self.not_implemented()
    }
    fn GetJob(&self, bstrjobid: &windows_core::BSTR) -> windows_core::Result<IFaxIncomingJob> {
        self.not_implemented()
    }
}

impl IFaxAccountNotify_Impl for FaxContractMock_Impl {
    fn OnIncomingJobAdded(
        &self,
        pfaxaccount: windows_core::Ref<'_, IFaxAccount>,
        bstrjobid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnIncomingJobRemoved(
        &self,
        pfaxaccount: windows_core::Ref<'_, IFaxAccount>,
        bstrjobid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnIncomingJobChanged(
        &self,
        pfaxaccount: windows_core::Ref<'_, IFaxAccount>,
        bstrjobid: &windows_core::BSTR,
        pjobstatus: windows_core::Ref<'_, IFaxJobStatus>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutgoingJobAdded(
        &self,
        pfaxaccount: windows_core::Ref<'_, IFaxAccount>,
        bstrjobid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutgoingJobRemoved(
        &self,
        pfaxaccount: windows_core::Ref<'_, IFaxAccount>,
        bstrjobid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutgoingJobChanged(
        &self,
        pfaxaccount: windows_core::Ref<'_, IFaxAccount>,
        bstrjobid: &windows_core::BSTR,
        pjobstatus: windows_core::Ref<'_, IFaxJobStatus>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnIncomingMessageAdded(
        &self,
        pfaxaccount: windows_core::Ref<'_, IFaxAccount>,
        bstrmessageid: &windows_core::BSTR,
        faddedtoreceivefolder: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnIncomingMessageRemoved(
        &self,
        pfaxaccount: windows_core::Ref<'_, IFaxAccount>,
        bstrmessageid: &windows_core::BSTR,
        fremovedfromreceivefolder: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutgoingMessageAdded(
        &self,
        pfaxaccount: windows_core::Ref<'_, IFaxAccount>,
        bstrmessageid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutgoingMessageRemoved(
        &self,
        pfaxaccount: windows_core::Ref<'_, IFaxAccount>,
        bstrmessageid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnServerShutDown(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxAccountOutgoingArchive_Impl for FaxContractMock_Impl {
    fn SizeLow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SizeHigh(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMessages(&self, lprefetchsize: i32) -> windows_core::Result<IFaxOutgoingMessageIterator> {
        self.not_implemented()
    }
    fn GetMessage(
        &self,
        bstrmessageid: &windows_core::BSTR,
    ) -> windows_core::Result<IFaxOutgoingMessage> {
        self.not_implemented()
    }
}

impl IFaxAccountOutgoingQueue_Impl for FaxContractMock_Impl {
    fn GetJobs(&self) -> windows_core::Result<IFaxOutgoingJobs> {
        self.not_implemented()
    }
    fn GetJob(&self, bstrjobid: &windows_core::BSTR) -> windows_core::Result<IFaxOutgoingJob> {
        self.not_implemented()
    }
}

impl IFaxAccountSet_Impl for FaxContractMock_Impl {
    fn GetAccounts(&self) -> windows_core::Result<IFaxAccounts> {
        self.not_implemented()
    }
    fn GetAccount(
        &self,
        bstraccountname: &windows_core::BSTR,
    ) -> windows_core::Result<IFaxAccount> {
        self.not_implemented()
    }
    fn AddAccount(
        &self,
        bstraccountname: &windows_core::BSTR,
    ) -> windows_core::Result<IFaxAccount> {
        self.not_implemented()
    }
    fn RemoveAccount(&self, bstraccountname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxAccounts_Impl for FaxContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        vindex: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IFaxAccount> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IFaxActivity_Impl for FaxContractMock_Impl {
    fn IncomingMessages(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RoutingMessages(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn OutgoingMessages(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn QueuedMessages(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxActivityLogging_Impl for FaxContractMock_Impl {
    fn LogIncoming(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetLogIncoming(
        &self,
        blogincoming: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogOutgoing(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetLogOutgoing(
        &self,
        blogoutgoing: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DatabasePath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDatabasePath(&self, bstrdatabasepath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxConfiguration_Impl for FaxContractMock_Impl {
    fn UseArchive(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUseArchive(
        &self,
        busearchive: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ArchiveLocation(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetArchiveLocation(
        &self,
        bstrarchivelocation: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SizeQuotaWarning(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSizeQuotaWarning(
        &self,
        bsizequotawarning: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HighQuotaWaterMark(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHighQuotaWaterMark(&self, lhighquotawatermark: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LowQuotaWaterMark(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLowQuotaWaterMark(&self, llowquotawatermark: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ArchiveAgeLimit(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetArchiveAgeLimit(&self, larchiveagelimit: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ArchiveSizeLow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ArchiveSizeHigh(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn OutgoingQueueBlocked(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetOutgoingQueueBlocked(
        &self,
        boutgoingblocked: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutgoingQueuePaused(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetOutgoingQueuePaused(
        &self,
        boutgoingpaused: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowPersonalCoverPages(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowPersonalCoverPages(
        &self,
        ballowpersonalcoverpages: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseDeviceTSID(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUseDeviceTSID(
        &self,
        busedevicetsid: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Retries(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRetries(&self, lretries: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RetryDelay(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRetryDelay(&self, lretrydelay: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DiscountRateStart(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetDiscountRateStart(&self, datediscountratestart: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DiscountRateEnd(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetDiscountRateEnd(&self, datediscountrateend: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutgoingQueueAgeLimit(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetOutgoingQueueAgeLimit(&self, loutgoingqueueagelimit: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Branding(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetBranding(
        &self,
        bbranding: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IncomingQueueBlocked(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIncomingQueueBlocked(
        &self,
        bincomingblocked: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoCreateAccountOnConnect(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoCreateAccountOnConnect(
        &self,
        bautocreateaccountonconnect: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IncomingFaxesArePublic(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIncomingFaxesArePublic(
        &self,
        bincomingfaxesarepublic: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxDevice_Impl for FaxContractMock_Impl {
    fn Id(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DeviceName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ProviderUniqueName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PoweredOff(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ReceivingNow(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SendingNow(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn UsedRoutingMethods(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSendEnabled(
        &self,
        bsendenabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceiveMode(&self) -> windows_core::Result<FAX_DEVICE_RECEIVE_MODE_ENUM> {
        self.not_implemented()
    }
    fn SetReceiveMode(
        &self,
        receivemode: FAX_DEVICE_RECEIVE_MODE_ENUM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RingsBeforeAnswer(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRingsBeforeAnswer(&self, lringsbeforeanswer: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCSID(&self, bstrcsid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTSID(&self, bstrtsid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionProperty(
        &self,
        bstrguid: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetExtensionProperty(
        &self,
        bstrguid: &windows_core::BSTR,
        vproperty: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseRoutingMethod(
        &self,
        bstrmethodguid: &windows_core::BSTR,
        buse: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RingingNow(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn AnswerCall(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxDeviceIds_Impl for FaxContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(&self, lindex: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(&self, ldeviceid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, lindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOrder(&self, ldeviceid: i32, lneworder: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxDeviceProvider_Impl for FaxContractMock_Impl {
    fn FriendlyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ImageName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UniqueName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TapiProviderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MajorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MinorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MajorBuild(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MinorBuild(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Debug(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<FAX_PROVIDER_STATUS_ENUM> {
        self.not_implemented()
    }
    fn InitErrorCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DeviceIds(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IFaxDeviceProviders_Impl for FaxContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        vindex: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IFaxDeviceProvider> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IFaxDevices_Impl for FaxContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        vindex: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IFaxDevice> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_ItemById(&self, lid: i32) -> windows_core::Result<IFaxDevice> {
        self.not_implemented()
    }
}

impl IFaxDocument_Impl for FaxContractMock_Impl {
    fn Body(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetBody(&self, bstrbody: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Sender(&self) -> windows_core::Result<IFaxSender> {
        self.not_implemented()
    }
    fn Recipients(&self) -> windows_core::Result<IFaxRecipients> {
        self.not_implemented()
    }
    fn CoverPage(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCoverPage(&self, bstrcoverpage: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Subject(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSubject(&self, bstrsubject: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Note(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetNote(&self, bstrnote: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScheduleTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetScheduleTime(&self, datescheduletime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceiptAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetReceiptAddress(
        &self,
        bstrreceiptaddress: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DocumentName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDocumentName(&self, bstrdocumentname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CallHandle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCallHandle(&self, lcallhandle: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoverPageType(&self) -> windows_core::Result<FAX_COVERPAGE_TYPE_ENUM> {
        self.not_implemented()
    }
    fn SetCoverPageType(&self, coverpagetype: FAX_COVERPAGE_TYPE_ENUM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScheduleType(&self) -> windows_core::Result<FAX_SCHEDULE_TYPE_ENUM> {
        self.not_implemented()
    }
    fn SetScheduleType(&self, scheduletype: FAX_SCHEDULE_TYPE_ENUM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceiptType(&self) -> windows_core::Result<FAX_RECEIPT_TYPE_ENUM> {
        self.not_implemented()
    }
    fn SetReceiptType(&self, receipttype: FAX_RECEIPT_TYPE_ENUM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GroupBroadcastReceipts(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetGroupBroadcastReceipts(
        &self,
        busegrouping: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<FAX_PRIORITY_TYPE_ENUM> {
        self.not_implemented()
    }
    fn SetPriority(&self, priority: FAX_PRIORITY_TYPE_ENUM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TapiConnection(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn putref_TapiConnection(
        &self,
        ptapiconnection: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Submit(
        &self,
        bstrfaxservername: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ConnectedSubmit(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer>,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AttachFaxToReceipt(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAttachFaxToReceipt(
        &self,
        battachfax: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxDocument2_Impl for FaxContractMock_Impl {
    fn SubmissionId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Bodies(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetBodies(
        &self,
        vbodies: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Submit2(
        &self,
        bstrfaxservername: &windows_core::BSTR,
        pvfaxoutgoingjobids: *mut windows::Win32::System::Variant::VARIANT,
        plerrorbodyfile: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectedSubmit2(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer>,
        pvfaxoutgoingjobids: *mut windows::Win32::System::Variant::VARIANT,
        plerrorbodyfile: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxEventLogging_Impl for FaxContractMock_Impl {
    fn InitEventsLevel(&self) -> windows_core::Result<FAX_LOG_LEVEL_ENUM> {
        self.not_implemented()
    }
    fn SetInitEventsLevel(&self, initeventlevel: FAX_LOG_LEVEL_ENUM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InboundEventsLevel(&self) -> windows_core::Result<FAX_LOG_LEVEL_ENUM> {
        self.not_implemented()
    }
    fn SetInboundEventsLevel(
        &self,
        inboundeventlevel: FAX_LOG_LEVEL_ENUM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutboundEventsLevel(&self) -> windows_core::Result<FAX_LOG_LEVEL_ENUM> {
        self.not_implemented()
    }
    fn SetOutboundEventsLevel(
        &self,
        outboundeventlevel: FAX_LOG_LEVEL_ENUM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GeneralEventsLevel(&self) -> windows_core::Result<FAX_LOG_LEVEL_ENUM> {
        self.not_implemented()
    }
    fn SetGeneralEventsLevel(
        &self,
        generaleventlevel: FAX_LOG_LEVEL_ENUM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxFolders_Impl for FaxContractMock_Impl {
    fn OutgoingQueue(&self) -> windows_core::Result<IFaxOutgoingQueue> {
        self.not_implemented()
    }
    fn IncomingQueue(&self) -> windows_core::Result<IFaxIncomingQueue> {
        self.not_implemented()
    }
    fn IncomingArchive(&self) -> windows_core::Result<IFaxIncomingArchive> {
        self.not_implemented()
    }
    fn OutgoingArchive(&self) -> windows_core::Result<IFaxOutgoingArchive> {
        self.not_implemented()
    }
}

impl IFaxInboundRouting_Impl for FaxContractMock_Impl {
    fn GetExtensions(&self) -> windows_core::Result<IFaxInboundRoutingExtensions> {
        self.not_implemented()
    }
    fn GetMethods(&self) -> windows_core::Result<IFaxInboundRoutingMethods> {
        self.not_implemented()
    }
}

impl IFaxInboundRoutingExtension_Impl for FaxContractMock_Impl {
    fn FriendlyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ImageName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UniqueName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MajorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MinorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MajorBuild(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MinorBuild(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Debug(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<FAX_PROVIDER_STATUS_ENUM> {
        self.not_implemented()
    }
    fn InitErrorCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Methods(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IFaxInboundRoutingExtensions_Impl for FaxContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        vindex: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IFaxInboundRoutingExtension> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IFaxInboundRoutingMethod_Impl for FaxContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GUID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn FunctionName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ExtensionFriendlyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ExtensionImageName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPriority(&self, lpriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxInboundRoutingMethods_Impl for FaxContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        vindex: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IFaxInboundRoutingMethod> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IFaxIncomingArchive_Impl for FaxContractMock_Impl {
    fn UseArchive(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUseArchive(
        &self,
        busearchive: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ArchiveFolder(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetArchiveFolder(&self, bstrarchivefolder: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SizeQuotaWarning(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSizeQuotaWarning(
        &self,
        bsizequotawarning: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HighQuotaWaterMark(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHighQuotaWaterMark(&self, lhighquotawatermark: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LowQuotaWaterMark(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLowQuotaWaterMark(&self, llowquotawatermark: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AgeLimit(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAgeLimit(&self, lagelimit: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SizeLow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SizeHigh(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMessages(&self, lprefetchsize: i32) -> windows_core::Result<IFaxIncomingMessageIterator> {
        self.not_implemented()
    }
    fn GetMessage(
        &self,
        bstrmessageid: &windows_core::BSTR,
    ) -> windows_core::Result<IFaxIncomingMessage> {
        self.not_implemented()
    }
}

impl IFaxIncomingJob_Impl for FaxContractMock_Impl {
    fn Size(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentPage(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DeviceId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<FAX_JOB_STATUS_ENUM> {
        self.not_implemented()
    }
    fn ExtendedStatusCode(&self) -> windows_core::Result<FAX_JOB_EXTENDED_STATUS_ENUM> {
        self.not_implemented()
    }
    fn ExtendedStatus(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AvailableOperations(&self) -> windows_core::Result<FAX_JOB_OPERATIONS_ENUM> {
        self.not_implemented()
    }
    fn Retries(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TransmissionStart(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn TransmissionEnd(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CallerId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RoutingInformation(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn JobType(&self) -> windows_core::Result<FAX_JOB_TYPE_ENUM> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyTiff(&self, bstrtiffpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxIncomingJobs_Impl for FaxContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        vindex: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IFaxIncomingJob> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IFaxIncomingMessage_Impl for FaxContractMock_Impl {
    fn Id(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Pages(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Size(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DeviceName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Retries(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TransmissionStart(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn TransmissionEnd(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CallerId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RoutingInformation(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CopyTiff(&self, bstrtiffpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxIncomingMessage2_Impl for FaxContractMock_Impl {
    fn Subject(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSubject(&self, bstrsubject: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SenderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSenderName(&self, bstrsendername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SenderFaxNumber(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSenderFaxNumber(
        &self,
        bstrsenderfaxnumber: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HasCoverPage(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetHasCoverPage(
        &self,
        bhascoverpage: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Recipients(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRecipients(&self, bstrrecipients: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WasReAssigned(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Read(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetRead(&self, bread: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReAssign(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxIncomingMessageIterator_Impl for FaxContractMock_Impl {
    fn Message(&self) -> windows_core::Result<IFaxIncomingMessage> {
        self.not_implemented()
    }
    fn PrefetchSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPrefetchSize(&self, lprefetchsize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AtEOF(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MoveFirst(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveNext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxIncomingQueue_Impl for FaxContractMock_Impl {
    fn Blocked(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetBlocked(
        &self,
        bblocked: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetJobs(&self) -> windows_core::Result<IFaxIncomingJobs> {
        self.not_implemented()
    }
    fn GetJob(&self, bstrjobid: &windows_core::BSTR) -> windows_core::Result<IFaxIncomingJob> {
        self.not_implemented()
    }
}

impl IFaxJobStatus_Impl for FaxContractMock_Impl {
    fn Status(&self) -> windows_core::Result<FAX_JOB_STATUS_ENUM> {
        self.not_implemented()
    }
    fn Pages(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Size(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentPage(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DeviceId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ExtendedStatusCode(&self) -> windows_core::Result<FAX_JOB_EXTENDED_STATUS_ENUM> {
        self.not_implemented()
    }
    fn ExtendedStatus(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AvailableOperations(&self) -> windows_core::Result<FAX_JOB_OPERATIONS_ENUM> {
        self.not_implemented()
    }
    fn Retries(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn JobType(&self) -> windows_core::Result<FAX_JOB_TYPE_ENUM> {
        self.not_implemented()
    }
    fn ScheduledTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn TransmissionStart(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn TransmissionEnd(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CallerId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RoutingInformation(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IFaxLoggingOptions_Impl for FaxContractMock_Impl {
    fn EventLogging(&self) -> windows_core::Result<IFaxEventLogging> {
        self.not_implemented()
    }
    fn ActivityLogging(&self) -> windows_core::Result<IFaxActivityLogging> {
        self.not_implemented()
    }
}

impl IFaxOutboundRouting_Impl for FaxContractMock_Impl {
    fn GetGroups(&self) -> windows_core::Result<IFaxOutboundRoutingGroups> {
        self.not_implemented()
    }
    fn GetRules(&self) -> windows_core::Result<IFaxOutboundRoutingRules> {
        self.not_implemented()
    }
}

impl IFaxOutboundRoutingGroup_Impl for FaxContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<FAX_GROUP_STATUS_ENUM> {
        self.not_implemented()
    }
    fn DeviceIds(&self) -> windows_core::Result<IFaxDeviceIds> {
        self.not_implemented()
    }
}

impl IFaxOutboundRoutingGroups_Impl for FaxContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        vindex: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IFaxOutboundRoutingGroup> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<IFaxOutboundRoutingGroup> {
        self.not_implemented()
    }
    fn Remove(
        &self,
        vindex: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxOutboundRoutingRule_Impl for FaxContractMock_Impl {
    fn CountryCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AreaCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<FAX_RULE_STATUS_ENUM> {
        self.not_implemented()
    }
    fn UseDevice(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUseDevice(
        &self,
        busedevice: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeviceId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDeviceId(&self, deviceid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GroupName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetGroupName(&self, bstrgroupname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxOutboundRoutingRules_Impl for FaxContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(&self, lindex: i32) -> windows_core::Result<IFaxOutboundRoutingRule> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ItemByCountryAndArea(
        &self,
        lcountrycode: i32,
        lareacode: i32,
    ) -> windows_core::Result<IFaxOutboundRoutingRule> {
        self.not_implemented()
    }
    fn RemoveByCountryAndArea(
        &self,
        lcountrycode: i32,
        lareacode: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, lindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Add(
        &self,
        lcountrycode: i32,
        lareacode: i32,
        busedevice: windows::Win32::Foundation::VARIANT_BOOL,
        bstrgroupname: &windows_core::BSTR,
        ldeviceid: i32,
    ) -> windows_core::Result<IFaxOutboundRoutingRule> {
        self.not_implemented()
    }
}

impl IFaxOutgoingArchive_Impl for FaxContractMock_Impl {
    fn UseArchive(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUseArchive(
        &self,
        busearchive: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ArchiveFolder(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetArchiveFolder(&self, bstrarchivefolder: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SizeQuotaWarning(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSizeQuotaWarning(
        &self,
        bsizequotawarning: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HighQuotaWaterMark(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHighQuotaWaterMark(&self, lhighquotawatermark: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LowQuotaWaterMark(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLowQuotaWaterMark(&self, llowquotawatermark: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AgeLimit(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAgeLimit(&self, lagelimit: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SizeLow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SizeHigh(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMessages(&self, lprefetchsize: i32) -> windows_core::Result<IFaxOutgoingMessageIterator> {
        self.not_implemented()
    }
    fn GetMessage(
        &self,
        bstrmessageid: &windows_core::BSTR,
    ) -> windows_core::Result<IFaxOutgoingMessage> {
        self.not_implemented()
    }
}

impl IFaxOutgoingJob_Impl for FaxContractMock_Impl {
    fn Subject(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DocumentName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Pages(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Size(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SubmissionId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn OriginalScheduledTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SubmissionTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn ReceiptType(&self) -> windows_core::Result<FAX_RECEIPT_TYPE_ENUM> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<FAX_PRIORITY_TYPE_ENUM> {
        self.not_implemented()
    }
    fn Sender(&self) -> windows_core::Result<IFaxSender> {
        self.not_implemented()
    }
    fn Recipient(&self) -> windows_core::Result<IFaxRecipient> {
        self.not_implemented()
    }
    fn CurrentPage(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DeviceId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<FAX_JOB_STATUS_ENUM> {
        self.not_implemented()
    }
    fn ExtendedStatusCode(&self) -> windows_core::Result<FAX_JOB_EXTENDED_STATUS_ENUM> {
        self.not_implemented()
    }
    fn ExtendedStatus(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AvailableOperations(&self) -> windows_core::Result<FAX_JOB_OPERATIONS_ENUM> {
        self.not_implemented()
    }
    fn Retries(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ScheduledTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn TransmissionStart(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn TransmissionEnd(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GroupBroadcastReceipts(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Restart(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyTiff(&self, bstrtiffpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxOutgoingJob2_Impl for FaxContractMock_Impl {
    fn HasCoverPage(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ReceiptAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ScheduleType(&self) -> windows_core::Result<FAX_SCHEDULE_TYPE_ENUM> {
        self.not_implemented()
    }
}

impl IFaxOutgoingJobs_Impl for FaxContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        vindex: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IFaxOutgoingJob> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IFaxOutgoingMessage_Impl for FaxContractMock_Impl {
    fn SubmissionId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Subject(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DocumentName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Retries(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Pages(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Size(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn OriginalScheduledTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SubmissionTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<FAX_PRIORITY_TYPE_ENUM> {
        self.not_implemented()
    }
    fn Sender(&self) -> windows_core::Result<IFaxSender> {
        self.not_implemented()
    }
    fn Recipient(&self) -> windows_core::Result<IFaxRecipient> {
        self.not_implemented()
    }
    fn DeviceName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TransmissionStart(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn TransmissionEnd(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CopyTiff(&self, bstrtiffpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxOutgoingMessage2_Impl for FaxContractMock_Impl {
    fn HasCoverPage(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ReceiptType(&self) -> windows_core::Result<FAX_RECEIPT_TYPE_ENUM> {
        self.not_implemented()
    }
    fn ReceiptAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Read(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetRead(&self, bread: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxOutgoingMessageIterator_Impl for FaxContractMock_Impl {
    fn Message(&self) -> windows_core::Result<IFaxOutgoingMessage> {
        self.not_implemented()
    }
    fn AtEOF(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn PrefetchSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPrefetchSize(&self, lprefetchsize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveFirst(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveNext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxOutgoingQueue_Impl for FaxContractMock_Impl {
    fn Blocked(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetBlocked(
        &self,
        bblocked: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Paused(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetPaused(
        &self,
        bpaused: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowPersonalCoverPages(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowPersonalCoverPages(
        &self,
        ballowpersonalcoverpages: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseDeviceTSID(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUseDeviceTSID(
        &self,
        busedevicetsid: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Retries(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRetries(&self, lretries: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RetryDelay(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRetryDelay(&self, lretrydelay: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DiscountRateStart(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetDiscountRateStart(&self, datediscountratestart: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DiscountRateEnd(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetDiscountRateEnd(&self, datediscountrateend: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AgeLimit(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAgeLimit(&self, lagelimit: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Branding(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetBranding(
        &self,
        bbranding: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetJobs(&self) -> windows_core::Result<IFaxOutgoingJobs> {
        self.not_implemented()
    }
    fn GetJob(&self, bstrjobid: &windows_core::BSTR) -> windows_core::Result<IFaxOutgoingJob> {
        self.not_implemented()
    }
}

impl IFaxReceiptOptions_Impl for FaxContractMock_Impl {
    fn AuthenticationType(&self) -> windows_core::Result<FAX_SMTP_AUTHENTICATION_TYPE_ENUM> {
        self.not_implemented()
    }
    fn SetAuthenticationType(
        &self,
        r#type: FAX_SMTP_AUTHENTICATION_TYPE_ENUM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SMTPServer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSMTPServer(&self, bstrsmtpserver: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SMTPPort(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSMTPPort(&self, lsmtpport: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SMTPSender(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSMTPSender(&self, bstrsmtpsender: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SMTPUser(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSMTPUser(&self, bstrsmtpuser: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowedReceipts(&self) -> windows_core::Result<FAX_RECEIPT_TYPE_ENUM> {
        self.not_implemented()
    }
    fn SetAllowedReceipts(
        &self,
        allowedreceipts: FAX_RECEIPT_TYPE_ENUM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SMTPPassword(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSMTPPassword(&self, bstrsmtppassword: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseForInboundRouting(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUseForInboundRouting(
        &self,
        buseforinboundrouting: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxRecipient_Impl for FaxContractMock_Impl {
    fn FaxNumber(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFaxNumber(&self, bstrfaxnumber: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxRecipients_Impl for FaxContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(&self, lindex: i32) -> windows_core::Result<IFaxRecipient> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(
        &self,
        bstrfaxnumber: &windows_core::BSTR,
        bstrrecipientname: &windows_core::BSTR,
    ) -> windows_core::Result<IFaxRecipient> {
        self.not_implemented()
    }
    fn Remove(&self, lindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxSecurity_Impl for FaxContractMock_Impl {
    fn Descriptor(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetDescriptor(
        &self,
        vdescriptor: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GrantedRights(&self) -> windows_core::Result<FAX_ACCESS_RIGHTS_ENUM> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InformationType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetInformationType(&self, linformationtype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxSecurity2_Impl for FaxContractMock_Impl {
    fn Descriptor(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetDescriptor(
        &self,
        vdescriptor: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GrantedRights(&self) -> windows_core::Result<FAX_ACCESS_RIGHTS_ENUM_2> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InformationType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetInformationType(&self, linformationtype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxSender_Impl for FaxContractMock_Impl {
    fn BillingCode(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetBillingCode(&self, bstrbillingcode: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn City(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCity(&self, bstrcity: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Company(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCompany(&self, bstrcompany: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Country(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCountry(&self, bstrcountry: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Department(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDepartment(&self, bstrdepartment: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Email(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetEmail(&self, bstremail: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FaxNumber(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFaxNumber(&self, bstrfaxnumber: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HomePhone(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetHomePhone(&self, bstrhomephone: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTSID(&self, bstrtsid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OfficePhone(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOfficePhone(&self, bstrofficephone: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OfficeLocation(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOfficeLocation(
        &self,
        bstrofficelocation: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetState(&self, bstrstate: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StreetAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetStreetAddress(&self, bstrstreetaddress: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Title(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTitle(&self, bstrtitle: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ZipCode(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetZipCode(&self, bstrzipcode: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadDefaultSender(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveDefaultSender(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFaxServer_Impl for FaxContractMock_Impl {
    fn Connect(&self, bstrservername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ServerName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDeviceProviders(&self) -> windows_core::Result<IFaxDeviceProviders> {
        self.not_implemented()
    }
    fn GetDevices(&self) -> windows_core::Result<IFaxDevices> {
        self.not_implemented()
    }
    fn InboundRouting(&self) -> windows_core::Result<IFaxInboundRouting> {
        self.not_implemented()
    }
    fn Folders(&self) -> windows_core::Result<IFaxFolders> {
        self.not_implemented()
    }
    fn LoggingOptions(&self) -> windows_core::Result<IFaxLoggingOptions> {
        self.not_implemented()
    }
    fn MajorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MinorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MajorBuild(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MinorBuild(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Debug(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Activity(&self) -> windows_core::Result<IFaxActivity> {
        self.not_implemented()
    }
    fn OutboundRouting(&self) -> windows_core::Result<IFaxOutboundRouting> {
        self.not_implemented()
    }
    fn ReceiptOptions(&self) -> windows_core::Result<IFaxReceiptOptions> {
        self.not_implemented()
    }
    fn Security(&self) -> windows_core::Result<IFaxSecurity> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionProperty(
        &self,
        bstrguid: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetExtensionProperty(
        &self,
        bstrguid: &windows_core::BSTR,
        vproperty: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ListenToServerEvents(
        &self,
        eventtypes: FAX_SERVER_EVENTS_TYPE_ENUM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterDeviceProvider(
        &self,
        bstrguid: &windows_core::BSTR,
        bstrfriendlyname: &windows_core::BSTR,
        bstrimagename: &windows_core::BSTR,
        tspname: &windows_core::BSTR,
        lfspiversion: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterDeviceProvider(
        &self,
        bstruniquename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterInboundRoutingExtension(
        &self,
        bstrextensionname: &windows_core::BSTR,
        bstrfriendlyname: &windows_core::BSTR,
        bstrimagename: &windows_core::BSTR,
        vmethods: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterInboundRoutingExtension(
        &self,
        bstrextensionuniquename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisteredEvents(&self) -> windows_core::Result<FAX_SERVER_EVENTS_TYPE_ENUM> {
        self.not_implemented()
    }
    fn APIVersion(&self) -> windows_core::Result<FAX_SERVER_APIVERSION_ENUM> {
        self.not_implemented()
    }
}

impl IFaxServer2_Impl for FaxContractMock_Impl {
    fn Configuration(&self) -> windows_core::Result<IFaxConfiguration> {
        self.not_implemented()
    }
    fn CurrentAccount(&self) -> windows_core::Result<IFaxAccount> {
        self.not_implemented()
    }
    fn FaxAccountSet(&self) -> windows_core::Result<IFaxAccountSet> {
        self.not_implemented()
    }
    fn Security2(&self) -> windows_core::Result<IFaxSecurity2> {
        self.not_implemented()
    }
}

impl IFaxServerNotify2_Impl for FaxContractMock_Impl {
    fn OnIncomingJobAdded(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        bstrjobid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnIncomingJobRemoved(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        bstrjobid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnIncomingJobChanged(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        bstrjobid: &windows_core::BSTR,
        pjobstatus: windows_core::Ref<'_, IFaxJobStatus>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutgoingJobAdded(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        bstrjobid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutgoingJobRemoved(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        bstrjobid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutgoingJobChanged(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        bstrjobid: &windows_core::BSTR,
        pjobstatus: windows_core::Ref<'_, IFaxJobStatus>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnIncomingMessageAdded(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        bstrmessageid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnIncomingMessageRemoved(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        bstrmessageid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutgoingMessageAdded(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        bstrmessageid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutgoingMessageRemoved(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        bstrmessageid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnReceiptOptionsChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnActivityLoggingConfigChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSecurityConfigChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEventLoggingConfigChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutgoingQueueConfigChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutgoingArchiveConfigChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnIncomingArchiveConfigChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDevicesConfigChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutboundRoutingGroupsConfigChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutboundRoutingRulesConfigChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnServerActivityChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        lincomingmessages: i32,
        lroutingmessages: i32,
        loutgoingmessages: i32,
        lqueuedmessages: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnQueuesStatusChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        boutgoingqueueblocked: windows::Win32::Foundation::VARIANT_BOOL,
        boutgoingqueuepaused: windows::Win32::Foundation::VARIANT_BOOL,
        bincomingqueueblocked: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnNewCall(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        lcallid: i32,
        ldeviceid: i32,
        bstrcallerid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnServerShutDown(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDeviceStatusChange(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
        ldeviceid: i32,
        bpoweredoff: windows::Win32::Foundation::VARIANT_BOOL,
        bsending: windows::Win32::Foundation::VARIANT_BOOL,
        breceiving: windows::Win32::Foundation::VARIANT_BOOL,
        bringing: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnGeneralServerConfigChanged(
        &self,
        pfaxserver: windows_core::Ref<'_, IFaxServer2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStiDevice_Impl for FaxContractMock_Impl {
    fn Initialize(
        &self,
        hinst: windows::Win32::Foundation::HINSTANCE,
        pwszdevicename: &windows_core::PCWSTR,
        dwversion: u32,
        dwmode: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCapabilities(&self, pdevcaps: *mut STI_DEV_CAPS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self, pdevstatus: *mut STI_DEVICE_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeviceReset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Diagnostic(&self, pbuffer: *mut STI_DIAG) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Escape(
        &self,
        escapefunction: u32,
        lpindata: *const core::ffi::c_void,
        cbindatasize: u32,
        poutdata: *mut core::ffi::c_void,
        dwoutdatasize: u32,
        pdwactualdata: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastError(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn LockDevice(&self, dwtimeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnLockDevice(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawReadData(
        &self,
        lpbuffer: *mut core::ffi::c_void,
        lpdwnumberofbytes: *mut u32,
        lpoverlapped: *const windows::Win32::System::IO::OVERLAPPED,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawWriteData(
        &self,
        lpbuffer: *const core::ffi::c_void,
        nnumberofbytes: u32,
        lpoverlapped: *const windows::Win32::System::IO::OVERLAPPED,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawReadCommand(
        &self,
        lpbuffer: *mut core::ffi::c_void,
        lpdwnumberofbytes: *mut u32,
        lpoverlapped: *const windows::Win32::System::IO::OVERLAPPED,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawWriteCommand(
        &self,
        lpbuffer: *const core::ffi::c_void,
        nnumberofbytes: u32,
        lpoverlapped: *const windows::Win32::System::IO::OVERLAPPED,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Subscribe(&self, lpsubsribe: *mut STISUBSCRIBE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastNotificationData(&self, lpnotify: *mut STINOTIFY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnSubscribe(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastErrorInfo(&self, plasterrorinfo: *mut _ERROR_INFOW) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStiDeviceControl_Impl for FaxContractMock_Impl {
    fn Initialize(
        &self,
        dwdevicetype: u32,
        dwmode: u32,
        pwszportname: &windows_core::PCWSTR,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawReadData(
        &self,
        lpbuffer: *mut core::ffi::c_void,
        lpdwnumberofbytes: *mut u32,
        lpoverlapped: *mut windows::Win32::System::IO::OVERLAPPED,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawWriteData(
        &self,
        lpbuffer: *mut core::ffi::c_void,
        nnumberofbytes: u32,
        lpoverlapped: *mut windows::Win32::System::IO::OVERLAPPED,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawReadCommand(
        &self,
        lpbuffer: *mut core::ffi::c_void,
        lpdwnumberofbytes: *mut u32,
        lpoverlapped: *mut windows::Win32::System::IO::OVERLAPPED,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawWriteCommand(
        &self,
        lpbuffer: *mut core::ffi::c_void,
        nnumberofbytes: u32,
        lpoverlapped: *mut windows::Win32::System::IO::OVERLAPPED,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawDeviceControl(
        &self,
        escapefunction: u32,
        lpindata: *mut core::ffi::c_void,
        cbindatasize: u32,
        poutdata: *mut core::ffi::c_void,
        dwoutdatasize: u32,
        pdwactualdata: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastError(&self, lpdwlasterror: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMyDevicePortName(
        &self,
        lpszdevicepath: windows_core::PWSTR,
        cwdevicepathsize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMyDeviceHandle(
        &self,
        lph: *mut windows::Win32::Foundation::HANDLE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMyDeviceOpenMode(&self, pdwopenmode: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteToErrorLog(
        &self,
        dwmessagetype: u32,
        pszmessage: &windows_core::PCWSTR,
        dwerrorcode: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStiUSD_Impl for FaxContractMock_Impl {
    fn Initialize(
        &self,
        pheldcb: windows_core::Ref<'_, IStiDeviceControl>,
        dwstiversion: u32,
        hparameterskey: windows::Win32::System::Registry::HKEY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCapabilities(&self) -> windows_core::Result<STI_USD_CAPS> {
        self.not_implemented()
    }
    fn GetStatus(&self, pdevstatus: *mut STI_DEVICE_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeviceReset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Diagnostic(&self, pbuffer: *mut STI_DIAG) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Escape(
        &self,
        escapefunction: u32,
        lpindata: *const core::ffi::c_void,
        cbindatasize: u32,
        poutdata: *mut core::ffi::c_void,
        cboutdatasize: u32,
        pdwactualdata: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastError(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn LockDevice(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnLockDevice(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawReadData(
        &self,
        lpbuffer: *mut core::ffi::c_void,
        lpdwnumberofbytes: *mut u32,
        lpoverlapped: *const windows::Win32::System::IO::OVERLAPPED,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawWriteData(
        &self,
        lpbuffer: *const core::ffi::c_void,
        nnumberofbytes: u32,
        lpoverlapped: *const windows::Win32::System::IO::OVERLAPPED,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawReadCommand(
        &self,
        lpbuffer: *mut core::ffi::c_void,
        lpdwnumberofbytes: *mut u32,
        lpoverlapped: *const windows::Win32::System::IO::OVERLAPPED,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RawWriteCommand(
        &self,
        lpbuffer: *const core::ffi::c_void,
        nnumberofbytes: u32,
        lpoverlapped: *const windows::Win32::System::IO::OVERLAPPED,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNotificationHandle(
        &self,
        hevent: windows::Win32::Foundation::HANDLE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotificationData(&self, lpnotify: *mut STINOTIFY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastErrorInfo(&self, plasterrorinfo: *mut _ERROR_INFOW) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStillImageW_Impl for FaxContractMock_Impl {
    fn Initialize(
        &self,
        hinst: windows::Win32::Foundation::HINSTANCE,
        dwversion: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeviceList(
        &self,
        dwtype: u32,
        dwflags: u32,
        pdwitemsreturned: *mut u32,
        ppbuffer: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeviceInfo(
        &self,
        pwszdevicename: &windows_core::PCWSTR,
        ppbuffer: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDevice(
        &self,
        pwszdevicename: &windows_core::PCWSTR,
        dwmode: u32,
        pdevice: windows_core::OutRef<'_, IStiDevice>,
        punkouter: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeviceValue(
        &self,
        pwszdevicename: &windows_core::PCWSTR,
        pvaluename: &windows_core::PCWSTR,
        ptype: *mut u32,
        pdata: *mut u8,
        cbdata: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDeviceValue(
        &self,
        pwszdevicename: &windows_core::PCWSTR,
        pvaluename: &windows_core::PCWSTR,
        r#type: u32,
        pdata: *const u8,
        cbdata: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSTILaunchInformation(
        &self,
        pwszdevicename: windows_core::PWSTR,
        pdweventcode: *mut u32,
        pwszeventname: windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterLaunchApplication(
        &self,
        pwszappname: &windows_core::PCWSTR,
        pwszcommandline: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterLaunchApplication(
        &self,
        pwszappname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableHwNotifications(
        &self,
        pwszdevicename: &windows_core::PCWSTR,
        bnewstate: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHwNotificationState(
        &self,
        pwszdevicename: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn RefreshDeviceBus(&self, pwszdevicename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LaunchApplicationForDevice(
        &self,
        pwszdevicename: &windows_core::PCWSTR,
        pwszappname: &windows_core::PCWSTR,
        pstinotify: *const STINOTIFY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetupDeviceParameters(
        &self,
        param0: *mut STI_DEVICE_INFORMATIONW,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteToErrorLog(
        &self,
        dwmessagetype: u32,
        pszmessage: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn fax_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(FaxContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IFaxAccount>();
            let _ = (interface.vtable().AccountName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Folders)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ListenToAccountEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisteredEvents)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IFaxAccountFolders>();
            let _ = (interface.vtable().OutgoingQueue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IncomingQueue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IncomingArchive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutgoingArchive)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxAccountIncomingArchive>();
            let _ = (interface.vtable().SizeLow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SizeHigh)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().GetMessages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxAccountIncomingQueue>();
            let _ = (interface.vtable().GetJobs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetJob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxAccountNotify>();
            let _ = (interface.vtable().OnIncomingJobAdded)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnIncomingJobRemoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnIncomingJobChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutgoingJobAdded)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutgoingJobRemoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutgoingJobChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnIncomingMessageAdded)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnIncomingMessageRemoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutgoingMessageAdded)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutgoingMessageRemoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnServerShutDown)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxAccountOutgoingArchive>();
            let _ = (interface.vtable().SizeLow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SizeHigh)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().GetMessages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxAccountOutgoingQueue>();
            let _ = (interface.vtable().GetJobs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetJob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxAccountSet>();
            let _ = (interface.vtable().GetAccounts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAccount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddAccount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAccount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxAccounts>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxActivity>();
            let _ = (interface.vtable().IncomingMessages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RoutingMessages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutgoingMessages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueuedMessages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxActivityLogging>();
            let _ = (interface.vtable().LogIncoming)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogIncoming)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogOutgoing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogOutgoing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DatabasePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDatabasePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxConfiguration>();
            let _ = (interface.vtable().UseArchive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseArchive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ArchiveLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetArchiveLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SizeQuotaWarning)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSizeQuotaWarning)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HighQuotaWaterMark)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetHighQuotaWaterMark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LowQuotaWaterMark)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetLowQuotaWaterMark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ArchiveAgeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetArchiveAgeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ArchiveSizeLow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ArchiveSizeHigh)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OutgoingQueueBlocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutgoingQueueBlocked)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OutgoingQueuePaused)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetOutgoingQueuePaused)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllowPersonalCoverPages)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllowPersonalCoverPages)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().UseDeviceTSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseDeviceTSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Retries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRetries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RetryDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRetryDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiscountRateStart)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDiscountRateStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiscountRateEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDiscountRateEnd)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OutgoingQueueAgeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutgoingQueueAgeLimit)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Branding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBranding)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IncomingQueueBlocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIncomingQueueBlocked)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AutoCreateAccountOnConnect)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAutoCreateAccountOnConnect)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().IncomingFaxesArePublic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIncomingFaxesArePublic)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxDevice>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderUniqueName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PoweredOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceivingNow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendingNow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UsedRoutingMethods)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSendEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiveMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReceiveMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RingsBeforeAnswer)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRingsBeforeAnswer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().GetExtensionProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetExtensionProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UseRoutingMethod)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RingingNow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AnswerCall)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxDeviceIds>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOrder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxDeviceProvider>();
            let _ = (interface.vtable().FriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ImageName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UniqueName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TapiProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MajorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MajorBuild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinorBuild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Debug)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitErrorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceIds)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxDeviceProviders>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxDevices>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_ItemById)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxDocument>();
            let _ = (interface.vtable().Body)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBody)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sender)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recipients)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CoverPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCoverPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Subject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Note)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNote)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScheduleTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScheduleTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiptAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReceiptAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DocumentName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDocumentName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCallHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CoverPageType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCoverPageType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScheduleType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScheduleType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiptType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReceiptType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GroupBroadcastReceipts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGroupBroadcastReceipts)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TapiConnection)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().putref_TapiConnection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Submit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ConnectedSubmit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AttachFaxToReceipt)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAttachFaxToReceipt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxDocument2>();
            let _ = (interface.vtable().SubmissionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Bodies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBodies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Submit2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ConnectedSubmit2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxEventLogging>();
            let _ = (interface.vtable().InitEventsLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitEventsLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InboundEventsLevel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetInboundEventsLevel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OutboundEventsLevel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetOutboundEventsLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GeneralEventsLevel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetGeneralEventsLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxFolders>();
            let _ = (interface.vtable().OutgoingQueue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IncomingQueue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IncomingArchive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutgoingArchive)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxInboundRouting>();
            let _ = (interface.vtable().GetExtensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMethods)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxInboundRoutingExtension>();
            let _ = (interface.vtable().FriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ImageName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UniqueName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MajorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MajorBuild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinorBuild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Debug)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitErrorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Methods)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxInboundRoutingExtensions>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxInboundRoutingMethod>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GUID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FunctionName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ExtensionFriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtensionImageName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxInboundRoutingMethods>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxIncomingArchive>();
            let _ = (interface.vtable().UseArchive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseArchive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ArchiveFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetArchiveFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SizeQuotaWarning)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSizeQuotaWarning)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HighQuotaWaterMark)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetHighQuotaWaterMark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LowQuotaWaterMark)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetLowQuotaWaterMark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AgeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAgeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SizeLow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SizeHigh)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().GetMessages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxIncomingJob>();
            let _ = (interface.vtable().Size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtendedStatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtendedStatus)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AvailableOperations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Retries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransmissionStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransmissionEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallerId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RoutingInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JobType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().CopyTiff)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxIncomingJobs>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxIncomingMessage>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Retries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransmissionStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransmissionEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallerId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RoutingInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyTiff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxIncomingMessage2>();
            let _ = (interface.vtable().Subject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSenderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderFaxNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSenderFaxNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HasCoverPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHasCoverPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recipients)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRecipients)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WasReAssigned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReAssign)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxIncomingMessageIterator>();
            let _ = (interface.vtable().Message)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrefetchSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrefetchSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AtEOF)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveFirst)(interface.as_raw());
            let _ = (interface.vtable().MoveNext)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxIncomingQueue>();
            let _ = (interface.vtable().Blocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBlocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().GetJobs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetJob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxJobStatus>();
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtendedStatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtendedStatus)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AvailableOperations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Retries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JobType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScheduledTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransmissionStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransmissionEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallerId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RoutingInformation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxLoggingOptions>();
            let _ = (interface.vtable().EventLogging)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActivityLogging)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxOutboundRouting>();
            let _ = (interface.vtable().GetGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRules)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxOutboundRoutingGroup>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceIds)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxOutboundRoutingGroups>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxOutboundRoutingRule>();
            let _ = (interface.vtable().CountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AreaCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDeviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GroupName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGroupName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxOutboundRoutingRules>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ItemByCountryAndArea)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveByCountryAndArea)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxOutgoingArchive>();
            let _ = (interface.vtable().UseArchive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseArchive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ArchiveFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetArchiveFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SizeQuotaWarning)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSizeQuotaWarning)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HighQuotaWaterMark)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetHighQuotaWaterMark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LowQuotaWaterMark)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetLowQuotaWaterMark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AgeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAgeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SizeLow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SizeHigh)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().GetMessages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxOutgoingJob>();
            let _ = (interface.vtable().Subject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DocumentName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubmissionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OriginalScheduledTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubmissionTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiptType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sender)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recipient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtendedStatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtendedStatus)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AvailableOperations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Retries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScheduledTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransmissionStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransmissionEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TSID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GroupBroadcastReceipts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().Restart)(interface.as_raw());
            let _ = (interface.vtable().CopyTiff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxOutgoingJob2>();
            let _ = (interface.vtable().HasCoverPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiptAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScheduleType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxOutgoingJobs>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxOutgoingMessage>();
            let _ = (interface.vtable().SubmissionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Subject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DocumentName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Retries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Size)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OriginalScheduledTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubmissionTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sender)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recipient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransmissionStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransmissionEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyTiff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxOutgoingMessage2>();
            let _ = (interface.vtable().HasCoverPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiptType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiptAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxOutgoingMessageIterator>();
            let _ = (interface.vtable().Message)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AtEOF)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrefetchSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrefetchSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveFirst)(interface.as_raw());
            let _ = (interface.vtable().MoveNext)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxOutgoingQueue>();
            let _ = (interface.vtable().Blocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBlocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Paused)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPaused)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllowPersonalCoverPages)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllowPersonalCoverPages)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().UseDeviceTSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseDeviceTSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Retries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRetries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RetryDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRetryDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiscountRateStart)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDiscountRateStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiscountRateEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDiscountRateEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AgeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAgeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Branding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBranding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().GetJobs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetJob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxReceiptOptions>();
            let _ = (interface.vtable().AuthenticationType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAuthenticationType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SMTPServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSMTPServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SMTPPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSMTPPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SMTPSender)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSMTPSender)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SMTPUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSMTPUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllowedReceipts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllowedReceipts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SMTPPassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSMTPPassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ =
                (interface.vtable().UseForInboundRouting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseForInboundRouting)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFaxRecipient>();
            let _ = (interface.vtable().FaxNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFaxNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxRecipients>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxSecurity>();
            let _ = (interface.vtable().Descriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GrantedRights)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().InformationType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInformationType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxSecurity2>();
            let _ = (interface.vtable().Descriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GrantedRights)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().InformationType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInformationType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxSender>();
            let _ = (interface.vtable().BillingCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBillingCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().City)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Company)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCompany)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Country)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCountry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Department)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDepartment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Email)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEmail)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FaxNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFaxNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HomePhone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHomePhone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OfficePhone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOfficePhone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OfficeLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOfficeLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StreetAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStreetAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ZipCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetZipCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadDefaultSender)(interface.as_raw());
            let _ = (interface.vtable().SaveDefaultSender)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFaxServer>();
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceProviders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDevices)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InboundRouting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Folders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoggingOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MajorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MajorBuild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinorBuild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Debug)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Activity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutboundRouting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiptOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Security)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
            let _ = (interface.vtable().GetExtensionProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetExtensionProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ListenToServerEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterDeviceProvider)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnregisterDeviceProvider)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RegisterInboundRoutingExtension)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnregisterInboundRoutingExtension)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RegisteredEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().APIVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxServer2>();
            let _ = (interface.vtable().Configuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAccount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FaxAccountSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Security2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFaxServerNotify2>();
            let _ = (interface.vtable().OnIncomingJobAdded)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnIncomingJobRemoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnIncomingJobChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutgoingJobAdded)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutgoingJobRemoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutgoingJobChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnIncomingMessageAdded)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnIncomingMessageRemoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutgoingMessageAdded)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutgoingMessageRemoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OnReceiptOptionsChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnActivityLoggingConfigChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OnSecurityConfigChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnEventLoggingConfigChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutgoingQueueConfigChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutgoingArchiveConfigChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnIncomingArchiveConfigChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OnDevicesConfigChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnOutboundRoutingGroupsConfigChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutboundRoutingRulesConfigChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnServerActivityChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnQueuesStatusChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnNewCall)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnServerShutDown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDeviceStatusChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnGeneralServerConfigChanged)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IStiDevice>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceReset)(interface.as_raw());
            let _ = (interface.vtable().Diagnostic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Escape)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLastError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LockDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnLockDevice)(interface.as_raw());
            let _ = (interface.vtable().RawReadData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RawWriteData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RawReadCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RawWriteCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Subscribe)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastNotificationData)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().UnSubscribe)(interface.as_raw());
            let _ = (interface.vtable().GetLastErrorInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStiDeviceControl>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RawReadData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RawWriteData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RawReadCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RawWriteCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RawDeviceControl)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLastError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMyDevicePortName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMyDeviceHandle)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetMyDeviceOpenMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteToErrorLog)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IStiUSD>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceReset)(interface.as_raw());
            let _ = (interface.vtable().Diagnostic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Escape)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLastError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LockDevice)(interface.as_raw());
            let _ = (interface.vtable().UnLockDevice)(interface.as_raw());
            let _ = (interface.vtable().RawReadData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RawWriteData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RawReadCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RawWriteCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetNotificationHandle)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetNotificationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastErrorInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStillImageW>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDeviceList)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDeviceInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDeviceValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDeviceValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSTILaunchInformation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RegisterLaunchApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnregisterLaunchApplication)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EnableHwNotifications)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetHwNotificationState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RefreshDeviceBus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LaunchApplicationForDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetupDeviceParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteToErrorLog)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        660,
        "every cataloged Windows.Win32.Devices.Fax COM method and required base vtable slot was dispatched"
    );
}
