#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::RemoteDesktop::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IADsTSUserEx,
    IDispatch,
    IAudioDeviceEndpoint,
    IAudioEndpoint,
    IAudioEndpointControl,
    IAudioEndpointRT,
    IAudioInputEndpointRT,
    IAudioOutputEndpointRT,
    IRemoteDesktopClient,
    IRemoteDesktopClientActions,
    IRemoteDesktopClientSettings,
    IRemoteDesktopClientTouchPointer,
    IRemoteSystemAdditionalInfoProvider,
    ITSGAccountingEngine,
    ITSGAuthenticateUserSink,
    ITSGAuthenticationEngine,
    ITSGAuthorizeConnectionSink,
    ITSGAuthorizeResourceSink,
    ITSGPolicyEngine,
    ITsSbBaseNotifySink,
    ITsSbClientConnection,
    ITsSbEnvironment,
    ITsSbFilterPluginStore,
    ITsSbGenericNotifySink,
    ITsSbGlobalStore,
    ITsSbLoadBalanceResult,
    ITsSbLoadBalancing,
    ITsSbPlugin,
    ITsSbLoadBalancingNotifySink,
    ITsSbOrchestration,
    ITsSbOrchestrationNotifySink,
    ITsSbPlacement,
    ITsSbPlacementNotifySink,
    ITsSbPluginNotifySink,
    ITsSbProvider,
    ITsSbProvisioning,
    ITsSbProvisioningPluginNotifySink,
    ITsSbResourceNotification,
    ITsSbResourceNotificationEx,
    ITsSbResourcePluginStore,
    ITsSbServiceNotification,
    ITsSbSession,
    ITsSbTarget,
    ITsSbTaskInfo,
    ITsSbTaskPlugin,
    ITsSbTaskPluginNotifySink,
    IWRdsEnhancedFastReconnectArbitrator,
    IWRdsGraphicsChannel,
    IWRdsGraphicsChannelEvents,
    IWRdsGraphicsChannelManager,
    IWRdsProtocolConnection,
    IWRdsProtocolConnectionCallback,
    IWRdsProtocolConnectionSettings,
    IWRdsProtocolLicenseConnection,
    IWRdsProtocolListener,
    IWRdsProtocolListenerCallback,
    IWRdsProtocolLogonErrorRedirector,
    IWRdsProtocolManager,
    IWRdsProtocolSettings,
    IWRdsProtocolShadowCallback,
    IWRdsProtocolShadowConnection,
    IWRdsWddmIddProps,
    IWRdsWddmIddProps1,
    IWTSBitmapRenderService,
    IWTSBitmapRenderer,
    IWTSBitmapRendererCallback,
    IWTSListener,
    IWTSListenerCallback,
    IWTSPlugin,
    IWTSPluginServiceProvider,
    IWTSProtocolConnection,
    IWTSProtocolConnectionCallback,
    IWTSProtocolLicenseConnection,
    IWTSProtocolListener,
    IWTSProtocolListenerCallback,
    IWTSProtocolLogonErrorRedirector,
    IWTSProtocolManager,
    IWTSProtocolShadowCallback,
    IWTSProtocolShadowConnection,
    IWTSSBPlugin,
    IWTSVirtualChannel,
    IWTSVirtualChannelCallback,
    IWTSVirtualChannelManager,
    IWorkspace,
    IWorkspace2,
    IWorkspace3,
    IWorkspaceClientExt,
    IWorkspaceRegistration,
    IWorkspaceRegistration2,
    IWorkspaceReportMessage,
    IWorkspaceResTypeRegistry,
    IWorkspaceScriptable,
    IWorkspaceScriptable2,
    IWorkspaceScriptable3,
    ItsPubPlugin,
    ItsPubPlugin2
)]
#[derive(Default)]
struct RemoteDesktopContractMock {
    invocations: AtomicUsize,
}

impl RemoteDesktopContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(RemoteDesktopContractMock_Impl);

