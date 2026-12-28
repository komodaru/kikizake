#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::RealTimeCommunications::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    INetworkTransportSettings,
    INotificationTransportSync,
    IRTCBuddy,
    IRTCPresenceContact,
    IRTCBuddy2,
    IRTCBuddyEvent,
    IDispatch,
    IRTCBuddyEvent2,
    IRTCBuddyGroup,
    IRTCBuddyGroupEvent,
    IRTCClient,
    IRTCClient2,
    IRTCClientEvent,
    IRTCClientPortManagement,
    IRTCClientPresence,
    IRTCClientPresence2,
    IRTCClientProvisioning,
    IRTCClientProvisioning2,
    IRTCCollection,
    IRTCEnumBuddies,
    IRTCEnumGroups,
    IRTCEnumParticipants,
    IRTCEnumPresenceDevices,
    IRTCEnumProfiles,
    IRTCEnumUserSearchResults,
    IRTCEnumWatchers,
    IRTCEventNotification,
    IRTCInfoEvent,
    IRTCIntensityEvent,
    IRTCMediaEvent,
    IRTCMediaRequestEvent,
    IRTCMessagingEvent,
    IRTCParticipant,
    IRTCParticipantStateChangeEvent,
    IRTCPortManager,
    IRTCPresenceDataEvent,
    IRTCPresenceDevice,
    IRTCPresencePropertyEvent,
    IRTCPresenceStatusEvent,
    IRTCProfile,
    IRTCProfile2,
    IRTCProfileEvent,
    IRTCProfileEvent2,
    IRTCReInviteEvent,
    IRTCRegistrationStateChangeEvent,
    IRTCRoamingEvent,
    IRTCSession,
    IRTCSession2,
    IRTCSessionCallControl,
    IRTCSessionDescriptionManager,
    IRTCSessionOperationCompleteEvent,
    IRTCSessionOperationCompleteEvent2,
    IRTCSessionPortManagement,
    IRTCSessionReferStatusEvent,
    IRTCSessionReferredEvent,
    IRTCSessionStateChangeEvent,
    IRTCSessionStateChangeEvent2,
    IRTCUserSearch,
    IRTCUserSearchQuery,
    IRTCUserSearchResult,
    IRTCUserSearchResultsEvent,
    IRTCWatcher,
    IRTCWatcher2,
    IRTCWatcherEvent,
    IRTCWatcherEvent2,
    ITransportSettingsInternal
)]
#[derive(Default)]
struct RealTimeCommunicationsContractMock {
    invocations: AtomicUsize,
}

impl RealTimeCommunicationsContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(RealTimeCommunicationsContractMock_Impl);

