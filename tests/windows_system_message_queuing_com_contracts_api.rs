#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::MessageQueuing::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IMSMQApplication,
    IDispatch,
    IMSMQApplication2,
    IMSMQApplication3,
    IMSMQCollection,
    IMSMQCoordinatedTransactionDispenser,
    IMSMQCoordinatedTransactionDispenser2,
    IMSMQCoordinatedTransactionDispenser3,
    IMSMQDestination,
    IMSMQEvent2,
    IMSMQEvent,
    IMSMQManagement,
    IMSMQMessage,
    IMSMQMessage2,
    IMSMQMessage3,
    IMSMQMessage4,
    IMSMQOutgoingQueueManagement,
    IMSMQPrivateDestination,
    IMSMQPrivateEvent,
    IMSMQQuery,
    IMSMQQuery2,
    IMSMQQuery3,
    IMSMQQuery4,
    IMSMQQueue,
    IMSMQQueue2,
    IMSMQQueue3,
    IMSMQQueue4,
    IMSMQQueueInfo,
    IMSMQQueueInfo2,
    IMSMQQueueInfo3,
    IMSMQQueueInfo4,
    IMSMQQueueInfos,
    IMSMQQueueInfos2,
    IMSMQQueueInfos3,
    IMSMQQueueInfos4,
    IMSMQQueueManagement,
    IMSMQTransaction,
    IMSMQTransaction2,
    IMSMQTransaction3,
    IMSMQTransactionDispenser,
    IMSMQTransactionDispenser2,
    IMSMQTransactionDispenser3
)]
#[derive(Default)]
struct MessageQueuingContractMock {
    invocations: AtomicUsize,
}

impl MessageQueuingContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(MessageQueuingContractMock_Impl);