impl IADsTSUserEx_Impl for RemoteDesktopContractMock_Impl {
    fn TerminalServicesProfilePath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTerminalServicesProfilePath(&self, pnewval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminalServicesHomeDirectory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTerminalServicesHomeDirectory(&self, pnewval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminalServicesHomeDrive(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTerminalServicesHomeDrive(&self, pnewval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowLogon(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAllowLogon(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableRemoteControl(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEnableRemoteControl(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxDisconnectionTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxDisconnectionTime(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxConnectionTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxConnectionTime(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxIdleTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxIdleTime(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReconnectionAction(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetReconnectionAction(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BrokenConnectionAction(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBrokenConnectionAction(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectClientDrivesAtLogon(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetConnectClientDrivesAtLogon(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectClientPrintersAtLogon(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetConnectClientPrintersAtLogon(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefaultToMainPrinter(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDefaultToMainPrinter(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminalServicesWorkDirectory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTerminalServicesWorkDirectory(&self, pnewval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminalServicesInitialProgram(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTerminalServicesInitialProgram(&self, pnewval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioDeviceEndpoint_Impl for RemoteDesktopContractMock_Impl {
    fn SetBuffer(&self, maxperiod: i64, u32latencycoefficient: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRTCaps(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetEventDrivenCapable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn WriteExclusiveModeParametersToSharedMemory(&self, htargetprocess: usize, hnsperiod: i64, hnsbufferduration: i64, u32latencycoefficient: u32, pu32sharedmemorysize: *mut u32, phsharedmemory: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioEndpoint_Impl for RemoteDesktopContractMock_Impl {
    fn GetFrameFormat(&self) -> windows_core::Result<*mut windows::Win32::Media::Audio::WAVEFORMATEX> {
        self.not_implemented()
    }
    fn GetFramesPerPacket(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLatency(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn SetStreamFlags(&self, streamflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventHandle(&self, eventhandle: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioEndpointControl_Impl for RemoteDesktopContractMock_Impl {
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioEndpointRT_Impl for RemoteDesktopContractMock_Impl {
    fn GetCurrentPadding(&self, ppadding: *mut i64, paecurrentposition: *mut AE_CURRENT_POSITION) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ProcessingComplete(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn SetPinInactive(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPinActive(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioInputEndpointRT_Impl for RemoteDesktopContractMock_Impl {
    fn GetInputDataPointer(&self, pconnectionproperty: *mut windows::Win32::Media::Audio::Apo::APO_CONNECTION_PROPERTY, paetimestamp: *mut AE_CURRENT_POSITION) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ReleaseInputDataPointer(&self, u32framecount: u32, pdatapointer: usize) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PulseEndpoint(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IAudioOutputEndpointRT_Impl for RemoteDesktopContractMock_Impl {
    fn GetOutputDataPointer(&self, u32framecount: u32, paetimestamp: *const AE_CURRENT_POSITION) -> usize {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn ReleaseOutputDataPointer(&self, pconnectionproperty: *const windows::Win32::Media::Audio::Apo::APO_CONNECTION_PROPERTY) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PulseEndpoint(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IRemoteDesktopClient_Impl for RemoteDesktopContractMock_Impl {
    fn Connect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reconnect(&self, width: u32, height: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Settings(&self) -> windows_core::Result<IRemoteDesktopClientSettings> {
        self.not_implemented()
    }
    fn Actions(&self) -> windows_core::Result<IRemoteDesktopClientActions> {
        self.not_implemented()
    }
    fn TouchPointer(&self) -> windows_core::Result<IRemoteDesktopClientTouchPointer> {
        self.not_implemented()
    }
    fn DeleteSavedCredentials(&self, servername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateSessionDisplaySettings(&self, width: u32, height: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn attachEvent(&self, eventname: &windows_core::BSTR, callback: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn detachEvent(&self, eventname: &windows_core::BSTR, callback: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRemoteDesktopClientActions_Impl for RemoteDesktopContractMock_Impl {
    fn SuspendScreenUpdates(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResumeScreenUpdates(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteRemoteAction(&self, remoteaction: RemoteActionType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSnapshot(&self, snapshotencoding: SnapshotEncodingType, snapshotformat: SnapshotFormatType, snapshotwidth: u32, snapshotheight: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRemoteDesktopClientSettings_Impl for RemoteDesktopContractMock_Impl {
    fn ApplySettings(&self, rdpfilecontents: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RetrieveSettings(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRdpProperty(&self, propertyname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetRdpProperty(&self, propertyname: &windows_core::BSTR, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRemoteDesktopClientTouchPointer_Impl for RemoteDesktopContractMock_Impl {
    fn SetEnabled(&self, enabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEventsEnabled(&self, eventsenabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventsEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetPointerSpeed(&self, pointerspeed: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PointerSpeed(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IRemoteSystemAdditionalInfoProvider_Impl for RemoteDesktopContractMock_Impl {
    fn GetAdditionalInfo(&self, deduplicationid: *mut windows_core::HSTRING, riid: *const windows_core::GUID, mapview: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITSGAccountingEngine_Impl for RemoteDesktopContractMock_Impl {
    fn DoAccounting(&self, accountingdatatype: AAAccountingDataType, accountingdata: &AAAccountingData) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITSGAuthenticateUserSink_Impl for RemoteDesktopContractMock_Impl {
    fn OnUserAuthenticated(&self, username: &windows_core::BSTR, userdomain: &windows_core::BSTR, context: usize, usertoken: windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnUserAuthenticationFailed(&self, context: usize, genericerrorcode: windows_core::HRESULT, specificerrorcode: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReauthenticateUser(&self, context: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisconnectUser(&self, context: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITSGAuthenticationEngine_Impl for RemoteDesktopContractMock_Impl {
    fn AuthenticateUser(&self, mainsessionid: &windows_core::GUID, cookiedata: *const u8, numcookiebytes: u32, context: usize, psink: windows_core::Ref<'_, ITSGAuthenticateUserSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelAuthentication(&self, mainsessionid: &windows_core::GUID, context: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITSGAuthorizeConnectionSink_Impl for RemoteDesktopContractMock_Impl {
    fn OnConnectionAuthorized(&self, hrin: windows_core::HRESULT, mainsessionid: &windows_core::GUID, cbsohresponse: u32, pbsohresponse: *const u8, idletimeout: u32, sessiontimeout: u32, sessiontimeoutaction: SESSION_TIMEOUT_ACTION_TYPE, trustclass: AATrustClassID, policyattributes: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITSGAuthorizeResourceSink_Impl for RemoteDesktopContractMock_Impl {
    fn OnChannelAuthorized(&self, hrin: windows_core::HRESULT, mainsessionid: &windows_core::GUID, subsessionid: i32, allowedresourcenames: *const windows_core::BSTR, numallowedresourcenames: u32, failedresourcenames: *const windows_core::BSTR, numfailedresourcenames: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITSGPolicyEngine_Impl for RemoteDesktopContractMock_Impl {
    fn AuthorizeConnection(&self, mainsessionid: &windows_core::GUID, username: &windows_core::BSTR, authtype: AAAuthSchemes, clientmachineip: &windows_core::BSTR, clientmachinename: &windows_core::BSTR, sohdata: *const u8, numsohbytes: u32, cookiedata: *const u8, numcookiebytes: u32, usertoken: windows::Win32::Foundation::HANDLE_PTR, psink: windows_core::Ref<'_, ITSGAuthorizeConnectionSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthorizeResource(&self, mainsessionid: &windows_core::GUID, subsessionid: i32, username: &windows_core::BSTR, resourcenames: *const windows_core::BSTR, numresources: u32, alternateresourcenames: *const windows_core::BSTR, numalternateresourcename: u32, portnumber: u32, operation: &windows_core::BSTR, cookie: *const u8, numbytesincookie: u32, psink: windows_core::Ref<'_, ITSGAuthorizeResourceSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsQuarantineEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITsSbBaseNotifySink_Impl for RemoteDesktopContractMock_Impl {
    fn OnError(&self, hrerror: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnReportStatus(&self, messagetype: CLIENT_MESSAGE_TYPE, messageid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbClientConnection_Impl for RemoteDesktopContractMock_Impl {
    fn UserName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Domain(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn InitialProgram(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LoadBalanceResult(&self) -> windows_core::Result<ITsSbLoadBalanceResult> {
        self.not_implemented()
    }
    fn FarmName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PutContext(&self, contextid: &windows_core::BSTR, context: &windows::Win32::System::Variant::VARIANT, existingcontext: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContext(&self, contextid: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Environment(&self) -> windows_core::Result<ITsSbEnvironment> {
        self.not_implemented()
    }
    fn get_ConnectionError(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SamUserAccount(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ClientConnectionPropertySet(&self) -> windows_core::Result<ITsSbClientConnectionPropertySet> {
        self.not_implemented()
    }
    fn IsFirstAssignment(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn RdFarmType(&self) -> windows_core::Result<RD_FARM_TYPE> {
        self.not_implemented()
    }
    fn UserSidString(&self) -> windows_core::Result<*mut i8> {
        self.not_implemented()
    }
    fn GetDisconnectedSession(&self) -> windows_core::Result<ITsSbSession> {
        self.not_implemented()
    }
}

impl ITsSbEnvironment_Impl for RemoteDesktopContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ServerWeight(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn EnvironmentPropertySet(&self) -> windows_core::Result<ITsSbEnvironmentPropertySet> {
        self.not_implemented()
    }
    fn SetEnvironmentPropertySet(&self, pval: windows_core::Ref<'_, ITsSbEnvironmentPropertySet>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbFilterPluginStore_Impl for RemoteDesktopContractMock_Impl {
    fn SaveProperties(&self, ppropertyset: windows_core::Ref<'_, ITsSbPropertySet>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateProperties(&self) -> windows_core::Result<ITsSbPropertySet> {
        self.not_implemented()
    }
    fn DeleteProperties(&self, propertyname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbGenericNotifySink_Impl for RemoteDesktopContractMock_Impl {
    fn OnCompleted(&self, status: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWaitTimeout(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
}

impl ITsSbGlobalStore_Impl for RemoteDesktopContractMock_Impl {
    fn QueryTarget(&self, providername: &windows_core::BSTR, targetname: &windows_core::BSTR, farmname: &windows_core::BSTR) -> windows_core::Result<ITsSbTarget> {
        self.not_implemented()
    }
    fn QuerySessionBySessionId(&self, providername: &windows_core::BSTR, dwsessionid: u32, targetname: &windows_core::BSTR) -> windows_core::Result<ITsSbSession> {
        self.not_implemented()
    }
    fn EnumerateFarms(&self, providername: &windows_core::BSTR, pdwcount: *mut u32, pval: *mut *mut windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateTargets(&self, providername: &windows_core::BSTR, farmname: &windows_core::BSTR, envname: &windows_core::BSTR, pdwcount: *mut u32, pval: *mut *mut Option<ITsSbTarget>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateEnvironmentsByProvider(&self, providername: &windows_core::BSTR, pdwcount: *mut u32, ppval: *mut *mut Option<ITsSbEnvironment>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateSessions(&self, providername: &windows_core::BSTR, targetname: &windows_core::BSTR, username: &windows_core::BSTR, userdomain: &windows_core::BSTR, poolname: &windows_core::BSTR, initialprogram: &windows_core::BSTR, psessionstate: *const TSSESSION_STATE, pdwcount: *mut u32, ppval: *mut *mut Option<ITsSbSession>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFarmProperty(&self, farmname: &windows_core::BSTR, propertyname: &windows_core::BSTR, pvarvalue: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbLoadBalanceResult_Impl for RemoteDesktopContractMock_Impl {
    fn TargetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITsSbLoadBalancing_Impl for RemoteDesktopContractMock_Impl {
    fn GetMostSuitableTarget(&self, pconnection: windows_core::Ref<'_, ITsSbClientConnection>, plbsink: windows_core::Ref<'_, ITsSbLoadBalancingNotifySink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbPlugin_Impl for RemoteDesktopContractMock_Impl {
    fn Initialize(&self, pprovider: windows_core::Ref<'_, ITsSbProvider>, pnotifysink: windows_core::Ref<'_, ITsSbPluginNotifySink>, ppropertyset: windows_core::Ref<'_, ITsSbPluginPropertySet>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Terminate(&self, hr: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbLoadBalancingNotifySink_Impl for RemoteDesktopContractMock_Impl {
    fn OnGetMostSuitableTarget(&self, plbresult: windows_core::Ref<'_, ITsSbLoadBalanceResult>, fisnewconnection: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbOrchestration_Impl for RemoteDesktopContractMock_Impl {
    fn PrepareTargetForConnect(&self, pconnection: windows_core::Ref<'_, ITsSbClientConnection>, porchestrationnotifysink: windows_core::Ref<'_, ITsSbOrchestrationNotifySink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbOrchestrationNotifySink_Impl for RemoteDesktopContractMock_Impl {
    fn OnReadyToConnect(&self, ptarget: windows_core::Ref<'_, ITsSbTarget>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbPlacement_Impl for RemoteDesktopContractMock_Impl {
    fn QueryEnvironmentForTarget(&self, pconnection: windows_core::Ref<'_, ITsSbClientConnection>, pplacementsink: windows_core::Ref<'_, ITsSbPlacementNotifySink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbPlacementNotifySink_Impl for RemoteDesktopContractMock_Impl {
    fn OnQueryEnvironmentCompleted(&self, penvironment: windows_core::Ref<'_, ITsSbEnvironment>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbPluginNotifySink_Impl for RemoteDesktopContractMock_Impl {
    fn OnInitialized(&self, hr: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTerminated(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbProvider_Impl for RemoteDesktopContractMock_Impl {
    fn CreateTargetObject(&self, targetname: &windows_core::BSTR, environmentname: &windows_core::BSTR) -> windows_core::Result<ITsSbTarget> {
        self.not_implemented()
    }
    fn CreateLoadBalanceResultObject(&self, targetname: &windows_core::BSTR) -> windows_core::Result<ITsSbLoadBalanceResult> {
        self.not_implemented()
    }
    fn CreateSessionObject(&self, targetname: &windows_core::BSTR, username: &windows_core::BSTR, domain: &windows_core::BSTR, sessionid: u32) -> windows_core::Result<ITsSbSession> {
        self.not_implemented()
    }
    fn CreatePluginPropertySet(&self) -> windows_core::Result<ITsSbPluginPropertySet> {
        self.not_implemented()
    }
    fn CreateTargetPropertySetObject(&self) -> windows_core::Result<ITsSbTargetPropertySet> {
        self.not_implemented()
    }
    fn CreateEnvironmentObject(&self, name: &windows_core::BSTR, serverweight: u32) -> windows_core::Result<ITsSbEnvironment> {
        self.not_implemented()
    }
    fn GetResourcePluginStore(&self) -> windows_core::Result<ITsSbResourcePluginStore> {
        self.not_implemented()
    }
    fn GetFilterPluginStore(&self) -> windows_core::Result<ITsSbFilterPluginStore> {
        self.not_implemented()
    }
    fn RegisterForNotification(&self, notificationtype: u32, resourcetomonitor: &windows_core::BSTR, ppluginnotification: windows_core::Ref<'_, ITsSbResourceNotification>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnRegisterForNotification(&self, notificationtype: u32, resourcetomonitor: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInstanceOfGlobalStore(&self) -> windows_core::Result<ITsSbGlobalStore> {
        self.not_implemented()
    }
    fn CreateEnvironmentPropertySetObject(&self) -> windows_core::Result<ITsSbEnvironmentPropertySet> {
        self.not_implemented()
    }
}

impl ITsSbProvisioning_Impl for RemoteDesktopContractMock_Impl {
    fn CreateVirtualMachines(&self, jobxmlstring: &windows_core::BSTR, jobguid: &windows_core::BSTR, psink: windows_core::Ref<'_, ITsSbProvisioningPluginNotifySink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PatchVirtualMachines(&self, jobxmlstring: &windows_core::BSTR, jobguid: &windows_core::BSTR, psink: windows_core::Ref<'_, ITsSbProvisioningPluginNotifySink>, pvmpatchinfo: *const VM_PATCH_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteVirtualMachines(&self, jobxmlstring: &windows_core::BSTR, jobguid: &windows_core::BSTR, psink: windows_core::Ref<'_, ITsSbProvisioningPluginNotifySink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelJob(&self, jobguid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbProvisioningPluginNotifySink_Impl for RemoteDesktopContractMock_Impl {
    fn OnJobCreated(&self, pvmnotifyinfo: *const VM_NOTIFY_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnVirtualMachineStatusChanged(&self, pvmnotifyentry: *const VM_NOTIFY_ENTRY, vmnotifystatus: VM_NOTIFY_STATUS, errorcode: windows_core::HRESULT, errordescr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnJobCompleted(&self, resultcode: windows_core::HRESULT, resultdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnJobCancelled(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LockVirtualMachine(&self, pvmnotifyentry: *const VM_NOTIFY_ENTRY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnVirtualMachineHostStatusChanged(&self, vmhost: &windows_core::BSTR, vmhostnotifystatus: VM_HOST_NOTIFY_STATUS, errorcode: windows_core::HRESULT, errordescr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbResourceNotification_Impl for RemoteDesktopContractMock_Impl {
    fn NotifySessionChange(&self, changetype: TSSESSION_STATE, psession: windows_core::Ref<'_, ITsSbSession>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyTargetChange(&self, targetchangetype: u32, ptarget: windows_core::Ref<'_, ITsSbTarget>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyClientConnectionStateChange(&self, changetype: CONNECTION_CHANGE_NOTIFICATION, pconnection: windows_core::Ref<'_, ITsSbClientConnection>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbResourceNotificationEx_Impl for RemoteDesktopContractMock_Impl {
    fn NotifySessionChangeEx(&self, targetname: &windows_core::BSTR, username: &windows_core::BSTR, domain: &windows_core::BSTR, sessionid: u32, sessionstate: TSSESSION_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyTargetChangeEx(&self, targetname: &windows_core::BSTR, targetchangetype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyClientConnectionStateChangeEx(&self, username: &windows_core::BSTR, domain: &windows_core::BSTR, initialprogram: &windows_core::BSTR, poolname: &windows_core::BSTR, targetname: &windows_core::BSTR, connectionchangetype: CONNECTION_CHANGE_NOTIFICATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbResourcePluginStore_Impl for RemoteDesktopContractMock_Impl {
    fn QueryTarget(&self, targetname: &windows_core::BSTR, farmname: &windows_core::BSTR) -> windows_core::Result<ITsSbTarget> {
        self.not_implemented()
    }
    fn QuerySessionBySessionId(&self, dwsessionid: u32, targetname: &windows_core::BSTR) -> windows_core::Result<ITsSbSession> {
        self.not_implemented()
    }
    fn AddTargetToStore(&self, ptarget: windows_core::Ref<'_, ITsSbTarget>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSessionToStore(&self, psession: windows_core::Ref<'_, ITsSbSession>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddEnvironmentToStore(&self, penvironment: windows_core::Ref<'_, ITsSbEnvironment>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEnvironmentFromStore(&self, environmentname: &windows_core::BSTR, bignoreowner: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateFarms(&self, pdwcount: *mut u32, pval: *mut *mut windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryEnvironment(&self, environmentname: &windows_core::BSTR) -> windows_core::Result<ITsSbEnvironment> {
        self.not_implemented()
    }
    fn EnumerateEnvironments(&self, pdwcount: *mut u32, pval: *mut *mut Option<ITsSbEnvironment>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveTarget(&self, ptarget: windows_core::Ref<'_, ITsSbTarget>, bforcewrite: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveEnvironment(&self, penvironment: windows_core::Ref<'_, ITsSbEnvironment>, bforcewrite: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveSession(&self, psession: windows_core::Ref<'_, ITsSbSession>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTargetProperty(&self, targetname: &windows_core::BSTR, propertyname: &windows_core::BSTR, pproperty: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnvironmentProperty(&self, environmentname: &windows_core::BSTR, propertyname: &windows_core::BSTR, pproperty: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTargetState(&self, targetname: &windows_core::BSTR, newstate: TARGET_STATE) -> windows_core::Result<TARGET_STATE> {
        self.not_implemented()
    }
    fn SetSessionState(&self, sbsession: windows_core::Ref<'_, ITsSbSession>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateTargets(&self, farmname: &windows_core::BSTR, envname: &windows_core::BSTR, sortbyfieldid: TS_SB_SORT_BY, sortybypropname: &windows_core::BSTR, pdwcount: *mut u32, pval: *mut *mut Option<ITsSbTarget>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateSessions(&self, targetname: &windows_core::BSTR, username: &windows_core::BSTR, userdomain: &windows_core::BSTR, poolname: &windows_core::BSTR, initialprogram: &windows_core::BSTR, psessionstate: *const TSSESSION_STATE, pdwcount: *mut u32, ppval: *mut *mut Option<ITsSbSession>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFarmProperty(&self, farmname: &windows_core::BSTR, propertyname: &windows_core::BSTR, pvarvalue: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteTarget(&self, targetname: &windows_core::BSTR, hostname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTargetPropertyWithVersionCheck(&self, ptarget: windows_core::Ref<'_, ITsSbTarget>, propertyname: &windows_core::BSTR, pproperty: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnvironmentPropertyWithVersionCheck(&self, penvironment: windows_core::Ref<'_, ITsSbEnvironment>, propertyname: &windows_core::BSTR, pproperty: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AcquireTargetLock(&self, targetname: &windows_core::BSTR, dwtimeout: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn ReleaseTargetLock(&self, pcontext: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TestAndSetServerState(&self, poolname: &windows_core::BSTR, serverfqdn: &windows_core::BSTR, newstate: TARGET_STATE, teststate: TARGET_STATE) -> windows_core::Result<TARGET_STATE> {
        self.not_implemented()
    }
    fn SetServerWaitingToStart(&self, poolname: &windows_core::BSTR, servername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetServerState(&self, poolname: &windows_core::BSTR, serverfqdn: &windows_core::BSTR) -> windows_core::Result<TARGET_STATE> {
        self.not_implemented()
    }
    fn SetServerDrainMode(&self, serverfqdn: &windows_core::BSTR, drainmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbServiceNotification_Impl for RemoteDesktopContractMock_Impl {
    fn NotifyServiceFailure(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyServiceSuccess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbSession_Impl for RemoteDesktopContractMock_Impl {
    fn SessionId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn TargetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTargetName(&self, targetname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Username(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Domain(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<TSSESSION_STATE> {
        self.not_implemented()
    }
    fn SetState(&self, state: TSSESSION_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateTime(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn SetCreateTime(&self, time: &windows::Win32::Foundation::FILETIME) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisconnectTime(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn SetDisconnectTime(&self, time: &windows::Win32::Foundation::FILETIME) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitialProgram(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetInitialProgram(&self, application: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClientDisplay(&self) -> windows_core::Result<CLIENT_DISPLAY> {
        self.not_implemented()
    }
    fn SetClientDisplay(&self, pclientdisplay: &CLIENT_DISPLAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProtocolType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetProtocolType(&self, val: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbTarget_Impl for RemoteDesktopContractMock_Impl {
    fn TargetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTargetName(&self, val: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FarmName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFarmName(&self, val: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TargetFQDN(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTargetFQDN(&self, val: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TargetNetbios(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTargetNetbios(&self, val: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_IpAddresses(&self, sockaddr: *mut TSSD_ConnectionPoint, numaddresses: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_IpAddresses(&self, sockaddr: *const TSSD_ConnectionPoint, numaddresses: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TargetState(&self) -> windows_core::Result<TARGET_STATE> {
        self.not_implemented()
    }
    fn SetTargetState(&self, state: TARGET_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TargetPropertySet(&self) -> windows_core::Result<ITsSbTargetPropertySet> {
        self.not_implemented()
    }
    fn SetTargetPropertySet(&self, pval: windows_core::Ref<'_, ITsSbTargetPropertySet>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnvironmentName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetEnvironmentName(&self, val: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NumSessions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn NumPendingConnections(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn TargetLoad(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ITsSbTaskInfo_Impl for RemoteDesktopContractMock_Impl {
    fn TargetId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn StartTime(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn EndTime(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn Deadline(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn Identifier(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Label(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Context(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn Plugin(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<RDV_TASK_STATUS> {
        self.not_implemented()
    }
}

impl ITsSbTaskPlugin_Impl for RemoteDesktopContractMock_Impl {
    fn InitializeTaskPlugin(&self, pitssbtaskpluginnotifysink: windows_core::Ref<'_, ITsSbTaskPluginNotifySink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTaskQueue(&self, pszhostname: &windows_core::BSTR, sbtaskinfosize: u32, pitssbtaskinfo: *const Option<ITsSbTaskInfo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITsSbTaskPluginNotifySink_Impl for RemoteDesktopContractMock_Impl {
    fn OnSetTaskTime(&self, sztargetname: &windows_core::BSTR, taskstarttime: &windows::Win32::Foundation::FILETIME, taskendtime: &windows::Win32::Foundation::FILETIME, taskdeadline: &windows::Win32::Foundation::FILETIME, sztasklabel: &windows_core::BSTR, sztaskidentifier: &windows_core::BSTR, sztaskplugin: &windows_core::BSTR, dwtaskstatus: u32, sacontext: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDeleteTaskTime(&self, sztargetname: &windows_core::BSTR, sztaskidentifier: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnUpdateTaskStatus(&self, sztargetname: &windows_core::BSTR, taskidentifier: &windows_core::BSTR, taskstatus: RDV_TASK_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnReportTasks(&self, szhostname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWRdsEnhancedFastReconnectArbitrator_Impl for RemoteDesktopContractMock_Impl {
    fn GetSessionForEnhancedFastReconnect(&self, psessionidarray: *const i32, dwsessioncount: u32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IWRdsGraphicsChannel_Impl for RemoteDesktopContractMock_Impl {
    fn Write(&self, cbsize: u32, pbuffer: *const u8, pcontext: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Open(&self, pchannelevents: windows_core::Ref<'_, IWRdsGraphicsChannelEvents>, popencontext: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWRdsGraphicsChannelEvents_Impl for RemoteDesktopContractMock_Impl {
    fn OnDataReceived(&self, cbsize: u32, pbuffer: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnClose(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnChannelOpened(&self, openresult: windows_core::HRESULT, popencontext: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDataSent(&self, pwritecontext: windows_core::Ref<'_, windows_core::IUnknown>, bcancelled: windows_core::BOOL, pbuffer: *const u8, cbbuffer: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnMetricsUpdate(&self, bandwidth: u32, rtt: u32, lastsentbyteindex: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWRdsGraphicsChannelManager_Impl for RemoteDesktopContractMock_Impl {
    fn CreateChannel(&self, pszchannelname: *const u8, channeltype: WRdsGraphicsChannelType) -> windows_core::Result<IWRdsGraphicsChannel> {
        self.not_implemented()
    }
}

impl IWRdsProtocolConnection_Impl for RemoteDesktopContractMock_Impl {
    fn GetLogonErrorRedirector(&self) -> windows_core::Result<IWRdsProtocolLogonErrorRedirector> {
        self.not_implemented()
    }
    fn AcceptConnection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClientData(&self, pclientdata: *mut WTS_CLIENT_DATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClientMonitorData(&self, pnummonitors: *mut u32, pprimarymonitor: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUserCredentials(&self, pusercreds: *mut WTS_USER_CREDENTIAL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLicenseConnection(&self) -> windows_core::Result<IWRdsProtocolLicenseConnection> {
        self.not_implemented()
    }
    fn AuthenticateClientToSession(&self, sessionid: *mut WTS_SESSION_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifySessionId(&self, sessionid: *const WTS_SESSION_ID, sessionhandle: windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputHandles(&self, pkeyboardhandle: *mut windows::Win32::Foundation::HANDLE_PTR, pmousehandle: *mut windows::Win32::Foundation::HANDLE_PTR, pbeephandle: *mut windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE_PTR> {
        self.not_implemented()
    }
    fn ConnectNotify(&self, sessionid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsUserAllowedToLogon(&self, sessionid: u32, usertoken: windows::Win32::Foundation::HANDLE_PTR, pdomainname: &windows_core::PCWSTR, pusername: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionArbitrationEnumeration(&self, husertoken: windows::Win32::Foundation::HANDLE_PTR, bsinglesessionperuserenabled: windows_core::BOOL, psessionidarray: *mut u32, pdwsessionidentifiercount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogonNotify(&self, hclienttoken: windows::Win32::Foundation::HANDLE_PTR, wszusername: &windows_core::PCWSTR, wszdomainname: &windows_core::PCWSTR, sessionid: *const WTS_SESSION_ID, pwrdsconnectionsettings: *mut WRDS_CONNECTION_SETTINGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreDisconnect(&self, disconnectreason: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisconnectNotify(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProtocolStatus(&self, pprotocolstatus: *mut WTS_PROTOCOL_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastInputTime(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetErrorInfo(&self, ulerror: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVirtualChannel(&self, szendpointname: &windows_core::PCSTR, bstatic: windows_core::BOOL, requestedpriority: u32) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn QueryProperty(&self, querytype: &windows_core::GUID, ulnumentriesin: u32, ulnumentriesout: u32, ppropertyentriesin: *const WTS_PROPERTY_VALUE, ppropertyentriesout: *mut WTS_PROPERTY_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetShadowConnection(&self) -> windows_core::Result<IWRdsProtocolShadowConnection> {
        self.not_implemented()
    }
    fn NotifyCommandProcessCreated(&self, sessionid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWRdsProtocolConnectionCallback_Impl for RemoteDesktopContractMock_Impl {
    fn OnReady(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BrokenConnection(&self, reason: u32, source: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopScreenUpdates(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RedrawWindow(&self, rect: *const WTS_SMALL_RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConnectionId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IWRdsProtocolConnectionSettings_Impl for RemoteDesktopContractMock_Impl {
    fn SetConnectionSetting(&self, propertyid: &windows_core::GUID, ppropertyentriesin: *const WTS_PROPERTY_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConnectionSetting(&self, propertyid: &windows_core::GUID, ppropertyentriesout: *mut WTS_PROPERTY_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWRdsProtocolLicenseConnection_Impl for RemoteDesktopContractMock_Impl {
    fn RequestLicensingCapabilities(&self, pplicensecapabilities: *mut WTS_LICENSE_CAPABILITIES, pcblicensecapabilities: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendClientLicense(&self, pclientlicense: *const u8, cbclientlicense: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestClientLicense(&self, reserve1: *const u8, reserve2: u32, ppclientlicense: *mut u8, pcbclientlicense: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProtocolComplete(&self, ulcomplete: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWRdsProtocolListener_Impl for RemoteDesktopContractMock_Impl {
    fn GetSettings(&self, wrdslistenersettinglevel: WRDS_LISTENER_SETTING_LEVEL) -> windows_core::Result<WRDS_LISTENER_SETTINGS> {
        self.not_implemented()
    }
    fn StartListen(&self, pcallback: windows_core::Ref<'_, IWRdsProtocolListenerCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopListen(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWRdsProtocolListenerCallback_Impl for RemoteDesktopContractMock_Impl {
    fn OnConnected(&self, pconnection: windows_core::Ref<'_, IWRdsProtocolConnection>, pwrdsconnectionsettings: *const WRDS_CONNECTION_SETTINGS) -> windows_core::Result<IWRdsProtocolConnectionCallback> {
        self.not_implemented()
    }
}

impl IWRdsProtocolLogonErrorRedirector_Impl for RemoteDesktopContractMock_Impl {
    fn OnBeginPainting(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RedirectStatus(&self, pszmessage: &windows_core::PCWSTR) -> windows_core::Result<WTS_LOGON_ERROR_REDIRECTOR_RESPONSE> {
        self.not_implemented()
    }
    fn RedirectMessage(&self, pszcaption: &windows_core::PCWSTR, pszmessage: &windows_core::PCWSTR, utype: u32) -> windows_core::Result<WTS_LOGON_ERROR_REDIRECTOR_RESPONSE> {
        self.not_implemented()
    }
    fn RedirectLogonError(&self, ntsstatus: i32, ntssubstatus: i32, pszcaption: &windows_core::PCWSTR, pszmessage: &windows_core::PCWSTR, utype: u32) -> windows_core::Result<WTS_LOGON_ERROR_REDIRECTOR_RESPONSE> {
        self.not_implemented()
    }
}

impl IWRdsProtocolManager_Impl for RemoteDesktopContractMock_Impl {
    fn Initialize(&self, piwrdssettings: windows_core::Ref<'_, IWRdsProtocolSettings>, pwrdssettings: *const WRDS_SETTINGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateListener(&self, wszlistenername: &windows_core::PCWSTR) -> windows_core::Result<IWRdsProtocolListener> {
        self.not_implemented()
    }
    fn NotifyServiceStateChange(&self, ptsservicestatechange: *const WTS_SERVICE_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifySessionOfServiceStart(&self, sessionid: *const WTS_SESSION_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifySessionOfServiceStop(&self, sessionid: *const WTS_SESSION_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifySessionStateChange(&self, sessionid: *const WTS_SESSION_ID, eventid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifySettingsChange(&self, pwrdssettings: *const WRDS_SETTINGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Uninitialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWRdsProtocolSettings_Impl for RemoteDesktopContractMock_Impl {
    fn GetSettings(&self, wrdssettingtype: WRDS_SETTING_TYPE, wrdssettinglevel: WRDS_SETTING_LEVEL, pwrdssettings: *mut WRDS_SETTINGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MergeSettings(&self, pwrdssettings: *const WRDS_SETTINGS, wrdsconnectionsettinglevel: WRDS_CONNECTION_SETTING_LEVEL, pwrdsconnectionsettings: *mut WRDS_CONNECTION_SETTINGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWRdsProtocolShadowCallback_Impl for RemoteDesktopContractMock_Impl {
    fn StopShadow(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvokeTargetShadow(&self, ptargetservername: &windows_core::PCWSTR, targetsessionid: u32, pparam1: *const u8, param1size: u32, pparam2: *const u8, param2size: u32, pparam3: *const u8, param3size: u32, pparam4: *const u8, param4size: u32, pclientname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWRdsProtocolShadowConnection_Impl for RemoteDesktopContractMock_Impl {
    fn Start(&self, ptargetservername: &windows_core::PCWSTR, targetsessionid: u32, hotkeyvk: u8, hotkeymodifiers: u16, pshadowcallback: windows_core::Ref<'_, IWRdsProtocolShadowCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DoTarget(&self, pparam1: *const u8, param1size: u32, pparam2: *const u8, param2size: u32, pparam3: *const u8, param3size: u32, pparam4: *const u8, param4size: u32, pclientname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWRdsWddmIddProps_Impl for RemoteDesktopContractMock_Impl {
    fn GetHardwareId(&self, pdisplaydriverhardwareid: &windows_core::PCWSTR, count: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDriverLoad(&self, sessionid: u32, driverhandle: windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDriverUnload(&self, sessionid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableWddmIdd(&self, enabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWRdsWddmIddProps1_Impl for RemoteDesktopContractMock_Impl {
    fn GetHardwareId(&self, pdisplaydriverhardwareid: &windows_core::PCWSTR, count: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDriverLoad(&self, sessionid: u32, deviceinstance: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDriverUnload(&self, sessionid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSBitmapRenderService_Impl for RemoteDesktopContractMock_Impl {
    fn GetMappedRenderer(&self, mappingid: u64, pmappedrenderercallback: windows_core::Ref<'_, IWTSBitmapRendererCallback>) -> windows_core::Result<IWTSBitmapRenderer> {
        self.not_implemented()
    }
}

impl IWTSBitmapRenderer_Impl for RemoteDesktopContractMock_Impl {
    fn Render(&self, imageformat: &windows_core::GUID, dwwidth: u32, dwheight: u32, cbstride: i32, cbimagebuffer: u32, pimagebuffer: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRendererStatistics(&self) -> windows_core::Result<BITMAP_RENDERER_STATISTICS> {
        self.not_implemented()
    }
    fn RemoveMapping(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSBitmapRendererCallback_Impl for RemoteDesktopContractMock_Impl {
    fn OnTargetSizeChanged(&self, rcnewsize: &windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSListener_Impl for RemoteDesktopContractMock_Impl {
    fn GetConfiguration(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IPropertyBag> {
        self.not_implemented()
    }
}

impl IWTSListenerCallback_Impl for RemoteDesktopContractMock_Impl {
    fn OnNewChannelConnection(&self, pchannel: windows_core::Ref<'_, IWTSVirtualChannel>, data: &windows_core::BSTR, pbaccept: *mut windows_core::BOOL, ppcallback: windows_core::OutRef<'_, IWTSVirtualChannelCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSPlugin_Impl for RemoteDesktopContractMock_Impl {
    fn Initialize(&self, pchannelmgr: windows_core::Ref<'_, IWTSVirtualChannelManager>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Connected(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnected(&self, dwdisconnectcode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Terminated(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSPluginServiceProvider_Impl for RemoteDesktopContractMock_Impl {
    fn GetService(&self, serviceid: &windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IWTSProtocolConnection_Impl for RemoteDesktopContractMock_Impl {
    fn GetLogonErrorRedirector(&self) -> windows_core::Result<IWTSProtocolLogonErrorRedirector> {
        self.not_implemented()
    }
    fn SendPolicyData(&self, ppolicydata: *const WTS_POLICY_DATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AcceptConnection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClientData(&self, pclientdata: *mut WTS_CLIENT_DATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUserCredentials(&self, pusercreds: *mut WTS_USER_CREDENTIAL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLicenseConnection(&self) -> windows_core::Result<IWTSProtocolLicenseConnection> {
        self.not_implemented()
    }
    fn AuthenticateClientToSession(&self, sessionid: *mut WTS_SESSION_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifySessionId(&self, sessionid: *const WTS_SESSION_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProtocolHandles(&self, pkeyboardhandle: *mut windows::Win32::Foundation::HANDLE_PTR, pmousehandle: *mut windows::Win32::Foundation::HANDLE_PTR, pbeephandle: *mut windows::Win32::Foundation::HANDLE_PTR, pvideohandle: *mut windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectNotify(&self, sessionid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsUserAllowedToLogon(&self, sessionid: u32, usertoken: windows::Win32::Foundation::HANDLE_PTR, pdomainname: &windows_core::PCWSTR, pusername: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionArbitrationEnumeration(&self, husertoken: windows::Win32::Foundation::HANDLE_PTR, bsinglesessionperuserenabled: windows_core::BOOL, psessionidarray: *mut u32, pdwsessionidentifiercount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogonNotify(&self, hclienttoken: windows::Win32::Foundation::HANDLE_PTR, wszusername: &windows_core::PCWSTR, wszdomainname: &windows_core::PCWSTR, sessionid: *const WTS_SESSION_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUserData(&self, ppolicydata: *const WTS_POLICY_DATA, pclientdata: *mut WTS_USER_DATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisconnectNotify(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProtocolStatus(&self, pprotocolstatus: *mut WTS_PROTOCOL_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastInputTime(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetErrorInfo(&self, ulerror: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendBeep(&self, frequency: u32, duration: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVirtualChannel(&self, szendpointname: &windows_core::PCSTR, bstatic: windows_core::BOOL, requestedpriority: u32) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn QueryProperty(&self, querytype: &windows_core::GUID, ulnumentriesin: u32, ulnumentriesout: u32, ppropertyentriesin: *const WTS_PROPERTY_VALUE, ppropertyentriesout: *mut WTS_PROPERTY_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetShadowConnection(&self) -> windows_core::Result<IWTSProtocolShadowConnection> {
        self.not_implemented()
    }
}

impl IWTSProtocolConnectionCallback_Impl for RemoteDesktopContractMock_Impl {
    fn OnReady(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BrokenConnection(&self, reason: u32, source: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopScreenUpdates(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RedrawWindow(&self, rect: *const WTS_SMALL_RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayIOCtl(&self, displayioctl: *const WTS_DISPLAY_IOCTL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSProtocolLicenseConnection_Impl for RemoteDesktopContractMock_Impl {
    fn RequestLicensingCapabilities(&self, pplicensecapabilities: *mut WTS_LICENSE_CAPABILITIES, pcblicensecapabilities: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendClientLicense(&self, pclientlicense: *const u8, cbclientlicense: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestClientLicense(&self, reserve1: *const u8, reserve2: u32, ppclientlicense: *mut u8, pcbclientlicense: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProtocolComplete(&self, ulcomplete: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSProtocolListener_Impl for RemoteDesktopContractMock_Impl {
    fn StartListen(&self, pcallback: windows_core::Ref<'_, IWTSProtocolListenerCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopListen(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSProtocolListenerCallback_Impl for RemoteDesktopContractMock_Impl {
    fn OnConnected(&self, pconnection: windows_core::Ref<'_, IWTSProtocolConnection>) -> windows_core::Result<IWTSProtocolConnectionCallback> {
        self.not_implemented()
    }
}

impl IWTSProtocolLogonErrorRedirector_Impl for RemoteDesktopContractMock_Impl {
    fn OnBeginPainting(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RedirectStatus(&self, pszmessage: &windows_core::PCWSTR) -> windows_core::Result<WTS_LOGON_ERROR_REDIRECTOR_RESPONSE> {
        self.not_implemented()
    }
    fn RedirectMessage(&self, pszcaption: &windows_core::PCWSTR, pszmessage: &windows_core::PCWSTR, utype: u32) -> windows_core::Result<WTS_LOGON_ERROR_REDIRECTOR_RESPONSE> {
        self.not_implemented()
    }
    fn RedirectLogonError(&self, ntsstatus: i32, ntssubstatus: i32, pszcaption: &windows_core::PCWSTR, pszmessage: &windows_core::PCWSTR, utype: u32) -> windows_core::Result<WTS_LOGON_ERROR_REDIRECTOR_RESPONSE> {
        self.not_implemented()
    }
}

impl IWTSProtocolManager_Impl for RemoteDesktopContractMock_Impl {
    fn CreateListener(&self, wszlistenername: &windows_core::PCWSTR) -> windows_core::Result<IWTSProtocolListener> {
        self.not_implemented()
    }
    fn NotifyServiceStateChange(&self, ptsservicestatechange: *const WTS_SERVICE_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifySessionOfServiceStart(&self, sessionid: *const WTS_SESSION_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifySessionOfServiceStop(&self, sessionid: *const WTS_SESSION_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifySessionStateChange(&self, sessionid: *const WTS_SESSION_ID, eventid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSProtocolShadowCallback_Impl for RemoteDesktopContractMock_Impl {
    fn StopShadow(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvokeTargetShadow(&self, ptargetservername: &windows_core::PCWSTR, targetsessionid: u32, pparam1: *const u8, param1size: u32, pparam2: *const u8, param2size: u32, pparam3: *const u8, param3size: u32, pparam4: *const u8, param4size: u32, pclientname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSProtocolShadowConnection_Impl for RemoteDesktopContractMock_Impl {
    fn Start(&self, ptargetservername: &windows_core::PCWSTR, targetsessionid: u32, hotkeyvk: u8, hotkeymodifiers: u16, pshadowcallback: windows_core::Ref<'_, IWTSProtocolShadowCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DoTarget(&self, pparam1: *const u8, param1size: u32, pparam2: *const u8, param2size: u32, pparam3: *const u8, param3size: u32, pparam4: *const u8, param4size: u32, pclientname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSSBPlugin_Impl for RemoteDesktopContractMock_Impl {
    fn Initialize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn WTSSBX_MachineChangeNotification(&self, notificationtype: WTSSBX_NOTIFICATION_TYPE, machineid: i32, pmachineinfo: *const WTSSBX_MACHINE_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WTSSBX_SessionChangeNotification(&self, notificationtype: WTSSBX_NOTIFICATION_TYPE, machineid: i32, numofsessions: u32, sessioninfo: *const WTSSBX_SESSION_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WTSSBX_GetMostSuitableServer(&self, username: &windows_core::PCWSTR, domainname: &windows_core::PCWSTR, applicationtype: &windows_core::PCWSTR, farmname: &windows_core::PCWSTR, pmachineid: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Terminated(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WTSSBX_GetUserExternalSession(&self, username: &windows_core::PCWSTR, domainname: &windows_core::PCWSTR, applicationtype: &windows_core::PCWSTR, redirectorinternalip: *const WTSSBX_IP_ADDRESS, psessionid: *mut u32, pmachineconnectinfo: *mut WTSSBX_MACHINE_CONNECT_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSVirtualChannel_Impl for RemoteDesktopContractMock_Impl {
    fn Write(&self, cbsize: u32, pbuffer: *const u8, preserved: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSVirtualChannelCallback_Impl for RemoteDesktopContractMock_Impl {
    fn OnDataReceived(&self, cbsize: u32, pbuffer: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnClose(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWTSVirtualChannelManager_Impl for RemoteDesktopContractMock_Impl {
    fn CreateListener(&self, pszchannelname: &windows_core::PCSTR, uflags: u32, plistenercallback: windows_core::Ref<'_, IWTSListenerCallback>) -> windows_core::Result<IWTSListener> {
        self.not_implemented()
    }
}

impl IWorkspace_Impl for RemoteDesktopContractMock_Impl {
    fn GetWorkspaceNames(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn StartRemoteApplication(&self, bstrworkspaceid: &windows_core::BSTR, psaparams: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IWorkspace2_Impl for RemoteDesktopContractMock_Impl {
    fn StartRemoteApplicationEx(&self, bstrworkspaceid: &windows_core::BSTR, bstrrequestingappid: &windows_core::BSTR, bstrrequestingappfamilyname: &windows_core::BSTR, blaunchintoimmersiveclient: windows::Win32::Foundation::VARIANT_BOOL, bstrimmersiveclientactivationcontext: &windows_core::BSTR, psaparams: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWorkspace3_Impl for RemoteDesktopContractMock_Impl {
    fn GetClaimsToken2(&self, bstrclaimshint: &windows_core::BSTR, bstruserhint: &windows_core::BSTR, claimcookie: u32, hwndcreduiparent: u32, rectcreduiparent: &windows::Win32::Foundation::RECT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetClaimsToken(&self, bstraccesstoken: &windows_core::BSTR, ullaccesstokenexpiration: u64, bstrrefreshtoken: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWorkspaceClientExt_Impl for RemoteDesktopContractMock_Impl {
    fn GetResourceId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetResourceDisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IssueDisconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWorkspaceRegistration_Impl for RemoteDesktopContractMock_Impl {
    fn AddResource(&self, punk: windows_core::Ref<'_, IWorkspaceClientExt>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RemoveResource(&self, dwcookieconnection: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWorkspaceRegistration2_Impl for RemoteDesktopContractMock_Impl {
    fn AddResourceEx(&self, punk: windows_core::Ref<'_, IWorkspaceClientExt>, bstreventloguploadaddress: &windows_core::BSTR, pdwcookie: *mut u32, correlationid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveResourceEx(&self, dwcookieconnection: u32, correlationid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWorkspaceReportMessage_Impl for RemoteDesktopContractMock_Impl {
    fn RegisterErrorLogMessage(&self, bstrmessage: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsErrorMessageRegistered(&self, bstrwkspid: &windows_core::BSTR, dwerrortype: u32, bstrerrormessagetype: &windows_core::BSTR, dwerrorcode: u32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn RegisterErrorEvent(&self, bstrwkspid: &windows_core::BSTR, dwerrortype: u32, bstrerrormessagetype: &windows_core::BSTR, dwerrorcode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWorkspaceResTypeRegistry_Impl for RemoteDesktopContractMock_Impl {
    fn AddResourceType(&self, fmachinewide: windows::Win32::Foundation::VARIANT_BOOL, bstrfileextension: &windows_core::BSTR, bstrlauncher: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteResourceType(&self, fmachinewide: windows::Win32::Foundation::VARIANT_BOOL, bstrfileextension: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRegisteredFileExtensions(&self, fmachinewide: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetResourceTypeInfo(&self, fmachinewide: windows::Win32::Foundation::VARIANT_BOOL, bstrfileextension: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ModifyResourceType(&self, fmachinewide: windows::Win32::Foundation::VARIANT_BOOL, bstrfileextension: &windows_core::BSTR, bstrlauncher: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWorkspaceScriptable_Impl for RemoteDesktopContractMock_Impl {
    fn DisconnectWorkspace(&self, bstrworkspaceid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartWorkspace(&self, bstrworkspaceid: &windows_core::BSTR, bstrusername: &windows_core::BSTR, bstrpassword: &windows_core::BSTR, bstrworkspaceparams: &windows_core::BSTR, ltimeout: i32, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsWorkspaceCredentialSpecified(&self, bstrworkspaceid: &windows_core::BSTR, bcountunauthenticatedcredentials: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsWorkspaceSSOEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ClearWorkspaceCredential(&self, bstrworkspaceid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAuthenticated(&self, bstrworkspaceid: &windows_core::BSTR, bstrusername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisconnectWorkspaceByFriendlyName(&self, bstrworkspacefriendlyname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWorkspaceScriptable2_Impl for RemoteDesktopContractMock_Impl {
    fn StartWorkspaceEx(&self, bstrworkspaceid: &windows_core::BSTR, bstrworkspacefriendlyname: &windows_core::BSTR, bstrredirectorname: &windows_core::BSTR, bstrusername: &windows_core::BSTR, bstrpassword: &windows_core::BSTR, bstrappcontainer: &windows_core::BSTR, bstrworkspaceparams: &windows_core::BSTR, ltimeout: i32, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResourceDismissed(&self, bstrworkspaceid: &windows_core::BSTR, bstrworkspacefriendlyname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWorkspaceScriptable3_Impl for RemoteDesktopContractMock_Impl {
    fn StartWorkspaceEx2(&self, bstrworkspaceid: &windows_core::BSTR, bstrworkspacefriendlyname: &windows_core::BSTR, bstrredirectorname: &windows_core::BSTR, bstrusername: &windows_core::BSTR, bstrpassword: &windows_core::BSTR, bstrappcontainer: &windows_core::BSTR, bstrworkspaceparams: &windows_core::BSTR, ltimeout: i32, lflags: i32, bstreventloguploadaddress: &windows_core::BSTR, correlationid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ItsPubPlugin_Impl for RemoteDesktopContractMock_Impl {
    fn GetResourceList(&self, userid: &windows_core::PCWSTR, pceapplistsize: *mut i32, resourcelist: *mut *mut pluginResource) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResource(&self, alias: &windows_core::PCWSTR, flags: i32, resource: *mut pluginResource) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCacheLastUpdateTime(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn pluginName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn pluginVersion(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ResolveResource(&self, resourcetype: *mut u32, resourcelocation: windows_core::PWSTR, endpointname: windows_core::PWSTR, userid: &windows_core::PCWSTR, alias: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ItsPubPlugin2_Impl for RemoteDesktopContractMock_Impl {
    fn GetResource2List(&self, userid: &windows_core::PCWSTR, pceapplistsize: *mut i32, resourcelist: *mut *mut pluginResource2) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResource2(&self, alias: &windows_core::PCWSTR, flags: i32, resource: *mut pluginResource2) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResolvePersonalDesktop(&self, userid: &windows_core::PCWSTR, poolid: &windows_core::PCWSTR, epdresolutiontype: TSPUB_PLUGIN_PD_RESOLUTION_TYPE, ppdassignmenttype: *mut TSPUB_PLUGIN_PD_ASSIGNMENT_TYPE, endpointname: windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePersonalDesktopAssignment(&self, userid: &windows_core::PCWSTR, poolid: &windows_core::PCWSTR, endpointname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn remote_desktop_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(RemoteDesktopContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IADsTSUserEx>();
            let _ = (interface.vtable().TerminalServicesProfilePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTerminalServicesProfilePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TerminalServicesHomeDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTerminalServicesHomeDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TerminalServicesHomeDrive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTerminalServicesHomeDrive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllowLogon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllowLogon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableRemoteControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableRemoteControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxDisconnectionTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxDisconnectionTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxConnectionTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxConnectionTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxIdleTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxIdleTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReconnectionAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReconnectionAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BrokenConnectionAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBrokenConnectionAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectClientDrivesAtLogon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetConnectClientDrivesAtLogon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectClientPrintersAtLogon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetConnectClientPrintersAtLogon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultToMainPrinter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultToMainPrinter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TerminalServicesWorkDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTerminalServicesWorkDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TerminalServicesInitialProgram)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTerminalServicesInitialProgram)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioDeviceEndpoint>();
            let _ = (interface.vtable().SetBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRTCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventDrivenCapable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteExclusiveModeParametersToSharedMemory)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioEndpoint>();
            let _ = (interface.vtable().GetFrameFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFramesPerPacket)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLatency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStreamFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioEndpointControl>();
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAudioEndpointRT>();
            let _ = (interface.vtable().GetCurrentPadding)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessingComplete)(interface.as_raw());
            let _ = (interface.vtable().SetPinInactive)(interface.as_raw());
            let _ = (interface.vtable().SetPinActive)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAudioInputEndpointRT>();
            let _ = (interface.vtable().GetInputDataPointer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseInputDataPointer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PulseEndpoint)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAudioOutputEndpointRT>();
            let _ = (interface.vtable().GetOutputDataPointer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseOutputDataPointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PulseEndpoint)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRemoteDesktopClient>();
            let _ = (interface.vtable().Connect)(interface.as_raw());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
            let _ = (interface.vtable().Reconnect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Settings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Actions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TouchPointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteSavedCredentials)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateSessionDisplaySettings)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().attachEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().detachEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRemoteDesktopClientActions>();
            let _ = (interface.vtable().SuspendScreenUpdates)(interface.as_raw());
            let _ = (interface.vtable().ResumeScreenUpdates)(interface.as_raw());
            let _ = (interface.vtable().ExecuteRemoteAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSnapshot)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRemoteDesktopClientSettings>();
            let _ = (interface.vtable().ApplySettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RetrieveSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRdpProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRdpProperty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRemoteDesktopClientTouchPointer>();
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventsEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventsEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPointerSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PointerSpeed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRemoteSystemAdditionalInfoProvider>();
            let _ = (interface.vtable().GetAdditionalInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITSGAccountingEngine>();
            let _ = (interface.vtable().DoAccounting)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITSGAuthenticateUserSink>();
            let _ = (interface.vtable().OnUserAuthenticated)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnUserAuthenticationFailed)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReauthenticateUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisconnectUser)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITSGAuthenticationEngine>();
            let _ = (interface.vtable().AuthenticateUser)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelAuthentication)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITSGAuthorizeConnectionSink>();
            let _ = (interface.vtable().OnConnectionAuthorized)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITSGAuthorizeResourceSink>();
            let _ = (interface.vtable().OnChannelAuthorized)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITSGPolicyEngine>();
            let _ = (interface.vtable().AuthorizeConnection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AuthorizeResource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().IsQuarantineEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbBaseNotifySink>();
            let _ = (interface.vtable().OnError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnReportStatus)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbClientConnection>();
            let _ = (interface.vtable().UserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Domain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitialProgram)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadBalanceResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FarmName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PutContext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Environment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_ConnectionError)(interface.as_raw());
            let _ = (interface.vtable().SamUserAccount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientConnectionPropertySet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsFirstAssignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RdFarmType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserSidString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisconnectedSession)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbEnvironment>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServerWeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnvironmentPropertySet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnvironmentPropertySet)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbFilterPluginStore>();
            let _ = (interface.vtable().SaveProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbGenericNotifySink>();
            let _ = (interface.vtable().OnCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWaitTimeout)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbGlobalStore>();
            let _ = (interface.vtable().QueryTarget)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QuerySessionBySessionId)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateFarms)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateTargets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateEnvironmentsByProvider)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateSessions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFarmProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbLoadBalanceResult>();
            let _ = (interface.vtable().TargetName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbLoadBalancing>();
            let _ = (interface.vtable().GetMostSuitableTarget)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbPlugin>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Terminate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbLoadBalancingNotifySink>();
            let _ = (interface.vtable().OnGetMostSuitableTarget)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbOrchestration>();
            let _ = (interface.vtable().PrepareTargetForConnect)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbOrchestrationNotifySink>();
            let _ = (interface.vtable().OnReadyToConnect)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbPlacement>();
            let _ = (interface.vtable().QueryEnvironmentForTarget)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbPlacementNotifySink>();
            let _ = (interface.vtable().OnQueryEnvironmentCompleted)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbPluginNotifySink>();
            let _ = (interface.vtable().OnInitialized)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnTerminated)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITsSbProvider>();
            let _ = (interface.vtable().CreateTargetObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateLoadBalanceResultObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSessionObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreatePluginPropertySet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTargetPropertySetObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateEnvironmentObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetResourcePluginStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFilterPluginStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterForNotification)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnRegisterForNotification)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInstanceOfGlobalStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateEnvironmentPropertySetObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbProvisioning>();
            let _ = (interface.vtable().CreateVirtualMachines)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PatchVirtualMachines)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteVirtualMachines)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelJob)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbProvisioningPluginNotifySink>();
            let _ = (interface.vtable().OnJobCreated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnVirtualMachineStatusChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnJobCompleted)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnJobCancelled)(interface.as_raw());
            let _ = (interface.vtable().LockVirtualMachine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnVirtualMachineHostStatusChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbResourceNotification>();
            let _ = (interface.vtable().NotifySessionChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyTargetChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyClientConnectionStateChange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbResourceNotificationEx>();
            let _ = (interface.vtable().NotifySessionChangeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyTargetChangeEx)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyClientConnectionStateChangeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbResourcePluginStore>();
            let _ = (interface.vtable().QueryTarget)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QuerySessionBySessionId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddTargetToStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSessionToStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddEnvironmentToStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveEnvironmentFromStore)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateFarms)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryEnvironment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateEnvironments)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveTarget)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveEnvironment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTargetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEnvironmentProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTargetState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSessionState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateTargets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateSessions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFarmProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteTarget)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTargetPropertyWithVersionCheck)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEnvironmentPropertyWithVersionCheck)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AcquireTargetLock)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseTargetLock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TestAndSetServerState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetServerWaitingToStart)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetServerState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetServerDrainMode)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbServiceNotification>();
            let _ = (interface.vtable().NotifyServiceFailure)(interface.as_raw());
            let _ = (interface.vtable().NotifyServiceSuccess)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITsSbSession>();
            let _ = (interface.vtable().SessionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TargetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTargetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Username)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Domain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCreateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisconnectTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisconnectTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitialProgram)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialProgram)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientDisplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientDisplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProtocolType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProtocolType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbTarget>();
            let _ = (interface.vtable().TargetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTargetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FarmName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFarmName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TargetFQDN)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTargetFQDN)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TargetNetbios)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTargetNetbios)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_IpAddresses)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_IpAddresses)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TargetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTargetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TargetPropertySet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTargetPropertySet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnvironmentName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnvironmentName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumSessions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumPendingConnections)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TargetLoad)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbTaskInfo>();
            let _ = (interface.vtable().TargetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Deadline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Identifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Label)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Context)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Plugin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbTaskPlugin>();
            let _ = (interface.vtable().InitializeTaskPlugin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTaskQueue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITsSbTaskPluginNotifySink>();
            let _ = (interface.vtable().OnSetTaskTime)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDeleteTaskTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnUpdateTaskStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnReportTasks)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsEnhancedFastReconnectArbitrator>();
            let _ = (interface.vtable().GetSessionForEnhancedFastReconnect)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsGraphicsChannel>();
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsGraphicsChannelEvents>();
            let _ = (interface.vtable().OnDataReceived)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnClose)(interface.as_raw());
            let _ = (interface.vtable().OnChannelOpened)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDataSent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnMetricsUpdate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsGraphicsChannelManager>();
            let _ = (interface.vtable().CreateChannel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsProtocolConnection>();
            let _ = (interface.vtable().GetLogonErrorRedirector)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AcceptConnection)(interface.as_raw());
            let _ = (interface.vtable().GetClientData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClientMonitorData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUserCredentials)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLicenseConnection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuthenticateClientToSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifySessionId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputHandles)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectNotify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUserAllowedToLogon)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SessionArbitrationEnumeration)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LogonNotify)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreDisconnect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisconnectNotify)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().GetProtocolStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastInputTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetErrorInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateVirtualChannel)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetShadowConnection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyCommandProcessCreated)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsProtocolConnectionCallback>();
            let _ = (interface.vtable().OnReady)(interface.as_raw());
            let _ = (interface.vtable().BrokenConnection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StopScreenUpdates)(interface.as_raw());
            let _ = (interface.vtable().RedrawWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectionId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsProtocolConnectionSettings>();
            let _ = (interface.vtable().SetConnectionSetting)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConnectionSetting)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsProtocolLicenseConnection>();
            let _ = (interface.vtable().RequestLicensingCapabilities)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendClientLicense)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestClientLicense)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProtocolComplete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsProtocolListener>();
            let _ = (interface.vtable().GetSettings)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartListen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopListen)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWRdsProtocolListenerCallback>();
            let _ = (interface.vtable().OnConnected)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsProtocolLogonErrorRedirector>();
            let _ = (interface.vtable().OnBeginPainting)(interface.as_raw());
            let _ = (interface.vtable().RedirectStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RedirectMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RedirectLogonError)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsProtocolManager>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateListener)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyServiceStateChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifySessionOfServiceStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifySessionOfServiceStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifySessionStateChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifySettingsChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Uninitialize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWRdsProtocolSettings>();
            let _ = (interface.vtable().GetSettings)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MergeSettings)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsProtocolShadowCallback>();
            let _ = (interface.vtable().StopShadow)(interface.as_raw());
            let _ = (interface.vtable().InvokeTargetShadow)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsProtocolShadowConnection>();
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().DoTarget)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsWddmIddProps>();
            let _ = (interface.vtable().GetHardwareId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDriverLoad)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDriverUnload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableWddmIdd)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsWddmIddProps1>();
            let _ = (interface.vtable().GetHardwareId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDriverLoad)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDriverUnload)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSBitmapRenderService>();
            let _ = (interface.vtable().GetMappedRenderer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSBitmapRenderer>();
            let _ = (interface.vtable().Render)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRendererStatistics)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveMapping)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWTSBitmapRendererCallback>();
            let _ = (interface.vtable().OnTargetSizeChanged)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSListener>();
            let _ = (interface.vtable().GetConfiguration)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSListenerCallback>();
            let _ = (interface.vtable().OnNewChannelConnection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSPlugin>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Connected)(interface.as_raw());
            let _ = (interface.vtable().Disconnected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminated)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWTSPluginServiceProvider>();
            let _ = (interface.vtable().GetService)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSProtocolConnection>();
            let _ = (interface.vtable().GetLogonErrorRedirector)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendPolicyData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AcceptConnection)(interface.as_raw());
            let _ = (interface.vtable().GetClientData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserCredentials)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLicenseConnection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuthenticateClientToSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifySessionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProtocolHandles)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectNotify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUserAllowedToLogon)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SessionArbitrationEnumeration)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LogonNotify)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUserData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectNotify)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().GetProtocolStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastInputTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetErrorInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendBeep)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVirtualChannel)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetShadowConnection)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSProtocolConnectionCallback>();
            let _ = (interface.vtable().OnReady)(interface.as_raw());
            let _ = (interface.vtable().BrokenConnection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StopScreenUpdates)(interface.as_raw());
            let _ = (interface.vtable().RedrawWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayIOCtl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSProtocolLicenseConnection>();
            let _ = (interface.vtable().RequestLicensingCapabilities)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendClientLicense)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestClientLicense)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProtocolComplete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSProtocolListener>();
            let _ = (interface.vtable().StartListen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopListen)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWTSProtocolListenerCallback>();
            let _ = (interface.vtable().OnConnected)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSProtocolLogonErrorRedirector>();
            let _ = (interface.vtable().OnBeginPainting)(interface.as_raw());
            let _ = (interface.vtable().RedirectStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RedirectMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RedirectLogonError)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSProtocolManager>();
            let _ = (interface.vtable().CreateListener)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyServiceStateChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifySessionOfServiceStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifySessionOfServiceStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifySessionStateChange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSProtocolShadowCallback>();
            let _ = (interface.vtable().StopShadow)(interface.as_raw());
            let _ = (interface.vtable().InvokeTargetShadow)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSProtocolShadowConnection>();
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().DoTarget)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSSBPlugin>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WTSSBX_MachineChangeNotification)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WTSSBX_SessionChangeNotification)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WTSSBX_GetMostSuitableServer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Terminated)(interface.as_raw());
            let _ = (interface.vtable().WTSSBX_GetUserExternalSession)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSVirtualChannel>();
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWTSVirtualChannelCallback>();
            let _ = (interface.vtable().OnDataReceived)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnClose)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWTSVirtualChannelManager>();
            let _ = (interface.vtable().CreateListener)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWorkspace>();
            let _ = (interface.vtable().GetWorkspaceNames)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartRemoteApplication)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWorkspace2>();
            let _ = (interface.vtable().StartRemoteApplicationEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWorkspace3>();
            let _ = (interface.vtable().GetClaimsToken2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetClaimsToken)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWorkspaceClientExt>();
            let _ = (interface.vtable().GetResourceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetResourceDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IssueDisconnect)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWorkspaceRegistration>();
            let _ = (interface.vtable().AddResource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveResource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWorkspaceRegistration2>();
            let _ = (interface.vtable().AddResourceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveResourceEx)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWorkspaceReportMessage>();
            let _ = (interface.vtable().RegisterErrorLogMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsErrorMessageRegistered)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterErrorEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWorkspaceResTypeRegistry>();
            let _ = (interface.vtable().AddResourceType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteResourceType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRegisteredFileExtensions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetResourceTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ModifyResourceType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWorkspaceScriptable>();
            let _ = (interface.vtable().DisconnectWorkspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartWorkspace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsWorkspaceCredentialSpecified)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsWorkspaceSSOEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearWorkspaceCredential)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnAuthenticated)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectWorkspaceByFriendlyName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWorkspaceScriptable2>();
            let _ = (interface.vtable().StartWorkspaceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResourceDismissed)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWorkspaceScriptable3>();
            let _ = (interface.vtable().StartWorkspaceEx2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ItsPubPlugin>();
            let _ = (interface.vtable().GetResourceList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetResource)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCacheLastUpdateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pluginName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pluginVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResolveResource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ItsPubPlugin2>();
            let _ = (interface.vtable().GetResource2List)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetResource2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolvePersonalDesktop)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePersonalDesktopAssignment)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        435,
        "every cataloged Windows.Win32.System.RemoteDesktop COM method and required base vtable slot was dispatched"
    );
}
