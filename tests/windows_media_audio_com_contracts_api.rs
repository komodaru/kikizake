#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Media::Audio::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IAcousticEchoCancellationControl,
    IActivateAudioInterfaceAsyncOperation,
    IActivateAudioInterfaceCompletionHandler,
    IAudioAmbisonicsControl,
    IAudioAutoGainControl,
    IAudioCaptureClient,
    IAudioChannelConfig,
    IAudioClient,
    IAudioClient2,
    IAudioClient3,
    IAudioClientDuckingControl,
    IAudioClock,
    IAudioClock2,
    IAudioClockAdjustment,
    IAudioEffectsChangedNotificationClient,
    IAudioEffectsManager,
    IAudioFormatEnumerator,
    IAudioInputSelector,
    IAudioLoudness,
    IAudioMute,
    IAudioOutputSelector,
    IAudioPeakMeter,
    IAudioRenderClient,
    IAudioSessionControl,
    IAudioSessionControl2,
    IAudioSessionEnumerator,
    IAudioSessionEvents,
    IAudioSessionManager,
    IAudioSessionManager2,
    IAudioSessionNotification,
    IAudioStateMonitor,
    IAudioStreamVolume,
    IAudioSystemEffectsPropertyChangeNotificationClient,
    IAudioSystemEffectsPropertyStore,
    IAudioViewManagerService,
    IAudioVolumeDuckNotification,
    IChannelAudioVolume,
    IConnector,
    IControlChangeNotify,
    IControlInterface,
    IDeviceSpecificProperty,
    IDeviceTopology,
    IMMDevice,
    IMMDeviceActivator,
    IMMDeviceCollection,
    IMMDeviceEnumerator,
    IMMEndpoint,
    IMMNotificationClient,
    IMessageFilter,
    IPart,
    IPartsList,
    IPerChannelDbLevel,
    ISimpleAudioVolume,
    ISpatialAudioClient,
    ISpatialAudioClient2,
    ISpatialAudioMetadataClient,
    ISpatialAudioMetadataCopier,
    ISpatialAudioMetadataItems,
    ISpatialAudioMetadataItemsBuffer,
    ISpatialAudioMetadataReader,
    ISpatialAudioMetadataWriter,
    ISpatialAudioObject,
    ISpatialAudioObjectBase,
    ISpatialAudioObjectForHrtf,
    ISpatialAudioObjectForMetadataCommands,
    ISpatialAudioObjectForMetadataItems,
    ISpatialAudioObjectRenderStream,
    ISpatialAudioObjectRenderStreamBase,
    ISpatialAudioObjectRenderStreamForHrtf,
    ISpatialAudioObjectRenderStreamForMetadata,
    ISpatialAudioObjectRenderStreamNotify
)]
#[derive(Default)]
struct AudioContractMock {
    invocations: AtomicUsize,
}