impl INetworkTransportSettings_Impl for RealTimeCommunicationsContractMock_Impl {
    fn ApplySetting(&self, settingid: *const windows::Win32::Networking::WinSock::TRANSPORT_SETTING_ID, lengthin: u32, valuein: *const u8, lengthout: *mut u32, valueout: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QuerySetting(&self, settingid: *const windows::Win32::Networking::WinSock::TRANSPORT_SETTING_ID, lengthin: u32, valuein: *const u8, lengthout: *mut u32, valueout: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INotificationTransportSync_Impl for RealTimeCommunicationsContractMock_Impl {
    fn CompleteDelivery(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCBuddy_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Status(&self) -> windows_core::Result<RTC_PRESENCE_STATUS> {
        self.not_implemented()
    }
    fn Notes(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRTCPresenceContact_Impl for RealTimeCommunicationsContractMock_Impl {
    fn PresentityURI(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPresentityURI(&self, bstrpresentityuri: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Data(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetData(&self, bstrdata: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Persistent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetPersistent(&self, fpersistent: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCBuddy2_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Profile(&self) -> windows_core::Result<IRTCProfile2> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateGroups(&self) -> windows_core::Result<IRTCEnumGroups> {
        self.not_implemented()
    }
    fn Groups(&self) -> windows_core::Result<IRTCCollection> {
        self.not_implemented()
    }
    fn get_PresenceProperty(&self, enproperty: RTC_PRESENCE_PROPERTY) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EnumeratePresenceDevices(&self) -> windows_core::Result<IRTCEnumPresenceDevices> {
        self.not_implemented()
    }
    fn PresenceDevices(&self) -> windows_core::Result<IRTCCollection> {
        self.not_implemented()
    }
    fn SubscriptionType(&self) -> windows_core::Result<RTC_BUDDY_SUBSCRIPTION_TYPE> {
        self.not_implemented()
    }
}

impl IRTCBuddyEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Buddy(&self) -> windows_core::Result<IRTCBuddy> {
        self.not_implemented()
    }
}

impl IRTCBuddyEvent2_Impl for RealTimeCommunicationsContractMock_Impl {
    fn EventType(&self) -> windows_core::Result<RTC_BUDDY_EVENT_TYPE> {
        self.not_implemented()
    }
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StatusText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRTCBuddyGroup_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrgroupname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddBuddy(&self, pbuddy: windows_core::Ref<'_, IRTCBuddy>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveBuddy(&self, pbuddy: windows_core::Ref<'_, IRTCBuddy>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateBuddies(&self) -> windows_core::Result<IRTCEnumBuddies> {
        self.not_implemented()
    }
    fn Buddies(&self) -> windows_core::Result<IRTCCollection> {
        self.not_implemented()
    }
    fn Data(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetData(&self, bstrdata: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Profile(&self) -> windows_core::Result<IRTCProfile2> {
        self.not_implemented()
    }
}

impl IRTCBuddyGroupEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn EventType(&self) -> windows_core::Result<RTC_GROUP_EVENT_TYPE> {
        self.not_implemented()
    }
    fn Group(&self) -> windows_core::Result<IRTCBuddyGroup> {
        self.not_implemented()
    }
    fn Buddy(&self) -> windows_core::Result<IRTCBuddy2> {
        self.not_implemented()
    }
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IRTCClient_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Initialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrepareForShutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilter(&self, lfilter: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventFilter(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPreferredMediaTypes(&self, lmediatypes: i32, fpersistent: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreferredMediaTypes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MediaCapabilities(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CreateSession(&self, entype: RTC_SESSION_TYPE, bstrlocalphoneuri: &windows_core::BSTR, pprofile: windows_core::Ref<'_, IRTCProfile>, lflags: i32) -> windows_core::Result<IRTCSession> {
        self.not_implemented()
    }
    fn SetListenForIncomingSessions(&self, enlisten: RTC_LISTEN_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ListenForIncomingSessions(&self) -> windows_core::Result<RTC_LISTEN_MODE> {
        self.not_implemented()
    }
    fn get_NetworkAddresses(&self, ftcp: windows::Win32::Foundation::VARIANT_BOOL, fexternal: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn put_Volume(&self, endevice: RTC_AUDIO_DEVICE, lvolume: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Volume(&self, endevice: RTC_AUDIO_DEVICE) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn put_AudioMuted(&self, endevice: RTC_AUDIO_DEVICE, fmuted: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AudioMuted(&self, endevice: RTC_AUDIO_DEVICE) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn get_IVideoWindow(&self, endevice: RTC_VIDEO_DEVICE) -> windows_core::Result<windows::Win32::Media::DirectShow::IVideoWindow> {
        self.not_implemented()
    }
    fn put_PreferredAudioDevice(&self, endevice: RTC_AUDIO_DEVICE, bstrdevicename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_PreferredAudioDevice(&self, endevice: RTC_AUDIO_DEVICE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_PreferredVolume(&self, endevice: RTC_AUDIO_DEVICE, lvolume: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_PreferredVolume(&self, endevice: RTC_AUDIO_DEVICE) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPreferredAEC(&self, benable: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreferredAEC(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetPreferredVideoDevice(&self, bstrdevicename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreferredVideoDevice(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ActiveMedia(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxBitrate(&self, lmaxbitrate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxBitrate(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTemporalSpatialTradeOff(&self, lvalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TemporalSpatialTradeOff(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NetworkQuality(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StartT120Applet(&self, enapplet: RTC_T120_APPLET) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopT120Applets(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_IsT120AppletRunning(&self, enapplet: RTC_T120_APPLET) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn LocalUserURI(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocalUserURI(&self, bstruseruri: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalUserName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocalUserName(&self, bstrusername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayRing(&self, entype: RTC_RING_TYPE, bplay: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendDTMF(&self, endtmf: RTC_DTMF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvokeTuningWizard(&self, hwndparent: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTuned(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IRTCClient2_Impl for RealTimeCommunicationsContractMock_Impl {
    fn put_AnswerMode(&self, entype: RTC_SESSION_TYPE, enmode: RTC_ANSWER_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AnswerMode(&self, entype: RTC_SESSION_TYPE) -> windows_core::Result<RTC_ANSWER_MODE> {
        self.not_implemented()
    }
    fn InvokeTuningWizardEx(&self, hwndparent: isize, fallowaudio: windows::Win32::Foundation::VARIANT_BOOL, fallowvideo: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Version(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetClientName(&self, bstrclientname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClientCurVer(&self, bstrclientcurver: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeEx(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateSessionWithDescription(&self, bstrcontenttype: &windows_core::BSTR, bstrsessiondescription: &windows_core::BSTR, pprofile: windows_core::Ref<'_, IRTCProfile>, lflags: i32) -> windows_core::Result<IRTCSession2> {
        self.not_implemented()
    }
    fn SetSessionDescriptionManager(&self, psessiondescriptionmanager: windows_core::Ref<'_, IRTCSessionDescriptionManager>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_PreferredSecurityLevel(&self, ensecuritytype: RTC_SECURITY_TYPE, ensecuritylevel: RTC_SECURITY_LEVEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_PreferredSecurityLevel(&self, ensecuritytype: RTC_SECURITY_TYPE) -> windows_core::Result<RTC_SECURITY_LEVEL> {
        self.not_implemented()
    }
    fn put_AllowedPorts(&self, ltransport: i32, enlistenmode: RTC_LISTEN_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AllowedPorts(&self, ltransport: i32) -> windows_core::Result<RTC_LISTEN_MODE> {
        self.not_implemented()
    }
}

impl IRTCClientEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn EventType(&self) -> windows_core::Result<RTC_CLIENT_EVENT_TYPE> {
        self.not_implemented()
    }
    fn Client(&self) -> windows_core::Result<IRTCClient> {
        self.not_implemented()
    }
}

impl IRTCClientPortManagement_Impl for RealTimeCommunicationsContractMock_Impl {
    fn StartListenAddressAndPort(&self, bstrinternallocaladdress: &windows_core::BSTR, linternallocalport: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopListenAddressAndPort(&self, bstrinternallocaladdress: &windows_core::BSTR, linternallocalport: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPortRange(&self, enporttype: RTC_PORT_TYPE, plminvalue: *mut i32, plmaxvalue: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCClientPresence_Impl for RealTimeCommunicationsContractMock_Impl {
    fn EnablePresence(&self, fusestorage: windows::Win32::Foundation::VARIANT_BOOL, varstorage: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Export(&self, varstorage: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Import(&self, varstorage: &windows::Win32::System::Variant::VARIANT, freplaceall: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateBuddies(&self) -> windows_core::Result<IRTCEnumBuddies> {
        self.not_implemented()
    }
    fn Buddies(&self) -> windows_core::Result<IRTCCollection> {
        self.not_implemented()
    }
    fn get_Buddy(&self, bstrpresentityuri: &windows_core::BSTR) -> windows_core::Result<IRTCBuddy> {
        self.not_implemented()
    }
    fn AddBuddy(&self, bstrpresentityuri: &windows_core::BSTR, bstrusername: &windows_core::BSTR, bstrdata: &windows_core::BSTR, fpersistent: windows::Win32::Foundation::VARIANT_BOOL, pprofile: windows_core::Ref<'_, IRTCProfile>, lflags: i32) -> windows_core::Result<IRTCBuddy> {
        self.not_implemented()
    }
    fn RemoveBuddy(&self, pbuddy: windows_core::Ref<'_, IRTCBuddy>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateWatchers(&self) -> windows_core::Result<IRTCEnumWatchers> {
        self.not_implemented()
    }
    fn Watchers(&self) -> windows_core::Result<IRTCCollection> {
        self.not_implemented()
    }
    fn get_Watcher(&self, bstrpresentityuri: &windows_core::BSTR) -> windows_core::Result<IRTCWatcher> {
        self.not_implemented()
    }
    fn AddWatcher(&self, bstrpresentityuri: &windows_core::BSTR, bstrusername: &windows_core::BSTR, bstrdata: &windows_core::BSTR, fblocked: windows::Win32::Foundation::VARIANT_BOOL, fpersistent: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<IRTCWatcher> {
        self.not_implemented()
    }
    fn RemoveWatcher(&self, pwatcher: windows_core::Ref<'_, IRTCWatcher>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLocalPresenceInfo(&self, enstatus: RTC_PRESENCE_STATUS, bstrnotes: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OfferWatcherMode(&self) -> windows_core::Result<RTC_OFFER_WATCHER_MODE> {
        self.not_implemented()
    }
    fn SetOfferWatcherMode(&self, enmode: RTC_OFFER_WATCHER_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrivacyMode(&self) -> windows_core::Result<RTC_PRIVACY_MODE> {
        self.not_implemented()
    }
    fn SetPrivacyMode(&self, enmode: RTC_PRIVACY_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCClientPresence2_Impl for RealTimeCommunicationsContractMock_Impl {
    fn EnablePresenceEx(&self, pprofile: windows_core::Ref<'_, IRTCProfile>, varstorage: &windows::Win32::System::Variant::VARIANT, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisablePresence(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddGroup(&self, bstrgroupname: &windows_core::BSTR, bstrdata: &windows_core::BSTR, pprofile: windows_core::Ref<'_, IRTCProfile>, lflags: i32) -> windows_core::Result<IRTCBuddyGroup> {
        self.not_implemented()
    }
    fn RemoveGroup(&self, pgroup: windows_core::Ref<'_, IRTCBuddyGroup>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateGroups(&self) -> windows_core::Result<IRTCEnumGroups> {
        self.not_implemented()
    }
    fn Groups(&self) -> windows_core::Result<IRTCCollection> {
        self.not_implemented()
    }
    fn get_Group(&self, bstrgroupname: &windows_core::BSTR) -> windows_core::Result<IRTCBuddyGroup> {
        self.not_implemented()
    }
    fn AddWatcherEx(&self, bstrpresentityuri: &windows_core::BSTR, bstrusername: &windows_core::BSTR, bstrdata: &windows_core::BSTR, enstate: RTC_WATCHER_STATE, fpersistent: windows::Win32::Foundation::VARIANT_BOOL, enscope: RTC_ACE_SCOPE, pprofile: windows_core::Ref<'_, IRTCProfile>, lflags: i32) -> windows_core::Result<IRTCWatcher2> {
        self.not_implemented()
    }
    fn get_WatcherEx(&self, enmode: RTC_WATCHER_MATCH_MODE, bstrpresentityuri: &windows_core::BSTR) -> windows_core::Result<IRTCWatcher2> {
        self.not_implemented()
    }
    fn put_PresenceProperty(&self, enproperty: RTC_PRESENCE_PROPERTY, bstrproperty: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_PresenceProperty(&self, enproperty: RTC_PRESENCE_PROPERTY) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPresenceData(&self, bstrnamespace: &windows_core::BSTR, bstrdata: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPresenceData(&self, pbstrnamespace: *mut windows_core::BSTR, pbstrdata: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLocalPresenceInfo(&self, penstatus: *mut RTC_PRESENCE_STATUS, pbstrnotes: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddBuddyEx(&self, bstrpresentityuri: &windows_core::BSTR, bstrusername: &windows_core::BSTR, bstrdata: &windows_core::BSTR, fpersistent: windows::Win32::Foundation::VARIANT_BOOL, ensubscriptiontype: RTC_BUDDY_SUBSCRIPTION_TYPE, pprofile: windows_core::Ref<'_, IRTCProfile>, lflags: i32) -> windows_core::Result<IRTCBuddy2> {
        self.not_implemented()
    }
}

impl IRTCClientProvisioning_Impl for RealTimeCommunicationsContractMock_Impl {
    fn CreateProfile(&self, bstrprofilexml: &windows_core::BSTR) -> windows_core::Result<IRTCProfile> {
        self.not_implemented()
    }
    fn EnableProfile(&self, pprofile: windows_core::Ref<'_, IRTCProfile>, lregisterflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableProfile(&self, pprofile: windows_core::Ref<'_, IRTCProfile>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateProfiles(&self) -> windows_core::Result<IRTCEnumProfiles> {
        self.not_implemented()
    }
    fn Profiles(&self) -> windows_core::Result<IRTCCollection> {
        self.not_implemented()
    }
    fn GetProfile(&self, bstruseraccount: &windows_core::BSTR, bstruserpassword: &windows_core::BSTR, bstruseruri: &windows_core::BSTR, bstrserver: &windows_core::BSTR, ltransport: i32, lcookie: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionCapabilities(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IRTCClientProvisioning2_Impl for RealTimeCommunicationsContractMock_Impl {
    fn EnableProfileEx(&self, pprofile: windows_core::Ref<'_, IRTCProfile>, lregisterflags: i32, lroamingflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCCollection_Impl for RealTimeCommunicationsContractMock_Impl {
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

impl IRTCEnumBuddies_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<IRTCBuddy>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IRTCEnumBuddies> {
        self.not_implemented()
    }
}

impl IRTCEnumGroups_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<IRTCBuddyGroup>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IRTCEnumGroups> {
        self.not_implemented()
    }
}

impl IRTCEnumParticipants_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<IRTCParticipant>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IRTCEnumParticipants> {
        self.not_implemented()
    }
}

impl IRTCEnumPresenceDevices_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<IRTCPresenceDevice>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IRTCEnumPresenceDevices> {
        self.not_implemented()
    }
}

impl IRTCEnumProfiles_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<IRTCProfile>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IRTCEnumProfiles> {
        self.not_implemented()
    }
}

impl IRTCEnumUserSearchResults_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<IRTCUserSearchResult>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IRTCEnumUserSearchResults> {
        self.not_implemented()
    }
}

impl IRTCEnumWatchers_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Next(&self, celt: u32, ppelements: *mut Option<IRTCWatcher>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IRTCEnumWatchers> {
        self.not_implemented()
    }
}

impl IRTCEventNotification_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Event(&self, rtcevent: RTC_EVENT, pevent: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCInfoEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Session(&self) -> windows_core::Result<IRTCSession2> {
        self.not_implemented()
    }
    fn Participant(&self) -> windows_core::Result<IRTCParticipant> {
        self.not_implemented()
    }
    fn Info(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn InfoHeader(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRTCIntensityEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Level(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Min(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Max(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Direction(&self) -> windows_core::Result<RTC_AUDIO_DEVICE> {
        self.not_implemented()
    }
}

impl IRTCMediaEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn MediaType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn EventType(&self) -> windows_core::Result<RTC_MEDIA_EVENT_TYPE> {
        self.not_implemented()
    }
    fn EventReason(&self) -> windows_core::Result<RTC_MEDIA_EVENT_REASON> {
        self.not_implemented()
    }
}

impl IRTCMediaRequestEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Session(&self) -> windows_core::Result<IRTCSession2> {
        self.not_implemented()
    }
    fn ProposedMedia(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentMedia(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Accept(&self, lmediatypes: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_RemotePreferredSecurityLevel(&self, ensecuritytype: RTC_SECURITY_TYPE) -> windows_core::Result<RTC_SECURITY_LEVEL> {
        self.not_implemented()
    }
    fn Reject(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<RTC_REINVITE_STATE> {
        self.not_implemented()
    }
}

impl IRTCMessagingEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Session(&self) -> windows_core::Result<IRTCSession> {
        self.not_implemented()
    }
    fn Participant(&self) -> windows_core::Result<IRTCParticipant> {
        self.not_implemented()
    }
    fn EventType(&self) -> windows_core::Result<RTC_MESSAGING_EVENT_TYPE> {
        self.not_implemented()
    }
    fn Message(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MessageHeader(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserStatus(&self) -> windows_core::Result<RTC_MESSAGING_USER_STATUS> {
        self.not_implemented()
    }
}

impl IRTCParticipant_Impl for RealTimeCommunicationsContractMock_Impl {
    fn UserURI(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Removable(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<RTC_PARTICIPANT_STATE> {
        self.not_implemented()
    }
    fn Session(&self) -> windows_core::Result<IRTCSession> {
        self.not_implemented()
    }
}

impl IRTCParticipantStateChangeEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Participant(&self) -> windows_core::Result<IRTCParticipant> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<RTC_PARTICIPANT_STATE> {
        self.not_implemented()
    }
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IRTCPortManager_Impl for RealTimeCommunicationsContractMock_Impl {
    fn GetMapping(&self, bstrremoteaddress: &windows_core::BSTR, enporttype: RTC_PORT_TYPE, pbstrinternallocaladdress: *mut windows_core::BSTR, plinternallocalport: *mut i32, pbstrexternallocaladdress: *mut windows_core::BSTR, plexternallocalport: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateRemoteAddress(&self, bstrremoteaddress: &windows_core::BSTR, bstrinternallocaladdress: &windows_core::BSTR, linternallocalport: i32, bstrexternallocaladdress: &windows_core::BSTR, lexternallocalport: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseMapping(&self, bstrinternallocaladdress: &windows_core::BSTR, linternallocalport: i32, bstrexternallocaladdress: &windows_core::BSTR, lexternallocaladdress: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCPresenceDataEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StatusText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPresenceData(&self, pbstrnamespace: *mut windows_core::BSTR, pbstrdata: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCPresenceDevice_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Status(&self) -> windows_core::Result<RTC_PRESENCE_STATUS> {
        self.not_implemented()
    }
    fn Notes(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_PresenceProperty(&self, enproperty: RTC_PRESENCE_PROPERTY) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPresenceData(&self, pbstrnamespace: *mut windows_core::BSTR, pbstrdata: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCPresencePropertyEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StatusText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PresenceProperty(&self) -> windows_core::Result<RTC_PRESENCE_PROPERTY> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRTCPresenceStatusEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StatusText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetLocalPresenceInfo(&self, penstatus: *mut RTC_PRESENCE_STATUS, pbstrnotes: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCProfile_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Key(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn XML(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ProviderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_ProviderURI(&self, enuri: RTC_PROVIDER_URI) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ProviderData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ClientName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ClientBanner(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ClientMinVer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ClientCurVer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ClientUpdateURI(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ClientData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserURI(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserAccount(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCredentials(&self, bstruseruri: &windows_core::BSTR, bstruseraccount: &windows_core::BSTR, bstrpassword: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionCapabilities(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<RTC_REGISTRATION_STATE> {
        self.not_implemented()
    }
}

impl IRTCProfile2_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Realm(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRealm(&self, bstrrealm: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowedAuth(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAllowedAuth(&self, lallowedauth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCProfileEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Profile(&self) -> windows_core::Result<IRTCProfile> {
        self.not_implemented()
    }
    fn Cookie(&self) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IRTCProfileEvent2_Impl for RealTimeCommunicationsContractMock_Impl {
    fn EventType(&self) -> windows_core::Result<RTC_PROFILE_EVENT_TYPE> {
        self.not_implemented()
    }
}

impl IRTCReInviteEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Session(&self) -> windows_core::Result<IRTCSession2> {
        self.not_implemented()
    }
    fn Accept(&self, bstrcontenttype: &windows_core::BSTR, bstrsessiondescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reject(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<RTC_REINVITE_STATE> {
        self.not_implemented()
    }
    fn GetRemoteSessionDescription(&self, pbstrcontenttype: *mut windows_core::BSTR, pbstrsessiondescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCRegistrationStateChangeEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Profile(&self) -> windows_core::Result<IRTCProfile> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<RTC_REGISTRATION_STATE> {
        self.not_implemented()
    }
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StatusText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRTCRoamingEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn EventType(&self) -> windows_core::Result<RTC_ROAMING_EVENT_TYPE> {
        self.not_implemented()
    }
    fn Profile(&self) -> windows_core::Result<IRTCProfile2> {
        self.not_implemented()
    }
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StatusText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRTCSession_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Client(&self) -> windows_core::Result<IRTCClient> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<RTC_SESSION_STATE> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<RTC_SESSION_TYPE> {
        self.not_implemented()
    }
    fn Profile(&self) -> windows_core::Result<IRTCProfile> {
        self.not_implemented()
    }
    fn Participants(&self) -> windows_core::Result<IRTCCollection> {
        self.not_implemented()
    }
    fn Answer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Terminate(&self, enreason: RTC_TERMINATE_REASON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Redirect(&self, entype: RTC_SESSION_TYPE, bstrlocalphoneuri: &windows_core::BSTR, pprofile: windows_core::Ref<'_, IRTCProfile>, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddParticipant(&self, bstraddress: &windows_core::BSTR, bstrname: &windows_core::BSTR) -> windows_core::Result<IRTCParticipant> {
        self.not_implemented()
    }
    fn RemoveParticipant(&self, pparticipant: windows_core::Ref<'_, IRTCParticipant>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateParticipants(&self) -> windows_core::Result<IRTCEnumParticipants> {
        self.not_implemented()
    }
    fn CanAddParticipants(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn RedirectedUserURI(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RedirectedUserName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn NextRedirectedUser(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendMessage(&self, bstrmessageheader: &windows_core::BSTR, bstrmessage: &windows_core::BSTR, lcookie: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendMessageStatus(&self, enuserstatus: RTC_MESSAGING_USER_STATUS, lcookie: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStream(&self, lmediatype: i32, lcookie: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStream(&self, lmediatype: i32, lcookie: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_EncryptionKey(&self, lmediatype: i32, encryptionkey: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCSession2_Impl for RealTimeCommunicationsContractMock_Impl {
    fn SendInfo(&self, bstrinfoheader: &windows_core::BSTR, bstrinfo: &windows_core::BSTR, lcookie: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_PreferredSecurityLevel(&self, ensecuritytype: RTC_SECURITY_TYPE, ensecuritylevel: RTC_SECURITY_LEVEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_PreferredSecurityLevel(&self, ensecuritytype: RTC_SECURITY_TYPE) -> windows_core::Result<RTC_SECURITY_LEVEL> {
        self.not_implemented()
    }
    fn IsSecurityEnabled(&self, ensecuritytype: RTC_SECURITY_TYPE) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn AnswerWithSessionDescription(&self, bstrcontenttype: &windows_core::BSTR, bstrsessiondescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReInviteWithSessionDescription(&self, bstrcontenttype: &windows_core::BSTR, bstrsessiondescription: &windows_core::BSTR, lcookie: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCSessionCallControl_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Hold(&self, lcookie: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnHold(&self, lcookie: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Forward(&self, bstrforwardtouri: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refer(&self, bstrrefertouri: &windows_core::BSTR, bstrrefercookie: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetReferredByURI(&self, bstrreferredbyuri: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReferredByURI(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetReferCookie(&self, bstrrefercookie: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReferCookie(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsReferred(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IRTCSessionDescriptionManager_Impl for RealTimeCommunicationsContractMock_Impl {
    fn EvaluateSessionDescription(&self, bstrcontenttype: &windows_core::BSTR, bstrsessiondescription: &windows_core::BSTR, pfapplicationsession: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCSessionOperationCompleteEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Session(&self) -> windows_core::Result<IRTCSession> {
        self.not_implemented()
    }
    fn Cookie(&self) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StatusText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRTCSessionOperationCompleteEvent2_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Participant(&self) -> windows_core::Result<IRTCParticipant> {
        self.not_implemented()
    }
    fn GetRemoteSessionDescription(&self, pbstrcontenttype: *mut windows_core::BSTR, pbstrsessiondescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCSessionPortManagement_Impl for RealTimeCommunicationsContractMock_Impl {
    fn SetPortManager(&self, pportmanager: windows_core::Ref<'_, IRTCPortManager>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCSessionReferStatusEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Session(&self) -> windows_core::Result<IRTCSession2> {
        self.not_implemented()
    }
    fn ReferStatus(&self) -> windows_core::Result<RTC_SESSION_REFER_STATUS> {
        self.not_implemented()
    }
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StatusText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRTCSessionReferredEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Session(&self) -> windows_core::Result<IRTCSession2> {
        self.not_implemented()
    }
    fn ReferredByURI(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ReferToURI(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ReferCookie(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Accept(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reject(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetReferredSessionState(&self, enstate: RTC_SESSION_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCSessionStateChangeEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Session(&self) -> windows_core::Result<IRTCSession> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<RTC_SESSION_STATE> {
        self.not_implemented()
    }
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StatusText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRTCSessionStateChangeEvent2_Impl for RealTimeCommunicationsContractMock_Impl {
    fn MediaTypes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_RemotePreferredSecurityLevel(&self, ensecuritytype: RTC_SECURITY_TYPE) -> windows_core::Result<RTC_SECURITY_LEVEL> {
        self.not_implemented()
    }
    fn IsForked(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetRemoteSessionDescription(&self, pbstrcontenttype: *mut windows_core::BSTR, pbstrsessiondescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCUserSearch_Impl for RealTimeCommunicationsContractMock_Impl {
    fn CreateQuery(&self) -> windows_core::Result<IRTCUserSearchQuery> {
        self.not_implemented()
    }
    fn ExecuteSearch(&self, pquery: windows_core::Ref<'_, IRTCUserSearchQuery>, pprofile: windows_core::Ref<'_, IRTCProfile>, lcookie: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCUserSearchQuery_Impl for RealTimeCommunicationsContractMock_Impl {
    fn put_SearchTerm(&self, bstrname: &windows_core::BSTR, bstrvalue: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_SearchTerm(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SearchTerms(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_SearchPreference(&self, enpreference: RTC_USER_SEARCH_PREFERENCE, lvalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_SearchPreference(&self, enpreference: RTC_USER_SEARCH_PREFERENCE) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSearchDomain(&self, bstrdomain: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SearchDomain(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRTCUserSearchResult_Impl for RealTimeCommunicationsContractMock_Impl {
    fn get_Value(&self, encolumn: RTC_USER_SEARCH_COLUMN) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRTCUserSearchResultsEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn EnumerateResults(&self) -> windows_core::Result<IRTCEnumUserSearchResults> {
        self.not_implemented()
    }
    fn Results(&self) -> windows_core::Result<IRTCCollection> {
        self.not_implemented()
    }
    fn Profile(&self) -> windows_core::Result<IRTCProfile2> {
        self.not_implemented()
    }
    fn Query(&self) -> windows_core::Result<IRTCUserSearchQuery> {
        self.not_implemented()
    }
    fn Cookie(&self) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoreAvailable(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IRTCWatcher_Impl for RealTimeCommunicationsContractMock_Impl {
    fn State(&self) -> windows_core::Result<RTC_WATCHER_STATE> {
        self.not_implemented()
    }
    fn SetState(&self, enstate: RTC_WATCHER_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRTCWatcher2_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Profile(&self) -> windows_core::Result<IRTCProfile2> {
        self.not_implemented()
    }
    fn Scope(&self) -> windows_core::Result<RTC_ACE_SCOPE> {
        self.not_implemented()
    }
}

impl IRTCWatcherEvent_Impl for RealTimeCommunicationsContractMock_Impl {
    fn Watcher(&self) -> windows_core::Result<IRTCWatcher> {
        self.not_implemented()
    }
}

impl IRTCWatcherEvent2_Impl for RealTimeCommunicationsContractMock_Impl {
    fn EventType(&self) -> windows_core::Result<RTC_WATCHER_EVENT_TYPE> {
        self.not_implemented()
    }
    fn StatusCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITransportSettingsInternal_Impl for RealTimeCommunicationsContractMock_Impl {
    fn ApplySetting(&self, setting: *mut TRANSPORT_SETTING) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QuerySetting(&self, setting: *mut TRANSPORT_SETTING) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn real_time_communications_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(RealTimeCommunicationsContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<INetworkTransportSettings>();
            let _ = (interface.vtable().ApplySetting)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QuerySetting)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INotificationTransportSync>();
            let _ = (interface.vtable().CompleteDelivery)(interface.as_raw());
            let _ = (interface.vtable().Flush)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRTCBuddy>();
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Notes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCPresenceContact>();
            let _ = (interface.vtable().PresentityURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPresentityURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Persistent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPersistent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCBuddy2>();
            let _ = (interface.vtable().Profile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().EnumerateGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Groups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_PresenceProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumeratePresenceDevices)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PresenceDevices)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubscriptionType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCBuddyEvent>();
            let _ = (interface.vtable().Buddy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCBuddyEvent2>();
            let _ = (interface.vtable().EventType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCBuddyGroup>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddBuddy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveBuddy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateBuddies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Buddies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Profile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCBuddyGroupEvent>();
            let _ = (interface.vtable().EventType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Group)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Buddy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCClient>();
            let _ = (interface.vtable().Initialize)(interface.as_raw());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
            let _ = (interface.vtable().PrepareForShutdown)(interface.as_raw());
            let _ = (interface.vtable().SetEventFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPreferredMediaTypes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PreferredMediaTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateSession)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetListenForIncomingSessions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ListenForIncomingSessions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_NetworkAddresses)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Volume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Volume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_AudioMuted)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_AudioMuted)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_IVideoWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_PreferredAudioDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_PreferredAudioDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_PreferredVolume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_PreferredVolume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPreferredAEC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PreferredAEC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPreferredVideoDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PreferredVideoDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActiveMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxBitrate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxBitrate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTemporalSpatialTradeOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TemporalSpatialTradeOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetworkQuality)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartT120Applet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopT120Applets)(interface.as_raw());
            let _ = (interface.vtable().get_IsT120AppletRunning)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LocalUserURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalUserURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalUserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalUserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayRing)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendDTMF)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InvokeTuningWizard)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsTuned)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCClient2>();
            let _ = (interface.vtable().put_AnswerMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_AnswerMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InvokeTuningWizardEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientCurVer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeEx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateSessionWithDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSessionDescriptionManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().put_PreferredSecurityLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_PreferredSecurityLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_AllowedPorts)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_AllowedPorts)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCClientEvent>();
            let _ = (interface.vtable().EventType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Client)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCClientPortManagement>();
            let _ = (interface.vtable().StartListenAddressAndPort)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StopListenAddressAndPort)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPortRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCClientPresence>();
            let _ = (interface.vtable().EnablePresence)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Export)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Import)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateBuddies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Buddies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Buddy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBuddy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBuddy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateWatchers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Watchers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Watcher)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddWatcher)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveWatcher)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalPresenceInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OfferWatcherMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOfferWatcherMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivacyMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrivacyMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCClientPresence2>();
            let _ = (interface.vtable().EnablePresenceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisablePresence)(interface.as_raw());
            let _ = (interface.vtable().AddGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Groups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Group)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddWatcherEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_WatcherEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().put_PresenceProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_PresenceProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPresenceData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPresenceData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLocalPresenceInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBuddyEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCClientProvisioning>();
            let _ = (interface.vtable().CreateProfile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnableProfile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisableProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateProfiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Profiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SessionCapabilities)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCClientProvisioning2>();
            let _ = (interface.vtable().EnableProfileEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCEnumBuddies>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCEnumGroups>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCEnumParticipants>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCEnumPresenceDevices>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCEnumProfiles>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCEnumUserSearchResults>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCEnumWatchers>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCEventNotification>();
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCInfoEvent>();
            let _ = (interface.vtable().Session)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Participant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Info)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InfoHeader)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCIntensityEvent>();
            let _ = (interface.vtable().Level)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Min)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Max)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Direction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCMediaEvent>();
            let _ = (interface.vtable().MediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventReason)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCMediaRequestEvent>();
            let _ = (interface.vtable().Session)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProposedMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Accept)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_RemotePreferredSecurityLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Reject)(interface.as_raw());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCMessagingEvent>();
            let _ = (interface.vtable().Session)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Participant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Message)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MessageHeader)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCParticipant>();
            let _ = (interface.vtable().UserURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Removable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Session)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCParticipantStateChangeEvent>();
            let _ = (interface.vtable().Participant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCPortManager>();
            let _ = (interface.vtable().GetMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateRemoteAddress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCPresenceDataEvent>();
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPresenceData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCPresenceDevice>();
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Notes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_PresenceProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPresenceData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCPresencePropertyEvent>();
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PresenceProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCPresenceStatusEvent>();
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocalPresenceInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCProfile>();
            let _ = (interface.vtable().Key)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().XML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_ProviderURI)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProviderData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientBanner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientMinVer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientCurVer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientUpdateURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserAccount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCredentials)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SessionCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCProfile2>();
            let _ = (interface.vtable().Realm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRealm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllowedAuth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllowedAuth)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCProfileEvent>();
            let _ = (interface.vtable().Profile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCProfileEvent2>();
            let _ = (interface.vtable().EventType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCReInviteEvent>();
            let _ = (interface.vtable().Session)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Accept)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Reject)(interface.as_raw());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRemoteSessionDescription)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCRegistrationStateChangeEvent>();
            let _ = (interface.vtable().Profile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCRoamingEvent>();
            let _ = (interface.vtable().EventType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Profile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCSession>();
            let _ = (interface.vtable().Client)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Profile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Participants)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Answer)(interface.as_raw());
            let _ = (interface.vtable().Terminate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Redirect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddParticipant)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveParticipant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateParticipants)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanAddParticipants)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RedirectedUserURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RedirectedUserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NextRedirectedUser)(interface.as_raw());
            let _ = (interface.vtable().SendMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SendMessageStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_EncryptionKey)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCSession2>();
            let _ = (interface.vtable().SendInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().put_PreferredSecurityLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_PreferredSecurityLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsSecurityEnabled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AnswerWithSessionDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReInviteWithSessionDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCSessionCallControl>();
            let _ = (interface.vtable().Hold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnHold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Forward)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetReferredByURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReferredByURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReferCookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReferCookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsReferred)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCSessionDescriptionManager>();
            let _ = (interface.vtable().EvaluateSessionDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCSessionOperationCompleteEvent>();
            let _ = (interface.vtable().Session)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCSessionOperationCompleteEvent2>();
            let _ = (interface.vtable().Participant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRemoteSessionDescription)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCSessionPortManagement>();
            let _ = (interface.vtable().SetPortManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCSessionReferStatusEvent>();
            let _ = (interface.vtable().Session)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReferStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCSessionReferredEvent>();
            let _ = (interface.vtable().Session)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReferredByURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReferToURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReferCookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Accept)(interface.as_raw());
            let _ = (interface.vtable().Reject)(interface.as_raw());
            let _ = (interface.vtable().SetReferredSessionState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCSessionStateChangeEvent>();
            let _ = (interface.vtable().Session)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCSessionStateChangeEvent2>();
            let _ = (interface.vtable().MediaTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_RemotePreferredSecurityLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsForked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRemoteSessionDescription)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCUserSearch>();
            let _ = (interface.vtable().CreateQuery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExecuteSearch)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCUserSearchQuery>();
            let _ = (interface.vtable().put_SearchTerm)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_SearchTerm)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SearchTerms)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().put_SearchPreference)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_SearchPreference)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSearchDomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SearchDomain)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCUserSearchResult>();
            let _ = (interface.vtable().get_Value)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCUserSearchResultsEvent>();
            let _ = (interface.vtable().EnumerateResults)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Results)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Profile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Query)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoreAvailable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCWatcher>();
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCWatcher2>();
            let _ = (interface.vtable().Profile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Scope)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCWatcherEvent>();
            let _ = (interface.vtable().Watcher)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRTCWatcherEvent2>();
            let _ = (interface.vtable().EventType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StatusCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransportSettingsInternal>();
            let _ = (interface.vtable().ApplySetting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QuerySetting)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        352,
        "every cataloged Windows.Win32.System.RealTimeCommunications COM method and required base vtable slot was dispatched"
    );
}
