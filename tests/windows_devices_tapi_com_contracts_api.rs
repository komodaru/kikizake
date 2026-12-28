#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Devices::Tapi::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IEnumACDGroup,
    IEnumAddress,
    IEnumAgent,
    IEnumAgentHandler,
    IEnumAgentSession,
    IEnumBstr,
    IEnumCall,
    IEnumCallHub,
    IEnumCallingCard,
    IEnumDialableAddrs,
    IEnumDirectory,
    IEnumDirectoryObject,
    IEnumLocation,
    IEnumMcastScope,
    IEnumPhone,
    IEnumPluggableSuperclassInfo,
    IEnumPluggableTerminalClassInfo,
    IEnumQueue,
    IEnumStream,
    IEnumSubStream,
    IEnumTerminal,
    IEnumTerminalClass,
    IMcastAddressAllocation,
    IDispatch,
    IMcastLeaseInfo,
    IMcastScope,
    ITACDGroup,
    ITACDGroupEvent,
    ITAMMediaFormat,
    ITASRTerminalEvent,
    ITAddress,
    ITAddress2,
    ITAddressCapabilities,
    ITAddressDeviceSpecificEvent,
    ITAddressEvent,
    ITAddressTranslation,
    ITAddressTranslationInfo,
    ITAgent,
    ITAgentEvent,
    ITAgentHandler,
    ITAgentHandlerEvent,
    ITAgentSession,
    ITAgentSessionEvent,
    ITAllocatorProperties,
    ITAutomatedPhoneControl,
    ITBasicAudioTerminal,
    ITBasicCallControl,
    ITBasicCallControl2,
    ITCallHub,
    ITCallHubEvent,
    ITCallInfo,
    ITCallInfo2,
    ITCallInfoChangeEvent,
    ITCallMediaEvent,
    ITCallNotificationEvent,
    ITCallStateEvent,
    ITCallingCard,
    ITCollection,
    ITCollection2,
    ITCustomTone,
    ITDetectTone,
    ITDigitDetectionEvent,
    ITDigitGenerationEvent,
    ITDigitsGatheredEvent,
    ITDirectory,
    ITDirectoryObject,
    ITDirectoryObjectConference,
    ITDirectoryObjectUser,
    ITDispatchMapper,
    ITFileTerminalEvent,
    ITFileTrack,
    ITForwardInformation,
    ITForwardInformation2,
    ITILSConfig,
    ITLegacyAddressMediaControl,
    ITLegacyAddressMediaControl2,
    ITLegacyCallMediaControl,
    ITLegacyCallMediaControl2,
    ITLegacyWaveSupport,
    ITLocationInfo,
    ITMSPAddress,
    ITMediaControl,
    ITMediaPlayback,
    ITMediaRecord,
    ITMediaSupport,
    ITMultiTrackTerminal,
    ITPhone,
    ITPhoneDeviceSpecificEvent,
    ITPhoneEvent,
    ITPluggableTerminalClassInfo,
    ITPluggableTerminalEventSink,
    ITPluggableTerminalEventSinkRegistration,
    ITPluggableTerminalSuperclassInfo,
    ITPrivateEvent,
    ITQOSEvent,
    ITQueue,
    ITQueueEvent,
    ITRendezvous,
    ITRequest,
    ITRequestEvent,
    ITScriptableAudioFormat,
    ITStaticAudioTerminal,
    ITStream,
    ITStreamControl,
    ITSubStream,
    ITSubStreamControl,
    ITTAPI,
    ITTAPI2,
    ITTAPICallCenter,
    ITTAPIEventNotification,
    ITTAPIObjectEvent,
    ITTAPIObjectEvent2,
    ITTTSTerminalEvent,
    ITTerminal,
    ITTerminalSupport,
    ITTerminalSupport2,
    ITToneDetectionEvent,
    ITToneTerminalEvent,
    ITnef
)]
#[derive(Default)]
struct TapiContractMock {
    invocations: AtomicUsize,
}

impl TapiContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(TapiContractMock_Impl);

impl IEnumACDGroup_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: windows_core::OutRef<'_, ITACDGroup>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumACDGroup> {
        self.not_implemented()
    }
}

impl IEnumAddress_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<ITAddress>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumAddress> {
        self.not_implemented()
    }
}

impl IEnumAgent_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: windows_core::OutRef<'_, ITAgent>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumAgent> {
        self.not_implemented()
    }
}

impl IEnumAgentHandler_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: windows_core::OutRef<'_, ITAgentHandler>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumAgentHandler> {
        self.not_implemented()
    }
}

impl IEnumAgentSession_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: windows_core::OutRef<'_, ITAgentSession>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumAgentSession> {
        self.not_implemented()
    }
}

impl IEnumBstr_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppstrings: *mut windows_core::BSTR, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumBstr> {
        self.not_implemented()
    }
}

impl IEnumCall_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: windows_core::OutRef<'_, ITCallInfo>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumCall> {
        self.not_implemented()
    }
}

impl IEnumCallHub_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<ITCallHub>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumCallHub> {
        self.not_implemented()
    }
}

impl IEnumCallingCard_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: windows_core::OutRef<'_, ITCallingCard>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumCallingCard> {
        self.not_implemented()
    }
}

impl IEnumDialableAddrs_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut windows_core::BSTR, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumDialableAddrs> {
        self.not_implemented()
    }
}

impl IEnumDirectory_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<ITDirectory>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumDirectory> {
        self.not_implemented()
    }
}

impl IEnumDirectoryObject_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, pval: *mut Option<ITDirectoryObject>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumDirectoryObject> {
        self.not_implemented()
    }
}

impl IEnumLocation_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: windows_core::OutRef<'_, ITLocationInfo>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumLocation> {
        self.not_implemented()
    }
}

impl IEnumMcastScope_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppscopes: windows_core::OutRef<'_, IMcastScope>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumMcastScope> {
        self.not_implemented()
    }
}

impl IEnumPhone_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<ITPhone>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumPhone> {
        self.not_implemented()
    }
}

impl IEnumPluggableSuperclassInfo_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<ITPluggableTerminalSuperclassInfo>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumPluggableSuperclassInfo> {
        self.not_implemented()
    }
}

impl IEnumPluggableTerminalClassInfo_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<ITPluggableTerminalClassInfo>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumPluggableTerminalClassInfo> {
        self.not_implemented()
    }
}

impl IEnumQueue_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: windows_core::OutRef<'_, ITQueue>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumQueue> {
        self.not_implemented()
    }
}

impl IEnumStream_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: windows_core::OutRef<'_, ITStream>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumStream> {
        self.not_implemented()
    }
}

impl IEnumSubStream_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: windows_core::OutRef<'_, ITSubStream>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSubStream> {
        self.not_implemented()
    }
}

impl IEnumTerminal_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: windows_core::OutRef<'_, ITTerminal>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumTerminal> {
        self.not_implemented()
    }
}