impl AudioContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IAcousticEchoCancellationControl_Impl for AudioContractMock_Impl {
    fn SetEchoCancellationRenderEndpoint(&self, endpointid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActivateAudioInterfaceAsyncOperation_Impl for AudioContractMock_Impl {
    fn GetActivateResult(&self, activateresult: *mut windows_core::HRESULT, activatedinterface: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActivateAudioInterfaceCompletionHandler_Impl for AudioContractMock_Impl {
    fn ActivateCompleted(&self, activateoperation: windows_core::Ref<'_, IActivateAudioInterfaceAsyncOperation>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioAmbisonicsControl_Impl for AudioContractMock_Impl {
    fn SetData(&self, pambisonicsparams: *const AMBISONICS_PARAMS, cbambisonicsparams: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHeadTracking(&self, benableheadtracking: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHeadTracking(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetRotation(&self, x: f32, y: f32, z: f32, w: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioAutoGainControl_Impl for AudioContractMock_Impl {
    fn GetEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(&self, benable: windows_core::BOOL, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioCaptureClient_Impl for AudioContractMock_Impl {
    fn GetBuffer(&self, ppdata: *mut *mut u8, pnumframestoread: *mut u32, pdwflags: *mut u32, pu64deviceposition: *mut u64, pu64qpcposition: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseBuffer(&self, numframesread: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextPacketSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAudioChannelConfig_Impl for AudioContractMock_Impl {
    fn SetChannelConfig(&self, dwconfig: u32, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChannelConfig(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAudioClient_Impl for AudioContractMock_Impl {
    fn Initialize(&self, sharemode: AUDCLNT_SHAREMODE, streamflags: u32, hnsbufferduration: i64, hnsperiodicity: i64, pformat: *const WAVEFORMATEX, audiosessionguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBufferSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStreamLatency(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn GetCurrentPadding(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsFormatSupported(&self, sharemode: AUDCLNT_SHAREMODE, pformat: *const WAVEFORMATEX, ppclosestmatch: *mut *mut WAVEFORMATEX) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetMixFormat(&self) -> windows_core::Result<*mut WAVEFORMATEX> {
        self.not_implemented()
    }
    fn GetDevicePeriod(&self, phnsdefaultdeviceperiod: *mut i64, phnsminimumdeviceperiod: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventHandle(&self, eventhandle: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetService(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioClient2_Impl for AudioContractMock_Impl {
    fn IsOffloadCapable(&self, category: AUDIO_STREAM_CATEGORY) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetClientProperties(&self, pproperties: *const AudioClientProperties) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBufferSizeLimits(&self, pformat: *const WAVEFORMATEX, beventdriven: windows_core::BOOL, phnsminbufferduration: *mut i64, phnsmaxbufferduration: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioClient3_Impl for AudioContractMock_Impl {
    fn GetSharedModeEnginePeriod(&self, pformat: *const WAVEFORMATEX, pdefaultperiodinframes: *mut u32, pfundamentalperiodinframes: *mut u32, pminperiodinframes: *mut u32, pmaxperiodinframes: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentSharedModeEnginePeriod(&self, ppformat: *mut *mut WAVEFORMATEX, pcurrentperiodinframes: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeSharedAudioStream(&self, streamflags: u32, periodinframes: u32, pformat: *const WAVEFORMATEX, audiosessionguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioClientDuckingControl_Impl for AudioContractMock_Impl {
    fn SetDuckingOptionsForCurrentStream(&self, options: AUDIO_DUCKING_OPTIONS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioClock_Impl for AudioContractMock_Impl {
    fn GetFrequency(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetPosition(&self, pu64position: *mut u64, pu64qpcposition: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCharacteristics(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAudioClock2_Impl for AudioContractMock_Impl {
    fn GetDevicePosition(&self, deviceposition: *mut u64, qpcposition: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioClockAdjustment_Impl for AudioContractMock_Impl {
    fn SetSampleRate(&self, flsamplerate: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioEffectsChangedNotificationClient_Impl for AudioContractMock_Impl {
    fn OnAudioEffectsChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioEffectsManager_Impl for AudioContractMock_Impl {
    fn RegisterAudioEffectsChangedNotificationCallback(&self, client: windows_core::Ref<'_, IAudioEffectsChangedNotificationClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterAudioEffectsChangedNotificationCallback(&self, client: windows_core::Ref<'_, IAudioEffectsChangedNotificationClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAudioEffects(&self, effects: *mut *mut AUDIO_EFFECT, numeffects: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAudioEffectState(&self, effectid: &windows_core::GUID, state: AUDIO_EFFECT_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioFormatEnumerator_Impl for AudioContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFormat(&self, index: u32) -> windows_core::Result<*mut WAVEFORMATEX> {
        self.not_implemented()
    }
}

impl IAudioInputSelector_Impl for AudioContractMock_Impl {
    fn GetSelection(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSelection(&self, nidselect: u32, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioLoudness_Impl for AudioContractMock_Impl {
    fn GetEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(&self, benable: windows_core::BOOL, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioMute_Impl for AudioContractMock_Impl {
    fn SetMute(&self, bmuted: windows_core::BOOL, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMute(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IAudioOutputSelector_Impl for AudioContractMock_Impl {
    fn GetSelection(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSelection(&self, nidselect: u32, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioPeakMeter_Impl for AudioContractMock_Impl {
    fn GetChannelCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLevel(&self, nchannel: u32) -> windows_core::Result<f32> {
        self.not_implemented()
    }
}

impl IAudioRenderClient_Impl for AudioContractMock_Impl {
    fn GetBuffer(&self, numframesrequested: u32) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn ReleaseBuffer(&self, numframeswritten: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioSessionControl_Impl for AudioContractMock_Impl {
    fn GetState(&self) -> windows_core::Result<AudioSessionState> {
        self.not_implemented()
    }
    fn GetDisplayName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, value: &windows_core::PCWSTR, eventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIconPath(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetIconPath(&self, value: &windows_core::PCWSTR, eventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGroupingParam(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetGroupingParam(&self, r#override: *const windows_core::GUID, eventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterAudioSessionNotification(&self, newnotifications: windows_core::Ref<'_, IAudioSessionEvents>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterAudioSessionNotification(&self, newnotifications: windows_core::Ref<'_, IAudioSessionEvents>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioSessionControl2_Impl for AudioContractMock_Impl {
    fn GetSessionIdentifier(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetSessionInstanceIdentifier(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetProcessId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsSystemSoundsSession(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetDuckingPreference(&self, optout: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioSessionEnumerator_Impl for AudioContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetSession(&self, sessioncount: i32) -> windows_core::Result<IAudioSessionControl> {
        self.not_implemented()
    }
}

impl IAudioSessionEvents_Impl for AudioContractMock_Impl {
    fn OnDisplayNameChanged(&self, newdisplayname: &windows_core::PCWSTR, eventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnIconPathChanged(&self, newiconpath: &windows_core::PCWSTR, eventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSimpleVolumeChanged(&self, newvolume: f32, newmute: windows_core::BOOL, eventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnChannelVolumeChanged(&self, channelcount: u32, newchannelvolumearray: *const f32, changedchannel: u32, eventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnGroupingParamChanged(&self, newgroupingparam: *const windows_core::GUID, eventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStateChanged(&self, newstate: AudioSessionState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSessionDisconnected(&self, disconnectreason: AudioSessionDisconnectReason) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioSessionManager_Impl for AudioContractMock_Impl {
    fn GetAudioSessionControl(&self, audiosessionguid: *const windows_core::GUID, streamflags: u32) -> windows_core::Result<IAudioSessionControl> {
        self.not_implemented()
    }
    fn GetSimpleAudioVolume(&self, audiosessionguid: *const windows_core::GUID, streamflags: u32) -> windows_core::Result<ISimpleAudioVolume> {
        self.not_implemented()
    }
}

impl IAudioSessionManager2_Impl for AudioContractMock_Impl {
    fn GetSessionEnumerator(&self) -> windows_core::Result<IAudioSessionEnumerator> {
        self.not_implemented()
    }
    fn RegisterSessionNotification(&self, sessionnotification: windows_core::Ref<'_, IAudioSessionNotification>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterSessionNotification(&self, sessionnotification: windows_core::Ref<'_, IAudioSessionNotification>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterDuckNotification(&self, sessionid: &windows_core::PCWSTR, ducknotification: windows_core::Ref<'_, IAudioVolumeDuckNotification>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterDuckNotification(&self, ducknotification: windows_core::Ref<'_, IAudioVolumeDuckNotification>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioSessionNotification_Impl for AudioContractMock_Impl {
    fn OnSessionCreated(&self, newsession: windows_core::Ref<'_, IAudioSessionControl>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioStateMonitor_Impl for AudioContractMock_Impl {
    fn RegisterCallback(&self, callback: PAudioStateMonitorCallback, context: *const core::ffi::c_void) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn UnregisterCallback(&self, registration: i64) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn GetSoundLevel(&self) -> AudioStateMonitorSoundLevel {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IAudioStreamVolume_Impl for AudioContractMock_Impl {
    fn GetChannelCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetChannelVolume(&self, dwindex: u32, flevel: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChannelVolume(&self, dwindex: u32) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetAllVolumes(&self, dwcount: u32, pfvolumes: *const f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllVolumes(&self, dwcount: u32, pfvolumes: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioSystemEffectsPropertyChangeNotificationClient_Impl for AudioContractMock_Impl {
    fn OnPropertyChanged(&self, r#type: AUDIO_SYSTEMEFFECTS_PROPERTYSTORE_TYPE, key: &windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioSystemEffectsPropertyStore_Impl for AudioContractMock_Impl {
    fn OpenDefaultPropertyStore(&self, stgmaccess: u32) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore> {
        self.not_implemented()
    }
    fn OpenUserPropertyStore(&self, stgmaccess: u32) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore> {
        self.not_implemented()
    }
    fn OpenVolatilePropertyStore(&self, stgmaccess: u32) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore> {
        self.not_implemented()
    }
    fn ResetUserPropertyStore(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetVolatilePropertyStore(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterPropertyChangeNotification(&self, callback: windows_core::Ref<'_, IAudioSystemEffectsPropertyChangeNotificationClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterPropertyChangeNotification(&self, callback: windows_core::Ref<'_, IAudioSystemEffectsPropertyChangeNotificationClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioViewManagerService_Impl for AudioContractMock_Impl {
    fn SetAudioStreamWindow(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioVolumeDuckNotification_Impl for AudioContractMock_Impl {
    fn OnVolumeDuckNotification(&self, sessionid: &windows_core::PCWSTR, countcommunicationsessions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnVolumeUnduckNotification(&self, sessionid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IChannelAudioVolume_Impl for AudioContractMock_Impl {
    fn GetChannelCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetChannelVolume(&self, dwindex: u32, flevel: f32, eventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChannelVolume(&self, dwindex: u32) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetAllVolumes(&self, dwcount: u32, pfvolumes: *const f32, eventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllVolumes(&self, dwcount: u32, pfvolumes: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConnector_Impl for AudioContractMock_Impl {
    fn GetType(&self) -> windows_core::Result<ConnectorType> {
        self.not_implemented()
    }
    fn GetDataFlow(&self) -> windows_core::Result<DataFlow> {
        self.not_implemented()
    }
    fn ConnectTo(&self, pconnectto: windows_core::Ref<'_, IConnector>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsConnected(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetConnectedTo(&self) -> windows_core::Result<IConnector> {
        self.not_implemented()
    }
    fn GetConnectorIdConnectedTo(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetDeviceIdConnectedTo(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IControlChangeNotify_Impl for AudioContractMock_Impl {
    fn OnNotify(&self, dwsenderprocessid: u32, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IControlInterface_Impl for AudioContractMock_Impl {
    fn GetName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetIID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IDeviceSpecificProperty_Impl for AudioContractMock_Impl {
    fn GetType(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetValue(&self, pvvalue: *mut core::ffi::c_void, pcbvalue: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValue(&self, pvvalue: *const core::ffi::c_void, cbvalue: u32, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Get4BRange(&self, plmin: *mut i32, plmax: *mut i32, plstepping: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDeviceTopology_Impl for AudioContractMock_Impl {
    fn GetConnectorCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetConnector(&self, nindex: u32) -> windows_core::Result<IConnector> {
        self.not_implemented()
    }
    fn GetSubunitCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSubunit(&self, nindex: u32) -> windows_core::Result<ISubunit> {
        self.not_implemented()
    }
    fn GetPartById(&self, nid: u32) -> windows_core::Result<IPart> {
        self.not_implemented()
    }
    fn GetDeviceId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetSignalPath(&self, pipartfrom: windows_core::Ref<'_, IPart>, pipartto: windows_core::Ref<'_, IPart>, brejectmixedpaths: windows_core::BOOL) -> windows_core::Result<IPartsList> {
        self.not_implemented()
    }
}

impl IMMDevice_Impl for AudioContractMock_Impl {
    fn Activate(&self, iid: *const windows_core::GUID, dwclsctx: windows::Win32::System::Com::CLSCTX, pactivationparams: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, ppinterface: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenPropertyStore(&self, stgmaccess: windows::Win32::System::Com::STGM) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore> {
        self.not_implemented()
    }
    fn GetId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetState(&self) -> windows_core::Result<DEVICE_STATE> {
        self.not_implemented()
    }
}

impl IMMDeviceActivator_Impl for AudioContractMock_Impl {
    fn Activate(&self, iid: *const windows_core::GUID, pdevice: windows_core::Ref<'_, IMMDevice>, pactivationparams: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, ppinterface: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMMDeviceCollection_Impl for AudioContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Item(&self, ndevice: u32) -> windows_core::Result<IMMDevice> {
        self.not_implemented()
    }
}

impl IMMDeviceEnumerator_Impl for AudioContractMock_Impl {
    fn EnumAudioEndpoints(&self, dataflow: EDataFlow, dwstatemask: DEVICE_STATE) -> windows_core::Result<IMMDeviceCollection> {
        self.not_implemented()
    }
    fn GetDefaultAudioEndpoint(&self, dataflow: EDataFlow, role: ERole) -> windows_core::Result<IMMDevice> {
        self.not_implemented()
    }
    fn GetDevice(&self, pwstrid: &windows_core::PCWSTR) -> windows_core::Result<IMMDevice> {
        self.not_implemented()
    }
    fn RegisterEndpointNotificationCallback(&self, pclient: windows_core::Ref<'_, IMMNotificationClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterEndpointNotificationCallback(&self, pclient: windows_core::Ref<'_, IMMNotificationClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMMEndpoint_Impl for AudioContractMock_Impl {
    fn GetDataFlow(&self) -> windows_core::Result<EDataFlow> {
        self.not_implemented()
    }
}

impl IMMNotificationClient_Impl for AudioContractMock_Impl {
    fn OnDeviceStateChanged(&self, pwstrdeviceid: &windows_core::PCWSTR, dwnewstate: DEVICE_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDeviceAdded(&self, pwstrdeviceid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDeviceRemoved(&self, pwstrdeviceid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, role: ERole, pwstrdefaultdeviceid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPropertyValueChanged(&self, pwstrdeviceid: &windows_core::PCWSTR, key: &windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMessageFilter_Impl for AudioContractMock_Impl {
    fn HandleInComingCall(&self, dwcalltype: u32, htaskcaller: windows::Win32::Media::HTASK, dwtickcount: u32, lpinterfaceinfo: *const windows::Win32::System::Com::INTERFACEINFO) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn RetryRejectedCall(&self, htaskcallee: windows::Win32::Media::HTASK, dwtickcount: u32, dwrejecttype: u32) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn MessagePending(&self, htaskcallee: windows::Win32::Media::HTASK, dwtickcount: u32, dwpendingtype: u32) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IPart_Impl for AudioContractMock_Impl {
    fn GetName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetLocalId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetGlobalId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetPartType(&self) -> windows_core::Result<PartType> {
        self.not_implemented()
    }
    fn GetSubType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetControlInterfaceCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetControlInterface(&self, nindex: u32) -> windows_core::Result<IControlInterface> {
        self.not_implemented()
    }
    fn EnumPartsIncoming(&self) -> windows_core::Result<IPartsList> {
        self.not_implemented()
    }
    fn EnumPartsOutgoing(&self) -> windows_core::Result<IPartsList> {
        self.not_implemented()
    }
    fn GetTopologyObject(&self) -> windows_core::Result<IDeviceTopology> {
        self.not_implemented()
    }
    fn Activate(&self, dwclscontext: u32, refiid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterControlChangeCallback(&self, riid: *const windows_core::GUID, pnotify: windows_core::Ref<'_, IControlChangeNotify>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterControlChangeCallback(&self, pnotify: windows_core::Ref<'_, IControlChangeNotify>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPartsList_Impl for AudioContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPart(&self, nindex: u32) -> windows_core::Result<IPart> {
        self.not_implemented()
    }
}

impl IPerChannelDbLevel_Impl for AudioContractMock_Impl {
    fn GetChannelCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLevelRange(&self, nchannel: u32, pfminleveldb: *mut f32, pfmaxleveldb: *mut f32, pfstepping: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLevel(&self, nchannel: u32) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetLevel(&self, nchannel: u32, fleveldb: f32, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLevelUniform(&self, fleveldb: f32, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLevelAllChannels(&self, alevelsdb: *const f32, cchannels: u32, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISimpleAudioVolume_Impl for AudioContractMock_Impl {
    fn SetMasterVolume(&self, flevel: f32, eventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMasterVolume(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetMute(&self, bmute: windows_core::BOOL, eventcontext: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMute(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ISpatialAudioClient_Impl for AudioContractMock_Impl {
    fn GetStaticObjectPosition(&self, r#type: AudioObjectType, x: *mut f32, y: *mut f32, z: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNativeStaticObjectTypeMask(&self) -> windows_core::Result<AudioObjectType> {
        self.not_implemented()
    }
    fn GetMaxDynamicObjectCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSupportedAudioObjectFormatEnumerator(&self) -> windows_core::Result<IAudioFormatEnumerator> {
        self.not_implemented()
    }
    fn GetMaxFrameCount(&self, objectformat: *const WAVEFORMATEX) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsAudioObjectFormatSupported(&self, objectformat: *const WAVEFORMATEX) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSpatialAudioStreamAvailable(&self, streamuuid: *const windows_core::GUID, auxiliaryinfo: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivateSpatialAudioStream(&self, activationparams: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, riid: *const windows_core::GUID, stream: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpatialAudioClient2_Impl for AudioContractMock_Impl {
    fn IsOffloadCapable(&self, category: AUDIO_STREAM_CATEGORY) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetMaxFrameCountForCategory(&self, category: AUDIO_STREAM_CATEGORY, offloadenabled: windows_core::BOOL, objectformat: *const WAVEFORMATEX) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ISpatialAudioMetadataClient_Impl for AudioContractMock_Impl {
    fn ActivateSpatialAudioMetadataItems(&self, maxitemcount: u16, framecount: u16, metadataitemsbuffer: windows_core::OutRef<'_, ISpatialAudioMetadataItemsBuffer>, metadataitems: windows_core::OutRef<'_, ISpatialAudioMetadataItems>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpatialAudioMetadataItemsBufferLength(&self, maxitemcount: u16) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ActivateSpatialAudioMetadataWriter(&self, overflowmode: SpatialAudioMetadataWriterOverflowMode) -> windows_core::Result<ISpatialAudioMetadataWriter> {
        self.not_implemented()
    }
    fn ActivateSpatialAudioMetadataCopier(&self) -> windows_core::Result<ISpatialAudioMetadataCopier> {
        self.not_implemented()
    }
    fn ActivateSpatialAudioMetadataReader(&self) -> windows_core::Result<ISpatialAudioMetadataReader> {
        self.not_implemented()
    }
}

impl ISpatialAudioMetadataCopier_Impl for AudioContractMock_Impl {
    fn Open(&self, metadataitems: windows_core::Ref<'_, ISpatialAudioMetadataItems>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyMetadataForFrames(&self, copyframecount: u16, copymode: SpatialAudioMetadataCopyMode, dstmetadataitems: windows_core::Ref<'_, ISpatialAudioMetadataItems>) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpatialAudioMetadataItems_Impl for AudioContractMock_Impl {
    fn GetFrameCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetItemCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetMaxItemCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetMaxValueBufferLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetInfo(&self) -> windows_core::Result<SpatialAudioMetadataItemsInfo> {
        self.not_implemented()
    }
}

impl ISpatialAudioMetadataItemsBuffer_Impl for AudioContractMock_Impl {
    fn AttachToBuffer(&self, buffer: *mut u8, bufferlength: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachToPopulatedBuffer(&self, buffer: *mut u8, bufferlength: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachBuffer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpatialAudioMetadataReader_Impl for AudioContractMock_Impl {
    fn Open(&self, metadataitems: windows_core::Ref<'_, ISpatialAudioMetadataItems>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadNextItem(&self, commandcount: *mut u8, frameoffset: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadNextItemCommand(&self, commandid: *mut u8, valuebuffer: *mut core::ffi::c_void, maxvaluebufferlength: u32, valuebufferlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpatialAudioMetadataWriter_Impl for AudioContractMock_Impl {
    fn Open(&self, metadataitems: windows_core::Ref<'_, ISpatialAudioMetadataItems>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteNextItem(&self, frameoffset: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteNextItemCommand(&self, commandid: u8, valuebuffer: *const core::ffi::c_void, valuebufferlength: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpatialAudioObject_Impl for AudioContractMock_Impl {
    fn SetPosition(&self, x: f32, y: f32, z: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVolume(&self, volume: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpatialAudioObjectBase_Impl for AudioContractMock_Impl {
    fn GetBuffer(&self, buffer: *mut *mut u8, bufferlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEndOfStream(&self, framecount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsActive(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetAudioObjectType(&self) -> windows_core::Result<AudioObjectType> {
        self.not_implemented()
    }
}

impl ISpatialAudioObjectForHrtf_Impl for AudioContractMock_Impl {
    fn SetPosition(&self, x: f32, y: f32, z: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGain(&self, gain: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOrientation(&self, orientation: *const *const f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnvironment(&self, environment: SpatialAudioHrtfEnvironmentType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDistanceDecay(&self, distancedecay: *const SpatialAudioHrtfDistanceDecay) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDirectivity(&self, directivity: *const SpatialAudioHrtfDirectivityUnion) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpatialAudioObjectForMetadataCommands_Impl for AudioContractMock_Impl {
    fn WriteNextMetadataCommand(&self, commandid: u8, valuebuffer: *const core::ffi::c_void, valuebufferlength: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpatialAudioObjectForMetadataItems_Impl for AudioContractMock_Impl {
    fn GetSpatialAudioMetadataItems(&self) -> windows_core::Result<ISpatialAudioMetadataItems> {
        self.not_implemented()
    }
}

impl ISpatialAudioObjectRenderStream_Impl for AudioContractMock_Impl {
    fn ActivateSpatialAudioObject(&self, r#type: AudioObjectType) -> windows_core::Result<ISpatialAudioObject> {
        self.not_implemented()
    }
}

impl ISpatialAudioObjectRenderStreamBase_Impl for AudioContractMock_Impl {
    fn GetAvailableDynamicObjectCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetService(&self, riid: *const windows_core::GUID, service: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginUpdatingAudioObjects(&self, availabledynamicobjectcount: *mut u32, framecountperbuffer: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndUpdatingAudioObjects(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpatialAudioObjectRenderStreamForHrtf_Impl for AudioContractMock_Impl {
    fn ActivateSpatialAudioObjectForHrtf(&self, r#type: AudioObjectType) -> windows_core::Result<ISpatialAudioObjectForHrtf> {
        self.not_implemented()
    }
}

impl ISpatialAudioObjectRenderStreamForMetadata_Impl for AudioContractMock_Impl {
    fn ActivateSpatialAudioObjectForMetadataCommands(&self, r#type: AudioObjectType) -> windows_core::Result<ISpatialAudioObjectForMetadataCommands> {
        self.not_implemented()
    }
    fn ActivateSpatialAudioObjectForMetadataItems(&self, r#type: AudioObjectType) -> windows_core::Result<ISpatialAudioObjectForMetadataItems> {
        self.not_implemented()
    }
}

impl ISpatialAudioObjectRenderStreamNotify_Impl for AudioContractMock_Impl {
    fn OnAvailableDynamicObjectCountChange(&self, sender: windows_core::Ref<'_, ISpatialAudioObjectRenderStreamBase>, hnscompliancedeadlinetime: i64, availabledynamicobjectcountchange: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn audio_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(AudioContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAcousticEchoCancellationControl>();
            let _ = (interface.vtable().SetEchoCancellationRenderEndpoint)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActivateAudioInterfaceAsyncOperation>();
            let _ = (interface.vtable().GetActivateResult)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IActivateAudioInterfaceCompletionHandler>();
            let _ = (interface.vtable().ActivateCompleted)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioAmbisonicsControl>();
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHeadTracking)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHeadTracking)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRotation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioAutoGainControl>();
            let _ = (interface.vtable().GetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioCaptureClient>();
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextPacketSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioChannelConfig>();
            let _ = (interface.vtable().SetChannelConfig)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChannelConfig)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioClient>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBufferSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamLatency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentPadding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsFormatSupported)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMixFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDevicePeriod)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().SetEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetService)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioClient2>();
            let _ = (interface.vtable().IsOffloadCapable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetClientProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBufferSizeLimits)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioClient3>();
            let _ = (interface.vtable().GetSharedModeEnginePeriod)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentSharedModeEnginePeriod)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeSharedAudioStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioClientDuckingControl>();
            let _ = (interface.vtable().SetDuckingOptionsForCurrentStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioClock>();
            let _ = (interface.vtable().GetFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCharacteristics)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioClock2>();
            let _ = (interface.vtable().GetDevicePosition)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioClockAdjustment>();
            let _ = (interface.vtable().SetSampleRate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioEffectsChangedNotificationClient>();
            let _ = (interface.vtable().OnAudioEffectsChanged)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAudioEffectsManager>();
            let _ = (interface.vtable().RegisterAudioEffectsChangedNotificationCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterAudioEffectsChangedNotificationCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAudioEffects)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAudioEffectState)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioFormatEnumerator>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormat)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioInputSelector>();
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelection)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioLoudness>();
            let _ = (interface.vtable().GetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioMute>();
            let _ = (interface.vtable().SetMute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMute)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioOutputSelector>();
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelection)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioPeakMeter>();
            let _ = (interface.vtable().GetChannelCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLevel)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioRenderClient>();
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseBuffer)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSessionControl>();
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIconPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIconPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGroupingParam)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGroupingParam)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterAudioSessionNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterAudioSessionNotification)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSessionControl2>();
            let _ = (interface.vtable().GetSessionIdentifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSessionInstanceIdentifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSystemSoundsSession)(interface.as_raw());
            let _ = (interface.vtable().SetDuckingPreference)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSessionEnumerator>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSession)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSessionEvents>();
            let _ = (interface.vtable().OnDisplayNameChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnIconPathChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnSimpleVolumeChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnChannelVolumeChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnGroupingParamChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnStateChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnSessionDisconnected)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSessionManager>();
            let _ = (interface.vtable().GetAudioSessionControl)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSimpleAudioVolume)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSessionManager2>();
            let _ = (interface.vtable().GetSessionEnumerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterSessionNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterSessionNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterDuckNotification)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterDuckNotification)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSessionNotification>();
            let _ = (interface.vtable().OnSessionCreated)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioStateMonitor>();
            let _ = (interface.vtable().RegisterCallback)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSoundLevel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAudioStreamVolume>();
            let _ = (interface.vtable().GetChannelCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChannelVolume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChannelVolume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAllVolumes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllVolumes)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSystemEffectsPropertyChangeNotificationClient>();
            let _ = (interface.vtable().OnPropertyChanged)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSystemEffectsPropertyStore>();
            let _ = (interface.vtable().OpenDefaultPropertyStore)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenUserPropertyStore)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenVolatilePropertyStore)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetUserPropertyStore)(interface.as_raw());
            let _ = (interface.vtable().ResetVolatilePropertyStore)(interface.as_raw());
            let _ = (interface.vtable().RegisterPropertyChangeNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterPropertyChangeNotification)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioViewManagerService>();
            let _ = (interface.vtable().SetAudioStreamWindow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioVolumeDuckNotification>();
            let _ = (interface.vtable().OnVolumeDuckNotification)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnVolumeUnduckNotification)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IChannelAudioVolume>();
            let _ = (interface.vtable().GetChannelCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChannelVolume)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChannelVolume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAllVolumes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllVolumes)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IConnector>();
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataFlow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
            let _ = (interface.vtable().IsConnected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectedTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectorIdConnectedTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceIdConnectedTo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IControlChangeNotify>();
            let _ = (interface.vtable().OnNotify)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IControlInterface>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDeviceSpecificProperty>();
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Get4BRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDeviceTopology>();
            let _ = (interface.vtable().GetConnectorCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnector)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSubunitCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubunit)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPartById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignalPath)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMMDevice>();
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenPropertyStore)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMMDeviceActivator>();
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMMDeviceCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMMDeviceEnumerator>();
            let _ = (interface.vtable().EnumAudioEndpoints)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultAudioEndpoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterEndpointNotificationCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterEndpointNotificationCallback)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMMEndpoint>();
            let _ = (interface.vtable().GetDataFlow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMMNotificationClient>();
            let _ = (interface.vtable().OnDeviceStateChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDeviceAdded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDeviceRemoved)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDefaultDeviceChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnPropertyValueChanged)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMessageFilter>();
            let _ = (interface.vtable().HandleInComingCall)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RetryRejectedCall)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MessagePending)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPart>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocalId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGlobalId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPartType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetControlInterfaceCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetControlInterface)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumPartsIncoming)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumPartsOutgoing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTopologyObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterControlChangeCallback)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterControlChangeCallback)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPartsList>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPart)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPerChannelDbLevel>();
            let _ = (interface.vtable().GetChannelCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLevelRange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetLevel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetLevelUniform)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetLevelAllChannels)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISimpleAudioVolume>();
            let _ = (interface.vtable().SetMasterVolume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMasterVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMute)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioClient>();
            let _ = (interface.vtable().GetStaticObjectPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNativeStaticObjectTypeMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxDynamicObjectCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedAudioObjectFormatEnumerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxFrameCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsAudioObjectFormatSupported)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSpatialAudioStreamAvailable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ActivateSpatialAudioStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioClient2>();
            let _ = (interface.vtable().IsOffloadCapable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMaxFrameCountForCategory)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioMetadataClient>();
            let _ = (interface.vtable().ActivateSpatialAudioMetadataItems)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpatialAudioMetadataItemsBufferLength)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ActivateSpatialAudioMetadataWriter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ActivateSpatialAudioMetadataCopier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActivateSpatialAudioMetadataReader)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioMetadataCopier>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyMetadataForFrames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpatialAudioMetadataItems>();
            let _ = (interface.vtable().GetFrameCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxValueBufferLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioMetadataItemsBuffer>();
            let _ = (interface.vtable().AttachToBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachToPopulatedBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DetachBuffer)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpatialAudioMetadataReader>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadNextItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadNextItemCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpatialAudioMetadataWriter>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteNextItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteNextItemCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpatialAudioObject>();
            let _ = (interface.vtable().SetPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVolume)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioObjectBase>();
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEndOfStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAudioObjectType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioObjectForHrtf>();
            let _ = (interface.vtable().SetPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOrientation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnvironment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDistanceDecay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDirectivity)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioObjectForMetadataCommands>();
            let _ = (interface.vtable().WriteNextMetadataCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioObjectForMetadataItems>();
            let _ = (interface.vtable().GetSpatialAudioMetadataItems)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioObjectRenderStream>();
            let _ = (interface.vtable().ActivateSpatialAudioObject)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioObjectRenderStreamBase>();
            let _ = (interface.vtable().GetAvailableDynamicObjectCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetService)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().BeginUpdatingAudioObjects)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndUpdatingAudioObjects)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpatialAudioObjectRenderStreamForHrtf>();
            let _ = (interface.vtable().ActivateSpatialAudioObjectForHrtf)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioObjectRenderStreamForMetadata>();
            let _ = (interface.vtable().ActivateSpatialAudioObjectForMetadataCommands)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ActivateSpatialAudioObjectForMetadataItems)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpatialAudioObjectRenderStreamNotify>();
            let _ = (interface.vtable().OnAvailableDynamicObjectCountChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        240,
        "every cataloged Windows.Win32.Media.Audio COM method and required base vtable slot was dispatched"
    );
}
