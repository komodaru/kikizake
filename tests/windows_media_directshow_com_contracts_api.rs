#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Media::DirectShow::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Com::StructuredStorage::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IAMAnalogVideoDecoder,
    IAMAnalogVideoEncoder,
    IAMAsyncReaderTimestampScaling,
    IAMAudioInputMixer,
    IAMAudioRendererStats,
    IAMBufferNegotiation,
    IAMCameraControl,
    IAMCertifiedOutputProtection,
    IAMChannelInfo,
    IDispatch,
    IAMClockAdjust,
    IAMClockSlave,
    IAMCollection,
    IAMCopyCaptureFileProgress,
    IAMCrossbar,
    IAMDecoderCaps,
    IAMDevMemoryAllocator,
    IAMDevMemoryControl,
    IAMDeviceRemoval,
    IAMDirectSound,
    IAMDroppedFrames,
    IAMExtDevice,
    IAMExtTransport,
    IAMExtendedErrorInfo,
    IAMExtendedSeeking,
    IAMFilterGraphCallback,
    IAMFilterMiscFlags,
    IAMGraphBuilderCallback,
    IAMGraphStreams,
    IAMLatency,
    IAMLine21Decoder,
    IAMMediaContent,
    IAMMediaContent2,
    IAMMediaStream,
    IMediaStream,
    IAMMediaTypeSample,
    IStreamSample,
    IAMMediaTypeStream,
    IAMMultiMediaStream,
    IMultiMediaStream,
    IAMNetShowConfig,
    IAMNetShowExProps,
    IAMNetShowPreroll,
    IAMNetworkStatus,
    IAMOpenProgress,
    IAMOverlayFX,
    IAMParse,
    IAMPhysicalPinInfo,
    IAMPlayList,
    IAMPlayListItem,
    IAMPluginControl,
    IAMPushSource,
    IAMRebuild,
    IAMResourceControl,
    IAMStats,
    IAMStreamConfig,
    IAMStreamControl,
    IAMStreamSelect,
    IAMTVAudio,
    IAMTVAudioNotification,
    IAMTVTuner,
    IAMTuner,
    IAMTimecodeDisplay,
    IAMTimecodeGenerator,
    IAMTimecodeReader,
    IAMTunerNotification,
    IAMVfwCaptureDialogs,
    IAMVfwCompressDialogs,
    IAMVideoAccelerator,
    IAMVideoAcceleratorNotify,
    IAMVideoCompression,
    IAMVideoControl,
    IAMVideoDecimationProperties,
    IAMVideoProcAmp,
    IAMWMBufferPass,
    IAMWMBufferPassCallback,
    IAMWstDecoder,
    IAMovieSetup,
    IAsyncReader,
    IAudioData,
    IMemoryData,
    IAudioMediaStream,
    IAudioStreamSample,
    IBDA_AUX,
    IBDA_AutoDemodulate,
    IBDA_AutoDemodulateEx,
    IBDA_ConditionalAccess,
    IBDA_ConditionalAccessEx,
    IBDA_DRIDRMService,
    IBDA_DRIWMDRMSession,
    IBDA_DRM,
    IBDA_DRMService,
    IBDA_DeviceControl,
    IBDA_DigitalDemodulator,
    IBDA_DigitalDemodulator2,
    IBDA_DigitalDemodulator3,
    IBDA_DiseqCommand,
    IBDA_EasMessage,
    IBDA_Encoder,
    IBDA_EthernetFilter,
    IBDA_EventingService,
    IBDA_FDC,
    IBDA_FrequencyFilter,
    IBDA_GuideDataDeliveryService,
    IBDA_IPSinkControl,
    IBDA_IPSinkInfo,
    IBDA_IPV4Filter,
    IBDA_IPV6Filter,
    IBDA_ISDBConditionalAccess,
    IBDA_LNBInfo,
    IBDA_MUX,
    IBDA_NameValueService,
    IBDA_NetworkProvider,
    IBDA_NullTransform,
    IBDA_PinControl,
    IBDA_SignalProperties,
    IBDA_SignalStatistics,
    IBDA_Topology,
    IBDA_TransportStreamInfo,
    IBDA_TransportStreamSelector,
    IBDA_UserActivityService,
    IBDA_VoidTransform,
    IBDA_WMDRMSession,
    IBDA_WMDRMTuner,
    IBPCSatelliteTuner,
    IBaseFilter,
    IMediaFilter,
    IPersist,
    IBaseVideoMixer,
    IBasicAudio,
    IBasicVideo,
    IBasicVideo2,
    IBroadcastEvent,
    IBroadcastEventEx,
    IBufferingTime,
    ICCSubStreamFiltering,
    ICameraControl,
    ICaptureGraphBuilder,
    ICaptureGraphBuilder2,
    IConfigAsfWriter,
    IConfigAsfWriter2,
    IConfigAviMux,
    IConfigInterleaving,
    ICreateDevEnum,
    IDDrawExclModeVideo,
    IDDrawExclModeVideoCallback,
    IDMOWrapperFilter,
    IDShowPlugin,
    IDVEnc,
    IDVRGB219,
    IDVSplitter,
    IDecimateVideoImage,
    IDeferredCommand,
    IDirectDrawMediaSample,
    IDirectDrawMediaSampleAllocator,
    IDirectDrawMediaStream,
    IDirectDrawStreamSample,
    IDirectDrawVideo,
    IDistributorNotify,
    IDrawVideoImage,
    IDvdCmd,
    IDvdControl,
    IDvdControl2,
    IDvdGraphBuilder,
    IDvdInfo,
    IDvdInfo2,
    IDvdState,
    IESEvent,
    IESEvents,
    IEncoderAPI,
    IEnumFilters,
    IEnumMediaTypes,
    IEnumPIDMap,
    IEnumPins,
    IEnumRegFilters,
    IEnumStreamIdMap,
    IFileSinkFilter,
    IFileSinkFilter2,
    IFileSourceFilter,
    IFilterChain,
    IFilterGraph,
    IFilterGraph2,
    IGraphBuilder,
    IFilterGraph3,
    IFilterInfo,
    IFilterMapper,
    IFilterMapper2,
    IFilterMapper3,
    IFrequencyMap,
    IFullScreenVideo,
    IFullScreenVideoEx,
    IGetCapabilitiesKey,
    IGraphConfig,
    IGraphConfigCallback,
    IGraphVersion,
    IIPDVDec,
    IMPEG2PIDMap,
    IMPEG2StreamIdMap,
    IMediaControl,
    IMediaEvent,
    IMediaEventEx,
    IMediaEventSink,
    IMediaParamInfo,
    IMediaParams,
    IMediaPosition,
    IMediaPropertyBag,
    IPropertyBag,
    IMediaSample,
    IMediaSample2,
    IMediaSample2Config,
    IMediaSeeking,
    IMediaStreamFilter,
    IMediaTypeInfo,
    IMemAllocator,
    IMemAllocatorCallbackTemp,
    IMemAllocatorNotifyCallbackTemp,
    IMemInputPin,
    IMixerOCX,
    IMixerOCXNotify,
    IMixerPinConfig,
    IMixerPinConfig2,
    IMpeg2Demultiplexer,
    IMpegAudioDecoder,
    IOverlay,
    IOverlayNotify,
    IOverlayNotify2,
    IPersistMediaPropertyBag,
    IPin,
    IPinConnection,
    IPinFlowControl,
    IPinInfo,
    IQualProp,
    IQualityControl,
    IQueueCommand,
    IRegFilterInfo,
    IRegisterServiceProvider,
    IResourceConsumer,
    IResourceManager,
    ISeekingPassThru,
    ISelector,
    ISpecifyParticularPages,
    IStreamBuilder,
    IVMRAspectRatioControl,
    IVMRAspectRatioControl9,
    IVMRDeinterlaceControl,
    IVMRDeinterlaceControl9,
    IVMRFilterConfig,
    IVMRFilterConfig9,
    IVMRImageCompositor,
    IVMRImageCompositor9,
    IVMRImagePresenter,
    IVMRImagePresenter9,
    IVMRImagePresenterConfig,
    IVMRImagePresenterConfig9,
    IVMRImagePresenterExclModeConfig,
    IVMRMixerBitmap,
    IVMRMixerBitmap9,
    IVMRMixerControl,
    IVMRMixerControl9,
    IVMRMonitorConfig,
    IVMRMonitorConfig9,
    IVMRSurface,
    IVMRSurface9,
    IVMRSurfaceAllocator,
    IVMRSurfaceAllocator9,
    IVMRSurfaceAllocatorEx9,
    IVMRSurfaceAllocatorNotify,
    IVMRSurfaceAllocatorNotify9,
    IVMRVideoStreamControl,
    IVMRVideoStreamControl9,
    IVMRWindowlessControl,
    IVMRWindowlessControl9,
    IVPBaseConfig,
    IVPBaseNotify,
    IVPConfig,
    IVPManager,
    IVPNotify,
    IVPNotify2,
    IVideoFrameStep,
    IVideoProcAmp,
    IVideoWindow,
    IWMCodecAMVideoAccelerator,
    IWMCodecVideoAccelerator
)]
#[derive(Default)]
struct DirectShowContractMock {
    invocations: AtomicUsize,
}

impl DirectShowContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(DirectShowContractMock_Impl);