impl IEnumTerminalClass_Impl for TapiContractMock_Impl {
    fn Next(&self, celt: u32, pelements: *mut windows_core::GUID, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumTerminalClass> {
        self.not_implemented()
    }
}

impl IMcastAddressAllocation_Impl for TapiContractMock_Impl {
    fn Scopes(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateScopes(&self) -> windows_core::Result<IEnumMcastScope> {
        self.not_implemented()
    }
    fn RequestAddress(&self, pscope: windows_core::Ref<'_, IMcastScope>, leasestarttime: f64, leasestoptime: f64, numaddresses: i32) -> windows_core::Result<IMcastLeaseInfo> {
        self.not_implemented()
    }
    fn RenewAddress(&self, lreserved: i32, prenewrequest: windows_core::Ref<'_, IMcastLeaseInfo>) -> windows_core::Result<IMcastLeaseInfo> {
        self.not_implemented()
    }
    fn ReleaseAddress(&self, preleaserequest: windows_core::Ref<'_, IMcastLeaseInfo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateLeaseInfo(&self, leasestarttime: f64, leasestoptime: f64, dwnumaddresses: u32, ppaddresses: *const windows_core::PCWSTR, prequestid: &windows_core::PCWSTR, pserveraddress: &windows_core::PCWSTR) -> windows_core::Result<IMcastLeaseInfo> {
        self.not_implemented()
    }
    fn CreateLeaseInfoFromVariant(&self, leasestarttime: f64, leasestoptime: f64, vaddresses: &windows::Win32::System::Variant::VARIANT, prequestid: &windows_core::BSTR, pserveraddress: &windows_core::BSTR) -> windows_core::Result<IMcastLeaseInfo> {
        self.not_implemented()
    }
}

impl IMcastLeaseInfo_Impl for TapiContractMock_Impl {
    fn RequestID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LeaseStartTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetLeaseStartTime(&self, time: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LeaseStopTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetLeaseStopTime(&self, time: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddressCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ServerAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TTL(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Addresses(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateAddresses(&self) -> windows_core::Result<IEnumBstr> {
        self.not_implemented()
    }
}

impl IMcastScope_Impl for TapiContractMock_Impl {
    fn ScopeID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ServerID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InterfaceID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ScopeDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TTL(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITACDGroup_Impl for TapiContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EnumerateQueues(&self) -> windows_core::Result<IEnumQueue> {
        self.not_implemented()
    }
    fn Queues(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITACDGroupEvent_Impl for TapiContractMock_Impl {
    fn Group(&self) -> windows_core::Result<ITACDGroup> {
        self.not_implemented()
    }
    fn Event(&self) -> windows_core::Result<ACDGROUP_EVENT> {
        self.not_implemented()
    }
}

impl ITAMMediaFormat_Impl for TapiContractMock_Impl {
    fn MediaFormat(&self) -> windows_core::Result<*mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE> {
        self.not_implemented()
    }
    fn SetMediaFormat(&self, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITASRTerminalEvent_Impl for TapiContractMock_Impl {
    fn Terminal(&self) -> windows_core::Result<ITTerminal> {
        self.not_implemented()
    }
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn Error(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
}

impl ITAddress_Impl for TapiContractMock_Impl {
    fn State(&self) -> windows_core::Result<ADDRESS_STATE> {
        self.not_implemented()
    }
    fn AddressName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ServiceProviderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TAPIObject(&self) -> windows_core::Result<ITTAPI> {
        self.not_implemented()
    }
    fn CreateCall(&self, pdestaddress: &windows_core::BSTR, laddresstype: i32, lmediatypes: i32) -> windows_core::Result<ITBasicCallControl> {
        self.not_implemented()
    }
    fn Calls(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateCalls(&self) -> windows_core::Result<IEnumCall> {
        self.not_implemented()
    }
    fn DialableAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreateForwardInfoObject(&self) -> windows_core::Result<ITForwardInformation> {
        self.not_implemented()
    }
    fn Forward(&self, pforwardinfo: windows_core::Ref<'_, ITForwardInformation>, pcall: windows_core::Ref<'_, ITBasicCallControl>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentForwardInfo(&self) -> windows_core::Result<ITForwardInformation> {
        self.not_implemented()
    }
    fn SetMessageWaiting(&self, fmessagewaiting: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MessageWaiting(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDoNotDisturb(&self, fdonotdisturb: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DoNotDisturb(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ITAddress2_Impl for TapiContractMock_Impl {
    fn Phones(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumeratePhones(&self) -> windows_core::Result<IEnumPhone> {
        self.not_implemented()
    }
    fn GetPhoneFromTerminal(&self, pterminal: windows_core::Ref<'_, ITTerminal>) -> windows_core::Result<ITPhone> {
        self.not_implemented()
    }
    fn PreferredPhones(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumeratePreferredPhones(&self) -> windows_core::Result<IEnumPhone> {
        self.not_implemented()
    }
    fn get_EventFilter(&self, tapievent: TAPI_EVENT, lsubevent: i32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn put_EventFilter(&self, tapievent: TAPI_EVENT, lsubevent: i32, benable: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeviceSpecific(&self, pcall: windows_core::Ref<'_, ITCallInfo>, pparams: *const u8, dwsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeviceSpecificVariant(&self, pcall: windows_core::Ref<'_, ITCallInfo>, vardevspecificbytearray: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NegotiateExtVersion(&self, llowversion: i32, lhighversion: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITAddressCapabilities_Impl for TapiContractMock_Impl {
    fn get_AddressCapability(&self, addresscap: ADDRESS_CAPABILITY) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_AddressCapabilityString(&self, addresscapstring: ADDRESS_CAPABILITY_STRING) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CallTreatments(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateCallTreatments(&self) -> windows_core::Result<IEnumBstr> {
        self.not_implemented()
    }
    fn CompletionMessages(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateCompletionMessages(&self) -> windows_core::Result<IEnumBstr> {
        self.not_implemented()
    }
    fn DeviceClasses(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateDeviceClasses(&self) -> windows_core::Result<IEnumBstr> {
        self.not_implemented()
    }
}

impl ITAddressDeviceSpecificEvent_Impl for TapiContractMock_Impl {
    fn Address(&self) -> windows_core::Result<ITAddress> {
        self.not_implemented()
    }
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn lParam1(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn lParam2(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn lParam3(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITAddressEvent_Impl for TapiContractMock_Impl {
    fn Address(&self) -> windows_core::Result<ITAddress> {
        self.not_implemented()
    }
    fn Event(&self) -> windows_core::Result<ADDRESS_EVENT> {
        self.not_implemented()
    }
    fn Terminal(&self) -> windows_core::Result<ITTerminal> {
        self.not_implemented()
    }
}

impl ITAddressTranslation_Impl for TapiContractMock_Impl {
    fn TranslateAddress(&self, paddresstotranslate: &windows_core::BSTR, lcard: i32, ltranslateoptions: i32) -> windows_core::Result<ITAddressTranslationInfo> {
        self.not_implemented()
    }
    fn TranslateDialog(&self, hwndowner: isize, paddressin: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateLocations(&self) -> windows_core::Result<IEnumLocation> {
        self.not_implemented()
    }
    fn Locations(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateCallingCards(&self) -> windows_core::Result<IEnumCallingCard> {
        self.not_implemented()
    }
    fn CallingCards(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITAddressTranslationInfo_Impl for TapiContractMock_Impl {
    fn DialableString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DisplayableString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentCountryCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DestinationCountryCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TranslationResults(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITAgent_Impl for TapiContractMock_Impl {
    fn EnumerateAgentSessions(&self) -> windows_core::Result<IEnumAgentSession> {
        self.not_implemented()
    }
    fn CreateSession(&self, pacdgroup: windows_core::Ref<'_, ITACDGroup>, paddress: windows_core::Ref<'_, ITAddress>) -> windows_core::Result<ITAgentSession> {
        self.not_implemented()
    }
    fn CreateSessionWithPIN(&self, pacdgroup: windows_core::Ref<'_, ITACDGroup>, paddress: windows_core::Ref<'_, ITAddress>, ppin: &windows_core::BSTR) -> windows_core::Result<ITAgentSession> {
        self.not_implemented()
    }
    fn ID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn User(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetState(&self, agentstate: AGENT_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<AGENT_STATE> {
        self.not_implemented()
    }
    fn SetMeasurementPeriod(&self, lperiod: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MeasurementPeriod(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn OverallCallRate(&self) -> windows_core::Result<windows::Win32::System::Com::CY> {
        self.not_implemented()
    }
    fn NumberOfACDCalls(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberOfIncomingCalls(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberOfOutgoingCalls(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalACDTalkTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalACDCallTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalWrapUpTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AgentSessions(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITAgentEvent_Impl for TapiContractMock_Impl {
    fn Agent(&self) -> windows_core::Result<ITAgent> {
        self.not_implemented()
    }
    fn Event(&self) -> windows_core::Result<AGENT_EVENT> {
        self.not_implemented()
    }
}

impl ITAgentHandler_Impl for TapiContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreateAgent(&self) -> windows_core::Result<ITAgent> {
        self.not_implemented()
    }
    fn CreateAgentWithID(&self, pid: &windows_core::BSTR, ppin: &windows_core::BSTR) -> windows_core::Result<ITAgent> {
        self.not_implemented()
    }
    fn EnumerateACDGroups(&self) -> windows_core::Result<IEnumACDGroup> {
        self.not_implemented()
    }
    fn EnumerateUsableAddresses(&self) -> windows_core::Result<IEnumAddress> {
        self.not_implemented()
    }
    fn ACDGroups(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn UsableAddresses(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITAgentHandlerEvent_Impl for TapiContractMock_Impl {
    fn AgentHandler(&self) -> windows_core::Result<ITAgentHandler> {
        self.not_implemented()
    }
    fn Event(&self) -> windows_core::Result<AGENTHANDLER_EVENT> {
        self.not_implemented()
    }
}

impl ITAgentSession_Impl for TapiContractMock_Impl {
    fn Agent(&self) -> windows_core::Result<ITAgent> {
        self.not_implemented()
    }
    fn Address(&self) -> windows_core::Result<ITAddress> {
        self.not_implemented()
    }
    fn ACDGroup(&self) -> windows_core::Result<ITACDGroup> {
        self.not_implemented()
    }
    fn SetState(&self, sessionstate: AGENT_SESSION_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<AGENT_SESSION_STATE> {
        self.not_implemented()
    }
    fn SessionStartTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SessionDuration(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberOfCalls(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalTalkTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AverageTalkTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalCallTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AverageCallTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalWrapUpTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AverageWrapUpTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ACDCallRate(&self) -> windows_core::Result<windows::Win32::System::Com::CY> {
        self.not_implemented()
    }
    fn LongestTimeToAnswer(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AverageTimeToAnswer(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITAgentSessionEvent_Impl for TapiContractMock_Impl {
    fn Session(&self) -> windows_core::Result<ITAgentSession> {
        self.not_implemented()
    }
    fn Event(&self) -> windows_core::Result<AGENT_SESSION_EVENT> {
        self.not_implemented()
    }
}

impl ITAllocatorProperties_Impl for TapiContractMock_Impl {
    fn SetAllocatorProperties(&self, pallocproperties: *const windows::Win32::Media::DirectShow::ALLOCATOR_PROPERTIES) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllocatorProperties(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::ALLOCATOR_PROPERTIES> {
        self.not_implemented()
    }
    fn SetAllocateBuffers(&self, ballocbuffers: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllocateBuffers(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetBufferSize(&self, buffersize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBufferSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ITAutomatedPhoneControl_Impl for TapiContractMock_Impl {
    fn StartTone(&self, tone: PHONE_TONE, lduration: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopTone(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Tone(&self) -> windows_core::Result<PHONE_TONE> {
        self.not_implemented()
    }
    fn StartRinger(&self, lringmode: i32, lduration: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopRinger(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Ringer(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetPhoneHandlingEnabled(&self, fenabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PhoneHandlingEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoEndOfNumberTimeout(&self, ltimeout: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoEndOfNumberTimeout(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAutoDialtone(&self, fenabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoDialtone(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoStopTonesOnOnHook(&self, fenabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoStopTonesOnOnHook(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoStopRingOnOffHook(&self, fenabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoStopRingOnOffHook(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoKeypadTones(&self, fenabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoKeypadTones(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoKeypadTonesMinimumDuration(&self, lduration: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoKeypadTonesMinimumDuration(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAutoVolumeControl(&self, fenabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoVolumeControl(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoVolumeControlStep(&self, lstepsize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoVolumeControlStep(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAutoVolumeControlRepeatDelay(&self, ldelay: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoVolumeControlRepeatDelay(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAutoVolumeControlRepeatPeriod(&self, lperiod: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoVolumeControlRepeatPeriod(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SelectCall(&self, pcall: windows_core::Ref<'_, ITCallInfo>, fselectdefaultterminals: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnselectCall(&self, pcall: windows_core::Ref<'_, ITCallInfo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateSelectedCalls(&self) -> windows_core::Result<IEnumCall> {
        self.not_implemented()
    }
    fn SelectedCalls(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITBasicAudioTerminal_Impl for TapiContractMock_Impl {
    fn SetVolume(&self, lvolume: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Volume(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBalance(&self, lbalance: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Balance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITBasicCallControl_Impl for TapiContractMock_Impl {
    fn Connect(&self, fsync: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Answer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self, code: DISCONNECT_CODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Hold(&self, fhold: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandoffDirect(&self, papplicationname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandoffIndirect(&self, lmediatype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Conference(&self, pcall: windows_core::Ref<'_, ITBasicCallControl>, fsync: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Transfer(&self, pcall: windows_core::Ref<'_, ITBasicCallControl>, fsync: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BlindTransfer(&self, pdestaddress: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SwapHold(&self, pcall: windows_core::Ref<'_, ITBasicCallControl>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParkDirect(&self, pparkaddress: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParkIndirect(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Unpark(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQOS(&self, lmediatype: i32, servicelevel: QOS_SERVICE_LEVEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pickup(&self, pgroupid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Dial(&self, pdestaddress: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish(&self, finishmode: FINISH_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFromConference(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITBasicCallControl2_Impl for TapiContractMock_Impl {
    fn RequestTerminal(&self, bstrterminalclassguid: &windows_core::BSTR, lmediatype: i32, direction: TERMINAL_DIRECTION) -> windows_core::Result<ITTerminal> {
        self.not_implemented()
    }
    fn SelectTerminalOnCall(&self, pterminal: windows_core::Ref<'_, ITTerminal>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnselectTerminalOnCall(&self, pterminal: windows_core::Ref<'_, ITTerminal>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITCallHub_Impl for TapiContractMock_Impl {
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateCalls(&self) -> windows_core::Result<IEnumCall> {
        self.not_implemented()
    }
    fn Calls(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn NumCalls(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<CALLHUB_STATE> {
        self.not_implemented()
    }
}

impl ITCallHubEvent_Impl for TapiContractMock_Impl {
    fn Event(&self) -> windows_core::Result<CALLHUB_EVENT> {
        self.not_implemented()
    }
    fn CallHub(&self) -> windows_core::Result<ITCallHub> {
        self.not_implemented()
    }
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
}

impl ITCallInfo_Impl for TapiContractMock_Impl {
    fn Address(&self) -> windows_core::Result<ITAddress> {
        self.not_implemented()
    }
    fn CallState(&self) -> windows_core::Result<CALL_STATE> {
        self.not_implemented()
    }
    fn Privilege(&self) -> windows_core::Result<CALL_PRIVILEGE> {
        self.not_implemented()
    }
    fn CallHub(&self) -> windows_core::Result<ITCallHub> {
        self.not_implemented()
    }
    fn get_CallInfoLong(&self, callinfolong: CALLINFO_LONG) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn put_CallInfoLong(&self, callinfolong: CALLINFO_LONG, lcallinfolongval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_CallInfoString(&self, callinfostring: CALLINFO_STRING) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_CallInfoString(&self, callinfostring: CALLINFO_STRING, pcallinfostring: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_CallInfoBuffer(&self, callinfobuffer: CALLINFO_BUFFER) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn put_CallInfoBuffer(&self, callinfobuffer: CALLINFO_BUFFER, pcallinfobuffer: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCallInfoBuffer(&self, callinfobuffer: CALLINFO_BUFFER, pdwsize: *mut u32, ppcallinfobuffer: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCallInfoBuffer(&self, callinfobuffer: CALLINFO_BUFFER, dwsize: u32, pcallinfobuffer: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseUserUserInfo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITCallInfo2_Impl for TapiContractMock_Impl {
    fn get_EventFilter(&self, tapievent: TAPI_EVENT, lsubevent: i32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn put_EventFilter(&self, tapievent: TAPI_EVENT, lsubevent: i32, benable: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITCallInfoChangeEvent_Impl for TapiContractMock_Impl {
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn Cause(&self) -> windows_core::Result<CALLINFOCHANGE_CAUSE> {
        self.not_implemented()
    }
    fn CallbackInstance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITCallMediaEvent_Impl for TapiContractMock_Impl {
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn Event(&self) -> windows_core::Result<CALL_MEDIA_EVENT> {
        self.not_implemented()
    }
    fn Error(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn Terminal(&self) -> windows_core::Result<ITTerminal> {
        self.not_implemented()
    }
    fn Stream(&self) -> windows_core::Result<ITStream> {
        self.not_implemented()
    }
    fn Cause(&self) -> windows_core::Result<CALL_MEDIA_EVENT_CAUSE> {
        self.not_implemented()
    }
}

impl ITCallNotificationEvent_Impl for TapiContractMock_Impl {
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn Event(&self) -> windows_core::Result<CALL_NOTIFICATION_EVENT> {
        self.not_implemented()
    }
    fn CallbackInstance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITCallStateEvent_Impl for TapiContractMock_Impl {
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<CALL_STATE> {
        self.not_implemented()
    }
    fn Cause(&self) -> windows_core::Result<CALL_STATE_EVENT_CAUSE> {
        self.not_implemented()
    }
    fn CallbackInstance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITCallingCard_Impl for TapiContractMock_Impl {
    fn PermanentCardID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberOfDigits(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Options(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CardName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SameAreaDialingRule(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LongDistanceDialingRule(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn InternationalDialingRule(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITCollection_Impl for TapiContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(&self, index: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ITCollection2_Impl for TapiContractMock_Impl {
    fn Add(&self, index: i32, pvariant: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITCustomTone_Impl for TapiContractMock_Impl {
    fn Frequency(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetFrequency(&self, lfrequency: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CadenceOn(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCadenceOn(&self, cadenceon: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CadenceOff(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCadenceOff(&self, lcadenceoff: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Volume(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetVolume(&self, lvolume: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITDetectTone_Impl for TapiContractMock_Impl {
    fn AppSpecific(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAppSpecific(&self, lappspecific: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Duration(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDuration(&self, lduration: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Frequency(&self, index: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn put_Frequency(&self, index: i32, lfrequency: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITDigitDetectionEvent_Impl for TapiContractMock_Impl {
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn Digit(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn DigitMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TickCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CallbackInstance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITDigitGenerationEvent_Impl for TapiContractMock_Impl {
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn GenerationTermination(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TickCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CallbackInstance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITDigitsGatheredEvent_Impl for TapiContractMock_Impl {
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn Digits(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GatherTermination(&self) -> windows_core::Result<TAPI_GATHERTERM> {
        self.not_implemented()
    }
    fn TickCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CallbackInstance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITDirectory_Impl for TapiContractMock_Impl {
    fn DirectoryType(&self) -> windows_core::Result<DIRECTORY_TYPE> {
        self.not_implemented()
    }
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsDynamic(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn DefaultObjectTTL(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDefaultObjectTTL(&self, ttl: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableAutoRefresh(&self, fenable: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Connect(&self, fsecure: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Bind(&self, pdomainname: &windows_core::BSTR, pusername: &windows_core::BSTR, ppassword: &windows_core::BSTR, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDirectoryObject(&self, pdirectoryobject: windows_core::Ref<'_, ITDirectoryObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModifyDirectoryObject(&self, pdirectoryobject: windows_core::Ref<'_, ITDirectoryObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RefreshDirectoryObject(&self, pdirectoryobject: windows_core::Ref<'_, ITDirectoryObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteDirectoryObject(&self, pdirectoryobject: windows_core::Ref<'_, ITDirectoryObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_DirectoryObjects(&self, directoryobjecttype: DIRECTORY_OBJECT_TYPE, pname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateDirectoryObjects(&self, directoryobjecttype: DIRECTORY_OBJECT_TYPE, pname: &windows_core::BSTR) -> windows_core::Result<IEnumDirectoryObject> {
        self.not_implemented()
    }
}

impl ITDirectoryObject_Impl for TapiContractMock_Impl {
    fn ObjectType(&self) -> windows_core::Result<DIRECTORY_OBJECT_TYPE> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, pname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_DialableAddrs(&self, dwaddresstype: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateDialableAddrs(&self, dwaddresstype: u32) -> windows_core::Result<IEnumDialableAddrs> {
        self.not_implemented()
    }
    fn SecurityDescriptor(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn SetSecurityDescriptor(&self, psecdes: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITDirectoryObjectConference_Impl for TapiContractMock_Impl {
    fn Protocol(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Originator(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOriginator(&self, poriginator: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdvertisingScope(&self) -> windows_core::Result<RND_ADVERTISING_SCOPE> {
        self.not_implemented()
    }
    fn SetAdvertisingScope(&self, advertisingscope: RND_ADVERTISING_SCOPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Url(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetUrl(&self, purl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, pdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEncrypted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIsEncrypted(&self, fencrypted: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetStartTime(&self, date: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetStopTime(&self, date: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITDirectoryObjectUser_Impl for TapiContractMock_Impl {
    fn IPPhonePrimary(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetIPPhonePrimary(&self, pname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITDispatchMapper_Impl for TapiContractMock_Impl {
    fn QueryDispatchInterface(&self, piid: &windows_core::BSTR, pinterfacetomap: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl ITFileTerminalEvent_Impl for TapiContractMock_Impl {
    fn Terminal(&self) -> windows_core::Result<ITTerminal> {
        self.not_implemented()
    }
    fn Track(&self) -> windows_core::Result<ITFileTrack> {
        self.not_implemented()
    }
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<TERMINAL_MEDIA_STATE> {
        self.not_implemented()
    }
    fn Cause(&self) -> windows_core::Result<FT_STATE_EVENT_CAUSE> {
        self.not_implemented()
    }
    fn Error(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
}

impl ITFileTrack_Impl for TapiContractMock_Impl {
    fn Format(&self) -> windows_core::Result<*mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE> {
        self.not_implemented()
    }
    fn SetFormat(&self, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControllingTerminal(&self) -> windows_core::Result<ITTerminal> {
        self.not_implemented()
    }
    fn AudioFormatForScripting(&self) -> windows_core::Result<ITScriptableAudioFormat> {
        self.not_implemented()
    }
    fn SetAudioFormatForScripting(&self, paudioformat: windows_core::Ref<'_, ITScriptableAudioFormat>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EmptyAudioFormatForScripting(&self) -> windows_core::Result<ITScriptableAudioFormat> {
        self.not_implemented()
    }
}

impl ITForwardInformation_Impl for TapiContractMock_Impl {
    fn SetNumRingsNoAnswer(&self, lnumrings: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NumRingsNoAnswer(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetForwardType(&self, forwardtype: i32, pdestaddress: &windows_core::BSTR, pcalleraddress: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ForwardTypeDestination(&self, forwardtype: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_ForwardTypeCaller(&self, forwardtype: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetForwardType(&self, forwardtype: i32, ppdestinationaddress: *mut windows_core::BSTR, ppcalleraddress: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITForwardInformation2_Impl for TapiContractMock_Impl {
    fn SetForwardType2(&self, forwardtype: i32, pdestaddress: &windows_core::BSTR, destaddresstype: i32, pcalleraddress: &windows_core::BSTR, calleraddresstype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetForwardType2(&self, forwardtype: i32, ppdestinationaddress: *mut windows_core::BSTR, pdestaddresstype: *mut i32, ppcalleraddress: *mut windows_core::BSTR, pcalleraddresstype: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ForwardTypeDestinationAddressType(&self, forwardtype: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_ForwardTypeCallerAddressType(&self, forwardtype: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITILSConfig_Impl for TapiContractMock_Impl {
    fn Port(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPort(&self, port: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITLegacyAddressMediaControl_Impl for TapiContractMock_Impl {
    fn GetID(&self, pdeviceclass: &windows_core::BSTR, pdwsize: *mut u32, ppdeviceid: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDevConfig(&self, pdeviceclass: &windows_core::BSTR, pdwsize: *mut u32, ppdeviceconfig: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDevConfig(&self, pdeviceclass: &windows_core::BSTR, dwsize: u32, pdeviceconfig: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITLegacyAddressMediaControl2_Impl for TapiContractMock_Impl {
    fn ConfigDialog(&self, hwndowner: windows::Win32::Foundation::HWND, pdeviceclass: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConfigDialogEdit(&self, hwndowner: windows::Win32::Foundation::HWND, pdeviceclass: &windows_core::BSTR, dwsizein: u32, pdeviceconfigin: *const u8, pdwsizeout: *mut u32, ppdeviceconfigout: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITLegacyCallMediaControl_Impl for TapiContractMock_Impl {
    fn DetectDigits(&self, digitmode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateDigits(&self, pdigits: &windows_core::BSTR, digitmode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetID(&self, pdeviceclass: &windows_core::BSTR, pdwsize: *mut u32, ppdeviceid: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMediaType(&self, lmediatype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MonitorMedia(&self, lmediatype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITLegacyCallMediaControl2_Impl for TapiContractMock_Impl {
    fn GenerateDigits2(&self, pdigits: &windows_core::BSTR, digitmode: i32, lduration: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GatherDigits(&self, digitmode: i32, lnumdigits: i32, pterminationdigits: &windows_core::BSTR, lfirstdigittimeout: i32, linterdigittimeout: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetectTones(&self, ptonelist: *const TAPI_DETECTTONE, lnumtones: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetectTonesByCollection(&self, pdetecttonecollection: windows_core::Ref<'_, ITCollection2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateTone(&self, tonemode: TAPI_TONEMODE, lduration: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateCustomTones(&self, ptonelist: *const TAPI_CUSTOMTONE, lnumtones: i32, lduration: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateCustomTonesByCollection(&self, pcustomtonecollection: windows_core::Ref<'_, ITCollection2>, lduration: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDetectToneObject(&self) -> windows_core::Result<ITDetectTone> {
        self.not_implemented()
    }
    fn CreateCustomToneObject(&self) -> windows_core::Result<ITCustomTone> {
        self.not_implemented()
    }
    fn GetIDAsVariant(&self, bstrdeviceclass: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITLegacyWaveSupport_Impl for TapiContractMock_Impl {
    fn IsFullDuplex(&self) -> windows_core::Result<FULLDUPLEX_SUPPORT> {
        self.not_implemented()
    }
}

impl ITLocationInfo_Impl for TapiContractMock_Impl {
    fn PermanentLocationID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CountryCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CountryID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Options(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PreferredCardID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LocationName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CityCode(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LocalAccessCode(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LongDistanceAccessCode(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TollPrefixList(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CancelCallWaitingCode(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITMSPAddress_Impl for TapiContractMock_Impl {
    fn Initialize(&self, hevent: *const i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateMSPCall(&self, hcall: *const i32, dwreserved: u32, dwmediatype: u32, pouterunknown: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn ShutdownMSPCall(&self, pstreamcontrol: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceiveTSPData(&self, pmspcall: windows_core::Ref<'_, windows_core::IUnknown>, pbuffer: *const u8, dwsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEvent(&self, pdwsize: *mut u32, peventbuffer: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITMediaControl_Impl for TapiContractMock_Impl {
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MediaState(&self) -> windows_core::Result<TERMINAL_MEDIA_STATE> {
        self.not_implemented()
    }
}

impl ITMediaPlayback_Impl for TapiContractMock_Impl {
    fn SetPlayList(&self, playlistvariant: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayList(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITMediaRecord_Impl for TapiContractMock_Impl {
    fn SetFileName(&self, bstrfilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITMediaSupport_Impl for TapiContractMock_Impl {
    fn MediaTypes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn QueryMediaType(&self, lmediatype: i32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ITMultiTrackTerminal_Impl for TapiContractMock_Impl {
    fn TrackTerminals(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateTrackTerminals(&self) -> windows_core::Result<IEnumTerminal> {
        self.not_implemented()
    }
    fn CreateTrackTerminal(&self, mediatype: i32, terminaldirection: TERMINAL_DIRECTION) -> windows_core::Result<ITTerminal> {
        self.not_implemented()
    }
    fn MediaTypesInUse(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DirectionsInUse(&self) -> windows_core::Result<TERMINAL_DIRECTION> {
        self.not_implemented()
    }
    fn RemoveTrackTerminal(&self, ptrackterminaltoremove: windows_core::Ref<'_, ITTerminal>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITPhone_Impl for TapiContractMock_Impl {
    fn Open(&self, privilege: PHONE_PRIVILEGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Addresses(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateAddresses(&self) -> windows_core::Result<IEnumAddress> {
        self.not_implemented()
    }
    fn get_PhoneCapsLong(&self, pclcap: PHONECAPS_LONG) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_PhoneCapsString(&self, pcscap: PHONECAPS_STRING) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_Terminals(&self, paddress: windows_core::Ref<'_, ITAddress>) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateTerminals(&self, paddress: windows_core::Ref<'_, ITAddress>) -> windows_core::Result<IEnumTerminal> {
        self.not_implemented()
    }
    fn get_ButtonMode(&self, lbuttonid: i32) -> windows_core::Result<PHONE_BUTTON_MODE> {
        self.not_implemented()
    }
    fn put_ButtonMode(&self, lbuttonid: i32, buttonmode: PHONE_BUTTON_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ButtonFunction(&self, lbuttonid: i32) -> windows_core::Result<PHONE_BUTTON_FUNCTION> {
        self.not_implemented()
    }
    fn put_ButtonFunction(&self, lbuttonid: i32, buttonfunction: PHONE_BUTTON_FUNCTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ButtonText(&self, lbuttonid: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_ButtonText(&self, lbuttonid: i32, bstrbuttontext: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ButtonState(&self, lbuttonid: i32) -> windows_core::Result<PHONE_BUTTON_STATE> {
        self.not_implemented()
    }
    fn get_HookSwitchState(&self, hookswitchdevice: PHONE_HOOK_SWITCH_DEVICE) -> windows_core::Result<PHONE_HOOK_SWITCH_STATE> {
        self.not_implemented()
    }
    fn put_HookSwitchState(&self, hookswitchdevice: PHONE_HOOK_SWITCH_DEVICE, hookswitchstate: PHONE_HOOK_SWITCH_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRingMode(&self, lringmode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RingMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRingVolume(&self, lringvolume: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RingVolume(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Privilege(&self) -> windows_core::Result<PHONE_PRIVILEGE> {
        self.not_implemented()
    }
    fn GetPhoneCapsBuffer(&self, pcbcaps: PHONECAPS_BUFFER, pdwsize: *mut u32, ppphonecapsbuffer: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_PhoneCapsBuffer(&self, pcbcaps: PHONECAPS_BUFFER) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn get_LampMode(&self, llampid: i32) -> windows_core::Result<PHONE_LAMP_MODE> {
        self.not_implemented()
    }
    fn put_LampMode(&self, llampid: i32, lampmode: PHONE_LAMP_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Display(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDisplay(&self, lrow: i32, lcolumn: i32, bstrdisplay: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreferredAddresses(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumeratePreferredAddresses(&self) -> windows_core::Result<IEnumAddress> {
        self.not_implemented()
    }
    fn DeviceSpecific(&self, pparams: *const u8, dwsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeviceSpecificVariant(&self, vardevspecificbytearray: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NegotiateExtVersion(&self, llowversion: i32, lhighversion: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITPhoneDeviceSpecificEvent_Impl for TapiContractMock_Impl {
    fn Phone(&self) -> windows_core::Result<ITPhone> {
        self.not_implemented()
    }
    fn lParam1(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn lParam2(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn lParam3(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITPhoneEvent_Impl for TapiContractMock_Impl {
    fn Phone(&self) -> windows_core::Result<ITPhone> {
        self.not_implemented()
    }
    fn Event(&self) -> windows_core::Result<PHONE_EVENT> {
        self.not_implemented()
    }
    fn ButtonState(&self) -> windows_core::Result<PHONE_BUTTON_STATE> {
        self.not_implemented()
    }
    fn HookSwitchState(&self) -> windows_core::Result<PHONE_HOOK_SWITCH_STATE> {
        self.not_implemented()
    }
    fn HookSwitchDevice(&self) -> windows_core::Result<PHONE_HOOK_SWITCH_DEVICE> {
        self.not_implemented()
    }
    fn RingMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ButtonLampId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberGathered(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
}

impl ITPluggableTerminalClassInfo_Impl for TapiContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Company(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Version(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TerminalClass(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CLSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Direction(&self) -> windows_core::Result<TERMINAL_DIRECTION> {
        self.not_implemented()
    }
    fn MediaTypes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITPluggableTerminalEventSink_Impl for TapiContractMock_Impl {
    fn FireEvent(&self, pmspeventinfo: *const MSP_EVENT_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITPluggableTerminalEventSinkRegistration_Impl for TapiContractMock_Impl {
    fn RegisterSink(&self, peventsink: windows_core::Ref<'_, ITPluggableTerminalEventSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterSink(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITPluggableTerminalSuperclassInfo_Impl for TapiContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CLSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITPrivateEvent_Impl for TapiContractMock_Impl {
    fn Address(&self) -> windows_core::Result<ITAddress> {
        self.not_implemented()
    }
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn CallHub(&self) -> windows_core::Result<ITCallHub> {
        self.not_implemented()
    }
    fn EventCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn EventInterface(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl ITQOSEvent_Impl for TapiContractMock_Impl {
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn Event(&self) -> windows_core::Result<QOS_EVENT> {
        self.not_implemented()
    }
    fn MediaType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITQueue_Impl for TapiContractMock_Impl {
    fn SetMeasurementPeriod(&self, lperiod: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MeasurementPeriod(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalCallsQueued(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentCallsQueued(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalCallsAbandoned(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalCallsFlowedIn(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalCallsFlowedOut(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LongestEverWaitTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentLongestWaitTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AverageWaitTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FinalDisposition(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITQueueEvent_Impl for TapiContractMock_Impl {
    fn Queue(&self) -> windows_core::Result<ITQueue> {
        self.not_implemented()
    }
    fn Event(&self) -> windows_core::Result<ACDQUEUE_EVENT> {
        self.not_implemented()
    }
}

impl ITRendezvous_Impl for TapiContractMock_Impl {
    fn DefaultDirectories(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateDefaultDirectories(&self) -> windows_core::Result<IEnumDirectory> {
        self.not_implemented()
    }
    fn CreateDirectory(&self, directorytype: DIRECTORY_TYPE, pname: &windows_core::BSTR) -> windows_core::Result<ITDirectory> {
        self.not_implemented()
    }
    fn CreateDirectoryObject(&self, directoryobjecttype: DIRECTORY_OBJECT_TYPE, pname: &windows_core::BSTR) -> windows_core::Result<ITDirectoryObject> {
        self.not_implemented()
    }
}

impl ITRequest_Impl for TapiContractMock_Impl {
    fn MakeCall(&self, pdestaddress: &windows_core::BSTR, pappname: &windows_core::BSTR, pcalledparty: &windows_core::BSTR, pcomment: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITRequestEvent_Impl for TapiContractMock_Impl {
    fn RegistrationInstance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RequestMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DestAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AppName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CalledParty(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Comment(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITScriptableAudioFormat_Impl for TapiContractMock_Impl {
    fn Channels(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetChannels(&self, nnewval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SamplesPerSec(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSamplesPerSec(&self, nnewval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AvgBytesPerSec(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAvgBytesPerSec(&self, nnewval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BlockAlign(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBlockAlign(&self, nnewval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BitsPerSample(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBitsPerSample(&self, nnewval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FormatTag(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetFormatTag(&self, nnewval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITStaticAudioTerminal_Impl for TapiContractMock_Impl {
    fn WaveId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITStream_Impl for TapiContractMock_Impl {
    fn MediaType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Direction(&self) -> windows_core::Result<TERMINAL_DIRECTION> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn StartStream(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PauseStream(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopStream(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectTerminal(&self, pterminal: windows_core::Ref<'_, ITTerminal>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnselectTerminal(&self, pterminal: windows_core::Ref<'_, ITTerminal>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateTerminals(&self) -> windows_core::Result<IEnumTerminal> {
        self.not_implemented()
    }
    fn Terminals(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITStreamControl_Impl for TapiContractMock_Impl {
    fn CreateStream(&self, lmediatype: i32, td: TERMINAL_DIRECTION) -> windows_core::Result<ITStream> {
        self.not_implemented()
    }
    fn RemoveStream(&self, pstream: windows_core::Ref<'_, ITStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateStreams(&self) -> windows_core::Result<IEnumStream> {
        self.not_implemented()
    }
    fn Streams(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITSubStream_Impl for TapiContractMock_Impl {
    fn StartSubStream(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PauseSubStream(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopSubStream(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectTerminal(&self, pterminal: windows_core::Ref<'_, ITTerminal>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnselectTerminal(&self, pterminal: windows_core::Ref<'_, ITTerminal>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateTerminals(&self) -> windows_core::Result<IEnumTerminal> {
        self.not_implemented()
    }
    fn Terminals(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Stream(&self) -> windows_core::Result<ITStream> {
        self.not_implemented()
    }
}

impl ITSubStreamControl_Impl for TapiContractMock_Impl {
    fn CreateSubStream(&self) -> windows_core::Result<ITSubStream> {
        self.not_implemented()
    }
    fn RemoveSubStream(&self, psubstream: windows_core::Ref<'_, ITSubStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateSubStreams(&self) -> windows_core::Result<IEnumSubStream> {
        self.not_implemented()
    }
    fn SubStreams(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITTAPI_Impl for TapiContractMock_Impl {
    fn Initialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Addresses(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateAddresses(&self) -> windows_core::Result<IEnumAddress> {
        self.not_implemented()
    }
    fn RegisterCallNotifications(&self, paddress: windows_core::Ref<'_, ITAddress>, fmonitor: windows::Win32::Foundation::VARIANT_BOOL, fowner: windows::Win32::Foundation::VARIANT_BOOL, lmediatypes: i32, lcallbackinstance: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn UnregisterNotifications(&self, lregister: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CallHubs(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateCallHubs(&self) -> windows_core::Result<IEnumCallHub> {
        self.not_implemented()
    }
    fn SetCallHubTracking(&self, paddresses: &windows::Win32::System::Variant::VARIANT, btracking: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumeratePrivateTAPIObjects(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumUnknown> {
        self.not_implemented()
    }
    fn PrivateTAPIObjects(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn RegisterRequestRecipient(&self, lregistrationinstance: i32, lrequestmode: i32, fenable: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAssistedTelephonyPriority(&self, pappfilename: &windows_core::BSTR, fpriority: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetApplicationPriority(&self, pappfilename: &windows_core::BSTR, lmediatype: i32, fpriority: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilter(&self, lfiltermask: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventFilter(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITTAPI2_Impl for TapiContractMock_Impl {
    fn Phones(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumeratePhones(&self) -> windows_core::Result<IEnumPhone> {
        self.not_implemented()
    }
    fn CreateEmptyCollectionObject(&self) -> windows_core::Result<ITCollection2> {
        self.not_implemented()
    }
}

impl ITTAPICallCenter_Impl for TapiContractMock_Impl {
    fn EnumerateAgentHandlers(&self) -> windows_core::Result<IEnumAgentHandler> {
        self.not_implemented()
    }
    fn AgentHandlers(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITTAPIEventNotification_Impl for TapiContractMock_Impl {
    fn Event(&self, tapievent: TAPI_EVENT, pevent: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITTAPIObjectEvent_Impl for TapiContractMock_Impl {
    fn TAPIObject(&self) -> windows_core::Result<ITTAPI> {
        self.not_implemented()
    }
    fn Event(&self) -> windows_core::Result<TAPIOBJECT_EVENT> {
        self.not_implemented()
    }
    fn Address(&self) -> windows_core::Result<ITAddress> {
        self.not_implemented()
    }
    fn CallbackInstance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITTAPIObjectEvent2_Impl for TapiContractMock_Impl {
    fn Phone(&self) -> windows_core::Result<ITPhone> {
        self.not_implemented()
    }
}

impl ITTTSTerminalEvent_Impl for TapiContractMock_Impl {
    fn Terminal(&self) -> windows_core::Result<ITTerminal> {
        self.not_implemented()
    }
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn Error(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
}

impl ITTerminal_Impl for TapiContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<TERMINAL_STATE> {
        self.not_implemented()
    }
    fn TerminalType(&self) -> windows_core::Result<TERMINAL_TYPE> {
        self.not_implemented()
    }
    fn TerminalClass(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MediaType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Direction(&self) -> windows_core::Result<TERMINAL_DIRECTION> {
        self.not_implemented()
    }
}

impl ITTerminalSupport_Impl for TapiContractMock_Impl {
    fn StaticTerminals(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateStaticTerminals(&self) -> windows_core::Result<IEnumTerminal> {
        self.not_implemented()
    }
    fn DynamicTerminalClasses(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumerateDynamicTerminalClasses(&self) -> windows_core::Result<IEnumTerminalClass> {
        self.not_implemented()
    }
    fn CreateTerminal(&self, pterminalclass: &windows_core::BSTR, lmediatype: i32, direction: TERMINAL_DIRECTION) -> windows_core::Result<ITTerminal> {
        self.not_implemented()
    }
    fn GetDefaultStaticTerminal(&self, lmediatype: i32, direction: TERMINAL_DIRECTION) -> windows_core::Result<ITTerminal> {
        self.not_implemented()
    }
}

impl ITTerminalSupport2_Impl for TapiContractMock_Impl {
    fn PluggableSuperclasses(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumeratePluggableSuperclasses(&self) -> windows_core::Result<IEnumPluggableSuperclassInfo> {
        self.not_implemented()
    }
    fn get_PluggableTerminalClasses(&self, bstrterminalsuperclass: &windows_core::BSTR, lmediatype: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumeratePluggableTerminalClasses(&self, iidterminalsuperclass: &windows_core::GUID, lmediatype: i32) -> windows_core::Result<IEnumPluggableTerminalClassInfo> {
        self.not_implemented()
    }
}

impl ITToneDetectionEvent_Impl for TapiContractMock_Impl {
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn AppSpecific(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TickCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CallbackInstance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITToneTerminalEvent_Impl for TapiContractMock_Impl {
    fn Terminal(&self) -> windows_core::Result<ITTerminal> {
        self.not_implemented()
    }
    fn Call(&self) -> windows_core::Result<ITCallInfo> {
        self.not_implemented()
    }
    fn Error(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
}

impl ITnef_Impl for TapiContractMock_Impl {
    fn AddProps(&self, ulflags: u32, ulelemid: u32, lpvdata: *mut core::ffi::c_void, lpproplist: *mut windows::Win32::System::AddressBook::SPropTagArray) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExtractProps(&self, ulflags: u32, lpproplist: *mut windows::Win32::System::AddressBook::SPropTagArray, lpproblems: *mut *mut STnefProblemArray) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish(&self, ulflags: u32, lpkey: *mut u16, lpproblems: *mut *mut STnefProblemArray) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenTaggedBody(&self, lpmessage: windows_core::Ref<'_, windows::Win32::System::AddressBook::IMessage>, ulflags: u32) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn SetProps(&self, ulflags: u32, ulelemid: u32, cvalues: u32, lpprops: *mut windows::Win32::System::AddressBook::SPropValue) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncodeRecips(&self, ulflags: u32, lprecipienttable: windows_core::Ref<'_, windows::Win32::System::AddressBook::IMAPITable>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FinishComponent(&self, ulflags: u32, ulcomponentid: u32, lpcustomproplist: *mut windows::Win32::System::AddressBook::SPropTagArray, lpcustomprops: *mut windows::Win32::System::AddressBook::SPropValue, lpproplist: *mut windows::Win32::System::AddressBook::SPropTagArray, lpproblems: *mut *mut STnefProblemArray) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn tapi_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(TapiContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IEnumACDGroup>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumAddress>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumAgent>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumAgentHandler>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumAgentSession>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumBstr>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumCall>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumCallHub>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumCallingCard>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumDialableAddrs>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumDirectory>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumDirectoryObject>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumLocation>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumMcastScope>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumPhone>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumPluggableSuperclassInfo>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumPluggableTerminalClassInfo>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumQueue>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumStream>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSubStream>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTerminal>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTerminalClass>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMcastAddressAllocation>();
            let _ = (interface.vtable().Scopes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateScopes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestAddress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RenewAddress)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateLeaseInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateLeaseInfoFromVariant)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMcastLeaseInfo>();
            let _ = (interface.vtable().RequestID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LeaseStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLeaseStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LeaseStopTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLeaseStopTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddressCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServerAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TTL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Addresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateAddresses)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMcastScope>();
            let _ = (interface.vtable().ScopeID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServerID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InterfaceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScopeDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TTL)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITACDGroup>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateQueues)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Queues)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITACDGroupEvent>();
            let _ = (interface.vtable().Group)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAMMediaFormat>();
            let _ = (interface.vtable().MediaFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMediaFormat)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITASRTerminalEvent>();
            let _ = (interface.vtable().Terminal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Error)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAddress>();
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddressName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TAPIObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateCall)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Calls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateCalls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DialableAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateForwardInfoObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Forward)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CurrentForwardInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMessageWaiting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MessageWaiting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDoNotDisturb)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DoNotDisturb)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAddress2>();
            let _ = (interface.vtable().Phones)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumeratePhones)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPhoneFromTerminal)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PreferredPhones)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumeratePreferredPhones)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_EventFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().put_EventFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeviceSpecific)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeviceSpecificVariant)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NegotiateExtVersion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAddressCapabilities>();
            let _ = (interface.vtable().get_AddressCapability)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_AddressCapabilityString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CallTreatments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateCallTreatments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompletionMessages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateCompletionMessages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceClasses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateDeviceClasses)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAddressDeviceSpecificEvent>();
            let _ = (interface.vtable().Address)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lParam1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lParam2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lParam3)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAddressEvent>();
            let _ = (interface.vtable().Address)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAddressTranslation>();
            let _ = (interface.vtable().TranslateAddress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TranslateDialog)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateLocations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Locations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateCallingCards)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallingCards)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAddressTranslationInfo>();
            let _ = (interface.vtable().DialableString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayableString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestinationCountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TranslationResults)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAgent>();
            let _ = (interface.vtable().EnumerateAgentSessions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateSession)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSessionWithPIN)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().User)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMeasurementPeriod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MeasurementPeriod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OverallCallRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfACDCalls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfIncomingCalls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfOutgoingCalls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalACDTalkTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalACDCallTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalWrapUpTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AgentSessions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAgentEvent>();
            let _ = (interface.vtable().Agent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAgentHandler>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateAgent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateAgentWithID)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateACDGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateUsableAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ACDGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UsableAddresses)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAgentHandlerEvent>();
            let _ = (interface.vtable().AgentHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAgentSession>();
            let _ = (interface.vtable().Agent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Address)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ACDGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfCalls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalTalkTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AverageTalkTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalCallTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AverageCallTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalWrapUpTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AverageWrapUpTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ACDCallRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LongestTimeToAnswer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AverageTimeToAnswer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAgentSessionEvent>();
            let _ = (interface.vtable().Session)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAllocatorProperties>();
            let _ = (interface.vtable().SetAllocatorProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAllocatorProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllocateBuffers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAllocateBuffers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBufferSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBufferSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITAutomatedPhoneControl>();
            let _ = (interface.vtable().StartTone)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StopTone)(interface.as_raw());
            let _ = (interface.vtable().Tone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartRinger)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StopRinger)(interface.as_raw());
            let _ = (interface.vtable().Ringer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPhoneHandlingEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PhoneHandlingEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoEndOfNumberTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoEndOfNumberTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoDialtone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoDialtone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoStopTonesOnOnHook)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoStopTonesOnOnHook)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoStopRingOnOffHook)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoStopRingOnOffHook)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoKeypadTones)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoKeypadTones)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoKeypadTonesMinimumDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoKeypadTonesMinimumDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoVolumeControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoVolumeControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoVolumeControlStep)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoVolumeControlStep)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoVolumeControlRepeatDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoVolumeControlRepeatDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoVolumeControlRepeatPeriod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoVolumeControlRepeatPeriod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectCall)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnselectCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateSelectedCalls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectedCalls)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITBasicAudioTerminal>();
            let _ = (interface.vtable().SetVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Volume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBalance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Balance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITBasicCallControl>();
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Answer)(interface.as_raw());
            let _ = (interface.vtable().Disconnect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Hold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HandoffDirect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HandoffIndirect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Conference)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Transfer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BlindTransfer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SwapHold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParkDirect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParkIndirect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unpark)(interface.as_raw());
            let _ = (interface.vtable().SetQOS)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Pickup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Dial)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveFromConference)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITBasicCallControl2>();
            let _ = (interface.vtable().RequestTerminal)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectTerminalOnCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnselectTerminalOnCall)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITCallHub>();
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().EnumerateCalls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Calls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumCalls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITCallHubEvent>();
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallHub)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITCallInfo>();
            let _ = (interface.vtable().Address)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Privilege)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallHub)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_CallInfoLong)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_CallInfoLong)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_CallInfoString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_CallInfoString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_CallInfoBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_CallInfoBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCallInfoBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCallInfoBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseUserUserInfo)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITCallInfo2>();
            let _ = (interface.vtable().get_EventFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().put_EventFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITCallInfoChangeEvent>();
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cause)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallbackInstance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITCallMediaEvent>();
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Error)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cause)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITCallNotificationEvent>();
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallbackInstance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITCallStateEvent>();
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cause)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallbackInstance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITCallingCard>();
            let _ = (interface.vtable().PermanentCardID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfDigits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Options)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CardName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SameAreaDialingRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LongDistanceDialingRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InternationalDialingRule)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITCollection2>();
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITCustomTone>();
            let _ = (interface.vtable().Frequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CadenceOn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCadenceOn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CadenceOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCadenceOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Volume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVolume)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITDetectTone>();
            let _ = (interface.vtable().AppSpecific)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAppSpecific)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Duration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Frequency)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Frequency)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITDigitDetectionEvent>();
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Digit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DigitMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TickCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallbackInstance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITDigitGenerationEvent>();
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GenerationTermination)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TickCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallbackInstance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITDigitsGatheredEvent>();
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Digits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GatherTermination)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TickCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallbackInstance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITDirectory>();
            let _ = (interface.vtable().DirectoryType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDynamic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultObjectTTL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultObjectTTL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableAutoRefresh)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Bind)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDirectoryObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModifyDirectoryObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RefreshDirectoryObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteDirectoryObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_DirectoryObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateDirectoryObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITDirectoryObject>();
            let _ = (interface.vtable().ObjectType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_DialableAddrs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateDialableAddrs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SecurityDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurityDescriptor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITDirectoryObjectConference>();
            let _ = (interface.vtable().Protocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Originator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOriginator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AdvertisingScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAdvertisingScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Url)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEncrypted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsEncrypted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStopTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITDirectoryObjectUser>();
            let _ = (interface.vtable().IPPhonePrimary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIPPhonePrimary)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITDispatchMapper>();
            let _ = (interface.vtable().QueryDispatchInterface)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITFileTerminalEvent>();
            let _ = (interface.vtable().Terminal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Track)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cause)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Error)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITFileTrack>();
            let _ = (interface.vtable().Format)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ControllingTerminal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioFormatForScripting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAudioFormatForScripting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EmptyAudioFormatForScripting)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITForwardInformation>();
            let _ = (interface.vtable().SetNumRingsNoAnswer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumRingsNoAnswer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetForwardType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ForwardTypeDestination)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ForwardTypeCaller)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetForwardType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITForwardInformation2>();
            let _ = (interface.vtable().SetForwardType2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetForwardType2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ForwardTypeDestinationAddressType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ForwardTypeCallerAddressType)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITILSConfig>();
            let _ = (interface.vtable().Port)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPort)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITLegacyAddressMediaControl>();
            let _ = (interface.vtable().GetID)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDevConfig)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDevConfig)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITLegacyAddressMediaControl2>();
            let _ = (interface.vtable().ConfigDialog)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConfigDialogEdit)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITLegacyCallMediaControl>();
            let _ = (interface.vtable().DetectDigits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GenerateDigits)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetID)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MonitorMedia)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITLegacyCallMediaControl2>();
            let _ = (interface.vtable().GenerateDigits2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GatherDigits)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DetectTones)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DetectTonesByCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GenerateTone)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GenerateCustomTones)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GenerateCustomTonesByCollection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateDetectToneObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateCustomToneObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIDAsVariant)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITLegacyWaveSupport>();
            let _ = (interface.vtable().IsFullDuplex)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITLocationInfo>();
            let _ = (interface.vtable().PermanentLocationID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CountryID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Options)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PreferredCardID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CityCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalAccessCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LongDistanceAccessCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TollPrefixList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelCallWaitingCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITMSPAddress>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
            let _ = (interface.vtable().CreateMSPCall)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShutdownMSPCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiveTSPData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITMediaControl>();
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().MediaState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITMediaPlayback>();
            let _ = (interface.vtable().SetPlayList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayList)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITMediaRecord>();
            let _ = (interface.vtable().SetFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FileName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITMediaSupport>();
            let _ = (interface.vtable().MediaTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryMediaType)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITMultiTrackTerminal>();
            let _ = (interface.vtable().TrackTerminals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateTrackTerminals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTrackTerminal)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MediaTypesInUse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DirectionsInUse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveTrackTerminal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITPhone>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Addresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_PhoneCapsLong)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_PhoneCapsString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Terminals)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateTerminals)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ButtonMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_ButtonMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ButtonFunction)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_ButtonFunction)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ButtonText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_ButtonText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ButtonState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_HookSwitchState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_HookSwitchState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRingVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RingVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Privilege)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPhoneCapsBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_PhoneCapsBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_LampMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_LampMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Display)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplay)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreferredAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumeratePreferredAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceSpecific)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeviceSpecificVariant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NegotiateExtVersion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITPhoneDeviceSpecificEvent>();
            let _ = (interface.vtable().Phone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lParam1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lParam2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lParam3)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITPhoneEvent>();
            let _ = (interface.vtable().Phone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ButtonState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HookSwitchState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HookSwitchDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ButtonLampId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberGathered)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITPluggableTerminalClassInfo>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Company)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TerminalClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Direction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaTypes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITPluggableTerminalEventSink>();
            let _ = (interface.vtable().FireEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITPluggableTerminalEventSinkRegistration>();
            let _ = (interface.vtable().RegisterSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterSink)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITPluggableTerminalSuperclassInfo>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CLSID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITPrivateEvent>();
            let _ = (interface.vtable().Address)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallHub)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventInterface)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITQOSEvent>();
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITQueue>();
            let _ = (interface.vtable().SetMeasurementPeriod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MeasurementPeriod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalCallsQueued)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCallsQueued)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalCallsAbandoned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalCallsFlowedIn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalCallsFlowedOut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LongestEverWaitTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentLongestWaitTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AverageWaitTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FinalDisposition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITQueueEvent>();
            let _ = (interface.vtable().Queue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITRendezvous>();
            let _ = (interface.vtable().DefaultDirectories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateDefaultDirectories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateDirectory)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateDirectoryObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITRequest>();
            let _ = (interface.vtable().MakeCall)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITRequestEvent>();
            let _ = (interface.vtable().RegistrationInstance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CalledParty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Comment)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITScriptableAudioFormat>();
            let _ = (interface.vtable().Channels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChannels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SamplesPerSec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSamplesPerSec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AvgBytesPerSec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAvgBytesPerSec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BlockAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBlockAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BitsPerSample)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBitsPerSample)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FormatTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormatTag)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITStaticAudioTerminal>();
            let _ = (interface.vtable().WaveId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITStream>();
            let _ = (interface.vtable().MediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Direction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartStream)(interface.as_raw());
            let _ = (interface.vtable().PauseStream)(interface.as_raw());
            let _ = (interface.vtable().StopStream)(interface.as_raw());
            let _ = (interface.vtable().SelectTerminal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnselectTerminal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateTerminals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminals)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITStreamControl>();
            let _ = (interface.vtable().CreateStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateStreams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Streams)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITSubStream>();
            let _ = (interface.vtable().StartSubStream)(interface.as_raw());
            let _ = (interface.vtable().PauseSubStream)(interface.as_raw());
            let _ = (interface.vtable().StopSubStream)(interface.as_raw());
            let _ = (interface.vtable().SelectTerminal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnselectTerminal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateTerminals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITSubStreamControl>();
            let _ = (interface.vtable().CreateSubStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveSubStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateSubStreams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubStreams)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITTAPI>();
            let _ = (interface.vtable().Initialize)(interface.as_raw());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
            let _ = (interface.vtable().Addresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterCallNotifications)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterNotifications)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallHubs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateCallHubs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCallHubTracking)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumeratePrivateTAPIObjects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateTAPIObjects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterRequestRecipient)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAssistedTelephonyPriority)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetApplicationPriority)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITTAPI2>();
            let _ = (interface.vtable().Phones)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumeratePhones)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateEmptyCollectionObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITTAPICallCenter>();
            let _ = (interface.vtable().EnumerateAgentHandlers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AgentHandlers)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITTAPIEventNotification>();
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITTAPIObjectEvent>();
            let _ = (interface.vtable().TAPIObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Address)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallbackInstance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITTAPIObjectEvent2>();
            let _ = (interface.vtable().Phone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITTTSTerminalEvent>();
            let _ = (interface.vtable().Terminal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Error)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITTerminal>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TerminalType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TerminalClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Direction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITTerminalSupport>();
            let _ = (interface.vtable().StaticTerminals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateStaticTerminals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DynamicTerminalClasses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateDynamicTerminalClasses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTerminal)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultStaticTerminal)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITTerminalSupport2>();
            let _ = (interface.vtable().PluggableSuperclasses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumeratePluggableSuperclasses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_PluggableTerminalClasses)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumeratePluggableTerminalClasses)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITToneDetectionEvent>();
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppSpecific)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TickCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallbackInstance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITToneTerminalEvent>();
            let _ = (interface.vtable().Terminal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Error)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITnef>();
            let _ = (interface.vtable().AddProps)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExtractProps)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenTaggedBody)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProps)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EncodeRecips)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FinishComponent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        673,
        "every cataloged Windows.Win32.Devices.Tapi COM method and required base vtable slot was dispatched"
    );
}