impl IMSMQApplication_Impl for MessageQueuingContractMock_Impl {
    fn MachineIdOfMachineName(
        &self,
        machinename: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IMSMQApplication2_Impl for MessageQueuingContractMock_Impl {
    fn RegisterCertificate(
        &self,
        flags: *const windows::Win32::System::Variant::VARIANT,
        externalcertificate: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MachineNameOfMachineId(
        &self,
        bstrguid: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MSMQVersionMajor(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn MSMQVersionMinor(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn MSMQVersionBuild(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn IsDsEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMSMQApplication3_Impl for MessageQueuingContractMock_Impl {
    fn ActiveQueues(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PrivateQueues(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn DirectoryServiceServer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsConnected(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn BytesInAllQueues(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetMachine(&self, bstrmachine: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Machine(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Connect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Tidy(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSMQCollection_Impl for MessageQueuingContractMock_Impl {
    fn Item(
        &self,
        index: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMSMQCoordinatedTransactionDispenser_Impl for MessageQueuingContractMock_Impl {
    fn BeginTransaction(&self) -> windows_core::Result<IMSMQTransaction> {
        self.not_implemented()
    }
}

impl IMSMQCoordinatedTransactionDispenser2_Impl for MessageQueuingContractMock_Impl {
    fn BeginTransaction(&self) -> windows_core::Result<IMSMQTransaction2> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMSMQCoordinatedTransactionDispenser3_Impl for MessageQueuingContractMock_Impl {
    fn BeginTransaction(&self) -> windows_core::Result<IMSMQTransaction3> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMSMQDestination_Impl for MessageQueuingContractMock_Impl {
    fn Open(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsOpen(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IADs(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn putref_IADs(
        &self,
        piads: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ADsPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetADsPath(&self, bstradspath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PathName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPathName(&self, bstrpathname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FormatName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFormatName(&self, bstrformatname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Destinations(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn putref_Destinations(
        &self,
        pdestinations: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMSMQEvent2_Impl for MessageQueuingContractMock_Impl {
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMSMQEvent_Impl for MessageQueuingContractMock_Impl {}

impl IMSMQManagement_Impl for MessageQueuingContractMock_Impl {
    fn Init(
        &self,
        machine: *const windows::Win32::System::Variant::VARIANT,
        pathname: *const windows::Win32::System::Variant::VARIANT,
        formatname: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FormatName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Machine(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MessageCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ForeignStatus(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn QueueType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsLocal(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn TransactionalStatus(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn BytesInQueue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IMSMQMessage_Impl for MessageQueuingContractMock_Impl {
    fn Class(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PrivLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPrivLevel(&self, lprivlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAuthLevel(&self, lauthlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsAuthenticated(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Delivery(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDelivery(&self, ldelivery: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Trace(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTrace(&self, ltrace: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPriority(&self, lpriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Journal(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetJournal(&self, ljournal: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResponseQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo> {
        self.not_implemented()
    }
    fn putref_ResponseQueueInfo(
        &self,
        pqinforesponse: windows_core::Ref<'_, IMSMQQueueInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppSpecific(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAppSpecific(&self, lappspecific: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SourceMachineGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn BodyLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Body(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetBody(
        &self,
        varbody: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdminQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo> {
        self.not_implemented()
    }
    fn putref_AdminQueueInfo(
        &self,
        pqinfoadmin: windows_core::Ref<'_, IMSMQQueueInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CorrelationId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetCorrelationId(
        &self,
        varmsgid: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Ack(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAck(&self, lack: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Label(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLabel(&self, bstrlabel: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxTimeToReachQueue(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxTimeToReachQueue(&self, lmaxtimetoreachqueue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxTimeToReceive(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxTimeToReceive(&self, lmaxtimetoreceive: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HashAlgorithm(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHashAlgorithm(&self, lhashalg: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncryptAlgorithm(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEncryptAlgorithm(&self, lencryptalg: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SentTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ArrivedTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn DestinationQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo> {
        self.not_implemented()
    }
    fn SenderCertificate(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSenderCertificate(
        &self,
        varsendercert: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SenderId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SenderIdType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSenderIdType(&self, lsenderidtype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Send(
        &self,
        destinationqueue: windows_core::Ref<'_, IMSMQQueue>,
        transaction: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachCurrentSecurityContext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSMQMessage2_Impl for MessageQueuingContractMock_Impl {
    fn Class(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PrivLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPrivLevel(&self, lprivlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAuthLevel(&self, lauthlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsAuthenticated(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Delivery(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDelivery(&self, ldelivery: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Trace(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTrace(&self, ltrace: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPriority(&self, lpriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Journal(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetJournal(&self, ljournal: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResponseQueueInfo_v1(&self) -> windows_core::Result<IMSMQQueueInfo> {
        self.not_implemented()
    }
    fn putref_ResponseQueueInfo_v1(
        &self,
        pqinforesponse: windows_core::Ref<'_, IMSMQQueueInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppSpecific(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAppSpecific(&self, lappspecific: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SourceMachineGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn BodyLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Body(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetBody(
        &self,
        varbody: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdminQueueInfo_v1(&self) -> windows_core::Result<IMSMQQueueInfo> {
        self.not_implemented()
    }
    fn putref_AdminQueueInfo_v1(
        &self,
        pqinfoadmin: windows_core::Ref<'_, IMSMQQueueInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CorrelationId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetCorrelationId(
        &self,
        varmsgid: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Ack(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAck(&self, lack: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Label(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLabel(&self, bstrlabel: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxTimeToReachQueue(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxTimeToReachQueue(&self, lmaxtimetoreachqueue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxTimeToReceive(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxTimeToReceive(&self, lmaxtimetoreceive: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HashAlgorithm(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHashAlgorithm(&self, lhashalg: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncryptAlgorithm(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEncryptAlgorithm(&self, lencryptalg: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SentTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ArrivedTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn DestinationQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo2> {
        self.not_implemented()
    }
    fn SenderCertificate(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSenderCertificate(
        &self,
        varsendercert: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SenderId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SenderIdType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSenderIdType(&self, lsenderidtype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Send(
        &self,
        destinationqueue: windows_core::Ref<'_, IMSMQQueue2>,
        transaction: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachCurrentSecurityContext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SenderVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Extension(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetExtension(
        &self,
        varextension: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectorTypeGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetConnectorTypeGuid(
        &self,
        bstrguidconnectortype: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransactionStatusQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo2> {
        self.not_implemented()
    }
    fn DestinationSymmetricKey(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetDestinationSymmetricKey(
        &self,
        vardestsymmkey: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Signature(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSignature(
        &self,
        varsignature: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthenticationProviderType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAuthenticationProviderType(&self, lauthprovtype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthenticationProviderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetAuthenticationProviderName(
        &self,
        bstrauthprovname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSenderId(
        &self,
        varsenderid: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MsgClass(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMsgClass(&self, lmsgclass: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn TransactionId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn IsFirstInTransaction(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn IsLastInTransaction(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn ResponseQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo2> {
        self.not_implemented()
    }
    fn putref_ResponseQueueInfo(
        &self,
        pqinforesponse: windows_core::Ref<'_, IMSMQQueueInfo2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdminQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo2> {
        self.not_implemented()
    }
    fn putref_AdminQueueInfo(
        &self,
        pqinfoadmin: windows_core::Ref<'_, IMSMQQueueInfo2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceivedAuthenticationLevel(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
}

impl IMSMQMessage3_Impl for MessageQueuingContractMock_Impl {
    fn Class(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PrivLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPrivLevel(&self, lprivlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAuthLevel(&self, lauthlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsAuthenticated(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Delivery(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDelivery(&self, ldelivery: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Trace(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTrace(&self, ltrace: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPriority(&self, lpriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Journal(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetJournal(&self, ljournal: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResponseQueueInfo_v1(&self) -> windows_core::Result<IMSMQQueueInfo> {
        self.not_implemented()
    }
    fn putref_ResponseQueueInfo_v1(
        &self,
        pqinforesponse: windows_core::Ref<'_, IMSMQQueueInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppSpecific(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAppSpecific(&self, lappspecific: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SourceMachineGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn BodyLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Body(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetBody(
        &self,
        varbody: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdminQueueInfo_v1(&self) -> windows_core::Result<IMSMQQueueInfo> {
        self.not_implemented()
    }
    fn putref_AdminQueueInfo_v1(
        &self,
        pqinfoadmin: windows_core::Ref<'_, IMSMQQueueInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CorrelationId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetCorrelationId(
        &self,
        varmsgid: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Ack(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAck(&self, lack: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Label(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLabel(&self, bstrlabel: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxTimeToReachQueue(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxTimeToReachQueue(&self, lmaxtimetoreachqueue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxTimeToReceive(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxTimeToReceive(&self, lmaxtimetoreceive: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HashAlgorithm(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHashAlgorithm(&self, lhashalg: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncryptAlgorithm(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEncryptAlgorithm(&self, lencryptalg: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SentTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ArrivedTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn DestinationQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo3> {
        self.not_implemented()
    }
    fn SenderCertificate(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSenderCertificate(
        &self,
        varsendercert: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SenderId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SenderIdType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSenderIdType(&self, lsenderidtype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Send(
        &self,
        destinationqueue: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        transaction: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachCurrentSecurityContext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SenderVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Extension(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetExtension(
        &self,
        varextension: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectorTypeGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetConnectorTypeGuid(
        &self,
        bstrguidconnectortype: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransactionStatusQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo3> {
        self.not_implemented()
    }
    fn DestinationSymmetricKey(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetDestinationSymmetricKey(
        &self,
        vardestsymmkey: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Signature(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSignature(
        &self,
        varsignature: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthenticationProviderType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAuthenticationProviderType(&self, lauthprovtype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthenticationProviderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetAuthenticationProviderName(
        &self,
        bstrauthprovname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSenderId(
        &self,
        varsenderid: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MsgClass(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMsgClass(&self, lmsgclass: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn TransactionId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn IsFirstInTransaction(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn IsLastInTransaction(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn ResponseQueueInfo_v2(&self) -> windows_core::Result<IMSMQQueueInfo2> {
        self.not_implemented()
    }
    fn putref_ResponseQueueInfo_v2(
        &self,
        pqinforesponse: windows_core::Ref<'_, IMSMQQueueInfo2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdminQueueInfo_v2(&self) -> windows_core::Result<IMSMQQueueInfo2> {
        self.not_implemented()
    }
    fn putref_AdminQueueInfo_v2(
        &self,
        pqinfoadmin: windows_core::Ref<'_, IMSMQQueueInfo2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceivedAuthenticationLevel(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn ResponseQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo3> {
        self.not_implemented()
    }
    fn putref_ResponseQueueInfo(
        &self,
        pqinforesponse: windows_core::Ref<'_, IMSMQQueueInfo3>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdminQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo3> {
        self.not_implemented()
    }
    fn putref_AdminQueueInfo(
        &self,
        pqinfoadmin: windows_core::Ref<'_, IMSMQQueueInfo3>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResponseDestination(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn putref_ResponseDestination(
        &self,
        pdestresponse: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Destination(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn LookupId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn IsAuthenticated2(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsFirstInTransaction2(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsLastInTransaction2(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn AttachCurrentSecurityContext2(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SoapEnvelope(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CompoundMessage(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSoapHeader(&self, bstrsoapheader: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSoapBody(&self, bstrsoapbody: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSMQMessage4_Impl for MessageQueuingContractMock_Impl {
    fn Class(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PrivLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPrivLevel(&self, lprivlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAuthLevel(&self, lauthlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsAuthenticated(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Delivery(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDelivery(&self, ldelivery: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Trace(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTrace(&self, ltrace: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPriority(&self, lpriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Journal(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetJournal(&self, ljournal: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResponseQueueInfo_v1(&self) -> windows_core::Result<IMSMQQueueInfo> {
        self.not_implemented()
    }
    fn putref_ResponseQueueInfo_v1(
        &self,
        pqinforesponse: windows_core::Ref<'_, IMSMQQueueInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppSpecific(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAppSpecific(&self, lappspecific: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SourceMachineGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn BodyLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Body(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetBody(
        &self,
        varbody: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdminQueueInfo_v1(&self) -> windows_core::Result<IMSMQQueueInfo> {
        self.not_implemented()
    }
    fn putref_AdminQueueInfo_v1(
        &self,
        pqinfoadmin: windows_core::Ref<'_, IMSMQQueueInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CorrelationId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetCorrelationId(
        &self,
        varmsgid: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Ack(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAck(&self, lack: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Label(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLabel(&self, bstrlabel: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxTimeToReachQueue(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxTimeToReachQueue(&self, lmaxtimetoreachqueue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxTimeToReceive(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxTimeToReceive(&self, lmaxtimetoreceive: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HashAlgorithm(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHashAlgorithm(&self, lhashalg: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncryptAlgorithm(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEncryptAlgorithm(&self, lencryptalg: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SentTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ArrivedTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn DestinationQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo4> {
        self.not_implemented()
    }
    fn SenderCertificate(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSenderCertificate(
        &self,
        varsendercert: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SenderId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SenderIdType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSenderIdType(&self, lsenderidtype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Send(
        &self,
        destinationqueue: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        transaction: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachCurrentSecurityContext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SenderVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Extension(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetExtension(
        &self,
        varextension: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectorTypeGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetConnectorTypeGuid(
        &self,
        bstrguidconnectortype: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransactionStatusQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo4> {
        self.not_implemented()
    }
    fn DestinationSymmetricKey(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetDestinationSymmetricKey(
        &self,
        vardestsymmkey: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Signature(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSignature(
        &self,
        varsignature: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthenticationProviderType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAuthenticationProviderType(&self, lauthprovtype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthenticationProviderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetAuthenticationProviderName(
        &self,
        bstrauthprovname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSenderId(
        &self,
        varsenderid: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MsgClass(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMsgClass(&self, lmsgclass: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn TransactionId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn IsFirstInTransaction(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn IsLastInTransaction(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn ResponseQueueInfo_v2(&self) -> windows_core::Result<IMSMQQueueInfo2> {
        self.not_implemented()
    }
    fn putref_ResponseQueueInfo_v2(
        &self,
        pqinforesponse: windows_core::Ref<'_, IMSMQQueueInfo2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdminQueueInfo_v2(&self) -> windows_core::Result<IMSMQQueueInfo2> {
        self.not_implemented()
    }
    fn putref_AdminQueueInfo_v2(
        &self,
        pqinfoadmin: windows_core::Ref<'_, IMSMQQueueInfo2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceivedAuthenticationLevel(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn ResponseQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo4> {
        self.not_implemented()
    }
    fn putref_ResponseQueueInfo(
        &self,
        pqinforesponse: windows_core::Ref<'_, IMSMQQueueInfo4>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdminQueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo4> {
        self.not_implemented()
    }
    fn putref_AdminQueueInfo(
        &self,
        pqinfoadmin: windows_core::Ref<'_, IMSMQQueueInfo4>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResponseDestination(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn putref_ResponseDestination(
        &self,
        pdestresponse: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Destination(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn LookupId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn IsAuthenticated2(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsFirstInTransaction2(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsLastInTransaction2(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn AttachCurrentSecurityContext2(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SoapEnvelope(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CompoundMessage(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSoapHeader(&self, bstrsoapheader: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSoapBody(&self, bstrsoapbody: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSMQOutgoingQueueManagement_Impl for MessageQueuingContractMock_Impl {
    fn State(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NextHops(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EodGetSendInfo(&self) -> windows_core::Result<IMSMQCollection> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EodResend(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSMQPrivateDestination_Impl for MessageQueuingContractMock_Impl {
    fn Handle(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetHandle(
        &self,
        varhandle: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSMQPrivateEvent_Impl for MessageQueuingContractMock_Impl {
    fn Hwnd(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FireArrivedEvent(
        &self,
        pq: windows_core::Ref<'_, IMSMQQueue>,
        msgcursor: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FireArrivedErrorEvent(
        &self,
        pq: windows_core::Ref<'_, IMSMQQueue>,
        hrstatus: windows_core::HRESULT,
        msgcursor: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSMQQuery_Impl for MessageQueuingContractMock_Impl {
    fn LookupQueue(
        &self,
        queueguid: *const windows::Win32::System::Variant::VARIANT,
        servicetypeguid: *const windows::Win32::System::Variant::VARIANT,
        label: *const windows::Win32::System::Variant::VARIANT,
        createtime: *const windows::Win32::System::Variant::VARIANT,
        modifytime: *const windows::Win32::System::Variant::VARIANT,
        relservicetype: *const windows::Win32::System::Variant::VARIANT,
        rellabel: *const windows::Win32::System::Variant::VARIANT,
        relcreatetime: *const windows::Win32::System::Variant::VARIANT,
        relmodifytime: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQQueueInfos> {
        self.not_implemented()
    }
}

impl IMSMQQuery2_Impl for MessageQueuingContractMock_Impl {
    fn LookupQueue(
        &self,
        queueguid: *const windows::Win32::System::Variant::VARIANT,
        servicetypeguid: *const windows::Win32::System::Variant::VARIANT,
        label: *const windows::Win32::System::Variant::VARIANT,
        createtime: *const windows::Win32::System::Variant::VARIANT,
        modifytime: *const windows::Win32::System::Variant::VARIANT,
        relservicetype: *const windows::Win32::System::Variant::VARIANT,
        rellabel: *const windows::Win32::System::Variant::VARIANT,
        relcreatetime: *const windows::Win32::System::Variant::VARIANT,
        relmodifytime: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQQueueInfos2> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMSMQQuery3_Impl for MessageQueuingContractMock_Impl {
    fn LookupQueue_v2(
        &self,
        queueguid: *const windows::Win32::System::Variant::VARIANT,
        servicetypeguid: *const windows::Win32::System::Variant::VARIANT,
        label: *const windows::Win32::System::Variant::VARIANT,
        createtime: *const windows::Win32::System::Variant::VARIANT,
        modifytime: *const windows::Win32::System::Variant::VARIANT,
        relservicetype: *const windows::Win32::System::Variant::VARIANT,
        rellabel: *const windows::Win32::System::Variant::VARIANT,
        relcreatetime: *const windows::Win32::System::Variant::VARIANT,
        relmodifytime: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQQueueInfos3> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn LookupQueue(
        &self,
        queueguid: *const windows::Win32::System::Variant::VARIANT,
        servicetypeguid: *const windows::Win32::System::Variant::VARIANT,
        label: *const windows::Win32::System::Variant::VARIANT,
        createtime: *const windows::Win32::System::Variant::VARIANT,
        modifytime: *const windows::Win32::System::Variant::VARIANT,
        relservicetype: *const windows::Win32::System::Variant::VARIANT,
        rellabel: *const windows::Win32::System::Variant::VARIANT,
        relcreatetime: *const windows::Win32::System::Variant::VARIANT,
        relmodifytime: *const windows::Win32::System::Variant::VARIANT,
        multicastaddress: *const windows::Win32::System::Variant::VARIANT,
        relmulticastaddress: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQQueueInfos3> {
        self.not_implemented()
    }
}

impl IMSMQQuery4_Impl for MessageQueuingContractMock_Impl {
    fn LookupQueue_v2(
        &self,
        queueguid: *const windows::Win32::System::Variant::VARIANT,
        servicetypeguid: *const windows::Win32::System::Variant::VARIANT,
        label: *const windows::Win32::System::Variant::VARIANT,
        createtime: *const windows::Win32::System::Variant::VARIANT,
        modifytime: *const windows::Win32::System::Variant::VARIANT,
        relservicetype: *const windows::Win32::System::Variant::VARIANT,
        rellabel: *const windows::Win32::System::Variant::VARIANT,
        relcreatetime: *const windows::Win32::System::Variant::VARIANT,
        relmodifytime: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQQueueInfos4> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn LookupQueue(
        &self,
        queueguid: *const windows::Win32::System::Variant::VARIANT,
        servicetypeguid: *const windows::Win32::System::Variant::VARIANT,
        label: *const windows::Win32::System::Variant::VARIANT,
        createtime: *const windows::Win32::System::Variant::VARIANT,
        modifytime: *const windows::Win32::System::Variant::VARIANT,
        relservicetype: *const windows::Win32::System::Variant::VARIANT,
        rellabel: *const windows::Win32::System::Variant::VARIANT,
        relcreatetime: *const windows::Win32::System::Variant::VARIANT,
        relmodifytime: *const windows::Win32::System::Variant::VARIANT,
        multicastaddress: *const windows::Win32::System::Variant::VARIANT,
        relmulticastaddress: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQQueueInfos4> {
        self.not_implemented()
    }
}

impl IMSMQQueue_Impl for MessageQueuingContractMock_Impl {
    fn Access(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ShareMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn QueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo> {
        self.not_implemented()
    }
    fn Handle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsOpen(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Receive(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn Peek(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn EnableNotification(
        &self,
        event: windows_core::Ref<'_, IMSMQEvent>,
        cursor: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceiveCurrent(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn PeekNext(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn PeekCurrent(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
}

impl IMSMQQueue2_Impl for MessageQueuingContractMock_Impl {
    fn Access(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ShareMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn QueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo2> {
        self.not_implemented()
    }
    fn Handle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsOpen(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Receive_v1(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn Peek_v1(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn EnableNotification(
        &self,
        event: windows_core::Ref<'_, IMSMQEvent2>,
        cursor: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceiveCurrent_v1(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn PeekNext_v1(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn PeekCurrent_v1(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn Receive(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage2> {
        self.not_implemented()
    }
    fn Peek(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage2> {
        self.not_implemented()
    }
    fn ReceiveCurrent(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage2> {
        self.not_implemented()
    }
    fn PeekNext(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage2> {
        self.not_implemented()
    }
    fn PeekCurrent(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage2> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMSMQQueue3_Impl for MessageQueuingContractMock_Impl {
    fn Access(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ShareMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn QueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo3> {
        self.not_implemented()
    }
    fn Handle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsOpen(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Receive_v1(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn Peek_v1(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn EnableNotification(
        &self,
        event: windows_core::Ref<'_, IMSMQEvent3>,
        cursor: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceiveCurrent_v1(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn PeekNext_v1(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn PeekCurrent_v1(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn Receive(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn Peek(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn ReceiveCurrent(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn PeekNext(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn PeekCurrent(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Handle2(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ReceiveByLookupId(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn ReceiveNextByLookupId(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn ReceivePreviousByLookupId(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn ReceiveFirstByLookupId(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn ReceiveLastByLookupId(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn PeekByLookupId(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn PeekNextByLookupId(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn PeekPreviousByLookupId(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn PeekFirstByLookupId(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn PeekLastByLookupId(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage3> {
        self.not_implemented()
    }
    fn Purge(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsOpen2(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IMSMQQueue4_Impl for MessageQueuingContractMock_Impl {
    fn Access(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ShareMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn QueueInfo(&self) -> windows_core::Result<IMSMQQueueInfo4> {
        self.not_implemented()
    }
    fn Handle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsOpen(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Receive_v1(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn Peek_v1(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn EnableNotification(
        &self,
        event: windows_core::Ref<'_, IMSMQEvent3>,
        cursor: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceiveCurrent_v1(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn PeekNext_v1(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn PeekCurrent_v1(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage> {
        self.not_implemented()
    }
    fn Receive(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn Peek(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn ReceiveCurrent(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn PeekNext(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn PeekCurrent(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        receivetimeout: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Handle2(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ReceiveByLookupId(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn ReceiveNextByLookupId(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn ReceivePreviousByLookupId(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn ReceiveFirstByLookupId(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn ReceiveLastByLookupId(
        &self,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn PeekByLookupId(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn PeekNextByLookupId(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn PeekPreviousByLookupId(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn PeekFirstByLookupId(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn PeekLastByLookupId(
        &self,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
    fn Purge(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsOpen2(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ReceiveByLookupIdAllowPeek(
        &self,
        lookupid: &windows::Win32::System::Variant::VARIANT,
        transaction: *const windows::Win32::System::Variant::VARIANT,
        wantdestinationqueue: *const windows::Win32::System::Variant::VARIANT,
        wantbody: *const windows::Win32::System::Variant::VARIANT,
        wantconnectortype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IMSMQMessage4> {
        self.not_implemented()
    }
}

impl IMSMQQueueInfo_Impl for MessageQueuingContractMock_Impl {
    fn QueueGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ServiceTypeGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetServiceTypeGuid(
        &self,
        bstrguidservicetype: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Label(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLabel(&self, bstrlabel: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PathName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPathName(&self, bstrpathname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FormatName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFormatName(&self, bstrformatname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTransactional(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn PrivLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPrivLevel(&self, lprivlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Journal(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetJournal(&self, ljournal: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Quota(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetQuota(&self, lquota: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BasePriority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBasePriority(&self, lbasepriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ModifyTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Authenticate(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAuthenticate(&self, lauthenticate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JournalQuota(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetJournalQuota(&self, ljournalquota: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsWorldReadable(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Create(
        &self,
        istransactional: *const windows::Win32::System::Variant::VARIANT,
        isworldreadable: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Open(&self, access: i32, sharemode: i32) -> windows_core::Result<IMSMQQueue> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSMQQueueInfo2_Impl for MessageQueuingContractMock_Impl {
    fn QueueGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ServiceTypeGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetServiceTypeGuid(
        &self,
        bstrguidservicetype: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Label(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLabel(&self, bstrlabel: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PathName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPathName(&self, bstrpathname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FormatName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFormatName(&self, bstrformatname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTransactional(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn PrivLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPrivLevel(&self, lprivlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Journal(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetJournal(&self, ljournal: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Quota(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetQuota(&self, lquota: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BasePriority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBasePriority(&self, lbasepriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ModifyTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Authenticate(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAuthenticate(&self, lauthenticate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JournalQuota(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetJournalQuota(&self, ljournalquota: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsWorldReadable(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Create(
        &self,
        istransactional: *const windows::Win32::System::Variant::VARIANT,
        isworldreadable: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Open(&self, access: i32, sharemode: i32) -> windows_core::Result<IMSMQQueue2> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PathNameDNS(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Security(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSecurity(
        &self,
        varsecurity: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSMQQueueInfo3_Impl for MessageQueuingContractMock_Impl {
    fn QueueGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ServiceTypeGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetServiceTypeGuid(
        &self,
        bstrguidservicetype: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Label(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLabel(&self, bstrlabel: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PathName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPathName(&self, bstrpathname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FormatName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFormatName(&self, bstrformatname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTransactional(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn PrivLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPrivLevel(&self, lprivlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Journal(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetJournal(&self, ljournal: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Quota(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetQuota(&self, lquota: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BasePriority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBasePriority(&self, lbasepriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ModifyTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Authenticate(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAuthenticate(&self, lauthenticate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JournalQuota(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetJournalQuota(&self, ljournalquota: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsWorldReadable(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Create(
        &self,
        istransactional: *const windows::Win32::System::Variant::VARIANT,
        isworldreadable: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Open(&self, access: i32, sharemode: i32) -> windows_core::Result<IMSMQQueue3> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PathNameDNS(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Security(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSecurity(
        &self,
        varsecurity: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTransactional2(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsWorldReadable2(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MulticastAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMulticastAddress(
        &self,
        bstrmulticastaddress: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ADsPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IMSMQQueueInfo4_Impl for MessageQueuingContractMock_Impl {
    fn QueueGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ServiceTypeGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetServiceTypeGuid(
        &self,
        bstrguidservicetype: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Label(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLabel(&self, bstrlabel: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PathName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPathName(&self, bstrpathname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FormatName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFormatName(&self, bstrformatname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTransactional(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn PrivLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPrivLevel(&self, lprivlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Journal(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetJournal(&self, ljournal: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Quota(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetQuota(&self, lquota: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BasePriority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBasePriority(&self, lbasepriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ModifyTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Authenticate(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAuthenticate(&self, lauthenticate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JournalQuota(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetJournalQuota(&self, ljournalquota: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsWorldReadable(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Create(
        &self,
        istransactional: *const windows::Win32::System::Variant::VARIANT,
        isworldreadable: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Open(&self, access: i32, sharemode: i32) -> windows_core::Result<IMSMQQueue4> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PathNameDNS(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Security(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSecurity(
        &self,
        varsecurity: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTransactional2(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsWorldReadable2(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MulticastAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMulticastAddress(
        &self,
        bstrmulticastaddress: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ADsPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IMSMQQueueInfos_Impl for MessageQueuingContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Next(&self) -> windows_core::Result<IMSMQQueueInfo> {
        self.not_implemented()
    }
}

impl IMSMQQueueInfos2_Impl for MessageQueuingContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Next(&self) -> windows_core::Result<IMSMQQueueInfo2> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMSMQQueueInfos3_Impl for MessageQueuingContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Next(&self) -> windows_core::Result<IMSMQQueueInfo3> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMSMQQueueInfos4_Impl for MessageQueuingContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Next(&self) -> windows_core::Result<IMSMQQueueInfo4> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMSMQQueueManagement_Impl for MessageQueuingContractMock_Impl {
    fn JournalMessageCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn BytesInJournal(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EodGetReceiveInfo(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IMSMQTransaction_Impl for MessageQueuingContractMock_Impl {
    fn Transaction(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Commit(
        &self,
        fretaining: *const windows::Win32::System::Variant::VARIANT,
        grftc: *const windows::Win32::System::Variant::VARIANT,
        grfrm: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(
        &self,
        fretaining: *const windows::Win32::System::Variant::VARIANT,
        fasync: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSMQTransaction2_Impl for MessageQueuingContractMock_Impl {
    fn InitNew(
        &self,
        vartransaction: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMSMQTransaction3_Impl for MessageQueuingContractMock_Impl {
    fn ITransaction(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IMSMQTransactionDispenser_Impl for MessageQueuingContractMock_Impl {
    fn BeginTransaction(&self) -> windows_core::Result<IMSMQTransaction> {
        self.not_implemented()
    }
}

impl IMSMQTransactionDispenser2_Impl for MessageQueuingContractMock_Impl {
    fn BeginTransaction(&self) -> windows_core::Result<IMSMQTransaction2> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMSMQTransactionDispenser3_Impl for MessageQueuingContractMock_Impl {
    fn BeginTransaction(&self) -> windows_core::Result<IMSMQTransaction3> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

#[test]
fn message_queuing_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(MessageQueuingContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IMSMQApplication>();
            let _ = (interface.vtable().MachineIdOfMachineName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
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
            let interface = object.as_interface::<IMSMQApplication2>();
            let _ = (interface.vtable().RegisterCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MachineNameOfMachineId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MSMQVersionMajor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MSMQVersionMinor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MSMQVersionBuild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDsEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQApplication3>();
            let _ = (interface.vtable().ActiveQueues)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateQueues)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DirectoryServiceServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsConnected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BytesInAllQueues)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMachine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Machine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Connect)(interface.as_raw());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
            let _ = (interface.vtable().Tidy)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSMQCollection>();
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQCoordinatedTransactionDispenser>();
            let _ = (interface.vtable().BeginTransaction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQCoordinatedTransactionDispenser2>();
            let _ = (interface.vtable().BeginTransaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQCoordinatedTransactionDispenser3>();
            let _ = (interface.vtable().BeginTransaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQDestination>();
            let _ = (interface.vtable().Open)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().IsOpen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IADs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_IADs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ADsPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetADsPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PathName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPathName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FormatName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormatName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Destinations)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().putref_Destinations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQEvent2>();
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQEvent>();
        }
        {
            let interface = object.as_interface::<IMSMQManagement>();
            let _ = (interface.vtable().Init)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FormatName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Machine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MessageCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ForeignStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueueType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsLocal)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().TransactionalStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BytesInQueue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQMessage>();
            let _ = (interface.vtable().Class)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuthLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsAuthenticated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delivery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDelivery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Trace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTrace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Journal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJournal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResponseQueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ResponseQueueInfo)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AppSpecific)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAppSpecific)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceMachineGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BodyLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Body)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBody)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AdminQueueInfo)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().putref_AdminQueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CorrelationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCorrelationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAck)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Label)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLabel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MaxTimeToReachQueue)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaxTimeToReachQueue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxTimeToReceive)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaxTimeToReceive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EncryptAlgorithm)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetEncryptAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SentTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ArrivedTime)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DestinationQueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderCertificate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSenderCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderIdType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSenderIdType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Send)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AttachCurrentSecurityContext)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSMQMessage2>();
            let _ = (interface.vtable().Class)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuthLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsAuthenticated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delivery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDelivery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Trace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTrace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Journal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJournal)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ResponseQueueInfo_v1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ResponseQueueInfo_v1)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AppSpecific)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAppSpecific)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceMachineGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BodyLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Body)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBody)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AdminQueueInfo_v1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_AdminQueueInfo_v1)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CorrelationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCorrelationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAck)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Label)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLabel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MaxTimeToReachQueue)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaxTimeToReachQueue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxTimeToReceive)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaxTimeToReceive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EncryptAlgorithm)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetEncryptAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SentTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ArrivedTime)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DestinationQueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderCertificate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSenderCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderIdType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSenderIdType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Send)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AttachCurrentSecurityContext)(interface.as_raw());
            let _ = (interface.vtable().SenderVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Extension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectorTypeGuid)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetConnectorTypeGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransactionStatusQueueInfo)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DestinationSymmetricKey)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDestinationSymmetricKey)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Signature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuthenticationProviderType)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAuthenticationProviderType)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AuthenticationProviderName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAuthenticationProviderName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSenderId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MsgClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMsgClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransactionId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsFirstInTransaction)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsLastInTransaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResponseQueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ResponseQueueInfo)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AdminQueueInfo)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().putref_AdminQueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceivedAuthenticationLevel)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMSMQMessage3>();
            let _ = (interface.vtable().Class)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuthLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsAuthenticated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delivery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDelivery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Trace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTrace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Journal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJournal)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ResponseQueueInfo_v1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ResponseQueueInfo_v1)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AppSpecific)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAppSpecific)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceMachineGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BodyLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Body)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBody)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AdminQueueInfo_v1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_AdminQueueInfo_v1)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CorrelationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCorrelationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAck)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Label)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLabel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MaxTimeToReachQueue)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaxTimeToReachQueue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxTimeToReceive)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaxTimeToReceive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EncryptAlgorithm)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetEncryptAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SentTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ArrivedTime)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DestinationQueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderCertificate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSenderCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderIdType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSenderIdType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Send)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AttachCurrentSecurityContext)(interface.as_raw());
            let _ = (interface.vtable().SenderVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Extension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectorTypeGuid)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetConnectorTypeGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransactionStatusQueueInfo)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DestinationSymmetricKey)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDestinationSymmetricKey)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Signature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuthenticationProviderType)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAuthenticationProviderType)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AuthenticationProviderName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAuthenticationProviderName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSenderId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MsgClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMsgClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransactionId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsFirstInTransaction)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsLastInTransaction)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ResponseQueueInfo_v2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ResponseQueueInfo_v2)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AdminQueueInfo_v2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_AdminQueueInfo_v2)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceivedAuthenticationLevel)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ResponseQueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ResponseQueueInfo)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AdminQueueInfo)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().putref_AdminQueueInfo)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ResponseDestination)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ResponseDestination)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Destination)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LookupId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsAuthenticated2)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsFirstInTransaction2)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsLastInTransaction2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AttachCurrentSecurityContext2)(interface.as_raw());
            let _ = (interface.vtable().SoapEnvelope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompoundMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSoapHeader)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSoapBody)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQMessage4>();
            let _ = (interface.vtable().Class)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuthLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsAuthenticated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delivery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDelivery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Trace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTrace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Journal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJournal)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ResponseQueueInfo_v1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ResponseQueueInfo_v1)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AppSpecific)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAppSpecific)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceMachineGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BodyLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Body)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBody)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AdminQueueInfo_v1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_AdminQueueInfo_v1)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CorrelationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCorrelationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAck)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Label)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLabel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MaxTimeToReachQueue)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaxTimeToReachQueue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxTimeToReceive)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaxTimeToReceive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EncryptAlgorithm)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetEncryptAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SentTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ArrivedTime)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DestinationQueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderCertificate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSenderCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SenderIdType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSenderIdType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Send)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AttachCurrentSecurityContext)(interface.as_raw());
            let _ = (interface.vtable().SenderVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Extension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectorTypeGuid)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetConnectorTypeGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransactionStatusQueueInfo)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DestinationSymmetricKey)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDestinationSymmetricKey)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Signature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuthenticationProviderType)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAuthenticationProviderType)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AuthenticationProviderName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAuthenticationProviderName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSenderId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MsgClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMsgClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransactionId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsFirstInTransaction)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsLastInTransaction)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ResponseQueueInfo_v2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ResponseQueueInfo_v2)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AdminQueueInfo_v2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_AdminQueueInfo_v2)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceivedAuthenticationLevel)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ResponseQueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ResponseQueueInfo)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AdminQueueInfo)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().putref_AdminQueueInfo)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ResponseDestination)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ResponseDestination)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Destination)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LookupId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsAuthenticated2)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsFirstInTransaction2)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsLastInTransaction2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AttachCurrentSecurityContext2)(interface.as_raw());
            let _ = (interface.vtable().SoapEnvelope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompoundMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSoapHeader)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSoapBody)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQOutgoingQueueManagement>();
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NextHops)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EodGetSendInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().EodResend)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSMQPrivateDestination>();
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQPrivateEvent>();
            let _ = (interface.vtable().Hwnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FireArrivedEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FireArrivedErrorEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMSMQQuery>();
            let _ = (interface.vtable().LookupQueue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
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
            let interface = object.as_interface::<IMSMQQuery2>();
            let _ = (interface.vtable().LookupQueue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQQuery3>();
            let _ = (interface.vtable().LookupQueue_v2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LookupQueue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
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
            let interface = object.as_interface::<IMSMQQuery4>();
            let _ = (interface.vtable().LookupQueue_v2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LookupQueue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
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
            let interface = object.as_interface::<IMSMQQueue>();
            let _ = (interface.vtable().Access)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShareMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsOpen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Receive)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Peek)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnableNotification)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().ReceiveCurrent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekNext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekCurrent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMSMQQueue2>();
            let _ = (interface.vtable().Access)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShareMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsOpen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Receive_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Peek_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnableNotification)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().ReceiveCurrent_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekNext_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekCurrent_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Receive)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Peek)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceiveCurrent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekNext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekCurrent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQQueue3>();
            let _ = (interface.vtable().Access)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShareMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsOpen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Receive_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Peek_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnableNotification)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().ReceiveCurrent_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekNext_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekCurrent_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Receive)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Peek)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceiveCurrent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekNext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekCurrent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Handle2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiveByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceiveNextByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceivePreviousByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceiveFirstByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceiveLastByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekNextByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekPreviousByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekFirstByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekLastByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Purge)(interface.as_raw());
            let _ = (interface.vtable().IsOpen2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQQueue4>();
            let _ = (interface.vtable().Access)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShareMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueueInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsOpen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Receive_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Peek_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnableNotification)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().ReceiveCurrent_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekNext_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekCurrent_v1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Receive)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Peek)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceiveCurrent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekNext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekCurrent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Handle2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiveByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceiveNextByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceivePreviousByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceiveFirstByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReceiveLastByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekNextByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekPreviousByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekFirstByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PeekLastByLookupId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Purge)(interface.as_raw());
            let _ = (interface.vtable().IsOpen2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiveByLookupIdAllowPeek)(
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
            let interface = object.as_interface::<IMSMQQueueInfo>();
            let _ = (interface.vtable().QueueGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceTypeGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServiceTypeGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Label)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PathName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPathName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FormatName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormatName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsTransactional)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Journal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJournal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Quota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BasePriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBasePriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModifyTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Authenticate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthenticate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JournalQuota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJournalQuota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsWorldReadable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Open)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Update)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSMQQueueInfo2>();
            let _ = (interface.vtable().QueueGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceTypeGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServiceTypeGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Label)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PathName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPathName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FormatName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormatName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsTransactional)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Journal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJournal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Quota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BasePriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBasePriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModifyTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Authenticate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthenticate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JournalQuota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJournalQuota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsWorldReadable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Open)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Update)(interface.as_raw());
            let _ = (interface.vtable().PathNameDNS)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Security)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurity)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQQueueInfo3>();
            let _ = (interface.vtable().QueueGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceTypeGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServiceTypeGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Label)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PathName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPathName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FormatName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormatName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsTransactional)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Journal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJournal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Quota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BasePriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBasePriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModifyTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Authenticate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthenticate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JournalQuota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJournalQuota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsWorldReadable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Open)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Update)(interface.as_raw());
            let _ = (interface.vtable().PathNameDNS)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Security)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsTransactional2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsWorldReadable2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MulticastAddress)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMulticastAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ADsPath)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQQueueInfo4>();
            let _ = (interface.vtable().QueueGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceTypeGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServiceTypeGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Label)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PathName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPathName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FormatName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormatName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsTransactional)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrivLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Journal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJournal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Quota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BasePriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBasePriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModifyTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Authenticate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthenticate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JournalQuota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJournalQuota)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsWorldReadable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Open)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Update)(interface.as_raw());
            let _ = (interface.vtable().PathNameDNS)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Security)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsTransactional2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsWorldReadable2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MulticastAddress)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMulticastAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ADsPath)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQQueueInfos>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQQueueInfos2>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQQueueInfos3>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQQueueInfos4>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQQueueManagement>();
            let _ =
                (interface.vtable().JournalMessageCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BytesInJournal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EodGetReceiveInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQTransaction>();
            let _ = (interface.vtable().Transaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Commit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Abort)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMSMQTransaction2>();
            let _ = (interface.vtable().InitNew)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQTransaction3>();
            let _ = (interface.vtable().ITransaction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQTransactionDispenser>();
            let _ = (interface.vtable().BeginTransaction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQTransactionDispenser2>();
            let _ = (interface.vtable().BeginTransaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSMQTransactionDispenser3>();
            let _ = (interface.vtable().BeginTransaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        644,
        "every cataloged Windows.Win32.System.MessageQueuing COM method and required base vtable slot was dispatched"
    );
}