impl IAMAnalogVideoDecoder_Impl for DirectShowContractMock_Impl {
    fn AvailableTVFormats(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTVFormat(&self, lanalogvideostandard: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TVFormat(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn HorizontalLocked(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetVCRHorizontalLocking(&self, lvcrhorizontallocking: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VCRHorizontalLocking(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberOfLines(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetOutputEnable(&self, loutputenable: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputEnable(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IAMAnalogVideoEncoder_Impl for DirectShowContractMock_Impl {
    fn AvailableTVFormats(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTVFormat(&self, lanalogvideostandard: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TVFormat(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCopyProtection(&self, lvideocopyprotection: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyProtection(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCCEnable(&self, lccenable: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CCEnable(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IAMAsyncReaderTimestampScaling_Impl for DirectShowContractMock_Impl {
    fn GetTimestampMode(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetTimestampMode(&self, fraw: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMAudioInputMixer_Impl for DirectShowContractMock_Impl {
    fn SetEnable(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetMono(&self, fmono: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Mono(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetMixLevel(&self, level: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MixLevel(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetPan(&self, pan: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pan(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetLoudness(&self, floudness: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Loudness(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetTreble(&self, treble: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Treble(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn TrebleRange(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetBass(&self, bass: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Bass(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn BassRange(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
}

impl IAMAudioRendererStats_Impl for DirectShowContractMock_Impl {
    fn GetStatParam(&self, dwparam: u32, pdwparam1: *mut u32, pdwparam2: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMBufferNegotiation_Impl for DirectShowContractMock_Impl {
    fn SuggestAllocatorProperties(&self, pprop: *const ALLOCATOR_PROPERTIES) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllocatorProperties(&self) -> windows_core::Result<ALLOCATOR_PROPERTIES> {
        self.not_implemented()
    }
}

impl IAMCameraControl_Impl for DirectShowContractMock_Impl {
    fn GetRange(&self, property: i32, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Set(&self, property: i32, lvalue: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Get(&self, property: i32, lvalue: *mut i32, flags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMCertifiedOutputProtection_Impl for DirectShowContractMock_Impl {
    fn KeyExchange(&self, prandom: *mut windows_core::GUID, varlencertgh: *mut *mut u8, pdwlengthcertgh: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionSequenceStart(&self, psig: *const AMCOPPSignature) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProtectionCommand(&self, cmd: *const AMCOPPCommand) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProtectionStatus(&self, pstatusinput: *const AMCOPPStatusInput, pstatusoutput: *mut AMCOPPStatusOutput) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMChannelInfo_Impl for DirectShowContractMock_Impl {
    fn ChannelName(&self, pbstrchannelname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChannelDescription(&self, pbstrchanneldescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChannelURL(&self, pbstrchannelurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContactAddress(&self, pbstrcontactaddress: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContactPhone(&self, pbstrcontactphone: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContactEmail(&self, pbstrcontactemail: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMClockAdjust_Impl for DirectShowContractMock_Impl {
    fn SetClockDelta(&self, rtdelta: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMClockSlave_Impl for DirectShowContractMock_Impl {
    fn SetErrorTolerance(&self, dwtolerance: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetErrorTolerance(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAMCollection_Impl for DirectShowContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, litem: i32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IAMCopyCaptureFileProgress_Impl for DirectShowContractMock_Impl {
    fn Progress(&self, iprogress: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMCrossbar_Impl for DirectShowContractMock_Impl {
    fn get_PinCounts(&self, outputpincount: *mut i32, inputpincount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanRoute(&self, outputpinindex: i32, inputpinindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Route(&self, outputpinindex: i32, inputpinindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_IsRoutedTo(&self, outputpinindex: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_CrossbarPinInfo(&self, isinputpin: windows_core::BOOL, pinindex: i32, pinindexrelated: *mut i32, physicaltype: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMDecoderCaps_Impl for DirectShowContractMock_Impl {
    fn GetDecoderCaps(&self, dwcapindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAMDevMemoryAllocator_Impl for DirectShowContractMock_Impl {
    fn GetInfo(&self, pdwcbtotalfree: *mut u32, pdwcblargestfree: *mut u32, pdwcbtotalmemory: *mut u32, pdwcbminimumchunk: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckMemory(&self, pbuffer: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Alloc(&self, ppbuffer: *mut *mut u8, pdwcbbuffer: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Free(&self, pbuffer: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDevMemoryObject(&self, ppunkinnner: windows_core::OutRef<'_, windows_core::IUnknown>, punkouter: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMDevMemoryControl_Impl for DirectShowContractMock_Impl {
    fn QueryWriteSync(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteSync(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDevId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAMDeviceRemoval_Impl for DirectShowContractMock_Impl {
    fn DeviceInfo(&self, pclsidinterfaceclass: *mut windows_core::GUID, pwszsymboliclink: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reassociate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disassociate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMDirectSound_Impl for DirectShowContractMock_Impl {
    fn GetDirectSoundInterface(&self) -> windows_core::Result<windows::Win32::Media::Audio::DirectSound::IDirectSound> {
        self.not_implemented()
    }
    fn GetPrimaryBufferInterface(&self) -> windows_core::Result<windows::Win32::Media::Audio::DirectSound::IDirectSoundBuffer> {
        self.not_implemented()
    }
    fn GetSecondaryBufferInterface(&self) -> windows_core::Result<windows::Win32::Media::Audio::DirectSound::IDirectSoundBuffer> {
        self.not_implemented()
    }
    fn ReleaseDirectSoundInterface(&self, lpds: windows_core::Ref<'_, windows::Win32::Media::Audio::DirectSound::IDirectSound>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleasePrimaryBufferInterface(&self, lpdsb: windows_core::Ref<'_, windows::Win32::Media::Audio::DirectSound::IDirectSoundBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseSecondaryBufferInterface(&self, lpdsb: windows_core::Ref<'_, windows::Win32::Media::Audio::DirectSound::IDirectSoundBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFocusWindow(&self, param0: windows::Win32::Foundation::HWND, param1: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFocusWindow(&self, param0: *mut windows::Win32::Foundation::HWND, param1: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMDroppedFrames_Impl for DirectShowContractMock_Impl {
    fn GetNumDropped(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetNumNotDropped(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetDroppedInfo(&self, lsize: i32, plarray: *mut i32, plnumcopied: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAverageFrameSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IAMExtDevice_Impl for DirectShowContractMock_Impl {
    fn GetCapability(&self, capability: i32, pvalue: *mut i32, pdblvalue: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExternalDeviceID(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn ExternalDeviceVersion(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetDevicePower(&self, powermode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DevicePower(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Calibrate(&self, hevent: usize, mode: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDevicePort(&self, deviceport: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DevicePort(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IAMExtTransport_Impl for DirectShowContractMock_Impl {
    fn GetCapability(&self, capability: i32, pvalue: *mut i32, pdblvalue: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMediaState(&self, state: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MediaState(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLocalControl(&self, state: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalControl(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetStatus(&self, statusitem: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetTransportBasicParameters(&self, param: i32, pvalue: *mut i32, ppszdata: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTransportBasicParameters(&self, param: i32, value: i32, pszdata: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransportVideoParameters(&self, param: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTransportVideoParameters(&self, param: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransportAudioParameters(&self, param: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTransportAudioParameters(&self, param: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMode(&self, mode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Mode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRate(&self, dblrate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetChase(&self, penabled: *mut i32, poffset: *mut i32, phevent: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetChase(&self, enable: i32, offset: i32, hevent: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBump(&self, pspeed: *mut i32, pduration: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBump(&self, speed: i32, duration: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AntiClogControl(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAntiClogControl(&self, enable: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEditPropertySet(&self, editid: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEditPropertySet(&self, peditid: *mut i32, state: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEditProperty(&self, editid: i32, param: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEditProperty(&self, editid: i32, param: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EditStart(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEditStart(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMExtendedErrorInfo_Impl for DirectShowContractMock_Impl {
    fn HasError(&self, phaserror: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ErrorDescription(&self, pbstrerrordescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ErrorCode(&self, perrorcode: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMExtendedSeeking_Impl for DirectShowContractMock_Impl {
    fn ExSeekCapabilities(&self, pexcapabilities: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MarkerCount(&self, pmarkercount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentMarker(&self, pcurrentmarker: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMarkerTime(&self, markernum: i32, pmarkertime: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMarkerName(&self, markernum: i32, pbstrmarkername: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPlaybackSpeed(&self, speed: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlaybackSpeed(&self, pspeed: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMFilterGraphCallback_Impl for DirectShowContractMock_Impl {
    fn UnableToRender(&self, ppin: windows_core::Ref<'_, IPin>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMFilterMiscFlags_Impl for DirectShowContractMock_Impl {
    fn GetMiscFlags(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IAMGraphBuilderCallback_Impl for DirectShowContractMock_Impl {
    fn SelectedFilter(&self, pmon: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreatedFilter(&self, pfil: windows_core::Ref<'_, IBaseFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMGraphStreams_Impl for DirectShowContractMock_Impl {
    fn FindUpstreamInterface(&self, ppin: windows_core::Ref<'_, IPin>, riid: *const windows_core::GUID, ppvinterface: *mut *mut core::ffi::c_void, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SyncUsingStreamOffset(&self, busestreamoffset: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMaxGraphLatency(&self, rtmaxgraphlatency: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMLatency_Impl for DirectShowContractMock_Impl {
    fn GetLatency(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
}

impl IAMLine21Decoder_Impl for DirectShowContractMock_Impl {
    fn GetDecoderLevel(&self, lplevel: *mut AM_LINE21_CCLEVEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentService(&self, lpservice: *mut AM_LINE21_CCSERVICE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCurrentService(&self, service: AM_LINE21_CCSERVICE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetServiceState(&self, lpstate: *mut AM_LINE21_CCSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetServiceState(&self, state: AM_LINE21_CCSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputFormat(&self, lpbmih: *mut windows::Win32::Graphics::Gdi::BITMAPINFOHEADER) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputFormat(&self, lpbmi: *mut windows::Win32::Graphics::Gdi::BITMAPINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackgroundColor(&self, pdwphyscolor: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBackgroundColor(&self, dwphyscolor: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRedrawAlways(&self, lpboption: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRedrawAlways(&self, boption: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDrawBackgroundMode(&self, lpmode: *mut AM_LINE21_DRAWBGMODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDrawBackgroundMode(&self, mode: AM_LINE21_DRAWBGMODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMMediaContent_Impl for DirectShowContractMock_Impl {
    fn AuthorName(&self, pbstrauthorname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Title(&self, pbstrtitle: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rating(&self, pbstrrating: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self, pbstrdescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Copyright(&self, pbstrcopyright: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BaseURL(&self, pbstrbaseurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogoURL(&self, pbstrlogourl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogoIconURL(&self, pbstrlogourl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WatermarkURL(&self, pbstrwatermarkurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoreInfoURL(&self, pbstrmoreinfourl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoreInfoBannerImage(&self, pbstrmoreinfobannerimage: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoreInfoBannerURL(&self, pbstrmoreinfobannerurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoreInfoText(&self, pbstrmoreinfotext: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMMediaContent2_Impl for DirectShowContractMock_Impl {
    fn get_MediaParameter(&self, entrynum: i32, bstrname: &windows_core::BSTR, pbstrvalue: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_MediaParameterName(&self, entrynum: i32, index: i32, pbstrname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlaylistCount(&self, pnumberentries: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMMediaStream_Impl for DirectShowContractMock_Impl {
    fn Initialize(&self, psourceobject: windows_core::Ref<'_, windows_core::IUnknown>, dwflags: u32, purposeid: *const windows_core::GUID, streamtype: STREAM_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetState(&self, state: FILTER_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JoinAMMultiMediaStream(&self, pammultimediastream: windows_core::Ref<'_, IAMMultiMediaStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JoinFilter(&self, pmediastreamfilter: windows_core::Ref<'_, IMediaStreamFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JoinFilterGraph(&self, pfiltergraph: windows_core::Ref<'_, IFilterGraph>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMediaStream_Impl for DirectShowContractMock_Impl {
    fn GetMultiMediaStream(&self) -> windows_core::Result<IMultiMediaStream> {
        self.not_implemented()
    }
    fn GetInformation(&self, ppurposeid: *mut windows_core::GUID, ptype: *mut STREAM_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSameFormat(&self, pstreamthathasdesiredformat: windows_core::Ref<'_, IMediaStream>, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllocateSample(&self, dwflags: u32) -> windows_core::Result<IStreamSample> {
        self.not_implemented()
    }
    fn CreateSharedSample(&self, pexistingsample: windows_core::Ref<'_, IStreamSample>, dwflags: u32) -> windows_core::Result<IStreamSample> {
        self.not_implemented()
    }
    fn SendEndOfStream(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMMediaTypeSample_Impl for DirectShowContractMock_Impl {
    fn SetPointer(&self, pbuffer: *const u8, lsize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPointer(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetSize(&self) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetTime(&self, ptimestart: *mut i64, ptimeend: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTime(&self, ptimestart: *const i64, ptimeend: *const i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSyncPoint(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSyncPoint(&self, bissyncpoint: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPreroll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPreroll(&self, bispreroll: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActualDataLength(&self) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetActualDataLength(&self, __midl__iammediatypesample0000: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMediaType(&self) -> windows_core::Result<*mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE> {
        self.not_implemented()
    }
    fn SetMediaType(&self, pmediatype: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDiscontinuity(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDiscontinuity(&self, bdiscontinuity: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMediaTime(&self, ptimestart: *mut i64, ptimeend: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMediaTime(&self, ptimestart: *const i64, ptimeend: *const i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamSample_Impl for DirectShowContractMock_Impl {
    fn GetMediaStream(&self, ppmediastream: *const Option<IMediaStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSampleTimes(&self, pstarttime: *mut i64, pendtime: *mut i64, pcurrenttime: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSampleTimes(&self, pstarttime: *const i64, pendtime: *const i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(&self, dwflags: u32, hevent: windows::Win32::Foundation::HANDLE, pfnapc: windows::Win32::Foundation::PAPCFUNC, dwapcdata: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CompletionStatus(&self, dwflags: u32, dwmilliseconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMMediaTypeStream_Impl for DirectShowContractMock_Impl {
    fn GetFormat(&self, pmediatype: *mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFormat(&self, pmediatype: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateSample(&self, lsamplesize: i32, pbbuffer: *const u8, dwflags: u32, punkouter: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<IAMMediaTypeSample> {
        self.not_implemented()
    }
    fn GetStreamAllocatorRequirements(&self) -> windows_core::Result<ALLOCATOR_PROPERTIES> {
        self.not_implemented()
    }
    fn SetStreamAllocatorRequirements(&self, pprops: *const ALLOCATOR_PROPERTIES) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMMultiMediaStream_Impl for DirectShowContractMock_Impl {
    fn Initialize(&self, streamtype: STREAM_TYPE, dwflags: &AMMSF_MMS_INIT_FLAGS, pfiltergraph: windows_core::Ref<'_, IGraphBuilder>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFilterGraph(&self) -> windows_core::Result<IGraphBuilder> {
        self.not_implemented()
    }
    fn GetFilter(&self) -> windows_core::Result<IMediaStreamFilter> {
        self.not_implemented()
    }
    fn AddMediaStream(&self, pstreamobject: windows_core::Ref<'_, windows_core::IUnknown>, purposeid: *const windows_core::GUID, dwflags: &AMMSF_MS_FLAGS) -> windows_core::Result<IMediaStream> {
        self.not_implemented()
    }
    fn OpenFile(&self, pszfilename: &windows_core::PCWSTR, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenMoniker(&self, pctx: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, pmoniker: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Render(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMultiMediaStream_Impl for DirectShowContractMock_Impl {
    fn GetInformation(&self, pdwflags: *mut MMSSF_GET_INFORMATION_FLAGS, pstreamtype: *mut STREAM_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMediaStream(&self, idpurpose: *const windows_core::GUID) -> windows_core::Result<IMediaStream> {
        self.not_implemented()
    }
    fn EnumMediaStreams(&self, index: i32) -> windows_core::Result<IMediaStream> {
        self.not_implemented()
    }
    fn GetState(&self) -> windows_core::Result<STREAM_STATE> {
        self.not_implemented()
    }
    fn SetState(&self, newstate: STREAM_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTime(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn GetDuration(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn Seek(&self, seektime: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEndOfStreamEventHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
}

impl IAMNetShowConfig_Impl for DirectShowContractMock_Impl {
    fn BufferingTime(&self, pbufferingtime: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBufferingTime(&self, bufferingtime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseFixedUDPPort(&self, pusefixedudpport: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUseFixedUDPPort(&self, usefixedudpport: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FixedUDPPort(&self, pfixedudpport: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFixedUDPPort(&self, fixedudpport: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseHTTPProxy(&self, pusehttpproxy: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUseHTTPProxy(&self, usehttpproxy: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableAutoProxy(&self, penableautoproxy: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnableAutoProxy(&self, enableautoproxy: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HTTPProxyHost(&self, pbstrhttpproxyhost: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHTTPProxyHost(&self, bstrhttpproxyhost: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HTTPProxyPort(&self, phttpproxyport: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHTTPProxyPort(&self, httpproxyport: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableMulticast(&self, penablemulticast: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnableMulticast(&self, enablemulticast: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableUDP(&self, penableudp: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnableUDP(&self, enableudp: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableTCP(&self, penabletcp: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnableTCP(&self, enabletcp: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableHTTP(&self, penablehttp: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnableHTTP(&self, enablehttp: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMNetShowExProps_Impl for DirectShowContractMock_Impl {
    fn SourceProtocol(&self, psourceprotocol: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Bandwidth(&self, pbandwidth: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ErrorCorrection(&self, pbstrerrorcorrection: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CodecCount(&self, pcodeccount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodecInstalled(&self, codecnum: i32, pcodecinstalled: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodecDescription(&self, codecnum: i32, pbstrcodecdescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodecURL(&self, codecnum: i32, pbstrcodecurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreationDate(&self, pcreationdate: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SourceLink(&self, pbstrsourcelink: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMNetShowPreroll_Impl for DirectShowContractMock_Impl {
    fn SetPreroll(&self, fpreroll: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Preroll(&self, pfpreroll: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMNetworkStatus_Impl for DirectShowContractMock_Impl {
    fn ReceivedPackets(&self, preceivedpackets: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecoveredPackets(&self, precoveredpackets: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LostPackets(&self, plostpackets: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceptionQuality(&self, preceptionquality: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BufferingCount(&self, pbufferingcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsBroadcast(&self, pisbroadcast: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BufferingProgress(&self, pbufferingprogress: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMOpenProgress_Impl for DirectShowContractMock_Impl {
    fn QueryProgress(&self, plltotal: *mut i64, pllcurrent: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbortOperation(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMOverlayFX_Impl for DirectShowContractMock_Impl {
    fn QueryOverlayFXCaps(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOverlayFX(&self, dwoverlayfx: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOverlayFX(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAMParse_Impl for DirectShowContractMock_Impl {
    fn GetParseTime(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn SetParseTime(&self, rtcurrent: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMPhysicalPinInfo_Impl for DirectShowContractMock_Impl {
    fn GetPhysicalType(&self, ptype: *mut i32, ppsztype: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMPlayList_Impl for DirectShowContractMock_Impl {
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetItemCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetItem(&self, dwitemindex: u32) -> windows_core::Result<IAMPlayListItem> {
        self.not_implemented()
    }
    fn GetNamedEvent(&self, pwszeventname: &windows_core::PCWSTR, dwitemindex: u32, ppitem: windows_core::OutRef<'_, IAMPlayListItem>, pdwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRepeatInfo(&self, pdwrepeatcount: *mut u32, pdwrepeatstart: *mut u32, pdwrepeatend: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMPlayListItem_Impl for DirectShowContractMock_Impl {
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSourceCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSourceURL(&self, dwsourceindex: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSourceStart(&self, dwsourceindex: u32) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn GetSourceDuration(&self, dwsourceindex: u32) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn GetSourceStartMarker(&self, dwsourceindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSourceEndMarker(&self, dwsourceindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSourceStartMarkerName(&self, dwsourceindex: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSourceEndMarkerName(&self, dwsourceindex: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetLinkURL(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetScanDuration(&self, dwsourceindex: u32) -> windows_core::Result<i64> {
        self.not_implemented()
    }
}

impl IAMPluginControl_Impl for DirectShowContractMock_Impl {
    fn GetPreferredClsid(&self, subtype: *const windows_core::GUID) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetPreferredClsidByIndex(&self, index: u32, subtype: *mut windows_core::GUID, clsid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPreferredClsid(&self, subtype: *const windows_core::GUID, clsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDisabled(&self, clsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisabledByIndex(&self, index: u32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetDisabled(&self, clsid: *const windows_core::GUID, disabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsLegacyDisabled(&self, dllname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMPushSource_Impl for DirectShowContractMock_Impl {
    fn GetPushSourceFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetPushSourceFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStreamOffset(&self, rtoffset: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamOffset(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn GetMaxStreamOffset(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn SetMaxStreamOffset(&self, rtmaxoffset: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMRebuild_Impl for DirectShowContractMock_Impl {
    fn RebuildNow(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMResourceControl_Impl for DirectShowContractMock_Impl {
    fn Reserve(&self, dwflags: u32, pvreserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMStats_Impl for DirectShowContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetValueByIndex(&self, lindex: i32, szname: *mut windows_core::BSTR, lcount: *mut i32, dlast: *mut f64, daverage: *mut f64, dstddev: *mut f64, dmin: *mut f64, dmax: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValueByName(&self, szname: &windows_core::BSTR, lindex: *mut i32, lcount: *mut i32, dlast: *mut f64, daverage: *mut f64, dstddev: *mut f64, dmin: *mut f64, dmax: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIndex(&self, szname: &windows_core::BSTR, lcreate: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AddValue(&self, lindex: i32, dvalue: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMStreamConfig_Impl for DirectShowContractMock_Impl {
    fn SetFormat(&self, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFormat(&self) -> windows_core::Result<*mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE> {
        self.not_implemented()
    }
    fn GetNumberOfCapabilities(&self, picount: *mut i32, pisize: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamCaps(&self, iindex: i32, ppmt: *mut *mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE, pscc: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMStreamControl_Impl for DirectShowContractMock_Impl {
    fn StartAt(&self, ptstart: *const i64, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopAt(&self, ptstop: *const i64, bsendextra: windows_core::BOOL, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInfo(&self, pinfo: *mut AM_STREAM_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMStreamSelect_Impl for DirectShowContractMock_Impl {
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Info(&self, lindex: i32, ppmt: *mut *mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE, pdwflags: *mut u32, plcid: *mut u32, pdwgroup: *mut u32, ppszname: *mut windows_core::PWSTR, ppobject: windows_core::OutRef<'_, windows_core::IUnknown>, ppunk: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enable(&self, lindex: i32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMTVAudio_Impl for DirectShowContractMock_Impl {
    fn GetHardwareSupportedTVAudioModes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetAvailableTVAudioModes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TVAudioMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTVAudioMode(&self, lmode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterNotificationCallBack(&self, pnotify: windows_core::Ref<'_, IAMTunerNotification>, levents: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnRegisterNotificationCallBack(&self, pnotify: windows_core::Ref<'_, IAMTunerNotification>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMTVAudioNotification_Impl for DirectShowContractMock_Impl {
    fn OnEvent(&self, event: AMTVAudioEventType) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMTVTuner_Impl for DirectShowContractMock_Impl {
    fn AvailableTVFormats(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TVFormat(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AutoTune(&self, lchannel: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn StoreAutoTune(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NumInputConnections(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn put_InputType(&self, lindex: i32, inputtype: TunerInputType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_InputType(&self, lindex: i32) -> windows_core::Result<TunerInputType> {
        self.not_implemented()
    }
    fn SetConnectInput(&self, lindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectInput(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn VideoFrequency(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AudioFrequency(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IAMTuner_Impl for DirectShowContractMock_Impl {
    fn put_Channel(&self, lchannel: i32, lvideosubchannel: i32, laudiosubchannel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Channel(&self, plchannel: *mut i32, plvideosubchannel: *mut i32, plaudiosubchannel: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChannelMinMax(&self, lchannelmin: *mut i32, lchannelmax: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCountryCode(&self, lcountrycode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CountryCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTuningSpace(&self, ltuningspace: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TuningSpace(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Logon(&self, hcurrentuser: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Logout(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignalPresent(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMode(&self, lmode: AMTunerModeType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Mode(&self) -> windows_core::Result<AMTunerModeType> {
        self.not_implemented()
    }
    fn GetAvailableModes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RegisterNotificationCallBack(&self, pnotify: windows_core::Ref<'_, IAMTunerNotification>, levents: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnRegisterNotificationCallBack(&self, pnotify: windows_core::Ref<'_, IAMTunerNotification>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMTimecodeDisplay_Impl for DirectShowContractMock_Impl {
    fn GetTCDisplayEnable(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTCDisplayEnable(&self, state: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTCDisplay(&self, param: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTCDisplay(&self, param: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMTimecodeGenerator_Impl for DirectShowContractMock_Impl {
    fn GetTCGMode(&self, param: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTCGMode(&self, param: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVITCLine(&self, line: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VITCLine(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTimecode(&self, ptimecodesample: *const windows::Win32::Media::TIMECODE_SAMPLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTimecode(&self, ptimecodesample: *mut windows::Win32::Media::TIMECODE_SAMPLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMTimecodeReader_Impl for DirectShowContractMock_Impl {
    fn GetTCRMode(&self, param: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTCRMode(&self, param: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVITCLine(&self, line: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VITCLine(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetTimecode(&self, ptimecodesample: *mut windows::Win32::Media::TIMECODE_SAMPLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMTunerNotification_Impl for DirectShowContractMock_Impl {
    fn OnEvent(&self, event: AMTunerEventType) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMVfwCaptureDialogs_Impl for DirectShowContractMock_Impl {
    fn HasDialog(&self, idialog: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowDialog(&self, idialog: i32, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendDriverMessage(&self, idialog: i32, umsg: i32, dw1: i32, dw2: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMVfwCompressDialogs_Impl for DirectShowContractMock_Impl {
    fn ShowDialog(&self, idialog: i32, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetState(&self, pstate: *mut core::ffi::c_void, pcbstate: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetState(&self, pstate: *const core::ffi::c_void, cbstate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendDriverMessage(&self, umsg: i32, dw1: i32, dw2: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMVideoAccelerator_Impl for DirectShowContractMock_Impl {
    fn GetVideoAcceleratorGUIDs(&self, pdwnumguidssupported: *mut u32, pguidssupported: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUncompFormatsSupported(&self, pguid: *const windows_core::GUID, pdwnumformatssupported: *mut u32, pformatssupported: *mut windows::Win32::Graphics::DirectDraw::DDPIXELFORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInternalMemInfo(&self, pguid: *const windows_core::GUID, pamvauncompdatainfo: *const AMVAUncompDataInfo, pamvainternalmeminfo: *mut AMVAInternalMemInfo) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCompBufferInfo(&self, pguid: *const windows_core::GUID, pamvauncompdatainfo: *const AMVAUncompDataInfo, pdwnumtypescompbuffers: *mut u32, pamvacompbufferinfo: *mut AMVACompBufferInfo) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInternalCompBufferInfo(&self, pdwnumtypescompbuffers: *mut u32, pamvacompbufferinfo: *mut AMVACompBufferInfo) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginFrame(&self, amvabeginframeinfo: *const AMVABeginFrameInfo) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndFrame(&self, pendframeinfo: *const AMVAEndFrameInfo) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBuffer(&self, dwtypeindex: u32, dwbufferindex: u32, breadonly: windows_core::BOOL, ppbuffer: *mut *mut core::ffi::c_void, lpstride: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseBuffer(&self, dwtypeindex: u32, dwbufferindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self, dwfunction: u32, lpprivateinputdata: *const core::ffi::c_void, cbprivateinputdata: u32, lpprivateoutputdat: *const core::ffi::c_void, cbprivateoutputdata: u32, dwnumbuffers: u32, pamvabufferinfo: *const AMVABUFFERINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryRenderStatus(&self, dwtypeindex: u32, dwbufferindex: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayFrame(&self, dwfliptoindex: u32, pmediasample: windows_core::Ref<'_, IMediaSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMVideoAcceleratorNotify_Impl for DirectShowContractMock_Impl {
    fn GetUncompSurfacesInfo(&self, pguid: *const windows_core::GUID, puncompbufferinfo: *mut AMVAUncompBufferInfo) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUncompSurfacesInfo(&self, dwactualuncompsurfacesallocated: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCreateVideoAcceleratorData(&self, pguid: *const windows_core::GUID, pdwsizemiscdata: *mut u32, ppmiscdata: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMVideoCompression_Impl for DirectShowContractMock_Impl {
    fn SetKeyFrameRate(&self, keyframerate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeyFrameRate(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPFramesPerKeyFrame(&self, pframesperkeyframe: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PFramesPerKeyFrame(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetQuality(&self, quality: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Quality(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetWindowSize(&self, windowsize: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WindowSize(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetInfo(&self, pszversion: windows_core::PWSTR, pcbversion: *mut i32, pszdescription: windows_core::PWSTR, pcbdescription: *mut i32, pdefaultkeyframerate: *mut i32, pdefaultpframesperkey: *mut i32, pdefaultquality: *mut f64, pcapabilities: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OverrideKeyFrame(&self, framenumber: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OverrideFrameSize(&self, framenumber: i32, size: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMVideoControl_Impl for DirectShowContractMock_Impl {
    fn GetCaps(&self, ppin: windows_core::Ref<'_, IPin>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMode(&self, ppin: windows_core::Ref<'_, IPin>, mode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMode(&self, ppin: windows_core::Ref<'_, IPin>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetCurrentActualFrameRate(&self, ppin: windows_core::Ref<'_, IPin>) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn GetMaxAvailableFrameRate(&self, ppin: windows_core::Ref<'_, IPin>, iindex: i32, dimensions: &windows::Win32::Foundation::SIZE) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn GetFrameRateList(&self, ppin: windows_core::Ref<'_, IPin>, iindex: i32, dimensions: &windows::Win32::Foundation::SIZE, listsize: *mut i32, framerates: *mut *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMVideoDecimationProperties_Impl for DirectShowContractMock_Impl {
    fn QueryDecimationUsage(&self) -> windows_core::Result<DECIMATION_USAGE> {
        self.not_implemented()
    }
    fn SetDecimationUsage(&self, usage: DECIMATION_USAGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMVideoProcAmp_Impl for DirectShowContractMock_Impl {
    fn GetRange(&self, property: i32, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Set(&self, property: i32, lvalue: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Get(&self, property: i32, lvalue: *mut i32, flags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMWMBufferPass_Impl for DirectShowContractMock_Impl {
    fn SetNotify(&self, pcallback: windows_core::Ref<'_, IAMWMBufferPassCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMWMBufferPassCallback_Impl for DirectShowContractMock_Impl {
    fn Notify(&self, pnssbuffer3: windows_core::Ref<'_, windows::Win32::Media::WindowsMediaFormat::INSSBuffer3>, ppin: windows_core::Ref<'_, IPin>, prtstart: *const i64, prtend: *const i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMWstDecoder_Impl for DirectShowContractMock_Impl {
    fn GetDecoderLevel(&self, lplevel: *mut AM_WST_LEVEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentService(&self, lpservice: *mut AM_WST_SERVICE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetServiceState(&self, lpstate: *mut AM_WST_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetServiceState(&self, state: AM_WST_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputFormat(&self, lpbmih: *mut windows::Win32::Graphics::Gdi::BITMAPINFOHEADER) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputFormat(&self, lpbmi: *mut windows::Win32::Graphics::Gdi::BITMAPINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackgroundColor(&self, pdwphyscolor: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBackgroundColor(&self, dwphyscolor: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRedrawAlways(&self, lpboption: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRedrawAlways(&self, boption: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDrawBackgroundMode(&self, lpmode: *mut AM_WST_DRAWBGMODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDrawBackgroundMode(&self, mode: AM_WST_DRAWBGMODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAnswerMode(&self, banswer: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAnswerMode(&self, pbanswer: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHoldPage(&self, bholdpage: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHoldPage(&self, pbholdpage: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentPage(&self, pwstpage: *mut AM_WST_PAGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCurrentPage(&self, wstpage: &AM_WST_PAGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAMovieSetup_Impl for DirectShowContractMock_Impl {
    fn Register(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unregister(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAsyncReader_Impl for DirectShowContractMock_Impl {
    fn RequestAllocator(&self, ppreferred: windows_core::Ref<'_, IMemAllocator>, pprops: *const ALLOCATOR_PROPERTIES) -> windows_core::Result<IMemAllocator> {
        self.not_implemented()
    }
    fn Request(&self, psample: windows_core::Ref<'_, IMediaSample>, dwuser: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForNext(&self, dwtimeout: u32, ppsample: windows_core::OutRef<'_, IMediaSample>, pdwuser: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SyncReadAligned(&self, psample: windows_core::Ref<'_, IMediaSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SyncRead(&self, llposition: i64, llength: i32, pbuffer: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Length(&self, ptotal: *mut i64, pavailable: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginFlush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndFlush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioData_Impl for DirectShowContractMock_Impl {
    fn GetFormat(&self, pwaveformatcurrent: *mut windows::Win32::Media::Audio::WAVEFORMATEX) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFormat(&self, lpwaveformat: *const windows::Win32::Media::Audio::WAVEFORMATEX) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMemoryData_Impl for DirectShowContractMock_Impl {
    fn SetBuffer(&self, cbsize: u32, pbdata: *const u8, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInfo(&self, pdwlength: *mut u32, ppbdata: *mut *mut u8, pcbactualdata: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetActual(&self, cbdatavalid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioMediaStream_Impl for DirectShowContractMock_Impl {
    fn GetFormat(&self, pwaveformatcurrent: *mut windows::Win32::Media::Audio::WAVEFORMATEX) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFormat(&self, lpwaveformat: *const windows::Win32::Media::Audio::WAVEFORMATEX) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateSample(&self, paudiodata: windows_core::Ref<'_, IAudioData>, dwflags: u32) -> windows_core::Result<IAudioStreamSample> {
        self.not_implemented()
    }
}

impl IAudioStreamSample_Impl for DirectShowContractMock_Impl {
    fn GetAudioData(&self) -> windows_core::Result<IAudioData> {
        self.not_implemented()
    }
}

impl IBDA_AUX_Impl for DirectShowContractMock_Impl {
    fn QueryCapabilities(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn EnumCapability(&self, dwindex: u32, dwinputid: *mut u32, pconnectortype: *mut windows_core::GUID, conntypenum: *mut u32, numvideostds: *mut u32, analogstds: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_AutoDemodulate_Impl for DirectShowContractMock_Impl {
    fn put_AutoDemodulate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_AutoDemodulateEx_Impl for DirectShowContractMock_Impl {
    fn get_SupportedDeviceNodeTypes(&self, ulcdevicenodetypesmax: u32, pulcdevicenodetypes: *mut u32, pguiddevicenodetypes: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_SupportedVideoFormats(&self, pulamtunermodetype: *mut u32, pulanalogvideostandard: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AuxInputCount(&self, pulcompositecount: *mut u32, pulsvideocount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_ConditionalAccess_Impl for DirectShowContractMock_Impl {
    fn get_SmartCardStatus(&self, pcardstatus: *mut SmartCardStatusType, pcardassociation: *mut SmartCardAssociationType, pbstrcarderror: *mut windows_core::BSTR, pfooblocked: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_SmartCardInfo(&self, pbstrcardname: *mut windows_core::BSTR, pbstrcardmanufacturer: *mut windows_core::BSTR, pfdaylightsavings: *mut windows::Win32::Foundation::VARIANT_BOOL, pbyratingregion: *mut u8, pltimezoneoffsetminutes: *mut i32, pbstrlanguage: *mut windows_core::BSTR, pealocationcode: *mut EALocationCodeType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_SmartCardApplications(&self, pulcapplications: *mut u32, ulcapplicationsmax: u32, rgapplications: *mut SmartCardApplication) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Entitlement(&self, usvirtualchannel: u16) -> windows_core::Result<EntitlementType> {
        self.not_implemented()
    }
    fn TuneByChannel(&self, usvirtualchannel: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProgram(&self, usprogramnumber: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddProgram(&self, usprogramnumber: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProgram(&self, usprogramnumber: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleUI(&self, bydialognumber: u8) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn InformUIClosed(&self, bydialognumber: u8, closereason: UICloseReasonType) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_ConditionalAccessEx_Impl for DirectShowContractMock_Impl {
    fn CheckEntitlementToken(&self, uldialogrequest: u32, bstrlanguage: &windows_core::BSTR, requesttype: BDA_CONDITIONALACCESS_REQUESTTYPE, ulcbentitlementtokenlen: u32, pbentitlementtoken: *const u8) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCaptureToken(&self, ulcbcapturetokenlen: u32, pbcapturetoken: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenBroadcastMmi(&self, uldialogrequest: u32, bstrlanguage: &windows_core::BSTR, eventid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseMmiDialog(&self, uldialogrequest: u32, bstrlanguage: &windows_core::BSTR, uldialognumber: u32, reasoncode: BDA_CONDITIONALACCESS_MMICLOSEREASON) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CreateDialogRequestNumber(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IBDA_DRIDRMService_Impl for DirectShowContractMock_Impl {
    fn SetDRM(&self, bstrnewdrm: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDRMStatus(&self, pbstrdrmuuidlist: *mut windows_core::BSTR, drmuuid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPairingStatus(&self, penumpairingstatus: *mut BDA_DrmPairingError) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_DRIWMDRMSession_Impl for DirectShowContractMock_Impl {
    fn AcknowledgeLicense(&self, hrlicenseack: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessLicenseChallenge(&self, dwcblicensemessage: u32, pblicensemessage: *const u8, pdwcblicenseresponse: *mut u32, ppblicenseresponse: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessRegistrationChallenge(&self, dwcbregistrationmessage: u32, pbregistrationmessage: *const u8, pdwcbregistrationresponse: *mut u32, ppbregistrationresponse: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRevInfo(&self, dwrevinfolen: u32, pbrevinfo: *const u8, pdwresponse: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCrl(&self, dwcrllen: u32, pbcrllen: *const u8, pdwresponse: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHMSAssociationData(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastCardeaError(&self, pdwerror: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_DRM_Impl for DirectShowContractMock_Impl {
    fn GetDRMPairingStatus(&self, pdwstatus: *mut u32, pherror: *mut windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PerformDRMPairing(&self, fsync: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_DRMService_Impl for DirectShowContractMock_Impl {
    fn SetDRM(&self, puuidnewdrm: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDRMStatus(&self, pbstrdrmuuidlist: *mut windows_core::BSTR, drmuuid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_DeviceControl_Impl for DirectShowContractMock_Impl {
    fn StartChanges(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckChanges(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitChanges(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChangeState(&self, pstate: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_DigitalDemodulator_Impl for DirectShowContractMock_Impl {
    fn SetModulationType(&self, pmodulationtype: *const ModulationType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModulationType(&self, pmodulationtype: *mut ModulationType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInnerFECMethod(&self, pfecmethod: *const FECMethod) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InnerFECMethod(&self, pfecmethod: *mut FECMethod) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInnerFECRate(&self, pfecrate: *const BinaryConvolutionCodeRate) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InnerFECRate(&self, pfecrate: *mut BinaryConvolutionCodeRate) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOuterFECMethod(&self, pfecmethod: *const FECMethod) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OuterFECMethod(&self, pfecmethod: *mut FECMethod) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOuterFECRate(&self, pfecrate: *const BinaryConvolutionCodeRate) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OuterFECRate(&self, pfecrate: *mut BinaryConvolutionCodeRate) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolRate(&self, psymbolrate: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SymbolRate(&self, psymbolrate: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpectralInversion(&self, pspectralinversion: *const SpectralInversion) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SpectralInversion(&self, pspectralinversion: *mut SpectralInversion) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_DigitalDemodulator2_Impl for DirectShowContractMock_Impl {
    fn SetGuardInterval(&self, pguardinterval: *const GuardInterval) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GuardInterval(&self, pguardinterval: *mut GuardInterval) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTransmissionMode(&self, ptransmissionmode: *const TransmissionMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransmissionMode(&self, ptransmissionmode: *mut TransmissionMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRollOff(&self, prolloff: *const RollOff) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RollOff(&self, prolloff: *mut RollOff) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPilot(&self, ppilot: *const Pilot) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pilot(&self, ppilot: *mut Pilot) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_DigitalDemodulator3_Impl for DirectShowContractMock_Impl {
    fn SetSignalTimeouts(&self, psignaltimeouts: *const BDA_SIGNAL_TIMEOUTS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignalTimeouts(&self, psignaltimeouts: *mut BDA_SIGNAL_TIMEOUTS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPLPNumber(&self, pplpnumber: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PLPNumber(&self, pplpnumber: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_DiseqCommand_Impl for DirectShowContractMock_Impl {
    fn SetEnableDiseqCommands(&self, benable: bool) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDiseqLNBSource(&self, ullnbsource: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDiseqUseToneBurst(&self, busetoneburst: bool) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDiseqRepeats(&self, ulrepeats: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_DiseqSendCommand(&self, ulrequestid: u32, ulcbcommandlen: u32, pbcommand: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_DiseqResponse(&self, ulrequestid: u32, pulcbresponselen: *mut u32, pbresponse: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_EasMessage_Impl for DirectShowContractMock_Impl {
    fn get_EasMessage(&self, uleventid: u32, ppeasobject: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_Encoder_Impl for DirectShowContractMock_Impl {
    fn QueryCapabilities(&self, numaudiofmts: *mut u32, numvideofmts: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumAudioCapability(&self, fmtindex: u32, methodid: *mut u32, algorithmtype: *mut u32, samplingrate: *mut u32, bitdepth: *mut u32, numchannels: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumVideoCapability(&self, fmtindex: u32, methodid: *mut u32, algorithmtype: *mut u32, verticalsize: *mut u32, horizontalsize: *mut u32, aspectratio: *mut u32, frameratecode: *mut u32, progressivesequence: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetParameters(&self, audiobitratemode: u32, audiobitrate: u32, audiomethodid: u32, audioprogram: u32, videobitratemode: u32, videobitrate: u32, videomethodid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetState(&self, audiobitratemax: *mut u32, audiobitratemin: *mut u32, audiobitratemode: *mut u32, audiobitratestepping: *mut u32, audiobitrate: *mut u32, audiomethodid: *mut u32, availableaudioprograms: *mut u32, audioprogram: *mut u32, videobitratemax: *mut u32, videobitratemin: *mut u32, videobitratemode: *mut u32, videobitrate: *mut u32, videobitratestepping: *mut u32, videomethodid: *mut u32, signalsourceid: *mut u32, signalformat: *mut u64, signallock: *mut windows_core::BOOL, signallevel: *mut i32, signaltonoiseratio: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_EthernetFilter_Impl for DirectShowContractMock_Impl {
    fn GetMulticastListSize(&self, pulcbaddresses: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutMulticastList(&self, ulcbaddresses: u32, paddresslist: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMulticastList(&self, pulcbaddresses: *mut u32, paddresslist: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutMulticastMode(&self, ulmodemask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMulticastMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IBDA_EventingService_Impl for DirectShowContractMock_Impl {
    fn CompleteEvent(&self, uleventid: u32, uleventresult: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_FDC_Impl for DirectShowContractMock_Impl {
    fn GetStatus(&self, currentbitrate: *mut u32, carrierlock: *mut windows_core::BOOL, currentfrequency: *mut u32, currentspectruminversion: *mut windows_core::BOOL, currentpidlist: *mut windows_core::BSTR, currenttidlist: *mut windows_core::BSTR, overflow: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestTables(&self, tableids: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPid(&self, pidstoadd: &windows_core::BSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RemovePid(&self, pidstoremove: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTid(&self, tidstoadd: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RemoveTid(&self, tidstoremove: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTableSection(&self, pid: *mut u32, maxbuffersize: u32, actualsize: *mut u32, secbuffer: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_FrequencyFilter_Impl for DirectShowContractMock_Impl {
    fn SetAutotune(&self, ultransponder: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Autotune(&self, pultransponder: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFrequency(&self, ulfrequency: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Frequency(&self, pulfrequency: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPolarity(&self, polarity: Polarisation) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Polarity(&self, ppolarity: *mut Polarisation) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRange(&self, ulrange: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Range(&self, pulrange: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBandwidth(&self, ulbandwidth: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Bandwidth(&self, pulbandwidth: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFrequencyMultiplier(&self, ulmultiplier: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FrequencyMultiplier(&self, pulmultiplier: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_GuideDataDeliveryService_Impl for DirectShowContractMock_Impl {
    fn GetGuideDataType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetGuideData(&self, pulcbbufferlen: *mut u32, pbbuffer: *mut u8, pulguidedatapercentageprogress: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestGuideDataUpdate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTuneXmlFromServiceIdx(&self, ul64serviceidx: u64) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetServices(&self, pulcbbufferlen: *mut u32, pbbuffer: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetServiceInfoFromTuneXml(&self, bstrtunexml: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IBDA_IPSinkControl_Impl for DirectShowContractMock_Impl {
    fn GetMulticastList(&self, pulcbsize: *mut u32, pbbuffer: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAdapterIPAddress(&self, pulcbsize: *mut u32, pbbuffer: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_IPSinkInfo_Impl for DirectShowContractMock_Impl {
    fn get_MulticastList(&self, pulcbaddresses: *mut u32, ppbaddresslist: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdapterIPAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AdapterDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IBDA_IPV4Filter_Impl for DirectShowContractMock_Impl {
    fn GetMulticastListSize(&self, pulcbaddresses: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutMulticastList(&self, ulcbaddresses: u32, paddresslist: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMulticastList(&self, pulcbaddresses: *mut u32, paddresslist: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutMulticastMode(&self, ulmodemask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMulticastMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IBDA_IPV6Filter_Impl for DirectShowContractMock_Impl {
    fn GetMulticastListSize(&self, pulcbaddresses: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutMulticastList(&self, ulcbaddresses: u32, paddresslist: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMulticastList(&self, pulcbaddresses: *mut u32, paddresslist: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutMulticastMode(&self, ulmodemask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMulticastMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IBDA_ISDBConditionalAccess_Impl for DirectShowContractMock_Impl {
    fn SetIsdbCasRequest(&self, ulrequestid: u32, ulcbrequestbufferlen: u32, pbrequestbuffer: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_LNBInfo_Impl for DirectShowContractMock_Impl {
    fn SetLocalOscilatorFrequencyLowBand(&self, ulloflow: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalOscilatorFrequencyLowBand(&self, pulloflow: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLocalOscilatorFrequencyHighBand(&self, ullofhigh: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalOscilatorFrequencyHighBand(&self, pullofhigh: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHighLowSwitchFrequency(&self, ulswitchfrequency: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HighLowSwitchFrequency(&self, pulswitchfrequency: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_MUX_Impl for DirectShowContractMock_Impl {
    fn SetPidList(&self, ulpidlistcount: u32, pbpidlistbuffer: *const BDA_MUX_PIDLISTITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPidList(&self, pulpidlistcount: *mut u32, pbpidlistbuffer: *mut BDA_MUX_PIDLISTITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_NameValueService_Impl for DirectShowContractMock_Impl {
    fn GetValueNameByIndex(&self, ulindex: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetValue(&self, bstrname: &windows_core::BSTR, bstrlanguage: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetValue(&self, uldialogrequest: u32, bstrlanguage: &windows_core::BSTR, bstrname: &windows_core::BSTR, bstrvalue: &windows_core::BSTR, ulreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_NetworkProvider_Impl for DirectShowContractMock_Impl {
    fn PutSignalSource(&self, ulsignalsource: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSignalSource(&self, pulsignalsource: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNetworkType(&self, pguidnetworktype: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutTuningSpace(&self, guidtuningspace: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTuningSpace(&self, pguidtuingspace: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterDeviceFilter(&self, punkfiltercontrol: windows_core::Ref<'_, windows_core::IUnknown>, ppvregisitrationcontext: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnRegisterDeviceFilter(&self, pvregistrationcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_NullTransform_Impl for DirectShowContractMock_Impl {
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_PinControl_Impl for DirectShowContractMock_Impl {
    fn GetPinID(&self, pulpinid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPinType(&self, pulpintype: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegistrationContext(&self, pulregistrationctx: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_SignalProperties_Impl for DirectShowContractMock_Impl {
    fn PutNetworkType(&self, guidnetworktype: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNetworkType(&self, pguidnetworktype: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutSignalSource(&self, ulsignalsource: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSignalSource(&self, pulsignalsource: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutTuningSpace(&self, guidtuningspace: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTuningSpace(&self, pguidtuingspace: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_SignalStatistics_Impl for DirectShowContractMock_Impl {
    fn SetSignalStrength(&self, ldbstrength: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignalStrength(&self, pldbstrength: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSignalQuality(&self, lpercentquality: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignalQuality(&self, plpercentquality: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSignalPresent(&self, fpresent: bool) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignalPresent(&self, pfpresent: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSignalLocked(&self, flocked: bool) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignalLocked(&self, pflocked: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSampleTime(&self, lmssampletime: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SampleTime(&self, plmssampletime: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_Topology_Impl for DirectShowContractMock_Impl {
    fn GetNodeTypes(&self, pulcnodetypes: *mut u32, ulcnodetypesmax: u32, rgulnodetypes: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNodeDescriptors(&self, ulcnodedescriptors: *mut u32, ulcnodedescriptorsmax: u32, rgnodedescriptors: *mut BDANODE_DESCRIPTOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNodeInterfaces(&self, ulnodetype: u32, pulcinterfaces: *mut u32, ulcinterfacesmax: u32, rgguidinterfaces: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPinTypes(&self, pulcpintypes: *mut u32, ulcpintypesmax: u32, rgulpintypes: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTemplateConnections(&self, pulcconnections: *mut u32, ulcconnectionsmax: u32, rgconnections: *mut BDA_TEMPLATE_CONNECTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreatePin(&self, ulpintype: u32, pulpinid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePin(&self, ulpinid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMediaType(&self, ulpinid: u32, pmediatype: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMedium(&self, ulpinid: u32, pmedium: *const REGPINMEDIUM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateTopology(&self, ulinputpinid: u32, uloutputpinid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetControlNode(&self, ulinputpinid: u32, uloutputpinid: u32, ulnodetype: u32, ppcontrolnode: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_TransportStreamInfo_Impl for DirectShowContractMock_Impl {
    fn PatTableTickCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IBDA_TransportStreamSelector_Impl for DirectShowContractMock_Impl {
    fn SetTSID(&self, ustsid: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTSInformation(&self, pultsinformationbufferlen: *mut u32, pbtsinformationbuffer: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_UserActivityService_Impl for DirectShowContractMock_Impl {
    fn SetCurrentTunerUseReason(&self, dwusereason: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUserActivityInterval(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn UserActivityDetected(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_VoidTransform_Impl for DirectShowContractMock_Impl {
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_WMDRMSession_Impl for DirectShowContractMock_Impl {
    fn GetStatus(&self, maxcapturetoken: *mut u32, maxstreamingpid: *mut u32, maxlicense: *mut u32, minsecuritylevel: *mut u32, revinfosequencenumber: *mut u32, revinfoissuedtime: *mut u64, revinfottl: *mut u32, revlistversion: *mut u32, ulstate: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRevInfo(&self, ulrevinfolen: u32, pbrevinfo: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCrl(&self, ulcrllen: u32, pbcrllen: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransactMessage(&self, ulcbrequest: u32, pbrequest: *const u8, pulcbresponse: *mut u32, pbresponse: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLicense(&self, uuidkey: *const windows_core::GUID, pulpackagelen: *mut u32, pbpackage: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReissueLicense(&self, uuidkey: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenewLicense(&self, ulinxmrlicenselen: u32, pbinxmrlicense: *const u8, ulentitlementtokenlen: u32, pbentitlementtoken: *const u8, puldescramblestatus: *mut u32, puloutxmrlicenselen: *mut u32, pboutxmrlicense: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeyInfo(&self, pulkeyinfolen: *mut u32, pbkeyinfo: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBDA_WMDRMTuner_Impl for DirectShowContractMock_Impl {
    fn PurchaseEntitlement(&self, uldialogrequest: u32, bstrlanguage: &windows_core::BSTR, ulpurchasetokenlen: u32, pbpurchasetoken: *const u8, puldescramblestatus: *mut u32, pulcapturetokenlen: *mut u32, pbcapturetoken: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelCaptureToken(&self, ulcapturetokenlen: u32, pbcapturetoken: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPidProtection(&self, ulpid: u32, uuidkey: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPidProtection(&self, pulpid: u32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetSyncValue(&self, ulsyncvalue: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStartCodeProfile(&self, pulstartcodeprofilelen: *mut u32, pbstartcodeprofile: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBPCSatelliteTuner_Impl for DirectShowContractMock_Impl {
    fn get_DefaultSubChannelTypes(&self, pldefaultvideotype: *mut i32, pldefaultaudiotype: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_DefaultSubChannelTypes(&self, ldefaultvideotype: i32, ldefaultaudiotype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTapingPermitted(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBaseFilter_Impl for DirectShowContractMock_Impl {
    fn EnumPins(&self) -> windows_core::Result<IEnumPins> {
        self.not_implemented()
    }
    fn FindPin(&self, id: &windows_core::PCWSTR) -> windows_core::Result<IPin> {
        self.not_implemented()
    }
    fn QueryFilterInfo(&self, pinfo: *mut FILTER_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JoinFilterGraph(&self, pgraph: windows_core::Ref<'_, IFilterGraph>, pname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryVendorInfo(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IMediaFilter_Impl for DirectShowContractMock_Impl {
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Run(&self, tstart: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetState(&self, dwmillisecstimeout: u32) -> windows_core::Result<FILTER_STATE> {
        self.not_implemented()
    }
    fn SetSyncSource(&self, pclock: windows_core::Ref<'_, windows::Win32::Media::IReferenceClock>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSyncSource(&self) -> windows_core::Result<windows::Win32::Media::IReferenceClock> {
        self.not_implemented()
    }
}

impl IPersist_Impl for DirectShowContractMock_Impl {
    fn GetClassID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IBaseVideoMixer_Impl for DirectShowContractMock_Impl {
    fn SetLeadPin(&self, ipin: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLeadPin(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetInputPinCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsUsingClock(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetUsingClock(&self, bvalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClockPeriod(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetClockPeriod(&self, bvalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBasicAudio_Impl for DirectShowContractMock_Impl {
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

impl IBasicVideo_Impl for DirectShowContractMock_Impl {
    fn AvgTimePerFrame(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn BitRate(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn BitErrorRate(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn VideoWidth(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn VideoHeight(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSourceLeft(&self, sourceleft: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SourceLeft(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSourceWidth(&self, sourcewidth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SourceWidth(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSourceTop(&self, sourcetop: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SourceTop(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSourceHeight(&self, sourceheight: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SourceHeight(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDestinationLeft(&self, destinationleft: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestinationLeft(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDestinationWidth(&self, destinationwidth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestinationWidth(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDestinationTop(&self, destinationtop: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestinationTop(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDestinationHeight(&self, destinationheight: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestinationHeight(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSourcePosition(&self, left: i32, top: i32, width: i32, height: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePosition(&self, pleft: *mut i32, ptop: *mut i32, pwidth: *mut i32, pheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultSourcePosition(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDestinationPosition(&self, left: i32, top: i32, width: i32, height: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDestinationPosition(&self, pleft: *mut i32, ptop: *mut i32, pwidth: *mut i32, pheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultDestinationPosition(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoSize(&self, pwidth: *mut i32, pheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoPaletteEntries(&self, startindex: i32, entries: i32, pretrieved: *mut i32, ppalette: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentImage(&self, pbuffersize: *mut i32, pdibimage: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsUsingDefaultSource(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsUsingDefaultDestination(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBasicVideo2_Impl for DirectShowContractMock_Impl {
    fn GetPreferredAspectRatio(&self, plaspectx: *mut i32, plaspecty: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBroadcastEvent_Impl for DirectShowContractMock_Impl {
    fn Fire(&self, eventid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBroadcastEventEx_Impl for DirectShowContractMock_Impl {
    fn FireEx(&self, eventid: &windows_core::GUID, param1: u32, param2: u32, param3: u32, param4: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBufferingTime_Impl for DirectShowContractMock_Impl {
    fn GetBufferingTime(&self, pdwmilliseconds: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBufferingTime(&self, dwmilliseconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICCSubStreamFiltering_Impl for DirectShowContractMock_Impl {
    fn SubstreamTypes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSubstreamTypes(&self, types: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICameraControl_Impl for DirectShowContractMock_Impl {
    fn get_Exposure(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Exposure(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Exposure(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Focus(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Focus(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Focus(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Iris(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Iris(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Iris(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Zoom(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Zoom(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Zoom(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_FocalLengths(&self, plocularfocallength: *mut i32, plobjectivefocallengthmin: *mut i32, plobjectivefocallengthmax: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Pan(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Pan(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Pan(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Tilt(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Tilt(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Tilt(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_PanTilt(&self, ppanvalue: *mut i32, ptiltvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_PanTilt(&self, panvalue: i32, tiltvalue: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Roll(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Roll(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Roll(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ExposureRelative(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_ExposureRelative(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_ExposureRelative(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_FocusRelative(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_FocusRelative(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_FocusRelative(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_IrisRelative(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_IrisRelative(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_IrisRelative(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ZoomRelative(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_ZoomRelative(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_ZoomRelative(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_PanRelative(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_PanRelative(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_TiltRelative(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_TiltRelative(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_TiltRelative(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_PanTiltRelative(&self, ppanvalue: *mut i32, ptiltvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_PanTiltRelative(&self, panvalue: i32, tiltvalue: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_PanRelative(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_RollRelative(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_RollRelative(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_RollRelative(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ScanMode(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_ScanMode(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_PrivacyMode(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_PrivacyMode(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICaptureGraphBuilder_Impl for DirectShowContractMock_Impl {
    fn SetFiltergraph(&self, pfg: windows_core::Ref<'_, IGraphBuilder>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFiltergraph(&self) -> windows_core::Result<IGraphBuilder> {
        self.not_implemented()
    }
    fn SetOutputFileName(&self, ptype: *const windows_core::GUID, lpstrfile: &windows_core::PCWSTR, ppf: windows_core::OutRef<'_, IBaseFilter>, ppsink: windows_core::OutRef<'_, IFileSinkFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindInterface(&self, pcategory: *const windows_core::GUID, pf: windows_core::Ref<'_, IBaseFilter>, riid: *const windows_core::GUID, ppint: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenderStream(&self, pcategory: *const windows_core::GUID, psource: windows_core::Ref<'_, windows_core::IUnknown>, pfcompressor: windows_core::Ref<'_, IBaseFilter>, pfrenderer: windows_core::Ref<'_, IBaseFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlStream(&self, pcategory: *const windows_core::GUID, pfilter: windows_core::Ref<'_, IBaseFilter>, pstart: *const i64, pstop: *const i64, wstartcookie: u16, wstopcookie: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllocCapFile(&self, lpstr: &windows_core::PCWSTR, dwlsize: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyCaptureFile(&self, lpwstrold: &windows_core::PCWSTR, lpwstrnew: &windows_core::PCWSTR, fallowescabort: i32, pcallback: windows_core::Ref<'_, IAMCopyCaptureFileProgress>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICaptureGraphBuilder2_Impl for DirectShowContractMock_Impl {
    fn SetFiltergraph(&self, pfg: windows_core::Ref<'_, IGraphBuilder>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFiltergraph(&self) -> windows_core::Result<IGraphBuilder> {
        self.not_implemented()
    }
    fn SetOutputFileName(&self, ptype: *const windows_core::GUID, lpstrfile: &windows_core::PCWSTR, ppf: windows_core::OutRef<'_, IBaseFilter>, ppsink: windows_core::OutRef<'_, IFileSinkFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindInterface(&self, pcategory: *const windows_core::GUID, ptype: *const windows_core::GUID, pf: windows_core::Ref<'_, IBaseFilter>, riid: *const windows_core::GUID, ppint: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenderStream(&self, pcategory: *const windows_core::GUID, ptype: *const windows_core::GUID, psource: windows_core::Ref<'_, windows_core::IUnknown>, pfcompressor: windows_core::Ref<'_, IBaseFilter>, pfrenderer: windows_core::Ref<'_, IBaseFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlStream(&self, pcategory: *const windows_core::GUID, ptype: *const windows_core::GUID, pfilter: windows_core::Ref<'_, IBaseFilter>, pstart: *const i64, pstop: *const i64, wstartcookie: u16, wstopcookie: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllocCapFile(&self, lpstr: &windows_core::PCWSTR, dwlsize: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyCaptureFile(&self, lpwstrold: &windows_core::PCWSTR, lpwstrnew: &windows_core::PCWSTR, fallowescabort: i32, pcallback: windows_core::Ref<'_, IAMCopyCaptureFileProgress>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindPin(&self, psource: windows_core::Ref<'_, windows_core::IUnknown>, pindir: PIN_DIRECTION, pcategory: *const windows_core::GUID, ptype: *const windows_core::GUID, funconnected: windows_core::BOOL, num: i32) -> windows_core::Result<IPin> {
        self.not_implemented()
    }
}

impl IConfigAsfWriter_Impl for DirectShowContractMock_Impl {
    fn ConfigureFilterUsingProfileId(&self, dwprofileid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProfileId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ConfigureFilterUsingProfileGuid(&self, guidprofile: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProfileGuid(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn ConfigureFilterUsingProfile(&self, pprofile: windows_core::Ref<'_, windows::Win32::Media::WindowsMediaFormat::IWMProfile>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProfile(&self) -> windows_core::Result<windows::Win32::Media::WindowsMediaFormat::IWMProfile> {
        self.not_implemented()
    }
    fn SetIndexMode(&self, bindexfile: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIndexMode(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IConfigAsfWriter2_Impl for DirectShowContractMock_Impl {
    fn StreamNumFromPin(&self, ppin: windows_core::Ref<'_, IPin>) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn SetParam(&self, dwparam: u32, dwparam1: u32, dwparam2: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParam(&self, dwparam: u32, pdwparam1: *mut u32, pdwparam2: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetMultiPassState(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConfigAviMux_Impl for DirectShowContractMock_Impl {
    fn SetMasterStream(&self, istream: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMasterStream(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetOutputCompatibilityIndex(&self, foldindex: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCompatibilityIndex(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IConfigInterleaving_Impl for DirectShowContractMock_Impl {
    fn SetMode(&self, mode: InterleavingMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Mode(&self) -> windows_core::Result<InterleavingMode> {
        self.not_implemented()
    }
    fn put_Interleaving(&self, prtinterleave: *const i64, prtpreroll: *const i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Interleaving(&self, prtinterleave: *mut i64, prtpreroll: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICreateDevEnum_Impl for DirectShowContractMock_Impl {
    fn CreateClassEnumerator(&self, clsiddeviceclass: *const windows_core::GUID, ppenummoniker: windows_core::OutRef<'_, windows::Win32::System::Com::IEnumMoniker>, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDDrawExclModeVideo_Impl for DirectShowContractMock_Impl {
    fn SetDDrawObject(&self, pddrawobject: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDraw>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDDrawObject(&self, ppddrawobject: windows_core::OutRef<'_, windows::Win32::Graphics::DirectDraw::IDirectDraw>, pbusingexternal: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDDrawSurface(&self, pddrawsurface: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawSurface>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDDrawSurface(&self, ppddrawsurface: windows_core::OutRef<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawSurface>, pbusingexternal: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDrawParameters(&self, prcsource: *const windows::Win32::Foundation::RECT, prctarget: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNativeVideoProps(&self, pdwvideowidth: *mut u32, pdwvideoheight: *mut u32, pdwpictaspectratiox: *mut u32, pdwpictaspectratioy: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCallbackInterface(&self, pcallback: windows_core::Ref<'_, IDDrawExclModeVideoCallback>, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDDrawExclModeVideoCallback_Impl for DirectShowContractMock_Impl {
    fn OnUpdateOverlay(&self, bbefore: windows_core::BOOL, dwflags: u32, boldvisible: windows_core::BOOL, prcoldsrc: *const windows::Win32::Foundation::RECT, prcolddest: *const windows::Win32::Foundation::RECT, bnewvisible: windows_core::BOOL, prcnewsrc: *const windows::Win32::Foundation::RECT, prcnewdest: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnUpdateColorKey(&self, pkey: *const COLORKEY, dwcolor: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnUpdateSize(&self, dwwidth: u32, dwheight: u32, dwarwidth: u32, dwarheight: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDMOWrapperFilter_Impl for DirectShowContractMock_Impl {
    fn Init(&self, clsiddmo: *const windows_core::GUID, catdmo: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDShowPlugin_Impl for DirectShowContractMock_Impl {
    fn URL(&self, purl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UserAgent(&self, puseragent: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVEnc_Impl for DirectShowContractMock_Impl {
    fn get_IFormatResolution(&self, videoformat: *mut i32, dvformat: *mut i32, resolution: *mut i32, fdvinfo: u8, sdvinfo: *mut DVINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_IFormatResolution(&self, videoformat: i32, dvformat: i32, resolution: i32, fdvinfo: u8, sdvinfo: *const DVINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVRGB219_Impl for DirectShowContractMock_Impl {
    fn SetRGB219(&self, bstate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVSplitter_Impl for DirectShowContractMock_Impl {
    fn DiscardAlternateVideoFrames(&self, ndiscard: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDecimateVideoImage_Impl for DirectShowContractMock_Impl {
    fn SetDecimationImageSize(&self, lwidth: i32, lheight: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetDecimationImageSize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDeferredCommand_Impl for DirectShowContractMock_Impl {
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Confidence(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Postpone(&self, newtime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHResult(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
}

impl IDirectDrawMediaSample_Impl for DirectShowContractMock_Impl {
    fn GetSurfaceAndReleaseLock(&self, ppdirectdrawsurface: windows_core::OutRef<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawSurface>, prect: *mut windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LockMediaSamplePointer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirectDrawMediaSampleAllocator_Impl for DirectShowContractMock_Impl {
    fn GetDirectDraw(&self) -> windows_core::Result<windows::Win32::Graphics::DirectDraw::IDirectDraw> {
        self.not_implemented()
    }
}

impl IDirectDrawMediaStream_Impl for DirectShowContractMock_Impl {
    fn GetFormat(&self, pddsdcurrent: *mut windows::Win32::Graphics::DirectDraw::DDSURFACEDESC, ppdirectdrawpalette: windows_core::OutRef<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawPalette>, pddsddesired: *mut windows::Win32::Graphics::DirectDraw::DDSURFACEDESC, pdwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFormat(&self, pddsurfacedesc: *const windows::Win32::Graphics::DirectDraw::DDSURFACEDESC, pdirectdrawpalette: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawPalette>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDirectDraw(&self) -> windows_core::Result<windows::Win32::Graphics::DirectDraw::IDirectDraw> {
        self.not_implemented()
    }
    fn SetDirectDraw(&self, pdirectdraw: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDraw>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateSample(&self, psurface: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawSurface>, prect: *const windows::Win32::Foundation::RECT, dwflags: u32) -> windows_core::Result<IDirectDrawStreamSample> {
        self.not_implemented()
    }
    fn GetTimePerFrame(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
}

impl IDirectDrawStreamSample_Impl for DirectShowContractMock_Impl {
    fn GetSurface(&self, ppdirectdrawsurface: windows_core::OutRef<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawSurface>, prect: *mut windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRect(&self, prect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirectDrawVideo_Impl for DirectShowContractMock_Impl {
    fn GetSwitches(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSwitches(&self, switches: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCaps(&self, pcaps: *mut windows::Win32::Graphics::DirectDraw::DDCAPS_DX7) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEmulatedCaps(&self, pcaps: *mut windows::Win32::Graphics::DirectDraw::DDCAPS_DX7) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSurfaceDesc(&self, psurfacedesc: *mut windows::Win32::Graphics::DirectDraw::DDSURFACEDESC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFourCCCodes(&self, pcount: *mut u32, pcodes: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDirectDraw(&self, pdirectdraw: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDraw>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDirectDraw(&self) -> windows_core::Result<windows::Win32::Graphics::DirectDraw::IDirectDraw> {
        self.not_implemented()
    }
    fn GetSurfaceType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetDefault(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseScanLine(&self, usescanline: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanUseScanLine(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn UseOverlayStretch(&self, useoverlaystretch: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanUseOverlayStretch(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn UseWhenFullScreen(&self, usewhenfullscreen: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WillUseFullScreen(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IDistributorNotify_Impl for DirectShowContractMock_Impl {
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Run(&self, tstart: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSyncSource(&self, pclock: windows_core::Ref<'_, windows::Win32::Media::IReferenceClock>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyGraphChange(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDrawVideoImage_Impl for DirectShowContractMock_Impl {
    fn DrawVideoImageBegin(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DrawVideoImageEnd(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DrawVideoImageDraw(&self, hdc: windows::Win32::Graphics::Gdi::HDC, lprcsrc: *const windows::Win32::Foundation::RECT, lprcdst: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvdCmd_Impl for DirectShowContractMock_Impl {
    fn WaitForStart(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForEnd(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvdControl_Impl for DirectShowContractMock_Impl {
    fn TitlePlay(&self, ultitle: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChapterPlay(&self, ultitle: u32, ulchapter: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TimePlay(&self, ultitle: u32, bcdtime: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopForResume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GoUp(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TimeSearch(&self, bcdtime: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChapterSearch(&self, ulchapter: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrevPGSearch(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TopPGSearch(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NextPGSearch(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ForwardScan(&self, dwspeed: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackwardScan(&self, dwspeed: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MenuCall(&self, menuid: DVD_MENU_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpperButtonSelect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LowerButtonSelect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LeftButtonSelect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RightButtonSelect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ButtonActivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ButtonSelectAndActivate(&self, ulbutton: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StillOff(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PauseOn(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PauseOff(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MenuLanguageSelect(&self, language: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioStreamChange(&self, ulaudio: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SubpictureStreamChange(&self, ulsubpicture: u32, bdisplay: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AngleChange(&self, ulangle: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParentalLevelSelect(&self, ulparentallevel: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParentalCountrySelect(&self, wcountry: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KaraokeAudioPresentationModeChange(&self, ulmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VideoModePreferrence(&self, ulpreferreddisplaymode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRoot(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MouseActivate(&self, point: &windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MouseSelect(&self, point: &windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChapterPlayAutoStop(&self, ultitle: u32, ulchapter: u32, ulchapterstoplay: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvdControl2_Impl for DirectShowContractMock_Impl {
    fn PlayTitle(&self, ultitle: u32, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn PlayChapterInTitle(&self, ultitle: u32, ulchapter: u32, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn PlayAtTimeInTitle(&self, ultitle: u32, pstarttime: *const DVD_HMSF_TIMECODE, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnFromSubmenu(&self, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn PlayAtTime(&self, ptime: *const DVD_HMSF_TIMECODE, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn PlayChapter(&self, ulchapter: u32, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn PlayPrevChapter(&self, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn ReplayChapter(&self, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn PlayNextChapter(&self, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn PlayForwards(&self, dspeed: f64, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn PlayBackwards(&self, dspeed: f64, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn ShowMenu(&self, menuid: DVD_MENU_ID, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn Resume(&self, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn SelectRelativeButton(&self, buttondir: DVD_RELATIVE_BUTTON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivateButton(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectButton(&self, ulbutton: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectAndActivateButton(&self, ulbutton: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StillOff(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self, bstate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectAudioStream(&self, ulaudio: u32, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn SelectSubpictureStream(&self, ulsubpicture: u32, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn SetSubpictureState(&self, bstate: windows_core::BOOL, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn SelectAngle(&self, ulangle: u32, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn SelectParentalLevel(&self, ulparentallevel: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectParentalCountry(&self, bcountry: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectKaraokeAudioPresentationMode(&self, ulmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectVideoModePreference(&self, ulpreferreddisplaymode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDVDDirectory(&self, pszwpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivateAtPosition(&self, point: &windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectAtPosition(&self, point: &windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayChaptersAutoStop(&self, ultitle: u32, ulchapter: u32, ulchapterstoplay: u32, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn AcceptParentalLevelChange(&self, baccept: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOption(&self, flag: DVD_OPTION_FLAG, fstate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetState(&self, pstate: windows_core::Ref<'_, IDvdState>, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn PlayPeriodInTitleAutoStop(&self, ultitle: u32, pstarttime: *const DVD_HMSF_TIMECODE, pendtime: *const DVD_HMSF_TIMECODE, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn SetGPRM(&self, ulindex: u32, wvalue: u16, dwflags: u32) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn SelectDefaultMenuLanguage(&self, language: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectDefaultAudioLanguage(&self, language: u32, audioextension: DVD_AUDIO_LANG_EXT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectDefaultSubpictureLanguage(&self, language: u32, subpictureextension: DVD_SUBPICTURE_LANG_EXT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvdGraphBuilder_Impl for DirectShowContractMock_Impl {
    fn GetFiltergraph(&self) -> windows_core::Result<IGraphBuilder> {
        self.not_implemented()
    }
    fn GetDvdInterface(&self, riid: *const windows_core::GUID, ppvif: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenderDvdVideoVolume(&self, lpcwszpathname: &windows_core::PCWSTR, dwflags: u32, pstatus: *mut AM_DVD_RENDERSTATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvdInfo_Impl for DirectShowContractMock_Impl {
    fn GetCurrentDomain(&self) -> windows_core::Result<DVD_DOMAIN> {
        self.not_implemented()
    }
    fn GetCurrentLocation(&self) -> windows_core::Result<DVD_PLAYBACK_LOCATION> {
        self.not_implemented()
    }
    fn GetTotalTitleTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentButton(&self, pulbuttonsavailable: *mut u32, pulcurrentbutton: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentAngle(&self, pulanglesavailable: *mut u32, pulcurrentangle: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentAudio(&self, pulstreamsavailable: *mut u32, pulcurrentstream: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentSubpicture(&self, pulstreamsavailable: *mut u32, pulcurrentstream: *mut u32, pisdisabled: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentUOPS(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAllSPRMs(&self) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
    fn GetAllGPRMs(&self) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
    fn GetAudioLanguage(&self, ulstream: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSubpictureLanguage(&self, ulstream: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTitleAttributes(&self, ultitle: u32, patr: *mut DVD_ATR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVMGAttributes(&self, patr: *mut DVD_ATR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentVideoAttributes(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetCurrentAudioAttributes(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetCurrentSubpictureAttributes(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetCurrentVolumeInfo(&self, pulnumofvol: *mut u32, pulthisvolnum: *mut u32, pside: *mut DVD_DISC_SIDE, pulnumoftitles: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDVDTextInfo(&self, ptextmanager: *mut u8, ulbufsize: u32, pulactualsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPlayerParentalLevel(&self, pulparentallevel: *mut u32, pulcountrycode: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberOfChapters(&self, ultitle: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTitleParentalLevels(&self, ultitle: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRoot(&self, proot: windows_core::PSTR, ulbufsize: u32, pulactualsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvdInfo2_Impl for DirectShowContractMock_Impl {
    fn GetCurrentDomain(&self) -> windows_core::Result<DVD_DOMAIN> {
        self.not_implemented()
    }
    fn GetCurrentLocation(&self) -> windows_core::Result<DVD_PLAYBACK_LOCATION2> {
        self.not_implemented()
    }
    fn GetTotalTitleTime(&self, ptotaltime: *mut DVD_HMSF_TIMECODE, ultimecodeflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentButton(&self, pulbuttonsavailable: *mut u32, pulcurrentbutton: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentAngle(&self, pulanglesavailable: *mut u32, pulcurrentangle: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentAudio(&self, pulstreamsavailable: *mut u32, pulcurrentstream: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentSubpicture(&self, pulstreamsavailable: *mut u32, pulcurrentstream: *mut u32, pbisdisabled: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentUOPS(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAllSPRMs(&self) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
    fn GetAllGPRMs(&self) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
    fn GetAudioLanguage(&self, ulstream: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSubpictureLanguage(&self, ulstream: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTitleAttributes(&self, ultitle: u32, pmenu: *mut DVD_MenuAttributes, ptitle: *mut DVD_TitleAttributes) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVMGAttributes(&self, patr: *mut DVD_MenuAttributes) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentVideoAttributes(&self, patr: *mut DVD_VideoAttributes) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAudioAttributes(&self, ulstream: u32, patr: *mut DVD_AudioAttributes) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKaraokeAttributes(&self, ulstream: u32, pattributes: *mut DVD_KaraokeAttributes) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubpictureAttributes(&self, ulstream: u32) -> windows_core::Result<DVD_SubpictureAttributes> {
        self.not_implemented()
    }
    fn GetDVDVolumeInfo(&self, pulnumofvolumes: *mut u32, pulvolume: *mut u32, pside: *mut DVD_DISC_SIDE, pulnumoftitles: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDVDTextNumberOfLanguages(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDVDTextLanguageInfo(&self, ullangindex: u32, pulnumofstrings: *mut u32, plangcode: *mut u32, pbcharacterset: *mut DVD_TextCharSet) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDVDTextStringAsNative(&self, ullangindex: u32, ulstringindex: u32, pbbuffer: *mut u8, ulmaxbuffersize: u32, pulactualsize: *mut u32, ptype: *mut DVD_TextStringType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDVDTextStringAsUnicode(&self, ullangindex: u32, ulstringindex: u32, pchwbuffer: windows_core::PWSTR, ulmaxbuffersize: u32, pulactualsize: *mut u32, ptype: *mut DVD_TextStringType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPlayerParentalLevel(&self, pulparentallevel: *mut u32, pbcountrycode: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberOfChapters(&self, ultitle: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTitleParentalLevels(&self, ultitle: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDVDDirectory(&self, pszwpath: windows_core::PWSTR, ulmaxsize: u32, pulactualsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsAudioStreamEnabled(&self, ulstreamnum: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetDiscID(&self, pszwpath: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetState(&self) -> windows_core::Result<IDvdState> {
        self.not_implemented()
    }
    fn GetMenuLanguages(&self, planguages: *mut u32, ulmaxlanguages: u32, pulactuallanguages: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetButtonAtPosition(&self, point: &windows::Win32::Foundation::POINT) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCmdFromEvent(&self, lparam1: isize) -> windows_core::Result<IDvdCmd> {
        self.not_implemented()
    }
    fn GetDefaultMenuLanguage(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDefaultAudioLanguage(&self, planguage: *mut u32, paudioextension: *mut DVD_AUDIO_LANG_EXT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultSubpictureLanguage(&self, planguage: *mut u32, psubpictureextension: *mut DVD_SUBPICTURE_LANG_EXT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDecoderCaps(&self, pcaps: *mut DVD_DECODER_CAPS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetButtonRect(&self, ulbutton: u32) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn IsSubpictureStreamEnabled(&self, ulstreamnum: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IDvdState_Impl for DirectShowContractMock_Impl {
    fn GetDiscID(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetParentalLevel(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IESEvent_Impl for DirectShowContractMock_Impl {
    fn GetEventId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEventType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetCompletionStatus(&self, dwresult: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetData(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetStringData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IESEvents_Impl for DirectShowContractMock_Impl {
    fn OnESEventReceived(&self, guideventtype: &windows_core::GUID, pesevent: windows_core::Ref<'_, IESEvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEncoderAPI_Impl for DirectShowContractMock_Impl {
    fn IsSupported(&self, api: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsAvailable(&self, api: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParameterRange(&self, api: *const windows_core::GUID, valuemin: *mut windows::Win32::System::Variant::VARIANT, valuemax: *mut windows::Win32::System::Variant::VARIANT, steppingdelta: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParameterValues(&self, api: *const windows_core::GUID, values: *mut *mut windows::Win32::System::Variant::VARIANT, valuescount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultValue(&self, api: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetValue(&self, api: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(&self, api: *const windows_core::GUID, value: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumFilters_Impl for DirectShowContractMock_Impl {
    fn Next(&self, cfilters: u32, ppfilter: *mut Option<IBaseFilter>, pcfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, cfilters: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumFilters> {
        self.not_implemented()
    }
}

impl IEnumMediaTypes_Impl for DirectShowContractMock_Impl {
    fn Next(&self, cmediatypes: u32, ppmediatypes: *mut *mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE, pcfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, cmediatypes: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumMediaTypes> {
        self.not_implemented()
    }
}

impl IEnumPIDMap_Impl for DirectShowContractMock_Impl {
    fn Next(&self, crequest: u32, ppidmap: *mut PID_MAP, pcreceived: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, crecords: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumPIDMap> {
        self.not_implemented()
    }
}

impl IEnumPins_Impl for DirectShowContractMock_Impl {
    fn Next(&self, cpins: u32, pppins: *mut Option<IPin>, pcfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, cpins: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumPins> {
        self.not_implemented()
    }
}

impl IEnumRegFilters_Impl for DirectShowContractMock_Impl {
    fn Next(&self, cfilters: u32, apregfilter: *mut *mut REGFILTER, pcfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, cfilters: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumRegFilters> {
        self.not_implemented()
    }
}

impl IEnumStreamIdMap_Impl for DirectShowContractMock_Impl {
    fn Next(&self, crequest: u32, pstreamidmap: *mut STREAM_ID_MAP, pcreceived: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, crecords: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumStreamIdMap> {
        self.not_implemented()
    }
}

impl IFileSinkFilter_Impl for DirectShowContractMock_Impl {
    fn SetFileName(&self, pszfilename: &windows_core::PCWSTR, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurFile(&self, ppszfilename: *mut windows_core::PWSTR, pmt: *mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileSinkFilter2_Impl for DirectShowContractMock_Impl {
    fn SetMode(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IFileSourceFilter_Impl for DirectShowContractMock_Impl {
    fn Load(&self, pszfilename: &windows_core::PCWSTR, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurFile(&self, ppszfilename: *mut windows_core::PWSTR, pmt: *mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterChain_Impl for DirectShowContractMock_Impl {
    fn StartChain(&self, pstartfilter: windows_core::Ref<'_, IBaseFilter>, pendfilter: windows_core::Ref<'_, IBaseFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PauseChain(&self, pstartfilter: windows_core::Ref<'_, IBaseFilter>, pendfilter: windows_core::Ref<'_, IBaseFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopChain(&self, pstartfilter: windows_core::Ref<'_, IBaseFilter>, pendfilter: windows_core::Ref<'_, IBaseFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveChain(&self, pstartfilter: windows_core::Ref<'_, IBaseFilter>, pendfilter: windows_core::Ref<'_, IBaseFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterGraph_Impl for DirectShowContractMock_Impl {
    fn AddFilter(&self, pfilter: windows_core::Ref<'_, IBaseFilter>, pname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFilter(&self, pfilter: windows_core::Ref<'_, IBaseFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumFilters(&self) -> windows_core::Result<IEnumFilters> {
        self.not_implemented()
    }
    fn FindFilterByName(&self, pname: &windows_core::PCWSTR) -> windows_core::Result<IBaseFilter> {
        self.not_implemented()
    }
    fn ConnectDirect(&self, ppinout: windows_core::Ref<'_, IPin>, ppinin: windows_core::Ref<'_, IPin>, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reconnect(&self, ppin: windows_core::Ref<'_, IPin>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self, ppin: windows_core::Ref<'_, IPin>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultSyncSource(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterGraph2_Impl for DirectShowContractMock_Impl {
    fn AddSourceFilterForMoniker(&self, pmoniker: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, pctx: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, lpcwstrfiltername: &windows_core::PCWSTR) -> windows_core::Result<IBaseFilter> {
        self.not_implemented()
    }
    fn ReconnectEx(&self, ppin: windows_core::Ref<'_, IPin>, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenderEx(&self, ppinout: windows_core::Ref<'_, IPin>, dwflags: u32, pvcontext: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGraphBuilder_Impl for DirectShowContractMock_Impl {
    fn Connect(&self, ppinout: windows_core::Ref<'_, IPin>, ppinin: windows_core::Ref<'_, IPin>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Render(&self, ppinout: windows_core::Ref<'_, IPin>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenderFile(&self, lpcwstrfile: &windows_core::PCWSTR, lpcwstrplaylist: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSourceFilter(&self, lpcwstrfilename: &windows_core::PCWSTR, lpcwstrfiltername: &windows_core::PCWSTR) -> windows_core::Result<IBaseFilter> {
        self.not_implemented()
    }
    fn SetLogFile(&self, hfile: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShouldOperationContinue(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterGraph3_Impl for DirectShowContractMock_Impl {
    fn SetSyncSourceEx(&self, pclockformostoffiltergraph: windows_core::Ref<'_, windows::Win32::Media::IReferenceClock>, pclockforfilter: windows_core::Ref<'_, windows::Win32::Media::IReferenceClock>, pfilter: windows_core::Ref<'_, IBaseFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterInfo_Impl for DirectShowContractMock_Impl {
    fn FindPin(&self, strpinid: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn VendorInfo(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Filter(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Pins(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn IsFileSource(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Filename(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFilename(&self, strfilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterMapper_Impl for DirectShowContractMock_Impl {
    fn RegisterFilter(&self, clsid: &windows_core::GUID, name: &windows_core::PCWSTR, dwmerit: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterFilterInstance(&self, clsid: &windows_core::GUID, name: &windows_core::PCWSTR) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn RegisterPin(&self, filter: &windows_core::GUID, name: &windows_core::PCWSTR, brendered: windows_core::BOOL, boutput: windows_core::BOOL, bzero: windows_core::BOOL, bmany: windows_core::BOOL, connectstofilter: &windows_core::GUID, connectstopin: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterPinType(&self, clsfilter: &windows_core::GUID, strname: &windows_core::PCWSTR, clsmajortype: &windows_core::GUID, clssubtype: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterFilter(&self, filter: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterFilterInstance(&self, mrid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterPin(&self, filter: &windows_core::GUID, name: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumMatchingFilters(&self, ppenum: windows_core::OutRef<'_, IEnumRegFilters>, dwmerit: u32, binputneeded: windows_core::BOOL, clsinmaj: &windows_core::GUID, clsinsub: &windows_core::GUID, brender: windows_core::BOOL, boututneeded: windows_core::BOOL, clsoutmaj: &windows_core::GUID, clsoutsub: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterMapper2_Impl for DirectShowContractMock_Impl {
    fn CreateCategory(&self, clsidcategory: *const windows_core::GUID, dwcategorymerit: u32, description: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterFilter(&self, pclsidcategory: *const windows_core::GUID, szinstance: &windows_core::PCWSTR, filter: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterFilter(&self, clsidfilter: *const windows_core::GUID, name: &windows_core::PCWSTR, ppmoniker: windows_core::OutRef<'_, windows::Win32::System::Com::IMoniker>, pclsidcategory: *const windows_core::GUID, szinstance: &windows_core::PCWSTR, prf2: *const REGFILTER2) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumMatchingFilters(&self, ppenum: windows_core::OutRef<'_, windows::Win32::System::Com::IEnumMoniker>, dwflags: u32, bexactmatch: windows_core::BOOL, dwmerit: u32, binputneeded: windows_core::BOOL, cinputtypes: u32, pinputtypes: *const windows_core::GUID, pmedin: *const REGPINMEDIUM, ppincategoryin: *const windows_core::GUID, brender: windows_core::BOOL, boutputneeded: windows_core::BOOL, coutputtypes: u32, poutputtypes: *const windows_core::GUID, pmedout: *const REGPINMEDIUM, ppincategoryout: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterMapper3_Impl for DirectShowContractMock_Impl {
    fn GetICreateDevEnum(&self) -> windows_core::Result<ICreateDevEnum> {
        self.not_implemented()
    }
}

impl IFrequencyMap_Impl for DirectShowContractMock_Impl {
    fn get_FrequencyMapping(&self, ulcount: *mut u32, ppullist: *mut *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_FrequencyMapping(&self, ulcount: u32, plist: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CountryCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCountryCode(&self, ulcountrycode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_DefaultFrequencyMapping(&self, ulcountrycode: u32, pulcount: *mut u32, ppullist: *mut *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_CountryCodeList(&self, pulcount: *mut u32, ppullist: *mut *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFullScreenVideo_Impl for DirectShowContractMock_Impl {
    fn CountModes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetModeInfo(&self, mode: i32, pwidth: *mut i32, pheight: *mut i32, pdepth: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsModeAvailable(&self, mode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsModeEnabled(&self, mode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnabled(&self, mode: i32, benabled: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClipFactor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetClipFactor(&self, clipfactor: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMessageDrain(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMessageDrain(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn SetMonitor(&self, monitor: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMonitor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn HideOnDeactivate(&self, hide: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsHideOnDeactivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCaption(&self, strcaption: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCaption(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDefault(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFullScreenVideoEx_Impl for DirectShowContractMock_Impl {
    fn SetAcceleratorTable(&self, hwnd: windows::Win32::Foundation::HWND, haccel: windows::Win32::UI::WindowsAndMessaging::HACCEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAcceleratorTable(&self, phwnd: *mut windows::Win32::Foundation::HWND, phaccel: *mut windows::Win32::UI::WindowsAndMessaging::HACCEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeepPixelAspectRatio(&self, keepaspect: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsKeepPixelAspectRatio(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IGetCapabilitiesKey_Impl for DirectShowContractMock_Impl {
    fn GetCapabilitiesKey(&self) -> windows_core::Result<windows::Win32::System::Registry::HKEY> {
        self.not_implemented()
    }
}

impl IGraphConfig_Impl for DirectShowContractMock_Impl {
    fn Reconnect(&self, poutputpin: windows_core::Ref<'_, IPin>, pinputpin: windows_core::Ref<'_, IPin>, pmtfirstconnection: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE, pusingfilter: windows_core::Ref<'_, IBaseFilter>, habortevent: windows::Win32::Foundation::HANDLE, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reconfigure(&self, pcallback: windows_core::Ref<'_, IGraphConfigCallback>, pvcontext: *const core::ffi::c_void, dwflags: u32, habortevent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFilterToCache(&self, pfilter: windows_core::Ref<'_, IBaseFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumCacheFilter(&self) -> windows_core::Result<IEnumFilters> {
        self.not_implemented()
    }
    fn RemoveFilterFromCache(&self, pfilter: windows_core::Ref<'_, IBaseFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStartTime(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn PushThroughData(&self, poutputpin: windows_core::Ref<'_, IPin>, pconnection: windows_core::Ref<'_, IPinConnection>, heventabort: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFilterFlags(&self, pfilter: windows_core::Ref<'_, IBaseFilter>, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFilterFlags(&self, pfilter: windows_core::Ref<'_, IBaseFilter>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RemoveFilterEx(&self, pfilter: windows_core::Ref<'_, IBaseFilter>, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGraphConfigCallback_Impl for DirectShowContractMock_Impl {
    fn Reconfigure(&self, pvcontext: *mut core::ffi::c_void, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGraphVersion_Impl for DirectShowContractMock_Impl {
    fn QueryVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IIPDVDec_Impl for DirectShowContractMock_Impl {
    fn IPDisplay(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetIPDisplay(&self, displaypix: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMPEG2PIDMap_Impl for DirectShowContractMock_Impl {
    fn MapPID(&self, culpid: u32, pulpid: *const u32, mediasamplecontent: MEDIA_SAMPLE_CONTENT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnmapPID(&self, culpid: u32, pulpid: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumPIDMap(&self) -> windows_core::Result<IEnumPIDMap> {
        self.not_implemented()
    }
}

impl IMPEG2StreamIdMap_Impl for DirectShowContractMock_Impl {
    fn MapStreamId(&self, ulstreamid: u32, mediasamplecontent: u32, ulsubstreamfiltervalue: u32, idataoffset: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnmapStreamId(&self, culstreamid: u32, pulstreamid: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumStreamIdMap(&self) -> windows_core::Result<IEnumStreamIdMap> {
        self.not_implemented()
    }
}

impl IMediaControl_Impl for DirectShowContractMock_Impl {
    fn Run(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetState(&self, mstimeout: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RenderFile(&self, strfilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSourceFilter(&self, strfilename: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn FilterCollection(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn RegFilterCollection(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn StopWhenReady(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMediaEvent_Impl for DirectShowContractMock_Impl {
    fn GetEventHandle(&self) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn GetEvent(&self, leventcode: *mut i32, lparam1: *mut isize, lparam2: *mut isize, mstimeout: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForCompletion(&self, mstimeout: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CancelDefaultHandling(&self, levcode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestoreDefaultHandling(&self, levcode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeEventParams(&self, levcode: i32, lparam1: isize, lparam2: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMediaEventEx_Impl for DirectShowContractMock_Impl {
    fn SetNotifyWindow(&self, hwnd: isize, lmsg: i32, linstancedata: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNotifyFlags(&self, lnonotifyflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotifyFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IMediaEventSink_Impl for DirectShowContractMock_Impl {
    fn Notify(&self, eventcode: i32, eventparam1: isize, eventparam2: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMediaParamInfo_Impl for DirectShowContractMock_Impl {
    fn GetParamCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetParamInfo(&self, dwparamindex: u32, pinfo: *mut MP_PARAMINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParamText(&self, dwparamindex: u32) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
    fn GetNumTimeFormats(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSupportedTimeFormat(&self, dwformatindex: u32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetCurrentTimeFormat(&self, pguidtimeformat: *mut windows_core::GUID, ptimedata: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMediaParams_Impl for DirectShowContractMock_Impl {
    fn GetParam(&self, dwparamindex: u32) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetParam(&self, dwparamindex: u32, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddEnvelope(&self, dwparamindex: u32, csegments: u32, penvelopesegments: *const MP_ENVELOPE_SEGMENT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushEnvelope(&self, dwparamindex: u32, reftimestart: i64, reftimeend: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTimeFormat(&self, guidtimeformat: &windows_core::GUID, mptimedata: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMediaPosition_Impl for DirectShowContractMock_Impl {
    fn Duration(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetCurrentPosition(&self, lltime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentPosition(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn StopTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetStopTime(&self, lltime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrerollTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetPrerollTime(&self, lltime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRate(&self, drate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CanSeekForward(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CanSeekBackward(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IMediaPropertyBag_Impl for DirectShowContractMock_Impl {
    fn EnumProperty(&self, iproperty: u32, pvarpropertyname: *mut windows::Win32::System::Variant::VARIANT, pvarpropertyvalue: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPropertyBag_Impl for DirectShowContractMock_Impl {
    fn Read(&self, pszpropname: &windows_core::PCWSTR, pvar: *mut windows::Win32::System::Variant::VARIANT, perrorlog: windows_core::Ref<'_, windows::Win32::System::Com::IErrorLog>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Write(&self, pszpropname: &windows_core::PCWSTR, pvar: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMediaSample_Impl for DirectShowContractMock_Impl {
    fn GetPointer(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetSize(&self) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetTime(&self, ptimestart: *mut i64, ptimeend: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTime(&self, ptimestart: *const i64, ptimeend: *const i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSyncPoint(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetSyncPoint(&self, bissyncpoint: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPreroll(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetPreroll(&self, bispreroll: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActualDataLength(&self) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetActualDataLength(&self, __midl__imediasample0000: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMediaType(&self) -> windows_core::Result<*mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE> {
        self.not_implemented()
    }
    fn SetMediaType(&self, pmediatype: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDiscontinuity(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetDiscontinuity(&self, bdiscontinuity: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMediaTime(&self, ptimestart: *mut i64, ptimeend: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMediaTime(&self, ptimestart: *const i64, ptimeend: *const i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMediaSample2_Impl for DirectShowContractMock_Impl {
    fn GetProperties(&self, cbproperties: u32, pbproperties: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperties(&self, cbproperties: u32, pbproperties: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMediaSample2Config_Impl for DirectShowContractMock_Impl {
    fn GetSurface(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMediaSeeking_Impl for DirectShowContractMock_Impl {
    fn GetCapabilities(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CheckCapabilities(&self, pcapabilities: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsFormatSupported(&self, pformat: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryPreferredFormat(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetTimeFormat(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn IsUsingTimeFormat(&self, pformat: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTimeFormat(&self, pformat: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDuration(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn GetStopPosition(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn GetCurrentPosition(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn ConvertTimeFormat(&self, ptarget: *mut i64, ptargetformat: *const windows_core::GUID, source: i64, psourceformat: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPositions(&self, pcurrent: *mut i64, dwcurrentflags: u32, pstop: *mut i64, dwstopflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPositions(&self, pcurrent: *mut i64, pstop: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAvailable(&self, pearliest: *mut i64, platest: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRate(&self, drate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetPreroll(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
}

impl IMediaStreamFilter_Impl for DirectShowContractMock_Impl {
    fn AddMediaStream(&self, pammediastream: windows_core::Ref<'_, IAMMediaStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMediaStream(&self, idpurpose: *const windows_core::GUID) -> windows_core::Result<IMediaStream> {
        self.not_implemented()
    }
    fn EnumMediaStreams(&self, index: i32) -> windows_core::Result<IMediaStream> {
        self.not_implemented()
    }
    fn SupportSeeking(&self, brenderer: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReferenceTimeToStreamTime(&self, ptime: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentStreamTime(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn WaitUntil(&self, waitstreamtime: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flush(&self, bcanceleos: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndOfStream(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMediaTypeInfo_Impl for DirectShowContractMock_Impl {
    fn Type(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Subtype(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IMemAllocator_Impl for DirectShowContractMock_Impl {
    fn SetProperties(&self, prequest: *const ALLOCATOR_PROPERTIES) -> windows_core::Result<ALLOCATOR_PROPERTIES> {
        self.not_implemented()
    }
    fn GetProperties(&self) -> windows_core::Result<ALLOCATOR_PROPERTIES> {
        self.not_implemented()
    }
    fn Commit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Decommit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBuffer(&self, ppbuffer: windows_core::OutRef<'_, IMediaSample>, pstarttime: *const i64, pendtime: *const i64, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseBuffer(&self, pbuffer: windows_core::Ref<'_, IMediaSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMemAllocatorCallbackTemp_Impl for DirectShowContractMock_Impl {
    fn SetNotify(&self, pnotify: windows_core::Ref<'_, IMemAllocatorNotifyCallbackTemp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFreeCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IMemAllocatorNotifyCallbackTemp_Impl for DirectShowContractMock_Impl {
    fn NotifyRelease(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMemInputPin_Impl for DirectShowContractMock_Impl {
    fn GetAllocator(&self) -> windows_core::Result<IMemAllocator> {
        self.not_implemented()
    }
    fn NotifyAllocator(&self, pallocator: windows_core::Ref<'_, IMemAllocator>, breadonly: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllocatorRequirements(&self) -> windows_core::Result<ALLOCATOR_PROPERTIES> {
        self.not_implemented()
    }
    fn Receive(&self, psample: windows_core::Ref<'_, IMediaSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceiveMultiple(&self, psamples: *const Option<IMediaSample>, nsamples: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ReceiveCanBlock(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMixerOCX_Impl for DirectShowContractMock_Impl {
    fn OnDisplayChange(&self, ulbitsperpixel: u32, ulscreenwidth: u32, ulscreenheight: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAspectRatio(&self, pdwpictaspectratiox: *mut u32, pdwpictaspectratioy: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoSize(&self, pdwvideowidth: *mut u32, pdwvideoheight: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<*mut u32> {
        self.not_implemented()
    }
    fn OnDraw(&self, hdcdraw: windows::Win32::Graphics::Gdi::HDC, prcdraw: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDrawRegion(&self, lppttopleftsc: *const windows::Win32::Foundation::POINT, prcdrawcc: *const windows::Win32::Foundation::RECT, lprcclip: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Advise(&self, pmdns: windows_core::Ref<'_, IMixerOCXNotify>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnAdvise(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMixerOCXNotify_Impl for DirectShowContractMock_Impl {
    fn OnInvalidateRect(&self, lpcrect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStatusChange(&self, ulstatusflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDataChange(&self, uldataflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMixerPinConfig_Impl for DirectShowContractMock_Impl {
    fn SetRelativePosition(&self, dwleft: u32, dwtop: u32, dwright: u32, dwbottom: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRelativePosition(&self, pdwleft: *mut u32, pdwtop: *mut u32, pdwright: *mut u32, pdwbottom: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetZOrder(&self, dwzorder: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetZOrder(&self, pdwzorder: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetColorKey(&self, pcolorkey: *mut COLORKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColorKey(&self, pcolorkey: *mut COLORKEY, pcolor: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBlendingParameter(&self, dwblendingparameter: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBlendingParameter(&self, pdwblendingparameter: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAspectRatioMode(&self, amaspectratiomode: AM_ASPECT_RATIO_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAspectRatioMode(&self, pamaspectratiomode: *mut AM_ASPECT_RATIO_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStreamTransparent(&self, bstreamtransparent: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamTransparent(&self, pbstreamtransparent: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMixerPinConfig2_Impl for DirectShowContractMock_Impl {
    fn SetOverlaySurfaceColorControls(&self, pcolorcontrol: *mut windows::Win32::Graphics::DirectDraw::DDCOLORCONTROL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOverlaySurfaceColorControls(&self, pcolorcontrol: *mut windows::Win32::Graphics::DirectDraw::DDCOLORCONTROL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMpeg2Demultiplexer_Impl for DirectShowContractMock_Impl {
    fn CreateOutputPin(&self, pmediatype: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE, pszpinname: &windows_core::PCWSTR) -> windows_core::Result<IPin> {
        self.not_implemented()
    }
    fn SetOutputPinMediaType(&self, pszpinname: &windows_core::PCWSTR, pmediatype: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteOutputPin(&self, pszpinname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMpegAudioDecoder_Impl for DirectShowContractMock_Impl {
    fn FrequencyDivider(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFrequencyDivider(&self, divider: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DecoderAccuracy(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetDecoderAccuracy(&self, accuracy: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stereo(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetStereo(&self, stereo: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DecoderWordSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetDecoderWordSize(&self, wordsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IntegerDecode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetIntegerDecode(&self, intdecode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DualMode(&self, pintdecode: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDualMode(&self, intdecode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioFormat(&self, lpfmt: *mut MPEG1WAVEFORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOverlay_Impl for DirectShowContractMock_Impl {
    fn GetPalette(&self, pdwcolors: *mut u32, pppalette: *mut *mut windows::Win32::Graphics::Gdi::PALETTEENTRY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPalette(&self, dwcolors: u32, ppalette: *const windows::Win32::Graphics::Gdi::PALETTEENTRY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultColorKey(&self) -> windows_core::Result<COLORKEY> {
        self.not_implemented()
    }
    fn GetColorKey(&self) -> windows_core::Result<COLORKEY> {
        self.not_implemented()
    }
    fn SetColorKey(&self, pcolorkey: *mut COLORKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWindowHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn GetClipList(&self, psourcerect: *mut windows::Win32::Foundation::RECT, pdestinationrect: *mut windows::Win32::Foundation::RECT, pprgndata: *mut *mut windows::Win32::Graphics::Gdi::RGNDATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoPosition(&self, psourcerect: *mut windows::Win32::Foundation::RECT, pdestinationrect: *mut windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Advise(&self, poverlaynotify: windows_core::Ref<'_, IOverlayNotify>, dwinterests: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unadvise(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOverlayNotify_Impl for DirectShowContractMock_Impl {
    fn OnPaletteChange(&self, dwcolors: u32, ppalette: *const windows::Win32::Graphics::Gdi::PALETTEENTRY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnClipChange(&self, psourcerect: *const windows::Win32::Foundation::RECT, pdestinationrect: *const windows::Win32::Foundation::RECT, prgndata: *const windows::Win32::Graphics::Gdi::RGNDATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnColorKeyChange(&self, pcolorkey: *const COLORKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPositionChange(&self, psourcerect: *const windows::Win32::Foundation::RECT, pdestinationrect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOverlayNotify2_Impl for DirectShowContractMock_Impl {
    fn OnDisplayChange(&self, hmonitor: windows::Win32::Graphics::Gdi::HMONITOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPersistMediaPropertyBag_Impl for DirectShowContractMock_Impl {
    fn InitNew(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Load(&self, ppropbag: windows_core::Ref<'_, IMediaPropertyBag>, perrorlog: windows_core::Ref<'_, windows::Win32::System::Com::IErrorLog>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self, ppropbag: windows_core::Ref<'_, IMediaPropertyBag>, fcleardirty: windows_core::BOOL, fsaveallproperties: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPin_Impl for DirectShowContractMock_Impl {
    fn Connect(&self, preceivepin: windows_core::Ref<'_, IPin>, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReceiveConnection(&self, pconnector: windows_core::Ref<'_, IPin>, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectedTo(&self) -> windows_core::Result<IPin> {
        self.not_implemented()
    }
    fn ConnectionMediaType(&self, pmt: *mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryPinInfo(&self, pinfo: *mut PIN_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryDirection(&self) -> windows_core::Result<PIN_DIRECTION> {
        self.not_implemented()
    }
    fn QueryId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn QueryAccept(&self, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn EnumMediaTypes(&self) -> windows_core::Result<IEnumMediaTypes> {
        self.not_implemented()
    }
    fn QueryInternalConnections(&self, appin: windows_core::OutRef<'_, IPin>, npin: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndOfStream(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginFlush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndFlush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NewSegment(&self, tstart: i64, tstop: i64, drate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPinConnection_Impl for DirectShowContractMock_Impl {
    fn DynamicQueryAccept(&self, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyEndOfStream(&self, hnotifyevent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEndPin(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn DynamicDisconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPinFlowControl_Impl for DirectShowContractMock_Impl {
    fn Block(&self, dwblockflags: u32, hevent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPinInfo_Impl for DirectShowContractMock_Impl {
    fn Pin(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn ConnectedTo(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn ConnectionMediaType(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn FilterInfo(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Direction(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PinID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MediaTypes(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Connect(&self, ppin: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectDirect(&self, ppin: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectWithType(&self, ppin: windows_core::Ref<'_, windows_core::IUnknown>, pmediatype: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Render(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IQualProp_Impl for DirectShowContractMock_Impl {
    fn FramesDroppedInRenderer(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FramesDrawn(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AvgFrameRate(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Jitter(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AvgSyncOffset(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DevSyncOffset(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IQualityControl_Impl for DirectShowContractMock_Impl {
    fn Notify(&self, pself: windows_core::Ref<'_, IBaseFilter>, q: &Quality) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSink(&self, piqc: windows_core::Ref<'_, IQualityControl>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IQueueCommand_Impl for DirectShowContractMock_Impl {
    fn InvokeAtStreamTime(&self, pcmd: windows_core::OutRef<'_, IDeferredCommand>, time: f64, iid: *const windows_core::GUID, dispidmethod: i32, wflags: i16, cargs: i32, pdispparams: *const windows::Win32::System::Variant::VARIANT, pvarresult: *mut windows::Win32::System::Variant::VARIANT, puargerr: *mut i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvokeAtPresentationTime(&self, pcmd: windows_core::OutRef<'_, IDeferredCommand>, time: f64, iid: *const windows_core::GUID, dispidmethod: i32, wflags: i16, cargs: i32, pdispparams: *const windows::Win32::System::Variant::VARIANT, pvarresult: *mut windows::Win32::System::Variant::VARIANT, puargerr: *mut i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRegFilterInfo_Impl for DirectShowContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Filter(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IRegisterServiceProvider_Impl for DirectShowContractMock_Impl {
    fn RegisterService(&self, guidservice: *const windows_core::GUID, punkobject: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IResourceConsumer_Impl for DirectShowContractMock_Impl {
    fn AcquireResource(&self, idresource: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseResource(&self, idresource: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IResourceManager_Impl for DirectShowContractMock_Impl {
    fn Register(&self, pname: &windows_core::PCWSTR, cresource: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RegisterGroup(&self, pname: &windows_core::PCWSTR, cresource: i32, paltokens: *const i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RequestResource(&self, idresource: i32, pfocusobject: windows_core::Ref<'_, windows_core::IUnknown>, pconsumer: windows_core::Ref<'_, IResourceConsumer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyAcquire(&self, idresource: i32, pconsumer: windows_core::Ref<'_, IResourceConsumer>, hr: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyRelease(&self, idresource: i32, pconsumer: windows_core::Ref<'_, IResourceConsumer>, bstillwant: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelRequest(&self, idresource: i32, pconsumer: windows_core::Ref<'_, IResourceConsumer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFocus(&self, pfocusobject: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseFocus(&self, pfocusobject: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISeekingPassThru_Impl for DirectShowContractMock_Impl {
    fn Init(&self, bsupportrendering: windows_core::BOOL, ppin: windows_core::Ref<'_, IPin>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISelector_Impl for DirectShowContractMock_Impl {
    fn NumSources(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SourceNodeId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSourceNodeId(&self, dwpinid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpecifyParticularPages_Impl for DirectShowContractMock_Impl {
    fn GetPages(&self, guidwhatpages: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Ole::CAUUID> {
        self.not_implemented()
    }
}

impl IStreamBuilder_Impl for DirectShowContractMock_Impl {
    fn Render(&self, ppinout: windows_core::Ref<'_, IPin>, pgraph: windows_core::Ref<'_, IGraphBuilder>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Backout(&self, ppinout: windows_core::Ref<'_, IPin>, pgraph: windows_core::Ref<'_, IGraphBuilder>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRAspectRatioControl_Impl for DirectShowContractMock_Impl {
    fn GetAspectRatioMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetAspectRatioMode(&self, dwarmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRAspectRatioControl9_Impl for DirectShowContractMock_Impl {
    fn GetAspectRatioMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetAspectRatioMode(&self, dwarmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRDeinterlaceControl_Impl for DirectShowContractMock_Impl {
    fn GetNumberOfDeinterlaceModes(&self, lpvideodescription: *const VMRVideoDesc, lpdwnumdeinterlacemodes: *mut u32, lpdeinterlacemodes: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeinterlaceModeCaps(&self, lpdeinterlacemode: *const windows_core::GUID, lpvideodescription: *const VMRVideoDesc, lpdeinterlacecaps: *mut VMRDeinterlaceCaps) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeinterlaceMode(&self, dwstreamid: u32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetDeinterlaceMode(&self, dwstreamid: u32, lpdeinterlacemode: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeinterlacePrefs(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetDeinterlacePrefs(&self, dwdeinterlaceprefs: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActualDeinterlaceMode(&self, dwstreamid: u32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IVMRDeinterlaceControl9_Impl for DirectShowContractMock_Impl {
    fn GetNumberOfDeinterlaceModes(&self, lpvideodescription: *const VMR9VideoDesc, lpdwnumdeinterlacemodes: *mut u32, lpdeinterlacemodes: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeinterlaceModeCaps(&self, lpdeinterlacemode: *const windows_core::GUID, lpvideodescription: *const VMR9VideoDesc, lpdeinterlacecaps: *mut VMR9DeinterlaceCaps) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeinterlaceMode(&self, dwstreamid: u32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetDeinterlaceMode(&self, dwstreamid: u32, lpdeinterlacemode: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeinterlacePrefs(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetDeinterlacePrefs(&self, dwdeinterlaceprefs: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActualDeinterlaceMode(&self, dwstreamid: u32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IVMRFilterConfig_Impl for DirectShowContractMock_Impl {
    fn SetImageCompositor(&self, lpvmrimgcompositor: windows_core::Ref<'_, IVMRImageCompositor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNumberOfStreams(&self, dwmaxstreams: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberOfStreams(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRenderingPrefs(&self, dwrenderflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRenderingPrefs(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRenderingMode(&self, mode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRenderingMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IVMRFilterConfig9_Impl for DirectShowContractMock_Impl {
    fn SetImageCompositor(&self, lpvmrimgcompositor: windows_core::Ref<'_, IVMRImageCompositor9>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNumberOfStreams(&self, dwmaxstreams: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberOfStreams(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRenderingPrefs(&self, dwrenderflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRenderingPrefs(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRenderingMode(&self, mode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRenderingMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IVMRImageCompositor_Impl for DirectShowContractMock_Impl {
    fn InitCompositionTarget(&self, pd3ddevice: windows_core::Ref<'_, windows_core::IUnknown>, pddsrendertarget: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawSurface7>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TermCompositionTarget(&self, pd3ddevice: windows_core::Ref<'_, windows_core::IUnknown>, pddsrendertarget: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawSurface7>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStreamMediaType(&self, dwstrmid: u32, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE, ftexture: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CompositeImage(&self, pd3ddevice: windows_core::Ref<'_, windows_core::IUnknown>, pddsrendertarget: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawSurface7>, pmtrendertarget: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE, rtstart: i64, rtend: i64, dwclrbkgnd: u32, pvideostreaminfo: *const VMRVIDEOSTREAMINFO, cstreams: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRImageCompositor9_Impl for DirectShowContractMock_Impl {
    fn InitCompositionDevice(&self, pd3ddevice: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TermCompositionDevice(&self, pd3ddevice: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStreamMediaType(&self, dwstrmid: u32, pmt: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE, ftexture: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CompositeImage(&self, pd3ddevice: windows_core::Ref<'_, windows_core::IUnknown>, pddsrendertarget: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, pmtrendertarget: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE, rtstart: i64, rtend: i64, dwclrbkgnd: u32, pvideostreaminfo: *const VMR9VideoStreamInfo, cstreams: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRImagePresenter_Impl for DirectShowContractMock_Impl {
    fn StartPresenting(&self, dwuserid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopPresenting(&self, dwuserid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PresentImage(&self, dwuserid: usize, lppresinfo: *const VMRPRESENTATIONINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRImagePresenter9_Impl for DirectShowContractMock_Impl {
    fn StartPresenting(&self, dwuserid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopPresenting(&self, dwuserid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PresentImage(&self, dwuserid: usize, lppresinfo: *const VMR9PresentationInfo) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRImagePresenterConfig_Impl for DirectShowContractMock_Impl {
    fn SetRenderingPrefs(&self, dwrenderflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRenderingPrefs(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IVMRImagePresenterConfig9_Impl for DirectShowContractMock_Impl {
    fn SetRenderingPrefs(&self, dwrenderflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRenderingPrefs(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IVMRImagePresenterExclModeConfig_Impl for DirectShowContractMock_Impl {
    fn SetXlcModeDDObjAndPrimarySurface(&self, lpddobj: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDraw7>, lpprimarysurf: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawSurface7>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetXlcModeDDObjAndPrimarySurface(&self, lpddobj: windows_core::OutRef<'_, windows::Win32::Graphics::DirectDraw::IDirectDraw7>, lpprimarysurf: windows_core::OutRef<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawSurface7>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRMixerBitmap_Impl for DirectShowContractMock_Impl {
    fn SetAlphaBitmap(&self, pbmpparms: *const VMRALPHABITMAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateAlphaBitmapParameters(&self, pbmpparms: *const VMRALPHABITMAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAlphaBitmapParameters(&self, pbmpparms: *mut VMRALPHABITMAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRMixerBitmap9_Impl for DirectShowContractMock_Impl {
    fn SetAlphaBitmap(&self, pbmpparms: *const VMR9AlphaBitmap) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateAlphaBitmapParameters(&self, pbmpparms: *const VMR9AlphaBitmap) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAlphaBitmapParameters(&self, pbmpparms: *mut VMR9AlphaBitmap) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRMixerControl_Impl for DirectShowContractMock_Impl {
    fn SetAlpha(&self, dwstreamid: u32, alpha: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAlpha(&self, dwstreamid: u32) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetZOrder(&self, dwstreamid: u32, dwz: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetZOrder(&self, dwstreamid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputRect(&self, dwstreamid: u32, prect: *const NORMALIZEDRECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputRect(&self, dwstreamid: u32) -> windows_core::Result<NORMALIZEDRECT> {
        self.not_implemented()
    }
    fn SetBackgroundClr(&self, clrbkg: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackgroundClr(&self, lpclrbkg: *const windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMixingPrefs(&self, dwmixerprefs: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMixingPrefs(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IVMRMixerControl9_Impl for DirectShowContractMock_Impl {
    fn SetAlpha(&self, dwstreamid: u32, alpha: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAlpha(&self, dwstreamid: u32) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetZOrder(&self, dwstreamid: u32, dwz: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetZOrder(&self, dwstreamid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputRect(&self, dwstreamid: u32, prect: *const VMR9NormalizedRect) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputRect(&self, dwstreamid: u32) -> windows_core::Result<VMR9NormalizedRect> {
        self.not_implemented()
    }
    fn SetBackgroundClr(&self, clrbkg: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackgroundClr(&self, lpclrbkg: *const windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMixingPrefs(&self, dwmixerprefs: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMixingPrefs(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetProcAmpControl(&self, dwstreamid: u32, lpclrcontrol: *const VMR9ProcAmpControl) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcAmpControl(&self, dwstreamid: u32, lpclrcontrol: *mut VMR9ProcAmpControl) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcAmpControlRange(&self, dwstreamid: u32, lpclrcontrol: *mut VMR9ProcAmpControlRange) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRMonitorConfig_Impl for DirectShowContractMock_Impl {
    fn SetMonitor(&self, pguid: *const VMRGUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMonitor(&self, pguid: *mut VMRGUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultMonitor(&self, pguid: *const VMRGUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultMonitor(&self, pguid: *mut VMRGUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAvailableMonitors(&self, pinfo: *mut VMRMONITORINFO, dwmaxinfoarraysize: u32, pdwnumdevices: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRMonitorConfig9_Impl for DirectShowContractMock_Impl {
    fn SetMonitor(&self, udev: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMonitor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetDefaultMonitor(&self, udev: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultMonitor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAvailableMonitors(&self, pinfo: *mut VMR9MonitorInfo, dwmaxinfoarraysize: u32, pdwnumdevices: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRSurface_Impl for DirectShowContractMock_Impl {
    fn IsSurfaceLocked(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LockSurface(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn UnlockSurface(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSurface(&self) -> windows_core::Result<windows::Win32::Graphics::DirectDraw::IDirectDrawSurface7> {
        self.not_implemented()
    }
}

impl IVMRSurface9_Impl for DirectShowContractMock_Impl {
    fn IsSurfaceLocked(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LockSurface(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn UnlockSurface(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSurface(&self) -> windows_core::Result<windows::Win32::Graphics::Direct3D9::IDirect3DSurface9> {
        self.not_implemented()
    }
}

impl IVMRSurfaceAllocator_Impl for DirectShowContractMock_Impl {
    fn AllocateSurface(&self, dwuserid: usize, lpallocinfo: *const VMRALLOCATIONINFO, lpdwactualbuffers: *mut u32, lplpsurface: windows_core::OutRef<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawSurface7>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeSurface(&self, dwid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrepareSurface(&self, dwuserid: usize, lpsurface: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDrawSurface7>, dwsurfaceflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdviseNotify(&self, lpivmrsurfallocnotify: windows_core::Ref<'_, IVMRSurfaceAllocatorNotify>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRSurfaceAllocator9_Impl for DirectShowContractMock_Impl {
    fn InitializeDevice(&self, dwuserid: usize, lpallocinfo: *const VMR9AllocationInfo, lpnumbuffers: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateDevice(&self, dwid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSurface(&self, dwuserid: usize, surfaceindex: u32, surfaceflags: u32) -> windows_core::Result<windows::Win32::Graphics::Direct3D9::IDirect3DSurface9> {
        self.not_implemented()
    }
    fn AdviseNotify(&self, lpivmrsurfallocnotify: windows_core::Ref<'_, IVMRSurfaceAllocatorNotify9>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRSurfaceAllocatorEx9_Impl for DirectShowContractMock_Impl {
    fn GetSurfaceEx(&self, dwuserid: usize, surfaceindex: u32, surfaceflags: u32, lplpsurface: windows_core::OutRef<'_, windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, lprcdst: *mut windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRSurfaceAllocatorNotify_Impl for DirectShowContractMock_Impl {
    fn AdviseSurfaceAllocator(&self, dwuserid: usize, lpivrmsurfaceallocator: windows_core::Ref<'_, IVMRSurfaceAllocator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDDrawDevice(&self, lpddrawdevice: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDraw7>, hmonitor: windows::Win32::Graphics::Gdi::HMONITOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeDDrawDevice(&self, lpddrawdevice: windows_core::Ref<'_, windows::Win32::Graphics::DirectDraw::IDirectDraw7>, hmonitor: windows::Win32::Graphics::Gdi::HMONITOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestoreDDrawSurfaces(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyEvent(&self, eventcode: i32, param1: isize, param2: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBorderColor(&self, clrborder: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRSurfaceAllocatorNotify9_Impl for DirectShowContractMock_Impl {
    fn AdviseSurfaceAllocator(&self, dwuserid: usize, lpivrmsurfaceallocator: windows_core::Ref<'_, IVMRSurfaceAllocator9>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetD3DDevice(&self, lpd3ddevice: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D9::IDirect3DDevice9>, hmonitor: windows::Win32::Graphics::Gdi::HMONITOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeD3DDevice(&self, lpd3ddevice: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D9::IDirect3DDevice9>, hmonitor: windows::Win32::Graphics::Gdi::HMONITOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllocateSurfaceHelper(&self, lpallocinfo: *const VMR9AllocationInfo, lpnumbuffers: *mut u32, lplpsurface: windows_core::OutRef<'_, windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyEvent(&self, eventcode: i32, param1: isize, param2: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVMRVideoStreamControl_Impl for DirectShowContractMock_Impl {
    fn SetColorKey(&self, lpclrkey: *const windows::Win32::Graphics::DirectDraw::DDCOLORKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColorKey(&self) -> windows_core::Result<windows::Win32::Graphics::DirectDraw::DDCOLORKEY> {
        self.not_implemented()
    }
    fn SetStreamActiveState(&self, factive: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamActiveState(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IVMRVideoStreamControl9_Impl for DirectShowContractMock_Impl {
    fn SetStreamActiveState(&self, factive: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamActiveState(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IVMRWindowlessControl_Impl for DirectShowContractMock_Impl {
    fn GetNativeVideoSize(&self, lpwidth: *mut i32, lpheight: *mut i32, lparwidth: *mut i32, lparheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMinIdealVideoSize(&self, lpwidth: *mut i32, lpheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxIdealVideoSize(&self, lpwidth: *mut i32, lpheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVideoPosition(&self, lpsrcrect: *const windows::Win32::Foundation::RECT, lpdstrect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoPosition(&self, lpsrcrect: *mut windows::Win32::Foundation::RECT, lpdstrect: *mut windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAspectRatioMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetAspectRatioMode(&self, aspectratiomode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVideoClippingWindow(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RepaintVideo(&self, hwnd: windows::Win32::Foundation::HWND, hdc: windows::Win32::Graphics::Gdi::HDC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayModeChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentImage(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn SetBorderColor(&self, clr: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBorderColor(&self) -> windows_core::Result<windows::Win32::Foundation::COLORREF> {
        self.not_implemented()
    }
    fn SetColorKey(&self, clr: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColorKey(&self) -> windows_core::Result<windows::Win32::Foundation::COLORREF> {
        self.not_implemented()
    }
}

impl IVMRWindowlessControl9_Impl for DirectShowContractMock_Impl {
    fn GetNativeVideoSize(&self, lpwidth: *mut i32, lpheight: *mut i32, lparwidth: *mut i32, lparheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMinIdealVideoSize(&self, lpwidth: *mut i32, lpheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxIdealVideoSize(&self, lpwidth: *mut i32, lpheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVideoPosition(&self, lpsrcrect: *const windows::Win32::Foundation::RECT, lpdstrect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoPosition(&self, lpsrcrect: *mut windows::Win32::Foundation::RECT, lpdstrect: *mut windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAspectRatioMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetAspectRatioMode(&self, aspectratiomode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVideoClippingWindow(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RepaintVideo(&self, hwnd: windows::Win32::Foundation::HWND, hdc: windows::Win32::Graphics::Gdi::HDC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayModeChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentImage(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn SetBorderColor(&self, clr: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBorderColor(&self) -> windows_core::Result<windows::Win32::Foundation::COLORREF> {
        self.not_implemented()
    }
}

impl IVPBaseConfig_Impl for DirectShowContractMock_Impl {
    fn GetConnectInfo(&self, pdwnumconnectinfo: *mut u32, pddvpconnectinfo: *mut windows::Win32::Graphics::DirectDraw::DDVIDEOPORTCONNECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetConnectInfo(&self, dwchosenentry: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVPDataInfo(&self, pamvpdatainfo: *mut AMVPDATAINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxPixelRate(&self, pamvpsize: *mut AMVPSIZE, pdwmaxpixelspersecond: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InformVPInputFormats(&self, dwnumformats: u32, pddpixelformats: *mut windows::Win32::Graphics::DirectDraw::DDPIXELFORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoFormats(&self, pdwnumformats: *mut u32, pddpixelformats: *mut windows::Win32::Graphics::DirectDraw::DDPIXELFORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVideoFormat(&self, dwchosenentry: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInvertPolarity(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOverlaySurface(&self) -> windows_core::Result<windows::Win32::Graphics::DirectDraw::IDirectDrawSurface> {
        self.not_implemented()
    }
    fn SetDirectDrawKernelHandle(&self, dwddkernelhandle: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVideoPortID(&self, dwvideoportid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDDSurfaceKernelHandles(&self, chandles: u32, rgddkernelhandles: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSurfaceParameters(&self, dwpitch: u32, dwxorigin: u32, dwyorigin: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVPBaseNotify_Impl for DirectShowContractMock_Impl {
    fn RenegotiateVPParameters(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVPConfig_Impl for DirectShowContractMock_Impl {
    fn IsVPDecimationAllowed(&self, pbisdecimationallowed: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScalingFactors(&self, pamvpsize: *mut AMVPSIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVPManager_Impl for DirectShowContractMock_Impl {
    fn SetVideoPortIndex(&self, dwvideoportindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoPortIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IVPNotify_Impl for DirectShowContractMock_Impl {
    fn SetDeinterlaceMode(&self, mode: AMVP_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeinterlaceMode(&self, pmode: *mut AMVP_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVPNotify2_Impl for DirectShowContractMock_Impl {
    fn SetVPSyncMaster(&self, bvpsyncmaster: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVPSyncMaster(&self, pbvpsyncmaster: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVideoFrameStep_Impl for DirectShowContractMock_Impl {
    fn Step(&self, dwframes: u32, pstepobject: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanStep(&self, bmultiple: i32, pstepobject: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelStep(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVideoProcAmp_Impl for DirectShowContractMock_Impl {
    fn get_BacklightCompensation(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_BacklightCompensation(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_BacklightCompensation(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Brightness(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Brightness(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Brightness(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ColorEnable(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_ColorEnable(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_ColorEnable(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Contrast(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Contrast(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Contrast(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Gamma(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Gamma(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Gamma(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Saturation(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Saturation(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Saturation(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Sharpness(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Sharpness(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Sharpness(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_WhiteBalance(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_WhiteBalance(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_WhiteBalance(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Gain(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Gain(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Gain(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Hue(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Hue(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_Hue(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_DigitalMultiplier(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_DigitalMultiplier(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_DigitalMultiplier(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_PowerlineFrequency(&self, pvalue: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_PowerlineFrequency(&self, value: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_PowerlineFrequency(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_WhiteBalanceComponent(&self, pvalue1: *mut i32, pvalue2: *mut i32, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_WhiteBalanceComponent(&self, value1: i32, value2: i32, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getRange_WhiteBalanceComponent(&self, pmin: *mut i32, pmax: *mut i32, psteppingdelta: *mut i32, pdefault: *mut i32, pcapsflag: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVideoWindow_Impl for DirectShowContractMock_Impl {
    fn SetCaption(&self, strcaption: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Caption(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetWindowStyle(&self, windowstyle: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WindowStyle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetWindowStyleEx(&self, windowstyleex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WindowStyleEx(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAutoShow(&self, autoshow: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoShow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetWindowState(&self, windowstate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WindowState(&self) -> windows_core::Result<windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD> {
        self.not_implemented()
    }
    fn SetBackgroundPalette(&self, backgroundpalette: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackgroundPalette(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetVisible(&self, visible: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Visible(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLeft(&self, left: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Left(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetWidth(&self, width: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Width(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTop(&self, top: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Top(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHeight(&self, height: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Height(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetOwner(&self, owner: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Owner(&self) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn SetMessageDrain(&self, drain: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MessageDrain(&self) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn BorderColor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBorderColor(&self, color: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FullScreenMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetFullScreenMode(&self, fullscreenmode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWindowForeground(&self, focus: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyOwnerMessage(&self, hwnd: isize, umsg: i32, wparam: isize, lparam: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWindowPosition(&self, left: i32, top: i32, width: i32, height: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWindowPosition(&self, pleft: *mut i32, ptop: *mut i32, pwidth: *mut i32, pheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMinIdealImageSize(&self, pwidth: *mut i32, pheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxIdealImageSize(&self, pwidth: *mut i32, pheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRestorePosition(&self, pleft: *mut i32, ptop: *mut i32, pwidth: *mut i32, pheight: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HideCursor(&self, hidecursor: OA_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsCursorHidden(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IWMCodecAMVideoAccelerator_Impl for DirectShowContractMock_Impl {
    fn SetAcceleratorInterface(&self, piamva: windows_core::Ref<'_, IAMVideoAccelerator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NegotiateConnection(&self, pmediatype: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPlayerNotify(&self, phook: windows_core::Ref<'_, windows::Win32::Media::WindowsMediaFormat::IWMPlayerTimestampHook>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMCodecVideoAccelerator_Impl for DirectShowContractMock_Impl {
    fn NegotiateConnection(&self, piamva: windows_core::Ref<'_, IAMVideoAccelerator>, pmediatype: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPlayerNotify(&self, phook: windows_core::Ref<'_, windows::Win32::Media::WindowsMediaFormat::IWMPlayerTimestampHook>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn directshow_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(DirectShowContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAMAnalogVideoDecoder>();
            let _ = (interface.vtable().AvailableTVFormats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTVFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TVFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HorizontalLocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVCRHorizontalLocking)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VCRHorizontalLocking)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfLines)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputEnable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputEnable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMAnalogVideoEncoder>();
            let _ = (interface.vtable().AvailableTVFormats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTVFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TVFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCopyProtection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyProtection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCCEnable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CCEnable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMAsyncReaderTimestampScaling>();
            let _ = (interface.vtable().GetTimestampMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTimestampMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMAudioInputMixer>();
            let _ = (interface.vtable().SetEnable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMono)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Mono)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMixLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MixLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLoudness)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Loudness)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTreble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Treble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TrebleRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Bass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BassRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMAudioRendererStats>();
            let _ = (interface.vtable().GetStatParam)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMBufferNegotiation>();
            let _ = (interface.vtable().SuggestAllocatorProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAllocatorProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMCameraControl>();
            let _ = (interface.vtable().GetRange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Set)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMCertifiedOutputProtection>();
            let _ = (interface.vtable().KeyExchange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SessionSequenceStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProtectionCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProtectionStatus)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMChannelInfo>();
            let _ = (interface.vtable().ChannelName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChannelDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChannelURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContactAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContactPhone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContactEmail)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMClockAdjust>();
            let _ = (interface.vtable().SetClockDelta)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMClockSlave>();
            let _ = (interface.vtable().SetErrorTolerance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetErrorTolerance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMCopyCaptureFileProgress>();
            let _ = (interface.vtable().Progress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMCrossbar>();
            let _ = (interface.vtable().get_PinCounts)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CanRoute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Route)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_IsRoutedTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_CrossbarPinInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMDecoderCaps>();
            let _ = (interface.vtable().GetDecoderCaps)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMDevMemoryAllocator>();
            let _ = (interface.vtable().GetInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CheckMemory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Alloc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Free)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDevMemoryObject)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMDevMemoryControl>();
            let _ = (interface.vtable().QueryWriteSync)(interface.as_raw());
            let _ = (interface.vtable().WriteSync)(interface.as_raw());
            let _ = (interface.vtable().GetDevId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMDeviceRemoval>();
            let _ = (interface.vtable().DeviceInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Reassociate)(interface.as_raw());
            let _ = (interface.vtable().Disassociate)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAMDirectSound>();
            let _ = (interface.vtable().GetDirectSoundInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrimaryBufferInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSecondaryBufferInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseDirectSoundInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleasePrimaryBufferInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseSecondaryBufferInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFocusWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFocusWindow)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMDroppedFrames>();
            let _ = (interface.vtable().GetNumDropped)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumNotDropped)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDroppedInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAverageFrameSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMExtDevice>();
            let _ = (interface.vtable().GetCapability)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExternalDeviceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExternalDeviceVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDevicePower)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DevicePower)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Calibrate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDevicePort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DevicePort)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMExtTransport>();
            let _ = (interface.vtable().GetCapability)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMediaState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTransportBasicParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTransportBasicParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTransportVideoParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTransportVideoParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTransportAudioParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTransportAudioParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Mode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChase)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetChase)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBump)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBump)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AntiClogControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAntiClogControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEditPropertySet)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEditPropertySet)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEditProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEditProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EditStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEditStart)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMExtendedErrorInfo>();
            let _ = (interface.vtable().HasError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ErrorDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ErrorCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMExtendedSeeking>();
            let _ = (interface.vtable().ExSeekCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MarkerCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentMarker)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMarkerTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMarkerName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPlaybackSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlaybackSpeed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMFilterGraphCallback>();
            let _ = (interface.vtable().UnableToRender)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMFilterMiscFlags>();
            let _ = (interface.vtable().GetMiscFlags)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAMGraphBuilderCallback>();
            let _ = (interface.vtable().SelectedFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreatedFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMGraphStreams>();
            let _ = (interface.vtable().FindUpstreamInterface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SyncUsingStreamOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxGraphLatency)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMLatency>();
            let _ = (interface.vtable().GetLatency)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMLine21Decoder>();
            let _ = (interface.vtable().GetDecoderLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServiceState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRedrawAlways)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRedrawAlways)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDrawBackgroundMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDrawBackgroundMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMMediaContent>();
            let _ = (interface.vtable().AuthorName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rating)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Copyright)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BaseURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogoURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogoIconURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WatermarkURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoreInfoURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoreInfoBannerImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoreInfoBannerURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoreInfoText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMMediaContent2>();
            let _ = (interface.vtable().get_MediaParameter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_MediaParameterName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlaylistCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMMediaStream>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JoinAMMultiMediaStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JoinFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JoinFilterGraph)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaStream>();
            let _ = (interface.vtable().GetMultiMediaStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSameFormat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AllocateSample)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSharedSample)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SendEndOfStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMMediaTypeSample>();
            let _ = (interface.vtable().SetPointer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw());
            let _ = (interface.vtable().GetTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsSyncPoint)(interface.as_raw());
            let _ = (interface.vtable().SetSyncPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPreroll)(interface.as_raw());
            let _ = (interface.vtable().SetPreroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActualDataLength)(interface.as_raw());
            let _ = (interface.vtable().SetActualDataLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDiscontinuity)(interface.as_raw());
            let _ = (interface.vtable().SetDiscontinuity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMediaTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMediaTime)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamSample>();
            let _ = (interface.vtable().GetMediaStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSampleTimes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSampleTimes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Update)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CompletionStatus)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMMediaTypeStream>();
            let _ = (interface.vtable().GetFormat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFormat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSample)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamAllocatorRequirements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStreamAllocatorRequirements)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMMultiMediaStream>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFilterGraph)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddMediaStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenMoniker)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Render)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultiMediaStream>();
            let _ = (interface.vtable().GetInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMediaStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumMediaStreams)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Seek)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEndOfStreamEventHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMNetShowConfig>();
            let _ = (interface.vtable().BufferingTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBufferingTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseFixedUDPPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseFixedUDPPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FixedUDPPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFixedUDPPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseHTTPProxy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseHTTPProxy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableAutoProxy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableAutoProxy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTTPProxyHost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHTTPProxyHost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTTPProxyPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHTTPProxyPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableMulticast)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableMulticast)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableUDP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableUDP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableTCP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableTCP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableHTTP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableHTTP)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMNetShowExProps>();
            let _ = (interface.vtable().SourceProtocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Bandwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ErrorCorrection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CodecCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodecInstalled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCodecDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCodecURL)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreationDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceLink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMNetShowPreroll>();
            let _ = (interface.vtable().SetPreroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Preroll)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMNetworkStatus>();
            let _ = (interface.vtable().ReceivedPackets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecoveredPackets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LostPackets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceptionQuality)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BufferingCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsBroadcast)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BufferingProgress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMOpenProgress>();
            let _ = (interface.vtable().QueryProgress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AbortOperation)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAMOverlayFX>();
            let _ = (interface.vtable().QueryOverlayFXCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOverlayFX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOverlayFX)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMParse>();
            let _ = (interface.vtable().GetParseTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParseTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flush)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAMPhysicalPinInfo>();
            let _ = (interface.vtable().GetPhysicalType)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMPlayList>();
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNamedEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRepeatInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMPlayListItem>();
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourceCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourceURL)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceStart)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceDuration)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceStartMarker)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEndMarker)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceStartMarkerName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEndMarkerName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLinkURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScanDuration)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMPluginControl>();
            let _ = (interface.vtable().GetPreferredClsid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreferredClsidByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPreferredClsid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisabledByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDisabled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsLegacyDisabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMPushSource>();
            let _ = (interface.vtable().GetPushSourceFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPushSourceFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStreamOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxStreamOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxStreamOffset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMRebuild>();
            let _ = (interface.vtable().RebuildNow)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAMResourceControl>();
            let _ = (interface.vtable().Reserve)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMStats>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValueByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValueByName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMStreamConfig>();
            let _ = (interface.vtable().SetFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOfCapabilities)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamCaps)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMStreamControl>();
            let _ = (interface.vtable().StartAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StopAt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMStreamSelect>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Info)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMTVAudio>();
            let _ = (interface.vtable().GetHardwareSupportedTVAudioModes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAvailableTVAudioModes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TVAudioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTVAudioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterNotificationCallBack)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnRegisterNotificationCallBack)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMTVAudioNotification>();
            let _ = (interface.vtable().OnEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMTVTuner>();
            let _ = (interface.vtable().AvailableTVFormats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TVFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoTune)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StoreAutoTune)(interface.as_raw());
            let _ = (interface.vtable().NumInputConnections)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().put_InputType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_InputType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetConnectInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VideoFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioFrequency)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMTuner>();
            let _ = (interface.vtable().put_Channel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Channel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ChannelMinMax)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTuningSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TuningSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Logon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Logout)(interface.as_raw());
            let _ = (interface.vtable().SignalPresent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Mode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAvailableModes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterNotificationCallBack)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnRegisterNotificationCallBack)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMTimecodeDisplay>();
            let _ = (interface.vtable().GetTCDisplayEnable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTCDisplayEnable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTCDisplay)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTCDisplay)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMTimecodeGenerator>();
            let _ = (interface.vtable().GetTCGMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTCGMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVITCLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VITCLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTimecode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimecode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMTimecodeReader>();
            let _ = (interface.vtable().GetTCRMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTCRMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVITCLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VITCLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimecode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMTunerNotification>();
            let _ = (interface.vtable().OnEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMVfwCaptureDialogs>();
            let _ = (interface.vtable().HasDialog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowDialog)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendDriverMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMVfwCompressDialogs>();
            let _ = (interface.vtable().ShowDialog)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendDriverMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMVideoAccelerator>();
            let _ = (interface.vtable().GetVideoAcceleratorGUIDs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUncompFormatsSupported)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInternalMemInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCompBufferInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInternalCompBufferInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryRenderStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisplayFrame)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMVideoAcceleratorNotify>();
            let _ = (interface.vtable().GetUncompSurfacesInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUncompSurfacesInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCreateVideoAcceleratorData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMVideoCompression>();
            let _ = (interface.vtable().SetKeyFrameRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeyFrameRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPFramesPerKeyFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PFramesPerKeyFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuality)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Quality)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWindowSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WindowSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OverrideKeyFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OverrideFrameSize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMVideoControl>();
            let _ = (interface.vtable().GetCaps)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentActualFrameRate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMaxAvailableFrameRate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFrameRateList)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMVideoDecimationProperties>();
            let _ = (interface.vtable().QueryDecimationUsage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDecimationUsage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMVideoProcAmp>();
            let _ = (interface.vtable().GetRange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Set)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMWMBufferPass>();
            let _ = (interface.vtable().SetNotify)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMWMBufferPassCallback>();
            let _ = (interface.vtable().Notify)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMWstDecoder>();
            let _ = (interface.vtable().GetDecoderLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServiceState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRedrawAlways)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRedrawAlways)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDrawBackgroundMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDrawBackgroundMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAnswerMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAnswerMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHoldPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHoldPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentPage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAMovieSetup>();
            let _ = (interface.vtable().Register)(interface.as_raw());
            let _ = (interface.vtable().Unregister)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAsyncReader>();
            let _ = (interface.vtable().RequestAllocator)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Request)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WaitForNext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SyncReadAligned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SyncRead)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginFlush)(interface.as_raw());
            let _ = (interface.vtable().EndFlush)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAudioData>();
            let _ = (interface.vtable().GetFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormat)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMemoryData>();
            let _ = (interface.vtable().SetBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetActual)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioMediaStream>();
            let _ = (interface.vtable().GetFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateSample)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioStreamSample>();
            let _ = (interface.vtable().GetAudioData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_AUX>();
            let _ = (interface.vtable().QueryCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumCapability)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_AutoDemodulate>();
            let _ = (interface.vtable().put_AutoDemodulate)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBDA_AutoDemodulateEx>();
            let _ = (interface.vtable().get_SupportedDeviceNodeTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_SupportedVideoFormats)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_AuxInputCount)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_ConditionalAccess>();
            let _ = (interface.vtable().get_SmartCardStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_SmartCardInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_SmartCardApplications)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Entitlement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TuneByChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProgram)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProgram)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveProgram)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetModuleUI)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InformUIClosed)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_ConditionalAccessEx>();
            let _ = (interface.vtable().CheckEntitlementToken)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCaptureToken)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenBroadcastMmi)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseMmiDialog)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateDialogRequestNumber)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_DRIDRMService>();
            let _ = (interface.vtable().SetDRM)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDRMStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPairingStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_DRIWMDRMSession>();
            let _ = (interface.vtable().AcknowledgeLicense)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProcessLicenseChallenge)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessRegistrationChallenge)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRevInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCrl)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHMSAssociationData)(interface.as_raw());
            let _ = (interface.vtable().GetLastCardeaError)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_DRM>();
            let _ = (interface.vtable().GetDRMPairingStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PerformDRMPairing)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_DRMService>();
            let _ = (interface.vtable().SetDRM)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDRMStatus)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_DeviceControl>();
            let _ = (interface.vtable().StartChanges)(interface.as_raw());
            let _ = (interface.vtable().CheckChanges)(interface.as_raw());
            let _ = (interface.vtable().CommitChanges)(interface.as_raw());
            let _ = (interface.vtable().GetChangeState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_DigitalDemodulator>();
            let _ = (interface.vtable().SetModulationType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModulationType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInnerFECMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InnerFECMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInnerFECRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InnerFECRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOuterFECMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OuterFECMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOuterFECRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OuterFECRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSymbolRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SymbolRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSpectralInversion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SpectralInversion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_DigitalDemodulator2>();
            let _ = (interface.vtable().SetGuardInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GuardInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransmissionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransmissionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRollOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RollOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPilot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pilot)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_DigitalDemodulator3>();
            let _ = (interface.vtable().SetSignalTimeouts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignalTimeouts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPLPNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PLPNumber)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_DiseqCommand>();
            let _ = (interface.vtable().SetEnableDiseqCommands)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDiseqLNBSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDiseqUseToneBurst)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDiseqRepeats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().put_DiseqSendCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_DiseqResponse)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_EasMessage>();
            let _ = (interface.vtable().get_EasMessage)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_Encoder>();
            let _ = (interface.vtable().QueryCapabilities)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumAudioCapability)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumVideoCapability)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_EthernetFilter>();
            let _ = (interface.vtable().GetMulticastListSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PutMulticastList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMulticastList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PutMulticastMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMulticastMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_EventingService>();
            let _ = (interface.vtable().CompleteEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_FDC>();
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestTables)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemovePid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddTid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableSection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_FrequencyFilter>();
            let _ = (interface.vtable().SetAutotune)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Autotune)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Frequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPolarity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Polarity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Range)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBandwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Bandwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFrequencyMultiplier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FrequencyMultiplier)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_GuideDataDeliveryService>();
            let _ = (interface.vtable().GetGuideDataType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGuideData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestGuideDataUpdate)(interface.as_raw());
            let _ = (interface.vtable().GetTuneXmlFromServiceIdx)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetServices)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetServiceInfoFromTuneXml)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_IPSinkControl>();
            let _ = (interface.vtable().GetMulticastList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAdapterIPAddress)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_IPSinkInfo>();
            let _ = (interface.vtable().get_MulticastList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AdapterIPAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AdapterDescription)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_IPV4Filter>();
            let _ = (interface.vtable().GetMulticastListSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PutMulticastList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMulticastList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PutMulticastMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMulticastMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_IPV6Filter>();
            let _ = (interface.vtable().GetMulticastListSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PutMulticastList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMulticastList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PutMulticastMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMulticastMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_ISDBConditionalAccess>();
            let _ = (interface.vtable().SetIsdbCasRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_LNBInfo>();
            let _ = (interface.vtable().SetLocalOscilatorFrequencyLowBand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalOscilatorFrequencyLowBand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalOscilatorFrequencyHighBand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalOscilatorFrequencyHighBand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHighLowSwitchFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HighLowSwitchFrequency)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_MUX>();
            let _ = (interface.vtable().SetPidList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPidList)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_NameValueService>();
            let _ = (interface.vtable().GetValueNameByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_NetworkProvider>();
            let _ = (interface.vtable().PutSignalSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignalSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNetworkType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PutTuningSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTuningSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterDeviceFilter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnRegisterDeviceFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_NullTransform>();
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBDA_PinControl>();
            let _ = (interface.vtable().GetPinID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPinType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegistrationContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_SignalProperties>();
            let _ = (interface.vtable().PutNetworkType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNetworkType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PutSignalSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignalSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PutTuningSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTuningSpace)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_SignalStatistics>();
            let _ = (interface.vtable().SetSignalStrength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignalStrength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignalQuality)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignalQuality)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignalPresent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignalPresent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignalLocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignalLocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSampleTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SampleTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_Topology>();
            let _ = (interface.vtable().GetNodeTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNodeDescriptors)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNodeInterfaces)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPinTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTemplateConnections)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreatePin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMediaType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMedium)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTopology)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetControlNode)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_TransportStreamInfo>();
            let _ = (interface.vtable().PatTableTickCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_TransportStreamSelector>();
            let _ = (interface.vtable().SetTSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTSInformation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_UserActivityService>();
            let _ = (interface.vtable().SetCurrentTunerUseReason)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserActivityInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserActivityDetected)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBDA_VoidTransform>();
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBDA_WMDRMSession>();
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRevInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCrl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TransactMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLicense)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReissueLicense)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RenewLicense)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeyInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_WMDRMTuner>();
            let _ = (interface.vtable().PurchaseEntitlement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelCaptureToken)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPidProtection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPidProtection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSyncValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStartCodeProfile)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBPCSatelliteTuner>();
            let _ = (interface.vtable().get_DefaultSubChannelTypes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_DefaultSubChannelTypes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsTapingPermitted)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBaseFilter>();
            let _ = (interface.vtable().EnumPins)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindPin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryFilterInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JoinFilterGraph)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryVendorInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaFilter>();
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Run)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSyncSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSyncSource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersist>();
            let _ = (interface.vtable().GetClassID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBaseVideoMixer>();
            let _ = (interface.vtable().SetLeadPin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLeadPin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputPinCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUsingClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUsingClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClockPeriod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClockPeriod)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBasicAudio>();
            let _ = (interface.vtable().SetVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Volume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBalance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Balance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBasicVideo>();
            let _ = (interface.vtable().AvgTimePerFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BitRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BitErrorRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VideoWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VideoHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourceLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourceWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourceTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourceHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDestinationLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestinationLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDestinationWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestinationWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDestinationTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestinationTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDestinationHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestinationHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourcePosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourcePosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultSourcePosition)(interface.as_raw());
            let _ = (interface.vtable().SetDestinationPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDestinationPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultDestinationPosition)(interface.as_raw());
            let _ = (interface.vtable().GetVideoSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoPaletteEntries)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentImage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsUsingDefaultSource)(interface.as_raw());
            let _ = (interface.vtable().IsUsingDefaultDestination)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBasicVideo2>();
            let _ = (interface.vtable().GetPreferredAspectRatio)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBroadcastEvent>();
            let _ = (interface.vtable().Fire)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBroadcastEventEx>();
            let _ = (interface.vtable().FireEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBufferingTime>();
            let _ = (interface.vtable().GetBufferingTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBufferingTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICCSubStreamFiltering>();
            let _ = (interface.vtable().SubstreamTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubstreamTypes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICameraControl>();
            let _ = (interface.vtable().get_Exposure)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Exposure)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Exposure)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Focus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Focus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Focus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Iris)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Iris)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Iris)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Zoom)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Zoom)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Zoom)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_FocalLengths)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Pan)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Pan)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Pan)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Tilt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Tilt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Tilt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_PanTilt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().put_PanTilt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Roll)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Roll)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Roll)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ExposureRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_ExposureRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_ExposureRelative)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_FocusRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_FocusRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_FocusRelative)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_IrisRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_IrisRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_IrisRelative)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ZoomRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_ZoomRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_ZoomRelative)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_PanRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_PanRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_TiltRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_TiltRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_TiltRelative)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_PanTiltRelative)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().put_PanTiltRelative)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_PanRelative)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_RollRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_RollRelative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_RollRelative)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ScanMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_ScanMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_PrivacyMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_PrivacyMode)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICaptureGraphBuilder>();
            let _ = (interface.vtable().SetFiltergraph)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFiltergraph)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputFileName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindInterface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RenderStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AllocCapFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyCaptureFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICaptureGraphBuilder2>();
            let _ = (interface.vtable().SetFiltergraph)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFiltergraph)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputFileName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindInterface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RenderStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AllocCapFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyCaptureFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindPin)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IConfigAsfWriter>();
            let _ = (interface.vtable().ConfigureFilterUsingProfileId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentProfileId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConfigureFilterUsingProfileGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentProfileGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConfigureFilterUsingProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIndexMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIndexMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IConfigAsfWriter2>();
            let _ = (interface.vtable().StreamNumFromPin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParam)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParam)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetMultiPassState)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IConfigAviMux>();
            let _ = (interface.vtable().SetMasterStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMasterStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCompatibilityIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputCompatibilityIndex)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IConfigInterleaving>();
            let _ = (interface.vtable().SetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Mode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().put_Interleaving)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Interleaving)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICreateDevEnum>();
            let _ = (interface.vtable().CreateClassEnumerator)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDDrawExclModeVideo>();
            let _ = (interface.vtable().SetDDrawObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDDrawObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDDrawSurface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDDrawSurface)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDrawParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNativeVideoProps)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCallbackInterface)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDDrawExclModeVideoCallback>();
            let _ = (interface.vtable().OnUpdateOverlay)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnUpdateColorKey)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnUpdateSize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDMOWrapperFilter>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDShowPlugin>();
            let _ = (interface.vtable().URL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserAgent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVEnc>();
            let _ = (interface.vtable().get_IFormatResolution)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().put_IFormatResolution)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVRGB219>();
            let _ = (interface.vtable().SetRGB219)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVSplitter>();
            let _ = (interface.vtable().DiscardAlternateVideoFrames)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDecimateVideoImage>();
            let _ = (interface.vtable().SetDecimationImageSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetDecimationImageSize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDeferredCommand>();
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Confidence)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Postpone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHResult)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectDrawMediaSample>();
            let _ = (interface.vtable().GetSurfaceAndReleaseLock)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LockMediaSamplePointer)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDirectDrawMediaSampleAllocator>();
            let _ = (interface.vtable().GetDirectDraw)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectDrawMediaStream>();
            let _ = (interface.vtable().GetFormat)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFormat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDirectDraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDirectDraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateSample)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTimePerFrame)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectDrawStreamSample>();
            let _ = (interface.vtable().GetSurface)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRect)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectDrawVideo>();
            let _ = (interface.vtable().GetSwitches)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSwitches)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEmulatedCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSurfaceDesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFourCCCodes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDirectDraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDirectDraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSurfaceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefault)(interface.as_raw());
            let _ = (interface.vtable().UseScanLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanUseScanLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseOverlayStretch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanUseOverlayStretch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseWhenFullScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WillUseFullScreen)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDistributorNotify>();
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Run)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSyncSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyGraphChange)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDrawVideoImage>();
            let _ = (interface.vtable().DrawVideoImageBegin)(interface.as_raw());
            let _ = (interface.vtable().DrawVideoImageEnd)(interface.as_raw());
            let _ = (interface.vtable().DrawVideoImageDraw)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvdCmd>();
            let _ = (interface.vtable().WaitForStart)(interface.as_raw());
            let _ = (interface.vtable().WaitForEnd)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDvdControl>();
            let _ = (interface.vtable().TitlePlay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChapterPlay)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TimePlay)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StopForResume)(interface.as_raw());
            let _ = (interface.vtable().GoUp)(interface.as_raw());
            let _ = (interface.vtable().TimeSearch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChapterSearch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrevPGSearch)(interface.as_raw());
            let _ = (interface.vtable().TopPGSearch)(interface.as_raw());
            let _ = (interface.vtable().NextPGSearch)(interface.as_raw());
            let _ = (interface.vtable().ForwardScan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackwardScan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MenuCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().UpperButtonSelect)(interface.as_raw());
            let _ = (interface.vtable().LowerButtonSelect)(interface.as_raw());
            let _ = (interface.vtable().LeftButtonSelect)(interface.as_raw());
            let _ = (interface.vtable().RightButtonSelect)(interface.as_raw());
            let _ = (interface.vtable().ButtonActivate)(interface.as_raw());
            let _ = (interface.vtable().ButtonSelectAndActivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StillOff)(interface.as_raw());
            let _ = (interface.vtable().PauseOn)(interface.as_raw());
            let _ = (interface.vtable().PauseOff)(interface.as_raw());
            let _ = (interface.vtable().MenuLanguageSelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioStreamChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubpictureStreamChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AngleChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentalLevelSelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentalCountrySelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KaraokeAudioPresentationModeChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VideoModePreferrence)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MouseActivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MouseSelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChapterPlayAutoStop)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvdControl2>();
            let _ = (interface.vtable().PlayTitle)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayChapterInTitle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayAtTimeInTitle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().ReturnFromSubmenu)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayAtTime)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayChapter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayPrevChapter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReplayChapter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayNextChapter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayForwards)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayBackwards)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowMenu)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Resume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectRelativeButton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActivateButton)(interface.as_raw());
            let _ = (interface.vtable().SelectButton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectAndActivateButton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StillOff)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectAudioStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectSubpictureStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSubpictureState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectAngle)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectParentalLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectParentalCountry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectKaraokeAudioPresentationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectVideoModePreference)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDVDDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActivateAtPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectAtPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayChaptersAutoStop)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AcceptParentalLevelChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOption)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayPeriodInTitleAutoStop)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGPRM)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectDefaultMenuLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectDefaultAudioLanguage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectDefaultSubpictureLanguage)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvdGraphBuilder>();
            let _ = (interface.vtable().GetFiltergraph)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDvdInterface)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RenderDvdVideoVolume)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvdInfo>();
            let _ = (interface.vtable().GetCurrentDomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTotalTitleTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentButton)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentAngle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentAudio)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentSubpicture)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentUOPS)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAllSPRMs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAllGPRMs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAudioLanguage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSubpictureLanguage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTitleAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVMGAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentVideoAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentAudioAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSubpictureAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentVolumeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDVDTextInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPlayerParentalLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberOfChapters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTitleParentalLevels)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRoot)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvdInfo2>();
            let _ = (interface.vtable().GetCurrentDomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTotalTitleTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentButton)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentAngle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentAudio)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentSubpicture)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentUOPS)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAllSPRMs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAllGPRMs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAudioLanguage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSubpictureLanguage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTitleAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVMGAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentVideoAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAudioAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKaraokeAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSubpictureAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDVDVolumeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDVDTextNumberOfLanguages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDVDTextLanguageInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDVDTextStringAsNative)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDVDTextStringAsUnicode)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPlayerParentalLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberOfChapters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTitleParentalLevels)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDVDDirectory)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsAudioStreamEnabled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDiscID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMenuLanguages)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetButtonAtPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCmdFromEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultMenuLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultAudioLanguage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultSubpictureLanguage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDecoderCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetButtonRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsSubpictureStreamEnabled)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvdState>();
            let _ = (interface.vtable().GetDiscID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParentalLevel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IESEvent>();
            let _ = (interface.vtable().GetEventId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCompletionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStringData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IESEvents>();
            let _ = (interface.vtable().OnESEventReceived)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEncoderAPI>();
            let _ = (interface.vtable().IsSupported)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParameterRange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParameterValues)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumFilters>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumMediaTypes>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumPIDMap>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumPins>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumRegFilters>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumStreamIdMap>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileSinkFilter>();
            let _ = (interface.vtable().SetFileName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurFile)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileSinkFilter2>();
            let _ = (interface.vtable().SetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileSourceFilter>();
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurFile)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFilterChain>();
            let _ = (interface.vtable().StartChain)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PauseChain)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StopChain)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveChain)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFilterGraph>();
            let _ = (interface.vtable().AddFilter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumFilters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindFilterByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectDirect)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reconnect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultSyncSource)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFilterGraph2>();
            let _ = (interface.vtable().AddSourceFilterForMoniker)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReconnectEx)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RenderEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGraphBuilder>();
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Render)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RenderFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSourceFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetLogFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().ShouldOperationContinue)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFilterGraph3>();
            let _ = (interface.vtable().SetSyncSourceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFilterInfo>();
            let _ = (interface.vtable().FindPin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VendorInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Filter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pins)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsFileSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Filename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFilename)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFilterMapper>();
            let _ = (interface.vtable().RegisterFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterFilterInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterPin)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterPinType)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterFilterInstance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterPin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumMatchingFilters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFilterMapper2>();
            let _ = (interface.vtable().CreateCategory)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumMatchingFilters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFilterMapper3>();
            let _ = (interface.vtable().GetICreateDevEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFrequencyMap>();
            let _ = (interface.vtable().get_FrequencyMapping)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_FrequencyMapping)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_DefaultFrequencyMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_CountryCodeList)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFullScreenVideo>();
            let _ = (interface.vtable().CountModes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetModeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsModeAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsModeEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetClipFactor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClipFactor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMessageDrain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMessageDrain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMonitor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMonitor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HideOnDeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsHideOnDeactivate)(interface.as_raw());
            let _ = (interface.vtable().SetCaption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCaption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefault)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFullScreenVideoEx>();
            let _ = (interface.vtable().SetAcceleratorTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAcceleratorTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().KeepPixelAspectRatio)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsKeepPixelAspectRatio)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetCapabilitiesKey>();
            let _ = (interface.vtable().GetCapabilitiesKey)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGraphConfig>();
            let _ = (interface.vtable().Reconnect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reconfigure)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddFilterToCache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumCacheFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveFilterFromCache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PushThroughData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFilterFlags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFilterFlags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveFilterEx)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGraphConfigCallback>();
            let _ = (interface.vtable().Reconfigure)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGraphVersion>();
            let _ = (interface.vtable().QueryVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IIPDVDec>();
            let _ = (interface.vtable().IPDisplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIPDisplay)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMPEG2PIDMap>();
            let _ = (interface.vtable().MapPID)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnmapPID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumPIDMap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMPEG2StreamIdMap>();
            let _ = (interface.vtable().MapStreamId)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnmapStreamId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumStreamIdMap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaControl>();
            let _ = (interface.vtable().Run)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RenderFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSourceFilter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FilterCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegFilterCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopWhenReady)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMediaEvent>();
            let _ = (interface.vtable().GetEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WaitForCompletion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelDefaultHandling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RestoreDefaultHandling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeEventParams)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaEventEx>();
            let _ = (interface.vtable().SetNotifyWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetNotifyFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNotifyFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaEventSink>();
            let _ = (interface.vtable().Notify)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaParamInfo>();
            let _ = (interface.vtable().GetParamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParamInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParamText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumTimeFormats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedTimeFormat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentTimeFormat)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaParams>();
            let _ = (interface.vtable().GetParam)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParam)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddEnvelope)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FlushEnvelope)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTimeFormat)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaPosition>();
            let _ = (interface.vtable().Duration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStopTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrerollTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrerollTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanSeekForward)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanSeekBackward)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaPropertyBag>();
            let _ = (interface.vtable().EnumProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyBag>();
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaSample>();
            let _ = (interface.vtable().GetPointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw());
            let _ = (interface.vtable().GetTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsSyncPoint)(interface.as_raw());
            let _ = (interface.vtable().SetSyncPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPreroll)(interface.as_raw());
            let _ = (interface.vtable().SetPreroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActualDataLength)(interface.as_raw());
            let _ = (interface.vtable().SetActualDataLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDiscontinuity)(interface.as_raw());
            let _ = (interface.vtable().SetDiscontinuity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMediaTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMediaTime)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaSample2>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperties)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaSample2Config>();
            let _ = (interface.vtable().GetSurface)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaSeeking>();
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CheckCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsFormatSupported)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryPreferredFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimeFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUsingTimeFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTimeFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStopPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertTimeFormat)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPositions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPositions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAvailable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreroll)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaStreamFilter>();
            let _ = (interface.vtable().AddMediaStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMediaStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumMediaStreams)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SupportSeeking)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReferenceTimeToStreamTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentStreamTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitUntil)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flush)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndOfStream)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMediaTypeInfo>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Subtype)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMemAllocator>();
            let _ = (interface.vtable().SetProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw());
            let _ = (interface.vtable().Decommit)(interface.as_raw());
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseBuffer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMemAllocatorCallbackTemp>();
            let _ = (interface.vtable().SetNotify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFreeCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMemAllocatorNotifyCallbackTemp>();
            let _ = (interface.vtable().NotifyRelease)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMemInputPin>();
            let _ = (interface.vtable().GetAllocator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyAllocator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllocatorRequirements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Receive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReceiveMultiple)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReceiveCanBlock)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMixerOCX>();
            let _ = (interface.vtable().OnDisplayChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAspectRatio)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDraw)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDrawRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnAdvise)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMixerOCXNotify>();
            let _ = (interface.vtable().OnInvalidateRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnStatusChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDataChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMixerPinConfig>();
            let _ = (interface.vtable().SetRelativePosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRelativePosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetZOrder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetZOrder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetColorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColorKey)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBlendingParameter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBlendingParameter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAspectRatioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAspectRatioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStreamTransparent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamTransparent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMixerPinConfig2>();
            let _ = (interface.vtable().SetOverlaySurfaceColorControls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOverlaySurfaceColorControls)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMpeg2Demultiplexer>();
            let _ = (interface.vtable().CreateOutputPin)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputPinMediaType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteOutputPin)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMpegAudioDecoder>();
            let _ = (interface.vtable().FrequencyDivider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFrequencyDivider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DecoderAccuracy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDecoderAccuracy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stereo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStereo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DecoderWordSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDecoderWordSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IntegerDecode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIntegerDecode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DualMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDualMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioFormat)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOverlay>();
            let _ = (interface.vtable().GetPalette)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPalette)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultColorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetColorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWindowHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClipList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IOverlayNotify>();
            let _ = (interface.vtable().OnPaletteChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnClipChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnColorKeyChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnPositionChange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOverlayNotify2>();
            let _ = (interface.vtable().OnDisplayChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistMediaPropertyBag>();
            let _ = (interface.vtable().InitNew)(interface.as_raw());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPin>();
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReceiveConnection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
            let _ = (interface.vtable().ConnectedTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectionMediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryPinInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryAccept)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumMediaTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryInternalConnections)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndOfStream)(interface.as_raw());
            let _ = (interface.vtable().BeginFlush)(interface.as_raw());
            let _ = (interface.vtable().EndFlush)(interface.as_raw());
            let _ = (interface.vtable().NewSegment)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPinConnection>();
            let _ = (interface.vtable().DynamicQueryAccept)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyEndOfStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEndPin)(interface.as_raw());
            let _ = (interface.vtable().DynamicDisconnect)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPinFlowControl>();
            let _ = (interface.vtable().Block)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPinInfo>();
            let _ = (interface.vtable().Pin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectedTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectionMediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FilterInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Direction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PinID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectDirect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectWithType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
            let _ = (interface.vtable().Render)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IQualProp>();
            let _ = (interface.vtable().FramesDroppedInRenderer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FramesDrawn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AvgFrameRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Jitter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AvgSyncOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DevSyncOffset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IQualityControl>();
            let _ = (interface.vtable().Notify)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IQueueCommand>();
            let _ = (interface.vtable().InvokeAtStreamTime)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InvokeAtPresentationTime)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRegFilterInfo>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Filter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRegisterServiceProvider>();
            let _ = (interface.vtable().RegisterService)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IResourceConsumer>();
            let _ = (interface.vtable().AcquireResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseResource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IResourceManager>();
            let _ = (interface.vtable().Register)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestResource)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyAcquire)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyRelease)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelRequest)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseFocus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISeekingPassThru>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISelector>();
            let _ = (interface.vtable().NumSources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceNodeId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourceNodeId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpecifyParticularPages>();
            let _ = (interface.vtable().GetPages)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamBuilder>();
            let _ = (interface.vtable().Render)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Backout)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRAspectRatioControl>();
            let _ = (interface.vtable().GetAspectRatioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAspectRatioMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRAspectRatioControl9>();
            let _ = (interface.vtable().GetAspectRatioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAspectRatioMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRDeinterlaceControl>();
            let _ = (interface.vtable().GetNumberOfDeinterlaceModes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeinterlaceModeCaps)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeinterlaceMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDeinterlaceMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeinterlacePrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDeinterlacePrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActualDeinterlaceMode)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRDeinterlaceControl9>();
            let _ = (interface.vtable().GetNumberOfDeinterlaceModes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeinterlaceModeCaps)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeinterlaceMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDeinterlaceMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeinterlacePrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDeinterlacePrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActualDeinterlaceMode)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRFilterConfig>();
            let _ = (interface.vtable().SetImageCompositor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNumberOfStreams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOfStreams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRenderingPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRenderingPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRenderingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRenderingMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRFilterConfig9>();
            let _ = (interface.vtable().SetImageCompositor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNumberOfStreams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOfStreams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRenderingPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRenderingPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRenderingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRenderingMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRImageCompositor>();
            let _ = (interface.vtable().InitCompositionTarget)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TermCompositionTarget)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStreamMediaType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CompositeImage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRImageCompositor9>();
            let _ = (interface.vtable().InitCompositionDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TermCompositionDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStreamMediaType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CompositeImage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRImagePresenter>();
            let _ = (interface.vtable().StartPresenting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopPresenting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PresentImage)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRImagePresenter9>();
            let _ = (interface.vtable().StartPresenting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopPresenting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PresentImage)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRImagePresenterConfig>();
            let _ = (interface.vtable().SetRenderingPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRenderingPrefs)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRImagePresenterConfig9>();
            let _ = (interface.vtable().SetRenderingPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRenderingPrefs)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRImagePresenterExclModeConfig>();
            let _ = (interface.vtable().SetXlcModeDDObjAndPrimarySurface)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetXlcModeDDObjAndPrimarySurface)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRMixerBitmap>();
            let _ = (interface.vtable().SetAlphaBitmap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateAlphaBitmapParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlphaBitmapParameters)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRMixerBitmap9>();
            let _ = (interface.vtable().SetAlphaBitmap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateAlphaBitmapParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlphaBitmapParameters)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRMixerControl>();
            let _ = (interface.vtable().SetAlpha)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAlpha)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetZOrder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetZOrder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBackgroundClr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackgroundClr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMixingPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMixingPrefs)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRMixerControl9>();
            let _ = (interface.vtable().SetAlpha)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAlpha)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetZOrder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetZOrder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBackgroundClr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackgroundClr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMixingPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMixingPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcAmpControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcAmpControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcAmpControlRange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRMonitorConfig>();
            let _ = (interface.vtable().SetMonitor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMonitor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultMonitor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultMonitor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAvailableMonitors)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRMonitorConfig9>();
            let _ = (interface.vtable().SetMonitor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMonitor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultMonitor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultMonitor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAvailableMonitors)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRSurface>();
            let _ = (interface.vtable().IsSurfaceLocked)(interface.as_raw());
            let _ = (interface.vtable().LockSurface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnlockSurface)(interface.as_raw());
            let _ = (interface.vtable().GetSurface)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRSurface9>();
            let _ = (interface.vtable().IsSurfaceLocked)(interface.as_raw());
            let _ = (interface.vtable().LockSurface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnlockSurface)(interface.as_raw());
            let _ = (interface.vtable().GetSurface)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRSurfaceAllocator>();
            let _ = (interface.vtable().AllocateSurface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FreeSurface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrepareSurface)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AdviseNotify)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRSurfaceAllocator9>();
            let _ = (interface.vtable().InitializeDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TerminateDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSurface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AdviseNotify)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRSurfaceAllocatorEx9>();
            let _ = (interface.vtable().GetSurfaceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRSurfaceAllocatorNotify>();
            let _ = (interface.vtable().AdviseSurfaceAllocator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDDrawDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeDDrawDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RestoreDDrawSurfaces)(interface.as_raw());
            let _ = (interface.vtable().NotifyEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBorderColor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRSurfaceAllocatorNotify9>();
            let _ = (interface.vtable().AdviseSurfaceAllocator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetD3DDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeD3DDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AllocateSurfaceHelper)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRVideoStreamControl>();
            let _ = (interface.vtable().SetColorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStreamActiveState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamActiveState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRVideoStreamControl9>();
            let _ = (interface.vtable().SetStreamActiveState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamActiveState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRWindowlessControl>();
            let _ = (interface.vtable().GetNativeVideoSize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMinIdealVideoSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMaxIdealVideoSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVideoPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAspectRatioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAspectRatioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVideoClippingWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RepaintVideo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisplayModeChanged)(interface.as_raw());
            let _ = (interface.vtable().GetCurrentImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBorderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBorderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetColorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColorKey)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVMRWindowlessControl9>();
            let _ = (interface.vtable().GetNativeVideoSize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMinIdealVideoSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMaxIdealVideoSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVideoPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAspectRatioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAspectRatioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVideoClippingWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RepaintVideo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisplayModeChanged)(interface.as_raw());
            let _ = (interface.vtable().GetCurrentImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBorderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBorderColor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVPBaseConfig>();
            let _ = (interface.vtable().GetConnectInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetConnectInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVPDataInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxPixelRate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InformVPInputFormats)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoFormats)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVideoFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInvertPolarity)(interface.as_raw());
            let _ = (interface.vtable().GetOverlaySurface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDirectDrawKernelHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVideoPortID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDDSurfaceKernelHandles)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSurfaceParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVPBaseNotify>();
            let _ = (interface.vtable().RenegotiateVPParameters)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IVPConfig>();
            let _ = (interface.vtable().IsVPDecimationAllowed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScalingFactors)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVPManager>();
            let _ = (interface.vtable().SetVideoPortIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVideoPortIndex)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVPNotify>();
            let _ = (interface.vtable().SetDeinterlaceMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeinterlaceMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVPNotify2>();
            let _ = (interface.vtable().SetVPSyncMaster)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVPSyncMaster)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVideoFrameStep>();
            let _ = (interface.vtable().Step)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CanStep)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelStep)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IVideoProcAmp>();
            let _ = (interface.vtable().get_BacklightCompensation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_BacklightCompensation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_BacklightCompensation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Brightness)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Brightness)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Brightness)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ColorEnable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_ColorEnable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_ColorEnable)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Contrast)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Contrast)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Contrast)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Gamma)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Gamma)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Gamma)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Saturation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Saturation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Saturation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Sharpness)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Sharpness)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Sharpness)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_WhiteBalance)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_WhiteBalance)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_WhiteBalance)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Gain)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Gain)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Gain)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_Hue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Hue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_Hue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_DigitalMultiplier)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_DigitalMultiplier)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_DigitalMultiplier)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_PowerlineFrequency)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_PowerlineFrequency)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_PowerlineFrequency)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_WhiteBalanceComponent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().put_WhiteBalanceComponent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getRange_WhiteBalanceComponent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVideoWindow>();
            let _ = (interface.vtable().SetCaption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Caption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWindowStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WindowStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWindowStyleEx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WindowStyleEx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoShow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoShow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWindowState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WindowState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackgroundPalette)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackgroundPalette)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Visible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Left)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Top)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Owner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMessageDrain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MessageDrain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BorderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBorderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FullScreenMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFullScreenMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWindowForeground)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyOwnerMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetWindowPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindowPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMinIdealImageSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMaxIdealImageSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRestorePosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HideCursor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsCursorHidden)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMCodecAMVideoAccelerator>();
            let _ = (interface.vtable().SetAcceleratorInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NegotiateConnection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlayerNotify)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMCodecVideoAccelerator>();
            let _ = (interface.vtable().NegotiateConnection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPlayerNotify)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1631,
        "every cataloged Windows.Win32.Media.DirectShow COM method and required base vtable slot was dispatched"
    );
}
