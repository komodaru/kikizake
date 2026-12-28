#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Media::MediaFoundation::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IAdvancedMediaCapture,
    IAdvancedMediaCaptureInitializationSettings,
    IAdvancedMediaCaptureSettings,
    IAudioSourceProvider,
    IClusterDetector,
    ICodecAPI,
    ID3D12VideoDecodeCommandList,
    ID3D12CommandList,
    ID3D12DeviceChild,
    ID3D12Object,
    ID3D12VideoDecodeCommandList1,
    ID3D12VideoDecodeCommandList2,
    ID3D12VideoDecodeCommandList3,
    ID3D12VideoDecoder,
    ID3D12Pageable,
    ID3D12VideoDecoder1,
    ID3D12VideoDecoderHeap,
    ID3D12VideoDecoderHeap1,
    ID3D12VideoDevice,
    ID3D12VideoDevice1,
    ID3D12VideoDevice2,
    ID3D12VideoDevice3,
    ID3D12VideoEncodeCommandList,
    ID3D12VideoEncodeCommandList1,
    ID3D12VideoEncodeCommandList2,
    ID3D12VideoEncodeCommandList3,
    ID3D12VideoEncoder,
    ID3D12VideoEncoderHeap,
    ID3D12VideoExtensionCommand,
    ID3D12VideoMotionEstimator,
    ID3D12VideoMotionVectorHeap,
    ID3D12VideoProcessCommandList,
    ID3D12VideoProcessCommandList1,
    ID3D12VideoProcessCommandList2,
    ID3D12VideoProcessCommandList3,
    ID3D12VideoProcessor,
    ID3D12VideoProcessor1,
    IDXVAHD_Device,
    IDXVAHD_VideoProcessor,
    IDirect3D9ExOverlayExtension,
    IDirect3DAuthenticatedChannel9,
    IDirect3DCryptoSession9,
    IDirect3DDevice9Video,
    IDirect3DDeviceManager9,
    IDirectXVideoAccelerationService,
    IDirectXVideoDecoder,
    IDirectXVideoDecoderService,
    IDirectXVideoMemoryConfiguration,
    IDirectXVideoProcessor,
    IDirectXVideoProcessorService,
    IEVRFilterConfig,
    IEVRFilterConfigEx,
    IEVRTrustedVideoPlugin,
    IEVRVideoStreamControl,
    IFileClient,
    IFileIo,
    IMF2DBuffer,
    IMF2DBuffer2,
    IMFASFContentInfo,
    IMFASFIndexer,
    IMFASFMultiplexer,
    IMFASFMutualExclusion,
    IMFASFProfile,
    IMFAttributes,
    IMFASFSplitter,
    IMFASFStreamConfig,
    IMFASFStreamPrioritization,
    IMFASFStreamSelector,
    IMFActivate,
    IMFAsyncCallback,
    IMFAsyncCallbackLogging,
    IMFAsyncResult,
    IMFAudioMediaType,
    IMFMediaType,
    IMFAudioPolicy,
    IMFAudioStreamVolume,
    IMFBufferListNotify,
    IMFByteStream,
    IMFByteStreamBuffering,
    IMFByteStreamCacheControl,
    IMFByteStreamCacheControl2,
    IMFByteStreamHandler,
    IMFByteStreamProxyClassFactory,
    IMFByteStreamTimeSeek,
    IMFCameraConfigurationManager,
    IMFCameraControlDefaults,
    IMFCameraControlDefaultsCollection,
    IMFCameraControlMonitor,
    IMFCameraControlNotify,
    IMFCameraOcclusionStateMonitor,
    IMFCameraOcclusionStateReport,
    IMFCameraOcclusionStateReportCallback,
    IMFCameraSyncObject,
    IMFCaptureEngine,
    IMFCaptureEngineClassFactory,
    IMFCaptureEngineOnEventCallback,
    IMFCaptureEngineOnSampleCallback,
    IMFCaptureEngineOnSampleCallback2,
    IMFCapturePhotoConfirmation,
    IMFCapturePhotoSink,
    IMFCaptureSink,
    IMFCapturePreviewSink,
    IMFCaptureRecordSink,
    IMFCaptureSink2,
    IMFCaptureSource,
    IMFCdmSuspendNotify,
    IMFClock,
    IMFClockConsumer,
    IMFClockStateSink,
    IMFCollection,
    IMFContentDecryptionModule,
    IMFContentDecryptionModuleAccess,
    IMFContentDecryptionModuleFactory,
    IMFContentDecryptionModuleSession,
    IMFContentDecryptionModuleSessionCallbacks,
    IMFContentDecryptorContext,
    IMFContentEnabler,
    IMFContentProtectionDevice,
    IMFContentProtectionManager,
    IMFD3D12SynchronizationObject,
    IMFD3D12SynchronizationObjectCommands,
    IMFDLNASinkInit,
    IMFDRMNetHelper,
    IMFDXGIBuffer,
    IMFDXGIDeviceManager,
    IMFDXGIDeviceManagerSource,
    IMFDesiredSample,
    IMFDeviceTransform,
    IMFDeviceTransformCallback,
    IMFExtendedCameraControl,
    IMFExtendedCameraController,
    IMFExtendedCameraIntrinsicModel,
    IMFExtendedCameraIntrinsics,
    IMFExtendedCameraIntrinsicsDistortionModel6KT,
    IMFExtendedCameraIntrinsicsDistortionModelArcTan,
    IMFExtendedDRMTypeSupport,
    IMFFieldOfUseMFTUnlock,
    IMFFinalizableMediaSink,
    IMFMediaSink,
    IMFGetService,
    IMFHDCPStatus,
    IMFHttpDownloadRequest,
    IMFHttpDownloadSession,
    IMFHttpDownloadSessionProvider,
    IMFImageSharingEngine,
    IMFImageSharingEngineClassFactory,
    IMFInputTrustAuthority,
    IMFLocalMFTRegistration,
    IMFMediaBuffer,
    IMFMediaEngine,
    IMFMediaEngineAudioEndpointId,
    IMFMediaEngineClassFactory,
    IMFMediaEngineClassFactory2,
    IMFMediaEngineClassFactory3,
    IMFMediaEngineClassFactory4,
    IMFMediaEngineClassFactoryEx,
    IMFMediaEngineEME,
    IMFMediaEngineEMENotify,
    IMFMediaEngineEx,
    IMFMediaEngineExtension,
    IMFMediaEngineNeedKeyNotify,
    IMFMediaEngineNotify,
    IMFMediaEngineOPMInfo,
    IMFMediaEngineProtectedContent,
    IMFMediaEngineSrcElements,
    IMFMediaEngineSrcElementsEx,
    IMFMediaEngineSupportsSourceTransfer,
    IMFMediaEngineTransferSource,
    IMFMediaEngineWebSupport,
    IMFMediaError,
    IMFMediaEvent,
    IMFMediaEventGenerator,
    IMFMediaEventQueue,
    IMFMediaKeySession,
    IMFMediaKeySession2,
    IMFMediaKeySessionNotify,
    IMFMediaKeySessionNotify2,
    IMFMediaKeySystemAccess,
    IMFMediaKeys,
    IMFMediaKeys2,
    IMFMediaSession,
    IMFMediaSharingEngine,
    IMFMediaSharingEngineClassFactory,
    IMFMediaSinkPreroll,
    IMFMediaSource,
    IMFMediaSource2,
    IMFMediaSourceEx,
    IMFMediaSourceExtension,
    IMFMediaSourceExtensionLiveSeekableRange,
    IMFMediaSourceExtensionNotify,
    IMFMediaSourcePresentationProvider,
    IMFMediaSourceTopologyProvider,
    IMFMediaStream,
    IMFMediaStream2,
    IMFMediaStreamSourceSampleRequest,
    IMFMediaTimeRange,
    IMFMediaTypeHandler,
    IMFMetadata,
    IMFMetadataProvider,
    IMFMuxStreamAttributesManager,
    IMFMuxStreamMediaTypeManager,
    IMFMuxStreamSampleManager,
    IMFNetCredential,
    IMFNetCredentialCache,
    IMFNetCredentialManager,
    IMFNetCrossOriginSupport,
    IMFNetProxyLocator,
    IMFNetProxyLocatorFactory,
    IMFNetResourceFilter,
    IMFNetSchemeHandlerConfig,
    IMFObjectReferenceStream,
    IMFOutputPolicy,
    IMFOutputSchema,
    IMFOutputTrustAuthority,
    IMFPMPClient,
    IMFPMPClientApp,
    IMFPMPHost,
    IMFPMPHostApp,
    IMFPMPServer,
    IMFPMediaItem,
    IMFPMediaPlayer,
    IMFPMediaPlayerCallback,
    IMFPluginControl,
    IMFPluginControl2,
    IMFPresentationClock,
    IMFPresentationDescriptor,
    IMFPresentationTimeSource,
    IMFProtectedEnvironmentAccess,
    IMFQualityAdvise,
    IMFQualityAdvise2,
    IMFQualityAdviseLimits,
    IMFQualityManager,
    IMFRateControl,
    IMFRateSupport,
    IMFReadWriteClassFactory,
    IMFRealTimeClient,
    IMFRealTimeClientEx,
    IMFRelativePanelReport,
    IMFRelativePanelWatcher,
    IMFShutdown,
    IMFRemoteAsyncCallback,
    IMFRemoteDesktopPlugin,
    IMFRemoteProxy,
    IMFSAMIStyle,
    IMFSSLCertificateManager,
    IMFSample,
    IMFSampleAllocatorControl,
    IMFSampleGrabberSinkCallback,
    IMFSampleGrabberSinkCallback2,
    IMFSampleOutputStream,
    IMFSampleProtection,
    IMFSaveJob,
    IMFSchemeHandler,
    IMFSecureBuffer,
    IMFSecureChannel,
    IMFSeekInfo,
    IMFSensorActivitiesReport,
    IMFSensorActivitiesReportCallback,
    IMFSensorActivityMonitor,
    IMFSensorActivityReport,
    IMFSensorDevice,
    IMFSensorGroup,
    IMFSensorProcessActivity,
    IMFSensorProfile,
    IMFSensorProfileCollection,
    IMFSensorStream,
    IMFSensorTransformFactory,
    IMFSequencerSource,
    IMFSharingEngineClassFactory,
    IMFSignedLibrary,
    IMFSimpleAudioVolume,
    IMFSinkWriter,
    IMFSinkWriterCallback,
    IMFSinkWriterCallback2,
    IMFSinkWriterEncoderConfig,
    IMFSinkWriterEx,
    IMFSourceBuffer,
    IMFSourceBufferAppendMode,
    IMFSourceBufferList,
    IMFSourceBufferNotify,
    IMFSourceOpenMonitor,
    IMFSourceReader,
    IMFSourceReaderCallback,
    IMFSourceReaderCallback2,
    IMFSourceReaderEx,
    IMFSourceResolver,
    IMFSpatialAudioObjectBuffer,
    IMFSpatialAudioSample,
    IMFStreamDescriptor,
    IMFStreamSink,
    IMFStreamingSinkConfig,
    IMFSystemId,
    IMFTimecodeTranslate,
    IMFTimedText,
    IMFTimedTextBinary,
    IMFTimedTextBouten,
    IMFTimedTextCue,
    IMFTimedTextCueList,
    IMFTimedTextFormattedText,
    IMFTimedTextNotify,
    IMFTimedTextRegion,
    IMFTimedTextRuby,
    IMFTimedTextStyle,
    IMFTimedTextStyle2,
    IMFTimedTextTrack,
    IMFTimedTextTrackList,
    IMFTimer,
    IMFTopoLoader,
    IMFTopology,
    IMFTopologyNode,
    IMFTopologyNodeAttributeEditor,
    IMFTopologyServiceLookup,
    IMFTopologyServiceLookupClient,
    IMFTrackedSample,
    IMFTranscodeProfile,
    IMFTranscodeSinkInfoProvider,
    IMFTransform,
    IMFTrustedInput,
    IMFTrustedOutput,
    IMFVideoCaptureSampleAllocator,
    IMFVideoSampleAllocator,
    IMFVideoDeviceID,
    IMFVideoDisplayControl,
    IMFVideoMediaType,
    IMFVideoMixerBitmap,
    IMFVideoMixerControl,
    IMFVideoMixerControl2,
    IMFVideoPositionMapper,
    IMFVideoPresenter,
    IMFVideoProcessor,
    IMFVideoProcessorControl,
    IMFVideoProcessorControl2,
    IMFVideoProcessorControl3,
    IMFVideoRenderer,
    IMFVideoRendererEffectControl,
    IMFVideoSampleAllocatorCallback,
    IMFVideoSampleAllocatorEx,
    IMFVideoSampleAllocatorNotify,
    IMFVideoSampleAllocatorNotifyEx,
    IMFVirtualCamera,
    IMFWorkQueueServices,
    IMFWorkQueueServicesEx,
    IOPMVideoOutput,
    IPlayToControl,
    IPlayToControlWithCapabilities,
    IPlayToSourceClassFactory,
    IToc,
    ITocCollection,
    ITocEntry,
    ITocEntryList,
    ITocParser,
    IValidateBinding,
    IWMCodecLeakyBucket,
    IWMCodecOutputTimestamp,
    IWMCodecPrivateData,
    IWMCodecProps,
    IWMCodecStrings,
    IWMColorConvProps,
    IWMColorLegalizerProps,
    IWMFrameInterpProps,
    IWMInterlaceProps,
    IWMResamplerProps,
    IWMResizerProps,
    IWMSampleExtensionSupport,
    IWMValidate,
    IWMVideoDecoderHurryup,
    IWMVideoDecoderReconBuffer,
    IWMVideoForceKeyFrame
)]
#[derive(Default)]
struct MediaFoundationContractMock {
    invocations: AtomicUsize,
}

impl MediaFoundationContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IAdvancedMediaCapture_Impl for MediaFoundationContractMock_Impl {
    fn GetAdvancedMediaCaptureSettings(&self) -> windows_core::Result<IAdvancedMediaCaptureSettings> {
        self.not_implemented()
    }
}

impl IAdvancedMediaCaptureInitializationSettings_Impl for MediaFoundationContractMock_Impl {
    fn SetDirectxDeviceManager(&self, value: windows_core::Ref<'_, IMFDXGIDeviceManager>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAdvancedMediaCaptureSettings_Impl for MediaFoundationContractMock_Impl {
    fn GetDirectxDeviceManager(&self) -> windows_core::Result<IMFDXGIDeviceManager> {
        self.not_implemented()
    }
}

impl IAudioSourceProvider_Impl for MediaFoundationContractMock_Impl {
    fn ProvideInput(&self, dwsamplecount: u32, pdwchannelcount: *mut u32, pinterleavedaudiodata: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IClusterDetector_Impl for MediaFoundationContractMock_Impl {
    fn Initialize(&self, wbaseentrylevel: u16, wclusterentrylevel: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Detect(&self, dwmaxnumclusters: u32, fminclusterduration: f32, fmaxclusterduration: f32, psrctoc: windows_core::Ref<'_, IToc>) -> windows_core::Result<IToc> {
        self.not_implemented()
    }
}

impl ICodecAPI_Impl for MediaFoundationContractMock_Impl {
    fn IsSupported(&self, api: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsModifiable(&self, api: *const windows_core::GUID) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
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
    fn RegisterForEvent(&self, api: *const windows_core::GUID, userdata: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterForEvent(&self, api: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllDefaults(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValueWithNotify(&self, api: *const windows_core::GUID, value: *const windows::Win32::System::Variant::VARIANT, changedparam: *mut *mut windows_core::GUID, changedparamcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllDefaultsWithNotify(&self, changedparam: *mut *mut windows_core::GUID, changedparamcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllSettings(&self, __midl__icodecapi0000: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllSettings(&self, __midl__icodecapi0001: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllSettingsWithNotify(&self, __midl__icodecapi0002: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, changedparam: *mut *mut windows_core::GUID, changedparamcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12VideoDecodeCommandList_Impl for MediaFoundationContractMock_Impl {
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self, pallocator: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12CommandAllocator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearState(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ResourceBarrier(&self, numbarriers: u32, pbarriers: *const windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_BARRIER) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn DiscardResource(&self, presource: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, pregion: *const windows::Win32::Graphics::Direct3D12::D3D12_DISCARD_REGION) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn BeginQuery(&self, pqueryheap: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12QueryHeap>, r#type: windows::Win32::Graphics::Direct3D12::D3D12_QUERY_TYPE, index: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn EndQuery(&self, pqueryheap: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12QueryHeap>, r#type: windows::Win32::Graphics::Direct3D12::D3D12_QUERY_TYPE, index: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ResolveQueryData(&self, pqueryheap: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12QueryHeap>, r#type: windows::Win32::Graphics::Direct3D12::D3D12_QUERY_TYPE, startindex: u32, numqueries: u32, pdestinationbuffer: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, aligneddestinationbufferoffset: u64) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn SetPredication(&self, pbuffer: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, alignedbufferoffset: u64, operation: windows::Win32::Graphics::Direct3D12::D3D12_PREDICATION_OP) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn SetMarker(&self, metadata: u32, pdata: *const core::ffi::c_void, size: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn BeginEvent(&self, metadata: u32, pdata: *const core::ffi::c_void, size: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn EndEvent(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn DecodeFrame(&self, pdecoder: windows_core::Ref<'_, ID3D12VideoDecoder>, poutputarguments: *const D3D12_VIDEO_DECODE_OUTPUT_STREAM_ARGUMENTS, pinputarguments: *const D3D12_VIDEO_DECODE_INPUT_STREAM_ARGUMENTS) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn WriteBufferImmediate(&self, count: u32, pparams: *const windows::Win32::Graphics::Direct3D12::D3D12_WRITEBUFFERIMMEDIATE_PARAMETER, pmodes: *const windows::Win32::Graphics::Direct3D12::D3D12_WRITEBUFFERIMMEDIATE_MODE) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ID3D12CommandList_Impl for MediaFoundationContractMock_Impl {
    fn GetType(&self) -> D3D12_COMMAND_LIST_TYPE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ID3D12DeviceChild_Impl for MediaFoundationContractMock_Impl {
    fn GetDevice(&self, riid: *const windows_core::GUID, ppvdevice: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12Object_Impl for MediaFoundationContractMock_Impl {
    fn GetPrivateData(&self, guid: *const windows_core::GUID, pdatasize: *mut u32, pdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPrivateData(&self, guid: *const windows_core::GUID, datasize: u32, pdata: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPrivateDataInterface(&self, guid: *const windows_core::GUID, pdata: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12VideoDecodeCommandList1_Impl for MediaFoundationContractMock_Impl {
    fn DecodeFrame1(&self, pdecoder: windows_core::Ref<'_, ID3D12VideoDecoder>, poutputarguments: *const D3D12_VIDEO_DECODE_OUTPUT_STREAM_ARGUMENTS1, pinputarguments: *const D3D12_VIDEO_DECODE_INPUT_STREAM_ARGUMENTS) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ID3D12VideoDecodeCommandList2_Impl for MediaFoundationContractMock_Impl {
    fn SetProtectedResourceSession(&self, pprotectedresourcesession: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn InitializeExtensionCommand(&self, pextensioncommand: windows_core::Ref<'_, ID3D12VideoExtensionCommand>, pinitializationparameters: *const core::ffi::c_void, initializationparameterssizeinbytes: usize) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ExecuteExtensionCommand(&self, pextensioncommand: windows_core::Ref<'_, ID3D12VideoExtensionCommand>, pexecutionparameters: *const core::ffi::c_void, executionparameterssizeinbytes: usize) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ID3D12VideoDecodeCommandList3_Impl for MediaFoundationContractMock_Impl {
    fn Barrier(&self, numbarriergroups: u32, pbarriergroups: *const windows::Win32::Graphics::Direct3D12::D3D12_BARRIER_GROUP) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ID3D12VideoDecoder_Impl for MediaFoundationContractMock_Impl {
    fn GetDesc(&self) -> D3D12_VIDEO_DECODER_DESC {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ID3D12Pageable_Impl for MediaFoundationContractMock_Impl {
}

impl ID3D12VideoDecoder1_Impl for MediaFoundationContractMock_Impl {
    fn GetProtectedResourceSession(&self, riid: *const windows_core::GUID, ppprotectedsession: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12VideoDecoderHeap_Impl for MediaFoundationContractMock_Impl {
    fn GetDesc(&self) -> D3D12_VIDEO_DECODER_HEAP_DESC {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ID3D12VideoDecoderHeap1_Impl for MediaFoundationContractMock_Impl {
    fn GetProtectedResourceSession(&self, riid: *const windows_core::GUID, ppprotectedsession: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12VideoDevice_Impl for MediaFoundationContractMock_Impl {
    fn CheckFeatureSupport(&self, featurevideo: D3D12_FEATURE_VIDEO, pfeaturesupportdata: *mut core::ffi::c_void, featuresupportdatasize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVideoDecoder(&self, pdesc: *const D3D12_VIDEO_DECODER_DESC, riid: *const windows_core::GUID, ppvideodecoder: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVideoDecoderHeap(&self, pvideodecoderheapdesc: *const D3D12_VIDEO_DECODER_HEAP_DESC, riid: *const windows_core::GUID, ppvideodecoderheap: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVideoProcessor(&self, nodemask: u32, poutputstreamdesc: *const D3D12_VIDEO_PROCESS_OUTPUT_STREAM_DESC, numinputstreamdescs: u32, pinputstreamdescs: *const D3D12_VIDEO_PROCESS_INPUT_STREAM_DESC, riid: *const windows_core::GUID, ppvideoprocessor: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12VideoDevice1_Impl for MediaFoundationContractMock_Impl {
    fn CreateVideoMotionEstimator(&self, pdesc: *const D3D12_VIDEO_MOTION_ESTIMATOR_DESC, pprotectedresourcesession: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>, riid: *const windows_core::GUID, ppvideomotionestimator: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVideoMotionVectorHeap(&self, pdesc: *const D3D12_VIDEO_MOTION_VECTOR_HEAP_DESC, pprotectedresourcesession: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>, riid: *const windows_core::GUID, ppvideomotionvectorheap: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12VideoDevice2_Impl for MediaFoundationContractMock_Impl {
    fn CreateVideoDecoder1(&self, pdesc: *const D3D12_VIDEO_DECODER_DESC, pprotectedresourcesession: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>, riid: *const windows_core::GUID, ppvideodecoder: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVideoDecoderHeap1(&self, pvideodecoderheapdesc: *const D3D12_VIDEO_DECODER_HEAP_DESC, pprotectedresourcesession: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>, riid: *const windows_core::GUID, ppvideodecoderheap: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVideoProcessor1(&self, nodemask: u32, poutputstreamdesc: *const D3D12_VIDEO_PROCESS_OUTPUT_STREAM_DESC, numinputstreamdescs: u32, pinputstreamdescs: *const D3D12_VIDEO_PROCESS_INPUT_STREAM_DESC, pprotectedresourcesession: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>, riid: *const windows_core::GUID, ppvideoprocessor: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVideoExtensionCommand(&self, pdesc: *const D3D12_VIDEO_EXTENSION_COMMAND_DESC, pcreationparameters: *const core::ffi::c_void, creationparametersdatasizeinbytes: usize, pprotectedresourcesession: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>, riid: *const windows_core::GUID, ppvideoextensioncommand: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteExtensionCommand(&self, pextensioncommand: windows_core::Ref<'_, ID3D12VideoExtensionCommand>, pexecutionparameters: *const core::ffi::c_void, executionparameterssizeinbytes: usize, poutputdata: *mut core::ffi::c_void, outputdatasizeinbytes: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12VideoDevice3_Impl for MediaFoundationContractMock_Impl {
    fn CreateVideoEncoder(&self, pdesc: *const D3D12_VIDEO_ENCODER_DESC, riid: *const windows_core::GUID, ppvideoencoder: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVideoEncoderHeap(&self, pdesc: *const D3D12_VIDEO_ENCODER_HEAP_DESC, riid: *const windows_core::GUID, ppvideoencoderheap: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12VideoEncodeCommandList_Impl for MediaFoundationContractMock_Impl {
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self, pallocator: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12CommandAllocator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearState(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ResourceBarrier(&self, numbarriers: u32, pbarriers: *const windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_BARRIER) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn DiscardResource(&self, presource: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, pregion: *const windows::Win32::Graphics::Direct3D12::D3D12_DISCARD_REGION) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn BeginQuery(&self, pqueryheap: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12QueryHeap>, r#type: windows::Win32::Graphics::Direct3D12::D3D12_QUERY_TYPE, index: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn EndQuery(&self, pqueryheap: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12QueryHeap>, r#type: windows::Win32::Graphics::Direct3D12::D3D12_QUERY_TYPE, index: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ResolveQueryData(&self, pqueryheap: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12QueryHeap>, r#type: windows::Win32::Graphics::Direct3D12::D3D12_QUERY_TYPE, startindex: u32, numqueries: u32, pdestinationbuffer: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, aligneddestinationbufferoffset: u64) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn SetPredication(&self, pbuffer: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, alignedbufferoffset: u64, operation: windows::Win32::Graphics::Direct3D12::D3D12_PREDICATION_OP) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn SetMarker(&self, metadata: u32, pdata: *const core::ffi::c_void, size: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn BeginEvent(&self, metadata: u32, pdata: *const core::ffi::c_void, size: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn EndEvent(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn EstimateMotion(&self, pmotionestimator: windows_core::Ref<'_, ID3D12VideoMotionEstimator>, poutputarguments: *const D3D12_VIDEO_MOTION_ESTIMATOR_OUTPUT, pinputarguments: *const D3D12_VIDEO_MOTION_ESTIMATOR_INPUT) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ResolveMotionVectorHeap(&self, poutputarguments: *const D3D12_RESOLVE_VIDEO_MOTION_VECTOR_HEAP_OUTPUT, pinputarguments: *const D3D12_RESOLVE_VIDEO_MOTION_VECTOR_HEAP_INPUT) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn WriteBufferImmediate(&self, count: u32, pparams: *const windows::Win32::Graphics::Direct3D12::D3D12_WRITEBUFFERIMMEDIATE_PARAMETER, pmodes: *const windows::Win32::Graphics::Direct3D12::D3D12_WRITEBUFFERIMMEDIATE_MODE) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn SetProtectedResourceSession(&self, pprotectedresourcesession: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ID3D12VideoEncodeCommandList1_Impl for MediaFoundationContractMock_Impl {
    fn InitializeExtensionCommand(&self, pextensioncommand: windows_core::Ref<'_, ID3D12VideoExtensionCommand>, pinitializationparameters: *const core::ffi::c_void, initializationparameterssizeinbytes: usize) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ExecuteExtensionCommand(&self, pextensioncommand: windows_core::Ref<'_, ID3D12VideoExtensionCommand>, pexecutionparameters: *const core::ffi::c_void, executionparameterssizeinbytes: usize) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ID3D12VideoEncodeCommandList2_Impl for MediaFoundationContractMock_Impl {
    fn EncodeFrame(&self, pencoder: windows_core::Ref<'_, ID3D12VideoEncoder>, pheap: windows_core::Ref<'_, ID3D12VideoEncoderHeap>, pinputarguments: *const D3D12_VIDEO_ENCODER_ENCODEFRAME_INPUT_ARGUMENTS, poutputarguments: *const D3D12_VIDEO_ENCODER_ENCODEFRAME_OUTPUT_ARGUMENTS) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ResolveEncoderOutputMetadata(&self, pinputarguments: *const D3D12_VIDEO_ENCODER_RESOLVE_METADATA_INPUT_ARGUMENTS, poutputarguments: *const D3D12_VIDEO_ENCODER_RESOLVE_METADATA_OUTPUT_ARGUMENTS) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ID3D12VideoEncodeCommandList3_Impl for MediaFoundationContractMock_Impl {
    fn Barrier(&self, numbarriergroups: u32, pbarriergroups: *const windows::Win32::Graphics::Direct3D12::D3D12_BARRIER_GROUP) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ID3D12VideoEncoder_Impl for MediaFoundationContractMock_Impl {
    fn GetNodeMask(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetEncoderFlags(&self) -> D3D12_VIDEO_ENCODER_FLAGS {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetCodec(&self) -> D3D12_VIDEO_ENCODER_CODEC {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetCodecProfile(&self, dstprofile: &D3D12_VIDEO_ENCODER_PROFILE_DESC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodecConfiguration(&self, dstcodecconfig: &D3D12_VIDEO_ENCODER_CODEC_CONFIGURATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputFormat(&self) -> windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetMaxMotionEstimationPrecision(&self) -> D3D12_VIDEO_ENCODER_MOTION_ESTIMATION_PRECISION_MODE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ID3D12VideoEncoderHeap_Impl for MediaFoundationContractMock_Impl {
    fn GetNodeMask(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetEncoderHeapFlags(&self) -> D3D12_VIDEO_ENCODER_HEAP_FLAGS {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetCodec(&self) -> D3D12_VIDEO_ENCODER_CODEC {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetCodecProfile(&self, dstprofile: &D3D12_VIDEO_ENCODER_PROFILE_DESC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodecLevel(&self, dstlevel: &D3D12_VIDEO_ENCODER_LEVEL_SETTING) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResolutionListCount(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetResolutionList(&self, resolutionslistcount: u32, presolutionlist: *mut D3D12_VIDEO_ENCODER_PICTURE_RESOLUTION_DESC) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12VideoExtensionCommand_Impl for MediaFoundationContractMock_Impl {
    fn GetDesc(&self) -> D3D12_VIDEO_EXTENSION_COMMAND_DESC {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetProtectedResourceSession(&self, riid: *const windows_core::GUID, ppprotectedsession: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12VideoMotionEstimator_Impl for MediaFoundationContractMock_Impl {
    fn GetDesc(&self) -> D3D12_VIDEO_MOTION_ESTIMATOR_DESC {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetProtectedResourceSession(&self, riid: *const windows_core::GUID, ppprotectedsession: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12VideoMotionVectorHeap_Impl for MediaFoundationContractMock_Impl {
    fn GetDesc(&self) -> D3D12_VIDEO_MOTION_VECTOR_HEAP_DESC {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetProtectedResourceSession(&self, riid: *const windows_core::GUID, ppprotectedsession: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ID3D12VideoProcessCommandList_Impl for MediaFoundationContractMock_Impl {
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self, pallocator: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12CommandAllocator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearState(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ResourceBarrier(&self, numbarriers: u32, pbarriers: *const windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_BARRIER) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn DiscardResource(&self, presource: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, pregion: *const windows::Win32::Graphics::Direct3D12::D3D12_DISCARD_REGION) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn BeginQuery(&self, pqueryheap: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12QueryHeap>, r#type: windows::Win32::Graphics::Direct3D12::D3D12_QUERY_TYPE, index: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn EndQuery(&self, pqueryheap: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12QueryHeap>, r#type: windows::Win32::Graphics::Direct3D12::D3D12_QUERY_TYPE, index: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ResolveQueryData(&self, pqueryheap: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12QueryHeap>, r#type: windows::Win32::Graphics::Direct3D12::D3D12_QUERY_TYPE, startindex: u32, numqueries: u32, pdestinationbuffer: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, aligneddestinationbufferoffset: u64) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn SetPredication(&self, pbuffer: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12Resource>, alignedbufferoffset: u64, operation: windows::Win32::Graphics::Direct3D12::D3D12_PREDICATION_OP) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn SetMarker(&self, metadata: u32, pdata: *const core::ffi::c_void, size: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn BeginEvent(&self, metadata: u32, pdata: *const core::ffi::c_void, size: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn EndEvent(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ProcessFrames(&self, pvideoprocessor: windows_core::Ref<'_, ID3D12VideoProcessor>, poutputarguments: *const D3D12_VIDEO_PROCESS_OUTPUT_STREAM_ARGUMENTS, numinputstreams: u32, pinputarguments: *const D3D12_VIDEO_PROCESS_INPUT_STREAM_ARGUMENTS) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn WriteBufferImmediate(&self, count: u32, pparams: *const windows::Win32::Graphics::Direct3D12::D3D12_WRITEBUFFERIMMEDIATE_PARAMETER, pmodes: *const windows::Win32::Graphics::Direct3D12::D3D12_WRITEBUFFERIMMEDIATE_MODE) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ID3D12VideoProcessCommandList1_Impl for MediaFoundationContractMock_Impl {
    fn ProcessFrames1(&self, pvideoprocessor: windows_core::Ref<'_, ID3D12VideoProcessor>, poutputarguments: *const D3D12_VIDEO_PROCESS_OUTPUT_STREAM_ARGUMENTS, numinputstreams: u32, pinputarguments: *const D3D12_VIDEO_PROCESS_INPUT_STREAM_ARGUMENTS1) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ID3D12VideoProcessCommandList2_Impl for MediaFoundationContractMock_Impl {
    fn SetProtectedResourceSession(&self, pprotectedresourcesession: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn InitializeExtensionCommand(&self, pextensioncommand: windows_core::Ref<'_, ID3D12VideoExtensionCommand>, pinitializationparameters: *const core::ffi::c_void, initializationparameterssizeinbytes: usize) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ExecuteExtensionCommand(&self, pextensioncommand: windows_core::Ref<'_, ID3D12VideoExtensionCommand>, pexecutionparameters: *const core::ffi::c_void, executionparameterssizeinbytes: usize) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ID3D12VideoProcessCommandList3_Impl for MediaFoundationContractMock_Impl {
    fn Barrier(&self, numbarriergroups: u32, pbarriergroups: *const windows::Win32::Graphics::Direct3D12::D3D12_BARRIER_GROUP) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ID3D12VideoProcessor_Impl for MediaFoundationContractMock_Impl {
    fn GetNodeMask(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetNumInputStreamDescs(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetInputStreamDescs(&self, numinputstreamdescs: u32, pinputstreamdescs: *mut D3D12_VIDEO_PROCESS_INPUT_STREAM_DESC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputStreamDesc(&self) -> D3D12_VIDEO_PROCESS_OUTPUT_STREAM_DESC {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ID3D12VideoProcessor1_Impl for MediaFoundationContractMock_Impl {
    fn GetProtectedResourceSession(&self, riid: *const windows_core::GUID, ppprotectedsession: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDXVAHD_Device_Impl for MediaFoundationContractMock_Impl {
    fn CreateVideoSurface(&self, width: u32, height: u32, format: windows::Win32::Graphics::Direct3D9::D3DFORMAT, pool: windows::Win32::Graphics::Direct3D9::D3DPOOL, usage: u32, r#type: DXVAHD_SURFACE_TYPE, numsurfaces: u32, ppsurfaces: *mut Option<windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, psharedhandle: *mut windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorDeviceCaps(&self, pcaps: *mut DXVAHD_VPDEVCAPS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorOutputFormats(&self, count: u32, pformats: *mut windows::Win32::Graphics::Direct3D9::D3DFORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorInputFormats(&self, count: u32, pformats: *mut windows::Win32::Graphics::Direct3D9::D3DFORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorCaps(&self, count: u32, pcaps: *mut DXVAHD_VPCAPS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorCustomRates(&self, pvpguid: *const windows_core::GUID, count: u32, prates: *mut DXVAHD_CUSTOM_RATE_DATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorFilterRange(&self, filter: DXVAHD_FILTER) -> windows_core::Result<DXVAHD_FILTER_RANGE_DATA> {
        self.not_implemented()
    }
    fn CreateVideoProcessor(&self, pvpguid: *const windows_core::GUID) -> windows_core::Result<IDXVAHD_VideoProcessor> {
        self.not_implemented()
    }
}

impl IDXVAHD_VideoProcessor_Impl for MediaFoundationContractMock_Impl {
    fn SetVideoProcessBltState(&self, state: DXVAHD_BLT_STATE, datasize: u32, pdata: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessBltState(&self, state: DXVAHD_BLT_STATE, datasize: u32, pdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVideoProcessStreamState(&self, streamnumber: u32, state: DXVAHD_STREAM_STATE, datasize: u32, pdata: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessStreamState(&self, streamnumber: u32, state: DXVAHD_STREAM_STATE, datasize: u32, pdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VideoProcessBltHD(&self, poutputsurface: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, outputframe: u32, streamcount: u32, pstreams: *const DXVAHD_STREAM_DATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirect3D9ExOverlayExtension_Impl for MediaFoundationContractMock_Impl {
    fn CheckDeviceOverlayType(&self, adapter: u32, devtype: windows::Win32::Graphics::Direct3D9::D3DDEVTYPE, overlaywidth: u32, overlayheight: u32, overlayformat: windows::Win32::Graphics::Direct3D9::D3DFORMAT, pdisplaymode: *mut windows::Win32::Graphics::Direct3D9::D3DDISPLAYMODEEX, displayrotation: windows::Win32::Graphics::Direct3D9::D3DDISPLAYROTATION, poverlaycaps: *mut D3DOVERLAYCAPS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirect3DAuthenticatedChannel9_Impl for MediaFoundationContractMock_Impl {
    fn GetCertificateSize(&self, pcertificatesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCertificate(&self, certifactesize: u32, ppcertificate: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NegotiateKeyExchange(&self, datasize: u32, pdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Query(&self, inputsize: u32, pinput: *const core::ffi::c_void, outputsize: u32, poutput: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Configure(&self, inputsize: u32, pinput: *const core::ffi::c_void, poutput: *mut windows::Win32::Graphics::Direct3D9::D3DAUTHENTICATEDCHANNEL_CONFIGURE_OUTPUT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirect3DCryptoSession9_Impl for MediaFoundationContractMock_Impl {
    fn GetCertificateSize(&self, pcertificatesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCertificate(&self, certifactesize: u32, ppcertificate: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NegotiateKeyExchange(&self, datasize: u32, pdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncryptionBlt(&self, psrcsurface: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, pdstsurface: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, dstsurfacesize: u32, piv: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DecryptionBlt(&self, psrcsurface: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, pdstsurface: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, srcsurfacesize: u32, pencryptedblockinfo: *mut windows::Win32::Graphics::Direct3D9::D3DENCRYPTED_BLOCK_INFO, pcontentkey: *mut core::ffi::c_void, piv: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSurfacePitch(&self, psrcsurface: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, psurfacepitch: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartSessionKeyRefresh(&self, prandomnumber: *mut core::ffi::c_void, randomnumbersize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FinishSessionKeyRefresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEncryptionBltKey(&self, preadbackkey: *mut core::ffi::c_void, keysize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirect3DDevice9Video_Impl for MediaFoundationContractMock_Impl {
    fn GetContentProtectionCaps(&self, pcryptotype: *const windows_core::GUID, pdecodeprofile: *const windows_core::GUID, pcaps: *mut D3DCONTENTPROTECTIONCAPS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateAuthenticatedChannel(&self, channeltype: windows::Win32::Graphics::Direct3D9::D3DAUTHENTICATEDCHANNELTYPE, ppauthenticatedchannel: windows_core::OutRef<'_, IDirect3DAuthenticatedChannel9>, pchannelhandle: *mut windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateCryptoSession(&self, pcryptotype: *const windows_core::GUID, pdecodeprofile: *const windows_core::GUID, ppcryptosession: windows_core::OutRef<'_, IDirect3DCryptoSession9>, pcryptohandle: *mut windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirect3DDeviceManager9_Impl for MediaFoundationContractMock_Impl {
    fn ResetDevice(&self, pdevice: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D9::IDirect3DDevice9>, resettoken: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDeviceHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
    fn CloseDeviceHandle(&self, hdevice: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TestDevice(&self, hdevice: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LockDevice(&self, hdevice: windows::Win32::Foundation::HANDLE, ppdevice: windows_core::OutRef<'_, windows::Win32::Graphics::Direct3D9::IDirect3DDevice9>, fblock: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnlockDevice(&self, hdevice: windows::Win32::Foundation::HANDLE, fsavestate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoService(&self, hdevice: windows::Win32::Foundation::HANDLE, riid: *const windows_core::GUID, ppservice: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirectXVideoAccelerationService_Impl for MediaFoundationContractMock_Impl {
    fn CreateSurface(&self, width: u32, height: u32, backbuffers: u32, format: windows::Win32::Graphics::Direct3D9::D3DFORMAT, pool: windows::Win32::Graphics::Direct3D9::D3DPOOL, usage: u32, dxvatype: &DXVA2_VideoRenderTargetType, ppsurface: windows_core::OutRef<'_, windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, psharedhandle: *mut windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirectXVideoDecoder_Impl for MediaFoundationContractMock_Impl {
    fn GetVideoDecoderService(&self) -> windows_core::Result<IDirectXVideoDecoderService> {
        self.not_implemented()
    }
    fn GetCreationParameters(&self, pdeviceguid: *mut windows_core::GUID, pvideodesc: *mut DXVA2_VideoDesc, pconfig: *mut DXVA2_ConfigPictureDecode, pdecoderrendertargets: *mut *mut Option<windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, pnumsurfaces: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBuffer(&self, buffertype: &DXVA2_BufferfType, ppbuffer: *mut *mut core::ffi::c_void, pbuffersize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseBuffer(&self, buffertype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginFrame(&self, prendertarget: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, pvpvpdata: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndFrame(&self, phandlecomplete: *mut windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self, pexecuteparams: *const DXVA2_DecodeExecuteParams) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirectXVideoDecoderService_Impl for MediaFoundationContractMock_Impl {
    fn GetDecoderDeviceGuids(&self, pcount: *mut u32, pguids: *mut *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDecoderRenderTargets(&self, guid: *const windows_core::GUID, pcount: *mut u32, pformats: *mut *mut windows::Win32::Graphics::Direct3D9::D3DFORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDecoderConfigurations(&self, guid: *const windows_core::GUID, pvideodesc: *const DXVA2_VideoDesc, preserved: *const core::ffi::c_void, pcount: *mut u32, ppconfigs: *mut *mut DXVA2_ConfigPictureDecode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateVideoDecoder(&self, guid: *const windows_core::GUID, pvideodesc: *const DXVA2_VideoDesc, pconfig: *const DXVA2_ConfigPictureDecode, ppdecoderrendertargets: *const Option<windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, numrendertargets: u32) -> windows_core::Result<IDirectXVideoDecoder> {
        self.not_implemented()
    }
}

impl IDirectXVideoMemoryConfiguration_Impl for MediaFoundationContractMock_Impl {
    fn GetAvailableSurfaceTypeByIndex(&self, dwtypeindex: u32) -> windows_core::Result<DXVA2_SurfaceType> {
        self.not_implemented()
    }
    fn SetSurfaceType(&self, dwtype: DXVA2_SurfaceType) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirectXVideoProcessor_Impl for MediaFoundationContractMock_Impl {
    fn GetVideoProcessorService(&self) -> windows_core::Result<IDirectXVideoProcessorService> {
        self.not_implemented()
    }
    fn GetCreationParameters(&self, pdeviceguid: *mut windows_core::GUID, pvideodesc: *mut DXVA2_VideoDesc, prendertargetformat: *mut windows::Win32::Graphics::Direct3D9::D3DFORMAT, pmaxnumsubstreams: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorCaps(&self, pcaps: *mut DXVA2_VideoProcessorCaps) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcAmpRange(&self, procampcap: u32) -> windows_core::Result<DXVA2_ValueRange> {
        self.not_implemented()
    }
    fn GetFilterPropertyRange(&self, filtersetting: u32) -> windows_core::Result<DXVA2_ValueRange> {
        self.not_implemented()
    }
    fn VideoProcessBlt(&self, prendertarget: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D9::IDirect3DSurface9>, pbltparams: *const DXVA2_VideoProcessBltParams, psamples: *const DXVA2_VideoSample, numsamples: u32, phandlecomplete: *mut windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirectXVideoProcessorService_Impl for MediaFoundationContractMock_Impl {
    fn RegisterVideoProcessorSoftwareDevice(&self, pcallbacks: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorDeviceGuids(&self, pvideodesc: *const DXVA2_VideoDesc, pcount: *mut u32, pguids: *mut *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorRenderTargets(&self, videoprocdeviceguid: *const windows_core::GUID, pvideodesc: *const DXVA2_VideoDesc, pcount: *mut u32, pformats: *mut *mut windows::Win32::Graphics::Direct3D9::D3DFORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorSubStreamFormats(&self, videoprocdeviceguid: *const windows_core::GUID, pvideodesc: *const DXVA2_VideoDesc, rendertargetformat: windows::Win32::Graphics::Direct3D9::D3DFORMAT, pcount: *mut u32, pformats: *mut *mut windows::Win32::Graphics::Direct3D9::D3DFORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorCaps(&self, videoprocdeviceguid: *const windows_core::GUID, pvideodesc: *const DXVA2_VideoDesc, rendertargetformat: windows::Win32::Graphics::Direct3D9::D3DFORMAT, pcaps: *mut DXVA2_VideoProcessorCaps) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcAmpRange(&self, videoprocdeviceguid: *const windows_core::GUID, pvideodesc: *const DXVA2_VideoDesc, rendertargetformat: windows::Win32::Graphics::Direct3D9::D3DFORMAT, procampcap: u32) -> windows_core::Result<DXVA2_ValueRange> {
        self.not_implemented()
    }
    fn GetFilterPropertyRange(&self, videoprocdeviceguid: *const windows_core::GUID, pvideodesc: *const DXVA2_VideoDesc, rendertargetformat: windows::Win32::Graphics::Direct3D9::D3DFORMAT, filtersetting: u32) -> windows_core::Result<DXVA2_ValueRange> {
        self.not_implemented()
    }
    fn CreateVideoProcessor(&self, videoprocdeviceguid: *const windows_core::GUID, pvideodesc: *const DXVA2_VideoDesc, rendertargetformat: windows::Win32::Graphics::Direct3D9::D3DFORMAT, maxnumsubstreams: u32) -> windows_core::Result<IDirectXVideoProcessor> {
        self.not_implemented()
    }
}

impl IEVRFilterConfig_Impl for MediaFoundationContractMock_Impl {
    fn SetNumberOfStreams(&self, dwmaxstreams: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberOfStreams(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEVRFilterConfigEx_Impl for MediaFoundationContractMock_Impl {
    fn SetConfigPrefs(&self, dwconfigflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConfigPrefs(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEVRTrustedVideoPlugin_Impl for MediaFoundationContractMock_Impl {
    fn IsInTrustedVideoMode(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CanConstrict(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetConstriction(&self, dwkpix: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableImageExport(&self, bdisable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEVRVideoStreamControl_Impl for MediaFoundationContractMock_Impl {
    fn SetStreamActiveState(&self, factive: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamActiveState(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IFileClient_Impl for MediaFoundationContractMock_Impl {
    fn GetObjectDiskSize(&self, pqwsize: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Write(&self, pfio: windows_core::Ref<'_, IFileIo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Read(&self, pfio: windows_core::Ref<'_, IFileIo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFileIo_Impl for MediaFoundationContractMock_Impl {
    fn Initialize(&self, eaccessmode: FILE_ACCESSMODE, eopenmode: FILE_OPENMODE, pwszfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLength(&self, pqwlength: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLength(&self, qwlength: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentPosition(&self, pqwposition: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCurrentPosition(&self, qwposition: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEndOfStream(&self, pbendofstream: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Read(&self, pbt: *mut u8, ul: u32, pulread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Write(&self, pbt: *mut u8, ul: u32, pulwritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Seek(&self, eseekorigin: SEEK_ORIGIN, qwseekoffset: u64, dwseekflags: u32, pqwcurrentposition: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMF2DBuffer_Impl for MediaFoundationContractMock_Impl {
    fn Lock2D(&self, ppbscanline0: *mut *mut u8, plpitch: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unlock2D(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScanline0AndPitch(&self, pbscanline0: *mut *mut u8, plpitch: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsContiguousFormat(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetContiguousLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ContiguousCopyTo(&self, pbdestbuffer: *mut u8, cbdestbuffer: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContiguousCopyFrom(&self, pbsrcbuffer: *const u8, cbsrcbuffer: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMF2DBuffer2_Impl for MediaFoundationContractMock_Impl {
    fn Lock2DSize(&self, lockflags: MF2DBuffer_LockFlags, ppbscanline0: *mut *mut u8, plpitch: *mut i32, ppbbufferstart: *mut *mut u8, pcbbufferlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Copy2DTo(&self, pdestbuffer: windows_core::Ref<'_, IMF2DBuffer2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFASFContentInfo_Impl for MediaFoundationContractMock_Impl {
    fn GetHeaderSize(&self, pistartofcontent: windows_core::Ref<'_, IMFMediaBuffer>) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn ParseHeader(&self, piheaderbuffer: windows_core::Ref<'_, IMFMediaBuffer>, cboffsetwithinheader: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateHeader(&self, piheader: windows_core::Ref<'_, IMFMediaBuffer>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProfile(&self) -> windows_core::Result<IMFASFProfile> {
        self.not_implemented()
    }
    fn SetProfile(&self, piprofile: windows_core::Ref<'_, IMFASFProfile>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GeneratePresentationDescriptor(&self) -> windows_core::Result<IMFPresentationDescriptor> {
        self.not_implemented()
    }
    fn GetEncodingConfigurationPropertyStore(&self, wstreamnumber: u16) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore> {
        self.not_implemented()
    }
}

impl IMFASFIndexer_Impl for MediaFoundationContractMock_Impl {
    fn SetFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Initialize(&self, picontentinfo: windows_core::Ref<'_, IMFASFContentInfo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIndexPosition(&self, picontentinfo: windows_core::Ref<'_, IMFASFContentInfo>) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetIndexByteStreams(&self, ppibytestreams: *const Option<IMFByteStream>, cbytestreams: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIndexByteStreamCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetIndexStatus(&self, pindexidentifier: *const ASF_INDEX_IDENTIFIER, pfisindexed: *mut windows_core::BOOL, pbindexdescriptor: *mut u8, pcbindexdescriptor: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIndexStatus(&self, pbindexdescriptor: *const u8, cbindexdescriptor: u32, fgenerateindex: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSeekPositionForValue(&self, pvarvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pindexidentifier: *const ASF_INDEX_IDENTIFIER, pcboffsetwithindata: *mut u64, phnsapproxtime: *mut i64, pdwpayloadnumberofstreamwithinpacket: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateIndexEntries(&self, piasfpacketsample: windows_core::Ref<'_, IMFSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitIndex(&self, picontentinfo: windows_core::Ref<'_, IMFASFContentInfo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIndexWriteSpace(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetCompletedIndex(&self, piindexbuffer: windows_core::Ref<'_, IMFMediaBuffer>, cboffsetwithinindex: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFASFMultiplexer_Impl for MediaFoundationContractMock_Impl {
    fn Initialize(&self, picontentinfo: windows_core::Ref<'_, IMFASFContentInfo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ProcessSample(&self, wstreamnumber: u16, pisample: windows_core::Ref<'_, IMFSample>, hnstimestampadjust: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextPacket(&self, pdwstatusflags: *mut u32, ppipacket: windows_core::OutRef<'_, IMFSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn End(&self, picontentinfo: windows_core::Ref<'_, IMFASFContentInfo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatistics(&self, wstreamnumber: u16) -> windows_core::Result<ASF_MUX_STATISTICS> {
        self.not_implemented()
    }
    fn SetSyncTolerance(&self, mssynctolerance: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFASFMutualExclusion_Impl for MediaFoundationContractMock_Impl {
    fn GetType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetType(&self, guidtype: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecordCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStreamsForRecord(&self, dwrecordnumber: u32, pwstreamnumarray: *mut u16, pcstreams: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStreamForRecord(&self, dwrecordnumber: u32, wstreamnumber: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStreamFromRecord(&self, dwrecordnumber: u32, wstreamnumber: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveRecord(&self, dwrecordnumber: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRecord(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IMFASFMutualExclusion> {
        self.not_implemented()
    }
}

impl IMFASFProfile_Impl for MediaFoundationContractMock_Impl {
    fn GetStreamCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStream(&self, dwstreamindex: u32, pwstreamnumber: *mut u16, ppistream: windows_core::OutRef<'_, IMFASFStreamConfig>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamByNumber(&self, wstreamnumber: u16) -> windows_core::Result<IMFASFStreamConfig> {
        self.not_implemented()
    }
    fn SetStream(&self, pistream: windows_core::Ref<'_, IMFASFStreamConfig>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStream(&self, wstreamnumber: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateStream(&self, pimediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<IMFASFStreamConfig> {
        self.not_implemented()
    }
    fn GetMutualExclusionCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMutualExclusion(&self, dwmutexindex: u32) -> windows_core::Result<IMFASFMutualExclusion> {
        self.not_implemented()
    }
    fn AddMutualExclusion(&self, pimutex: windows_core::Ref<'_, IMFASFMutualExclusion>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveMutualExclusion(&self, dwmutexindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateMutualExclusion(&self) -> windows_core::Result<IMFASFMutualExclusion> {
        self.not_implemented()
    }
    fn GetStreamPrioritization(&self) -> windows_core::Result<IMFASFStreamPrioritization> {
        self.not_implemented()
    }
    fn AddStreamPrioritization(&self, pistreamprioritization: windows_core::Ref<'_, IMFASFStreamPrioritization>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStreamPrioritization(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateStreamPrioritization(&self) -> windows_core::Result<IMFASFStreamPrioritization> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IMFASFProfile> {
        self.not_implemented()
    }
}

impl IMFAttributes_Impl for MediaFoundationContractMock_Impl {
    fn GetItem(&self, guidkey: *const windows_core::GUID, pvalue: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemType(&self, guidkey: *const windows_core::GUID) -> windows_core::Result<MF_ATTRIBUTE_TYPE> {
        self.not_implemented()
    }
    fn CompareItem(&self, guidkey: *const windows_core::GUID, value: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Compare(&self, ptheirs: windows_core::Ref<'_, IMFAttributes>, matchtype: MF_ATTRIBUTES_MATCH_TYPE) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetUINT32(&self, guidkey: *const windows_core::GUID) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetUINT64(&self, guidkey: *const windows_core::GUID) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetDouble(&self, guidkey: *const windows_core::GUID) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetGUID(&self, guidkey: *const windows_core::GUID) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetStringLength(&self, guidkey: *const windows_core::GUID) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetString(&self, guidkey: *const windows_core::GUID, pwszvalue: windows_core::PWSTR, cchbufsize: u32, pcchlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllocatedString(&self, guidkey: *const windows_core::GUID, ppwszvalue: *mut windows_core::PWSTR, pcchlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBlobSize(&self, guidkey: *const windows_core::GUID) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBlob(&self, guidkey: *const windows_core::GUID, pbuf: *mut u8, cbbufsize: u32, pcbblobsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllocatedBlob(&self, guidkey: *const windows_core::GUID, ppbuf: *mut *mut u8, pcbsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUnknown(&self, guidkey: *const windows_core::GUID, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetItem(&self, guidkey: *const windows_core::GUID, value: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteItem(&self, guidkey: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAllItems(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUINT32(&self, guidkey: *const windows_core::GUID, unvalue: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUINT64(&self, guidkey: *const windows_core::GUID, unvalue: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDouble(&self, guidkey: *const windows_core::GUID, fvalue: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGUID(&self, guidkey: *const windows_core::GUID, guidvalue: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetString(&self, guidkey: *const windows_core::GUID, wszvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBlob(&self, guidkey: *const windows_core::GUID, pbuf: *const u8, cbbufsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUnknown(&self, guidkey: *const windows_core::GUID, punknown: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LockStore(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnlockStore(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetItemByIndex(&self, unindex: u32, pguidkey: *mut windows_core::GUID, pvalue: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyAllItems(&self, pdest: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFASFSplitter_Impl for MediaFoundationContractMock_Impl {
    fn Initialize(&self, picontentinfo: windows_core::Ref<'_, IMFASFContentInfo>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SelectStreams(&self, pwstreamnumbers: *const u16, wnumstreams: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSelectedStreams(&self, pwstreamnumbers: *mut u16, pwnumstreams: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParseData(&self, pibuffer: windows_core::Ref<'_, IMFMediaBuffer>, cbbufferoffset: u32, cblength: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextSample(&self, pdwstatusflags: *mut ASF_STATUSFLAGS, pwstreamnumber: *mut u16, ppisample: windows_core::OutRef<'_, IMFSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastSendTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMFASFStreamConfig_Impl for MediaFoundationContractMock_Impl {
    fn GetStreamType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetStreamNumber(&self) -> u16 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetStreamNumber(&self, wstreamnum: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMediaType(&self) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn SetMediaType(&self, pimediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPayloadExtensionCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetPayloadExtension(&self, wpayloadextensionnumber: u16, pguidextensionsystemid: *mut windows_core::GUID, pcbextensiondatasize: *mut u16, pbextensionsysteminfo: *mut u8, pcbextensionsysteminfo: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPayloadExtension(&self, guidextensionsystemid: &windows_core::GUID, cbextensiondatasize: u16, pbextensionsysteminfo: *const u8, cbextensionsysteminfo: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllPayloadExtensions(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IMFASFStreamConfig> {
        self.not_implemented()
    }
}

impl IMFASFStreamPrioritization_Impl for MediaFoundationContractMock_Impl {
    fn GetStreamCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStream(&self, dwstreamindex: u32, pwstreamnumber: *mut u16, pwstreamflags: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStream(&self, wstreamnumber: u16, wstreamflags: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStream(&self, dwstreamindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IMFASFStreamPrioritization> {
        self.not_implemented()
    }
}

impl IMFASFStreamSelector_Impl for MediaFoundationContractMock_Impl {
    fn GetStreamCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputStreamCount(&self, dwoutputnum: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputStreamNumbers(&self, dwoutputnum: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetOutputFromStream(&self, wstreamnum: u16) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputOverride(&self, dwoutputnum: u32) -> windows_core::Result<ASF_SELECTION_STATUS> {
        self.not_implemented()
    }
    fn SetOutputOverride(&self, dwoutputnum: u32, selection: ASF_SELECTION_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputMutexCount(&self, dwoutputnum: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputMutex(&self, dwoutputnum: u32, dwmutexnum: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn SetOutputMutexSelection(&self, dwoutputnum: u32, dwmutexnum: u32, wselectedrecord: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBandwidthStepCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBandwidthStep(&self, dwstepnum: u32, pdwbitrate: *mut u32, rgwstreamnumbers: *mut u16, rgselections: *mut ASF_SELECTION_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BitrateToStepNumber(&self, dwbitrate: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetStreamSelectorFlags(&self, dwstreamselectorflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFActivate_Impl for MediaFoundationContractMock_Impl {
    fn ActivateObject(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShutdownObject(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachObject(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFAsyncCallback_Impl for MediaFoundationContractMock_Impl {
    fn GetParameters(&self, pdwflags: *mut u32, pdwqueue: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Invoke(&self, pasyncresult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFAsyncCallbackLogging_Impl for MediaFoundationContractMock_Impl {
    fn GetObjectPointer(&self) -> *mut core::ffi::c_void {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetObjectTag(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IMFAsyncResult_Impl for MediaFoundationContractMock_Impl {
    fn GetState(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStatus(&self, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObject(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetStateNoAddRef(&self) -> Option<windows_core::IUnknown> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IMFAudioMediaType_Impl for MediaFoundationContractMock_Impl {
    fn GetAudioFormat(&self) -> *mut windows::Win32::Media::Audio::WAVEFORMATEX {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IMFMediaType_Impl for MediaFoundationContractMock_Impl {
    fn GetMajorType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn IsCompressedFormat(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsEqual(&self, pimediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRepresentation(&self, guidrepresentation: &windows_core::GUID, ppvrepresentation: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeRepresentation(&self, guidrepresentation: &windows_core::GUID, pvrepresentation: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFAudioPolicy_Impl for MediaFoundationContractMock_Impl {
    fn SetGroupingParam(&self, rguidclass: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGroupingParam(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisplayName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetIconPath(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIconPath(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IMFAudioStreamVolume_Impl for MediaFoundationContractMock_Impl {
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

impl IMFBufferListNotify_Impl for MediaFoundationContractMock_Impl {
    fn OnAddSourceBuffer(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnRemoveSourceBuffer(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFByteStream_Impl for MediaFoundationContractMock_Impl {
    fn GetCapabilities(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetLength(&self, qwlength: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentPosition(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetCurrentPosition(&self, qwposition: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEndOfStream(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Read(&self, pb: *mut u8, cb: u32, pcbread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginRead(&self, pb: *mut u8, cb: u32, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndRead(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Write(&self, pb: *const u8, cb: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn BeginWrite(&self, pb: *const u8, cb: u32, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndWrite(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Seek(&self, seekorigin: MFBYTESTREAM_SEEK_ORIGIN, llseekoffset: i64, dwseekflags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn Flush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFByteStreamBuffering_Impl for MediaFoundationContractMock_Impl {
    fn SetBufferingParams(&self, pparams: *const MFBYTESTREAM_BUFFERING_PARAMS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableBuffering(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopBuffering(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFByteStreamCacheControl_Impl for MediaFoundationContractMock_Impl {
    fn StopBackgroundTransfer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFByteStreamCacheControl2_Impl for MediaFoundationContractMock_Impl {
    fn GetByteRanges(&self, pcranges: *mut u32, ppranges: *mut *mut MF_BYTE_STREAM_CACHE_RANGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCacheLimit(&self, qwbytes: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsBackgroundTransferActive(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IMFByteStreamHandler_Impl for MediaFoundationContractMock_Impl {
    fn BeginCreateObject(&self, pbytestream: windows_core::Ref<'_, IMFByteStream>, pwszurl: &windows_core::PCWSTR, dwflags: u32, pprops: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>, ppiunknowncancelcookie: windows_core::OutRef<'_, windows_core::IUnknown>, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndCreateObject(&self, presult: windows_core::Ref<'_, IMFAsyncResult>, pobjecttype: *mut MF_OBJECT_TYPE, ppobject: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelObjectCreation(&self, piunknowncancelcookie: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxNumberOfBytesRequiredForResolution(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IMFByteStreamProxyClassFactory_Impl for MediaFoundationContractMock_Impl {
    fn CreateByteStreamProxy(&self, pbytestream: windows_core::Ref<'_, IMFByteStream>, pattributes: windows_core::Ref<'_, IMFAttributes>, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFByteStreamTimeSeek_Impl for MediaFoundationContractMock_Impl {
    fn IsTimeSeekSupported(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn TimeSeek(&self, qwtimeposition: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTimeSeekResult(&self, pqwstarttime: *mut u64, pqwstoptime: *mut u64, pqwduration: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCameraConfigurationManager_Impl for MediaFoundationContractMock_Impl {
    fn LoadDefaults(&self, cameraattributes: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<IMFCameraControlDefaultsCollection> {
        self.not_implemented()
    }
    fn SaveDefaults(&self, configurations: windows_core::Ref<'_, IMFCameraControlDefaultsCollection>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFCameraControlDefaults_Impl for MediaFoundationContractMock_Impl {
    fn GetType(&self) -> MF_CAMERA_CONTROL_CONFIGURATION_TYPE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetRangeInfo(&self) -> windows_core::Result<MF_CAMERA_CONTROL_RANGE_INFO> {
        self.not_implemented()
    }
    fn LockControlData(&self, control: *mut *mut core::ffi::c_void, controlsize: *mut u32, data: *mut *mut core::ffi::c_void, datasize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnlockControlData(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCameraControlDefaultsCollection_Impl for MediaFoundationContractMock_Impl {
    fn GetControlCount(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetControl(&self, index: u32) -> windows_core::Result<IMFCameraControlDefaults> {
        self.not_implemented()
    }
    fn GetOrAddExtendedControl(&self, configtype: MF_CAMERA_CONTROL_CONFIGURATION_TYPE, constrolid: u32, streamid: u32, datasize: u32) -> windows_core::Result<IMFCameraControlDefaults> {
        self.not_implemented()
    }
    fn GetOrAddControl(&self, configtype: MF_CAMERA_CONTROL_CONFIGURATION_TYPE, controlset: *const windows_core::GUID, constrolid: u32, controlsize: u32, datasize: u32) -> windows_core::Result<IMFCameraControlDefaults> {
        self.not_implemented()
    }
    fn RemoveControl(&self, controlset: *const windows_core::GUID, constrolid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllControls(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCameraControlMonitor_Impl for MediaFoundationContractMock_Impl {
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddControlSubscription(&self, controlset: &windows_core::GUID, id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveControlSubscription(&self, controlset: &windows_core::GUID, id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFCameraControlNotify_Impl for MediaFoundationContractMock_Impl {
    fn OnChange(&self, controlset: *const windows_core::GUID, id: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnError(&self, hrstatus: windows_core::HRESULT) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFCameraOcclusionStateMonitor_Impl for MediaFoundationContractMock_Impl {
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSupportedStates(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IMFCameraOcclusionStateReport_Impl for MediaFoundationContractMock_Impl {
    fn GetOcclusionState(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMFCameraOcclusionStateReportCallback_Impl for MediaFoundationContractMock_Impl {
    fn OnOcclusionStateReport(&self, occlusionstatereport: windows_core::Ref<'_, IMFCameraOcclusionStateReport>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCameraSyncObject_Impl for MediaFoundationContractMock_Impl {
    fn WaitOnSignal(&self, timeoutinms: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFCaptureEngine_Impl for MediaFoundationContractMock_Impl {
    fn Initialize(&self, peventcallback: windows_core::Ref<'_, IMFCaptureEngineOnEventCallback>, pattributes: windows_core::Ref<'_, IMFAttributes>, paudiosource: windows_core::Ref<'_, windows_core::IUnknown>, pvideosource: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartPreview(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopPreview(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartRecord(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopRecord(&self, bfinalize: windows_core::BOOL, bflushunprocessedsamples: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TakePhoto(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSink(&self, mfcaptureenginesinktype: MF_CAPTURE_ENGINE_SINK_TYPE) -> windows_core::Result<IMFCaptureSink> {
        self.not_implemented()
    }
    fn GetSource(&self) -> windows_core::Result<IMFCaptureSource> {
        self.not_implemented()
    }
}

impl IMFCaptureEngineClassFactory_Impl for MediaFoundationContractMock_Impl {
    fn CreateInstance(&self, clsid: *const windows_core::GUID, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCaptureEngineOnEventCallback_Impl for MediaFoundationContractMock_Impl {
    fn OnEvent(&self, pevent: windows_core::Ref<'_, IMFMediaEvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCaptureEngineOnSampleCallback_Impl for MediaFoundationContractMock_Impl {
    fn OnSample(&self, psample: windows_core::Ref<'_, IMFSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCaptureEngineOnSampleCallback2_Impl for MediaFoundationContractMock_Impl {
    fn OnSynchronizedEvent(&self, pevent: windows_core::Ref<'_, IMFMediaEvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCapturePhotoConfirmation_Impl for MediaFoundationContractMock_Impl {
    fn SetPhotoConfirmationCallback(&self, pnotificationcallback: windows_core::Ref<'_, IMFAsyncCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPixelFormat(&self, subtype: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPixelFormat(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IMFCapturePhotoSink_Impl for MediaFoundationContractMock_Impl {
    fn SetOutputFileName(&self, filename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSampleCallback(&self, pcallback: windows_core::Ref<'_, IMFCaptureEngineOnSampleCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputByteStream(&self, pbytestream: windows_core::Ref<'_, IMFByteStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCaptureSink_Impl for MediaFoundationContractMock_Impl {
    fn GetOutputMediaType(&self, dwsinkstreamindex: u32, ppmediatype: windows_core::OutRef<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetService(&self, dwsinkstreamindex: u32, rguidservice: *const windows_core::GUID, riid: *const windows_core::GUID, ppunknown: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStream(&self, dwsourcestreamindex: u32, pmediatype: windows_core::Ref<'_, IMFMediaType>, pattributes: windows_core::Ref<'_, IMFAttributes>, pdwsinkstreamindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Prepare(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllStreams(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCapturePreviewSink_Impl for MediaFoundationContractMock_Impl {
    fn SetRenderHandle(&self, handle: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRenderSurface(&self, psurface: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateVideo(&self, psrc: *const MFVideoNormalizedRect, pdst: *const windows::Win32::Foundation::RECT, pborderclr: *const windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSampleCallback(&self, dwstreamsinkindex: u32, pcallback: windows_core::Ref<'_, IMFCaptureEngineOnSampleCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMirrorState(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetMirrorState(&self, fmirrorstate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRotation(&self, dwstreamindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRotation(&self, dwstreamindex: u32, dwrotationvalue: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCustomSink(&self, pmediasink: windows_core::Ref<'_, IMFMediaSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCaptureRecordSink_Impl for MediaFoundationContractMock_Impl {
    fn SetOutputByteStream(&self, pbytestream: windows_core::Ref<'_, IMFByteStream>, guidcontainertype: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputFileName(&self, filename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSampleCallback(&self, dwstreamsinkindex: u32, pcallback: windows_core::Ref<'_, IMFCaptureEngineOnSampleCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCustomSink(&self, pmediasink: windows_core::Ref<'_, IMFMediaSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRotation(&self, dwstreamindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRotation(&self, dwstreamindex: u32, dwrotationvalue: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCaptureSink2_Impl for MediaFoundationContractMock_Impl {
    fn SetOutputMediaType(&self, dwstreamindex: u32, pmediatype: windows_core::Ref<'_, IMFMediaType>, pencodingattributes: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCaptureSource_Impl for MediaFoundationContractMock_Impl {
    fn GetCaptureDeviceSource(&self, mfcaptureenginedevicetype: MF_CAPTURE_ENGINE_DEVICE_TYPE, ppmediasource: windows_core::OutRef<'_, IMFMediaSource>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCaptureDeviceActivate(&self, mfcaptureenginedevicetype: MF_CAPTURE_ENGINE_DEVICE_TYPE, ppactivate: windows_core::OutRef<'_, IMFActivate>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetService(&self, rguidservice: *const windows_core::GUID, riid: *const windows_core::GUID, ppunknown: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddEffect(&self, dwsourcestreamindex: u32, punknown: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEffect(&self, dwsourcestreamindex: u32, punknown: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllEffects(&self, dwsourcestreamindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAvailableDeviceMediaType(&self, dwsourcestreamindex: u32, dwmediatypeindex: u32, ppmediatype: windows_core::OutRef<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCurrentDeviceMediaType(&self, dwsourcestreamindex: u32, pmediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentDeviceMediaType(&self, dwsourcestreamindex: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn GetDeviceStreamCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDeviceStreamCategory(&self, dwsourcestreamindex: u32) -> windows_core::Result<MF_CAPTURE_ENGINE_STREAM_CATEGORY> {
        self.not_implemented()
    }
    fn GetMirrorState(&self, dwstreamindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetMirrorState(&self, dwstreamindex: u32, fmirrorstate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamIndexFromFriendlyName(&self, uifriendlyname: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMFCdmSuspendNotify_Impl for MediaFoundationContractMock_Impl {
    fn Begin(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn End(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFClock_Impl for MediaFoundationContractMock_Impl {
    fn GetClockCharacteristics(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCorrelatedTime(&self, dwreserved: u32, pllclocktime: *mut i64, phnssystemtime: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContinuityKey(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetState(&self, dwreserved: u32) -> windows_core::Result<MFCLOCK_STATE> {
        self.not_implemented()
    }
    fn GetProperties(&self, pclockproperties: *mut MFCLOCK_PROPERTIES) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFClockConsumer_Impl for MediaFoundationContractMock_Impl {
    fn SetPresentationClock(&self, ppresentationclock: windows_core::Ref<'_, IMFPresentationClock>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPresentationClock(&self) -> windows_core::Result<IMFPresentationClock> {
        self.not_implemented()
    }
}

impl IMFClockStateSink_Impl for MediaFoundationContractMock_Impl {
    fn OnClockStart(&self, hnssystemtime: i64, llclockstartoffset: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnClockStop(&self, hnssystemtime: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnClockPause(&self, hnssystemtime: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnClockRestart(&self, hnssystemtime: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnClockSetRate(&self, hnssystemtime: i64, flrate: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFCollection_Impl for MediaFoundationContractMock_Impl {
    fn GetElementCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetElement(&self, dwelementindex: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn AddElement(&self, punkelement: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveElement(&self, dwelementindex: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn InsertElementAt(&self, dwindex: u32, punknown: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllElements(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFContentDecryptionModule_Impl for MediaFoundationContractMock_Impl {
    fn SetContentEnabler(&self, contentenabler: windows_core::Ref<'_, IMFContentEnabler>, result: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSuspendNotify(&self) -> windows_core::Result<IMFCdmSuspendNotify> {
        self.not_implemented()
    }
    fn SetPMPHostApp(&self, pmphostapp: windows_core::Ref<'_, IMFPMPHostApp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateSession(&self, sessiontype: MF_MEDIAKEYSESSION_TYPE, callbacks: windows_core::Ref<'_, IMFContentDecryptionModuleSessionCallbacks>) -> windows_core::Result<IMFContentDecryptionModuleSession> {
        self.not_implemented()
    }
    fn SetServerCertificate(&self, certificate: *const u8, certificatesize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateTrustedInput(&self, contentinitdata: *const u8, contentinitdatasize: u32) -> windows_core::Result<IMFTrustedInput> {
        self.not_implemented()
    }
    fn GetProtectionSystemIds(&self, systemids: *mut *mut windows_core::GUID, count: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFContentDecryptionModuleAccess_Impl for MediaFoundationContractMock_Impl {
    fn CreateContentDecryptionModule(&self, contentdecryptionmoduleproperties: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>) -> windows_core::Result<IMFContentDecryptionModule> {
        self.not_implemented()
    }
    fn GetConfiguration(&self) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore> {
        self.not_implemented()
    }
    fn GetKeySystem(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IMFContentDecryptionModuleFactory_Impl for MediaFoundationContractMock_Impl {
    fn IsTypeSupported(&self, keysystem: &windows_core::PCWSTR, contenttype: &windows_core::PCWSTR) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn CreateContentDecryptionModuleAccess(&self, keysystem: &windows_core::PCWSTR, configurations: *const Option<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>, numconfigurations: u32) -> windows_core::Result<IMFContentDecryptionModuleAccess> {
        self.not_implemented()
    }
}

impl IMFContentDecryptionModuleSession_Impl for MediaFoundationContractMock_Impl {
    fn GetSessionId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetExpiration(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetKeyStatuses(&self, keystatuses: *mut *mut MFMediaKeyStatus, numkeystatuses: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Load(&self, sessionid: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GenerateRequest(&self, initdatatype: &windows_core::PCWSTR, initdata: *const u8, initdatasize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(&self, response: *const u8, responsesize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFContentDecryptionModuleSessionCallbacks_Impl for MediaFoundationContractMock_Impl {
    fn KeyMessage(&self, messagetype: MF_MEDIAKEYSESSION_MESSAGETYPE, message: *const u8, messagesize: u32, destinationurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeyStatusChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFContentDecryptorContext_Impl for MediaFoundationContractMock_Impl {
    fn InitializeHardwareKey(&self, inputprivatedatabytecount: u32, inputprivatedata: *const core::ffi::c_void) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IMFContentEnabler_Impl for MediaFoundationContractMock_Impl {
    fn GetEnableType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetEnableURL(&self, ppwszurl: *mut windows_core::PWSTR, pcchurl: *mut u32, ptruststatus: *mut MF_URL_TRUST_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnableData(&self, ppbdata: *mut *mut u8, pcbdata: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsAutomaticSupported(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn AutomaticEnable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MonitorEnable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFContentProtectionDevice_Impl for MediaFoundationContractMock_Impl {
    fn InvokeFunction(&self, functionid: u32, inputbufferbytecount: u32, inputbuffer: *const u8, outputbufferbytecount: *mut u32, outputbuffer: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPrivateDataByteCount(&self, privateinputbytecount: *mut u32, privateoutputbytecount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFContentProtectionManager_Impl for MediaFoundationContractMock_Impl {
    fn BeginEnableContent(&self, penableractivate: windows_core::Ref<'_, IMFActivate>, ptopo: windows_core::Ref<'_, IMFTopology>, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndEnableContent(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFD3D12SynchronizationObject_Impl for MediaFoundationContractMock_Impl {
    fn SignalEventOnFinalResourceRelease(&self, hevent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFD3D12SynchronizationObjectCommands_Impl for MediaFoundationContractMock_Impl {
    fn EnqueueResourceReady(&self, pproducercommandqueue: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12CommandQueue>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnqueueResourceReadyWait(&self, pconsumercommandqueue: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12CommandQueue>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignalEventOnResourceReady(&self, hevent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnqueueResourceRelease(&self, pconsumercommandqueue: windows_core::Ref<'_, windows::Win32::Graphics::Direct3D12::ID3D12CommandQueue>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFDLNASinkInit_Impl for MediaFoundationContractMock_Impl {
    fn Initialize(&self, pbytestream: windows_core::Ref<'_, IMFByteStream>, fpal: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFDRMNetHelper_Impl for MediaFoundationContractMock_Impl {
    fn ProcessLicenseRequest(&self, plicenserequest: *const u8, cblicenserequest: u32, pplicenseresponse: *mut *mut u8, pcblicenseresponse: *mut u32, pbstrkid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChainedLicenseResponse(&self, pplicenseresponse: *mut *mut u8, pcblicenseresponse: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFDXGIBuffer_Impl for MediaFoundationContractMock_Impl {
    fn GetResource(&self, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubresourceIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetUnknown(&self, guid: *const windows_core::GUID, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUnknown(&self, guid: *const windows_core::GUID, punkdata: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFDXGIDeviceManager_Impl for MediaFoundationContractMock_Impl {
    fn CloseDeviceHandle(&self, hdevice: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoService(&self, hdevice: windows::Win32::Foundation::HANDLE, riid: *const windows_core::GUID, ppservice: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LockDevice(&self, hdevice: windows::Win32::Foundation::HANDLE, riid: *const windows_core::GUID, ppunkdevice: *mut *mut core::ffi::c_void, fblock: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDeviceHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
    fn ResetDevice(&self, punkdevice: windows_core::Ref<'_, windows_core::IUnknown>, resettoken: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TestDevice(&self, hdevice: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnlockDevice(&self, hdevice: windows::Win32::Foundation::HANDLE, fsavestate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFDXGIDeviceManagerSource_Impl for MediaFoundationContractMock_Impl {
    fn GetManager(&self) -> windows_core::Result<IMFDXGIDeviceManager> {
        self.not_implemented()
    }
}

impl IMFDesiredSample_Impl for MediaFoundationContractMock_Impl {
    fn GetDesiredSampleTimeAndDuration(&self, phnssampletime: *mut i64, phnssampleduration: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDesiredSampleTimeAndDuration(&self, hnssampletime: i64, hnssampleduration: i64) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Clear(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFDeviceTransform_Impl for MediaFoundationContractMock_Impl {
    fn InitializeTransform(&self, pattributes: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputAvailableType(&self, dwinputstreamid: u32, dwtypeindex: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn GetInputCurrentType(&self, dwinputstreamid: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn GetInputStreamAttributes(&self, dwinputstreamid: u32) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn GetOutputAvailableType(&self, dwoutputstreamid: u32, dwtypeindex: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn GetOutputCurrentType(&self, dwoutputstreamid: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn GetOutputStreamAttributes(&self, dwoutputstreamid: u32) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn GetStreamCount(&self, pcinputstreams: *mut u32, pcoutputstreams: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamIDs(&self, dwinputidarraysize: u32, pdwinputstreamids: *mut u32, dwoutputidarraysize: u32, pdwoutputstreamids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessEvent(&self, dwinputstreamid: u32, pevent: windows_core::Ref<'_, IMFMediaEvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessInput(&self, dwinputstreamid: u32, psample: windows_core::Ref<'_, IMFSample>, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessMessage(&self, emessage: MFT_MESSAGE_TYPE, ulparam: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessOutput(&self, dwflags: u32, coutputbuffercount: u32, poutputsample: *mut MFT_OUTPUT_DATA_BUFFER, pdwstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInputStreamState(&self, dwstreamid: u32, pmediatype: windows_core::Ref<'_, IMFMediaType>, value: DeviceStreamState, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputStreamState(&self, dwstreamid: u32) -> windows_core::Result<DeviceStreamState> {
        self.not_implemented()
    }
    fn SetOutputStreamState(&self, dwstreamid: u32, pmediatype: windows_core::Ref<'_, IMFMediaType>, value: DeviceStreamState, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputStreamState(&self, dwstreamid: u32) -> windows_core::Result<DeviceStreamState> {
        self.not_implemented()
    }
    fn GetInputStreamPreferredState(&self, dwstreamid: u32, value: *mut DeviceStreamState, ppmediatype: windows_core::OutRef<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushInputStream(&self, dwstreamindex: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushOutputStream(&self, dwstreamindex: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFDeviceTransformCallback_Impl for MediaFoundationContractMock_Impl {
    fn OnBufferSent(&self, pcallbackattributes: windows_core::Ref<'_, IMFAttributes>, pinid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFExtendedCameraControl_Impl for MediaFoundationContractMock_Impl {
    fn GetCapabilities(&self) -> u64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetFlags(&self, ulflags: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> u64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn LockPayload(&self, pppayload: *mut *mut u8, pulpayload: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnlockPayload(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitSettings(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFExtendedCameraController_Impl for MediaFoundationContractMock_Impl {
    fn GetExtendedCameraControl(&self, dwstreamindex: u32, ulpropertyid: u32) -> windows_core::Result<IMFExtendedCameraControl> {
        self.not_implemented()
    }
}

impl IMFExtendedCameraIntrinsicModel_Impl for MediaFoundationContractMock_Impl {
    fn GetModel(&self, pintrinsicmodel: *mut MFExtendedCameraIntrinsic_IntrinsicModel) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetModel(&self, pintrinsicmodel: *const MFExtendedCameraIntrinsic_IntrinsicModel) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDistortionModelType(&self) -> windows_core::Result<MFCameraIntrinsic_DistortionModelType> {
        self.not_implemented()
    }
}

impl IMFExtendedCameraIntrinsics_Impl for MediaFoundationContractMock_Impl {
    fn InitializeFromBuffer(&self, pbbuffer: *const u8, dwbuffersize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBufferSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SerializeToBuffer(&self, pbbuffer: *mut u8, pdwbuffersize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIntrinsicModelCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetIntrinsicModelByIndex(&self, dwindex: u32) -> windows_core::Result<IMFExtendedCameraIntrinsicModel> {
        self.not_implemented()
    }
    fn AddIntrinsicModel(&self, pintrinsicmodel: windows_core::Ref<'_, IMFExtendedCameraIntrinsicModel>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFExtendedCameraIntrinsicsDistortionModel6KT_Impl for MediaFoundationContractMock_Impl {
    fn GetDistortionModel(&self, pdistortionmodel: *mut MFCameraIntrinsic_DistortionModel6KT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDistortionModel(&self, pdistortionmodel: *const MFCameraIntrinsic_DistortionModel6KT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFExtendedCameraIntrinsicsDistortionModelArcTan_Impl for MediaFoundationContractMock_Impl {
    fn GetDistortionModel(&self, pdistortionmodel: *mut MFCameraIntrinsic_DistortionModelArcTan) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDistortionModel(&self, pdistortionmodel: *const MFCameraIntrinsic_DistortionModelArcTan) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFExtendedDRMTypeSupport_Impl for MediaFoundationContractMock_Impl {
    fn IsTypeSupportedEx(&self, r#type: &windows_core::BSTR, keysystem: &windows_core::BSTR) -> windows_core::Result<MF_MEDIA_ENGINE_CANPLAY> {
        self.not_implemented()
    }
}

impl IMFFieldOfUseMFTUnlock_Impl for MediaFoundationContractMock_Impl {
    fn Unlock(&self, punkmft: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFFinalizableMediaSink_Impl for MediaFoundationContractMock_Impl {
    fn BeginFinalize(&self, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndFinalize(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaSink_Impl for MediaFoundationContractMock_Impl {
    fn GetCharacteristics(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddStreamSink(&self, dwstreamsinkidentifier: u32, pmediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<IMFStreamSink> {
        self.not_implemented()
    }
    fn RemoveStreamSink(&self, dwstreamsinkidentifier: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamSinkCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStreamSinkByIndex(&self, dwindex: u32) -> windows_core::Result<IMFStreamSink> {
        self.not_implemented()
    }
    fn GetStreamSinkById(&self, dwstreamsinkidentifier: u32) -> windows_core::Result<IMFStreamSink> {
        self.not_implemented()
    }
    fn SetPresentationClock(&self, ppresentationclock: windows_core::Ref<'_, IMFPresentationClock>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPresentationClock(&self) -> windows_core::Result<IMFPresentationClock> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFGetService_Impl for MediaFoundationContractMock_Impl {
    fn GetService(&self, guidservice: *const windows_core::GUID, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFHDCPStatus_Impl for MediaFoundationContractMock_Impl {
    fn Query(&self, pstatus: *mut MF_HDCP_STATUS, pfstatus: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Set(&self, status: MF_HDCP_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFHttpDownloadRequest_Impl for MediaFoundationContractMock_Impl {
    fn AddHeader(&self, szheader: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginSendRequest(&self, pbpayload: *const u8, cbpayload: u32, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSendRequest(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginReceiveResponse(&self, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndReceiveResponse(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginReadPayload(&self, pb: *mut u8, cb: u32, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndReadPayload(&self, presult: windows_core::Ref<'_, IMFAsyncResult>, pqwoffset: *mut u64, pcbread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryHeader(&self, szheadername: &windows_core::PCWSTR, dwindex: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetURL(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn HasNullSourceOrigin(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetTimeSeekResult(&self, pqwstarttime: *mut u64, pqwstoptime: *mut u64, pqwduration: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHttpStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAtEndOfPayload(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetTotalLength(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetRangeEndOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFHttpDownloadSession_Impl for MediaFoundationContractMock_Impl {
    fn SetServer(&self, szservername: &windows_core::PCWSTR, nport: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateRequest(&self, szobjectname: &windows_core::PCWSTR, fbypassproxycache: windows_core::BOOL, fsecure: windows_core::BOOL, szverb: &windows_core::PCWSTR, szreferrer: &windows_core::PCWSTR) -> windows_core::Result<IMFHttpDownloadRequest> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFHttpDownloadSessionProvider_Impl for MediaFoundationContractMock_Impl {
    fn CreateHttpDownloadSession(&self, wszscheme: &windows_core::PCWSTR) -> windows_core::Result<IMFHttpDownloadSession> {
        self.not_implemented()
    }
}

impl IMFImageSharingEngine_Impl for MediaFoundationContractMock_Impl {
    fn SetSource(&self, pstream: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDevice(&self, pdevice: *mut DEVICE_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFImageSharingEngineClassFactory_Impl for MediaFoundationContractMock_Impl {
    fn CreateInstanceFromUDN(&self, puniquedevicename: &windows_core::BSTR) -> windows_core::Result<IMFImageSharingEngine> {
        self.not_implemented()
    }
}

impl IMFInputTrustAuthority_Impl for MediaFoundationContractMock_Impl {
    fn GetDecrypter(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestAccess(&self, action: MFPOLICYMANAGER_ACTION) -> windows_core::Result<IMFActivate> {
        self.not_implemented()
    }
    fn GetPolicy(&self, action: MFPOLICYMANAGER_ACTION) -> windows_core::Result<IMFOutputPolicy> {
        self.not_implemented()
    }
    fn BindAccess(&self, pparam: *const MFINPUTTRUSTAUTHORITY_ACCESS_PARAMS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateAccess(&self, pparam: *const MFINPUTTRUSTAUTHORITY_ACCESS_PARAMS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFLocalMFTRegistration_Impl for MediaFoundationContractMock_Impl {
    fn RegisterMFTs(&self, pmfts: *const MFT_REGISTRATION_INFO, cmfts: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaBuffer_Impl for MediaFoundationContractMock_Impl {
    fn Lock(&self, ppbbuffer: *mut *mut u8, pcbmaxlength: *mut u32, pcbcurrentlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unlock(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentLength(&self, cbcurrentlength: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMFMediaEngine_Impl for MediaFoundationContractMock_Impl {
    fn GetError(&self) -> windows_core::Result<IMFMediaError> {
        self.not_implemented()
    }
    fn SetErrorCode(&self, error: MF_MEDIA_ENGINE_ERR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSourceElements(&self, psrcelements: windows_core::Ref<'_, IMFMediaEngineSrcElements>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSource(&self, purl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentSource(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetNetworkState(&self) -> u16 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetPreload(&self) -> MF_MEDIA_ENGINE_PRELOAD {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetPreload(&self, preload: MF_MEDIA_ENGINE_PRELOAD) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBuffered(&self) -> windows_core::Result<IMFMediaTimeRange> {
        self.not_implemented()
    }
    fn Load(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanPlayType(&self, r#type: &windows_core::BSTR) -> windows_core::Result<MF_MEDIA_ENGINE_CANPLAY> {
        self.not_implemented()
    }
    fn GetReadyState(&self) -> u16 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn IsSeeking(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetCurrentTime(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetCurrentTime(&self, seektime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStartTime(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetDuration(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn IsPaused(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetDefaultPlaybackRate(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetDefaultPlaybackRate(&self, rate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPlaybackRate(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetPlaybackRate(&self, rate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPlayed(&self) -> windows_core::Result<IMFMediaTimeRange> {
        self.not_implemented()
    }
    fn GetSeekable(&self) -> windows_core::Result<IMFMediaTimeRange> {
        self.not_implemented()
    }
    fn IsEnded(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetAutoPlay(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetAutoPlay(&self, autoplay: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLoop(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetLoop(&self, r#loop: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Play(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMuted(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetMuted(&self, muted: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVolume(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetVolume(&self, volume: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HasVideo(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn HasAudio(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetNativeVideoSize(&self, cx: *mut u32, cy: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoAspectRatio(&self, cx: *mut u32, cy: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransferVideoFrame(&self, pdstsurf: windows_core::Ref<'_, windows_core::IUnknown>, psrc: *const MFVideoNormalizedRect, pdst: *const windows::Win32::Foundation::RECT, pborderclr: *const MFARGB) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnVideoStreamTick(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
}

impl IMFMediaEngineAudioEndpointId_Impl for MediaFoundationContractMock_Impl {
    fn SetAudioEndpointId(&self, pszendpointid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAudioEndpointId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IMFMediaEngineClassFactory_Impl for MediaFoundationContractMock_Impl {
    fn CreateInstance(&self, dwflags: u32, pattr: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<IMFMediaEngine> {
        self.not_implemented()
    }
    fn CreateTimeRange(&self) -> windows_core::Result<IMFMediaTimeRange> {
        self.not_implemented()
    }
    fn CreateError(&self) -> windows_core::Result<IMFMediaError> {
        self.not_implemented()
    }
}

impl IMFMediaEngineClassFactory2_Impl for MediaFoundationContractMock_Impl {
    fn CreateMediaKeys2(&self, keysystem: &windows_core::BSTR, defaultcdmstorepath: &windows_core::BSTR, inprivatecdmstorepath: &windows_core::BSTR) -> windows_core::Result<IMFMediaKeys> {
        self.not_implemented()
    }
}

impl IMFMediaEngineClassFactory3_Impl for MediaFoundationContractMock_Impl {
    fn CreateMediaKeySystemAccess(&self, keysystem: &windows_core::BSTR, ppsupportedconfigurationsarray: *const Option<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>, usize: u32) -> windows_core::Result<IMFMediaKeySystemAccess> {
        self.not_implemented()
    }
}

impl IMFMediaEngineClassFactory4_Impl for MediaFoundationContractMock_Impl {
    fn CreateContentDecryptionModuleFactory(&self, keysystem: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaEngineClassFactoryEx_Impl for MediaFoundationContractMock_Impl {
    fn CreateMediaSourceExtension(&self, dwflags: u32, pattr: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<IMFMediaSourceExtension> {
        self.not_implemented()
    }
    fn CreateMediaKeys(&self, keysystem: &windows_core::BSTR, cdmstorepath: &windows_core::BSTR) -> windows_core::Result<IMFMediaKeys> {
        self.not_implemented()
    }
    fn IsTypeSupported(&self, r#type: &windows_core::BSTR, keysystem: &windows_core::BSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IMFMediaEngineEME_Impl for MediaFoundationContractMock_Impl {
    fn Keys(&self) -> windows_core::Result<IMFMediaKeys> {
        self.not_implemented()
    }
    fn SetMediaKeys(&self, keys: windows_core::Ref<'_, IMFMediaKeys>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaEngineEMENotify_Impl for MediaFoundationContractMock_Impl {
    fn Encrypted(&self, pbinitdata: *const u8, cb: u32, bstrinitdatatype: &windows_core::BSTR) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn WaitingForKey(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFMediaEngineEx_Impl for MediaFoundationContractMock_Impl {
    fn SetSourceFromByteStream(&self, pbytestream: windows_core::Ref<'_, IMFByteStream>, purl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatistics(&self, statisticid: MF_MEDIA_ENGINE_STATISTIC) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn UpdateVideoStream(&self, psrc: *const MFVideoNormalizedRect, pdst: *const windows::Win32::Foundation::RECT, pborderclr: *const MFARGB) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBalance(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetBalance(&self, balance: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPlaybackRateSupported(&self, rate: f64) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn FrameStep(&self, forward: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResourceCharacteristics(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPresentationAttribute(&self, guidmfattribute: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn GetNumberOfStreams(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStreamAttribute(&self, dwstreamindex: u32, guidmfattribute: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn GetStreamSelection(&self, dwstreamindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetStreamSelection(&self, dwstreamindex: u32, enabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplyStreamSelections(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsProtected(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn InsertVideoEffect(&self, peffect: windows_core::Ref<'_, windows_core::IUnknown>, foptional: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertAudioEffect(&self, peffect: windows_core::Ref<'_, windows_core::IUnknown>, foptional: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllEffects(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTimelineMarkerTimer(&self, timetofire: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTimelineMarkerTimer(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CancelTimelineMarkerTimer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsStereo3D(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetStereo3DFramePackingMode(&self) -> windows_core::Result<MF_MEDIA_ENGINE_S3D_PACKING_MODE> {
        self.not_implemented()
    }
    fn SetStereo3DFramePackingMode(&self, packmode: MF_MEDIA_ENGINE_S3D_PACKING_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStereo3DRenderMode(&self) -> windows_core::Result<MF3DVideoOutputType> {
        self.not_implemented()
    }
    fn SetStereo3DRenderMode(&self, outputtype: MF3DVideoOutputType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableWindowlessSwapchainMode(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoSwapchainHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
    fn EnableHorizontalMirrorMode(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAudioStreamCategory(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetAudioStreamCategory(&self, category: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAudioEndpointRole(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetAudioEndpointRole(&self, role: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRealTimeMode(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetRealTimeMode(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCurrentTimeEx(&self, seektime: f64, seekmode: MF_MEDIA_ENGINE_SEEK_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableTimeUpdateTimer(&self, fenabletimer: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaEngineExtension_Impl for MediaFoundationContractMock_Impl {
    fn CanPlayType(&self, audioonly: windows_core::BOOL, mimetype: &windows_core::BSTR) -> windows_core::Result<MF_MEDIA_ENGINE_CANPLAY> {
        self.not_implemented()
    }
    fn BeginCreateObject(&self, bstrurl: &windows_core::BSTR, pbytestream: windows_core::Ref<'_, IMFByteStream>, r#type: MF_OBJECT_TYPE, ppiunknowncancelcookie: windows_core::OutRef<'_, windows_core::IUnknown>, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelObjectCreation(&self, piunknowncancelcookie: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndCreateObject(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMFMediaEngineNeedKeyNotify_Impl for MediaFoundationContractMock_Impl {
    fn NeedKey(&self, initdata: *const u8, cb: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFMediaEngineNotify_Impl for MediaFoundationContractMock_Impl {
    fn EventNotify(&self, event: u32, param1: usize, param2: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaEngineOPMInfo_Impl for MediaFoundationContractMock_Impl {
    fn GetOPMInfo(&self, pstatus: *mut MF_MEDIA_ENGINE_OPM_STATUS, pconstricted: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaEngineProtectedContent_Impl for MediaFoundationContractMock_Impl {
    fn ShareResources(&self, punkdevicecontext: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRequiredProtections(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOPMWindow(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransferVideoFrame(&self, pdstsurf: windows_core::Ref<'_, windows_core::IUnknown>, psrc: *const MFVideoNormalizedRect, pdst: *const windows::Win32::Foundation::RECT, pborderclr: *const MFARGB) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetContentProtectionManager(&self, pcpm: windows_core::Ref<'_, IMFContentProtectionManager>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetApplicationCertificate(&self, pbblob: *const u8, cbblob: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaEngineSrcElements_Impl for MediaFoundationContractMock_Impl {
    fn GetLength(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetURL(&self, index: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetType(&self, index: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetMedia(&self, index: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AddElement(&self, purl: &windows_core::BSTR, ptype: &windows_core::BSTR, pmedia: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllElements(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaEngineSrcElementsEx_Impl for MediaFoundationContractMock_Impl {
    fn AddElementEx(&self, purl: &windows_core::BSTR, ptype: &windows_core::BSTR, pmedia: &windows_core::BSTR, keysystem: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeySystem(&self, index: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IMFMediaEngineSupportsSourceTransfer_Impl for MediaFoundationContractMock_Impl {
    fn ShouldTransferSource(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn DetachMediaSource(&self, ppbytestream: windows_core::OutRef<'_, IMFByteStream>, ppmediasource: windows_core::OutRef<'_, IMFMediaSource>, ppmse: windows_core::OutRef<'_, IMFMediaSourceExtension>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachMediaSource(&self, pbytestream: windows_core::Ref<'_, IMFByteStream>, pmediasource: windows_core::Ref<'_, IMFMediaSource>, pmse: windows_core::Ref<'_, IMFMediaSourceExtension>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaEngineTransferSource_Impl for MediaFoundationContractMock_Impl {
    fn TransferSourceToMediaEngine(&self, destination: windows_core::Ref<'_, IMFMediaEngine>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaEngineWebSupport_Impl for MediaFoundationContractMock_Impl {
    fn ShouldDelayTheLoadEvent(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn ConnectWebAudio(&self, dwsamplerate: u32) -> windows_core::Result<IAudioSourceProvider> {
        self.not_implemented()
    }
    fn DisconnectWebAudio(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaError_Impl for MediaFoundationContractMock_Impl {
    fn GetErrorCode(&self) -> u16 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetExtendedErrorCode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetErrorCode(&self, error: MF_MEDIA_ENGINE_ERR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExtendedErrorCode(&self, error: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaEvent_Impl for MediaFoundationContractMock_Impl {
    fn GetType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExtendedType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn GetValue(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
}

impl IMFMediaEventGenerator_Impl for MediaFoundationContractMock_Impl {
    fn GetEvent(&self, dwflags: MEDIA_EVENT_GENERATOR_GET_EVENT_FLAGS) -> windows_core::Result<IMFMediaEvent> {
        self.not_implemented()
    }
    fn BeginGetEvent(&self, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndGetEvent(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<IMFMediaEvent> {
        self.not_implemented()
    }
    fn QueueEvent(&self, met: u32, guidextendedtype: *const windows_core::GUID, hrstatus: windows_core::HRESULT, pvvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaEventQueue_Impl for MediaFoundationContractMock_Impl {
    fn GetEvent(&self, dwflags: u32) -> windows_core::Result<IMFMediaEvent> {
        self.not_implemented()
    }
    fn BeginGetEvent(&self, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndGetEvent(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<IMFMediaEvent> {
        self.not_implemented()
    }
    fn QueueEvent(&self, pevent: windows_core::Ref<'_, IMFMediaEvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueueEventParamVar(&self, met: u32, guidextendedtype: *const windows_core::GUID, hrstatus: windows_core::HRESULT, pvvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueueEventParamUnk(&self, met: u32, guidextendedtype: *const windows_core::GUID, hrstatus: windows_core::HRESULT, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaKeySession_Impl for MediaFoundationContractMock_Impl {
    fn GetError(&self, code: *mut u16, systemcode: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeySystem(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SessionId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Update(&self, key: *const u8, cb: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaKeySession2_Impl for MediaFoundationContractMock_Impl {
    fn get_KeyStatuses(&self, pkeystatusesarray: *mut *mut MFMediaKeyStatus, pusize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Load(&self, bstrsessionid: &windows_core::BSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GenerateRequest(&self, initdatatype: &windows_core::BSTR, pbinitdata: *const u8, cb: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Expiration(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Remove(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaKeySessionNotify_Impl for MediaFoundationContractMock_Impl {
    fn KeyMessage(&self, destinationurl: &windows_core::BSTR, message: *const u8, cb: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn KeyAdded(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn KeyError(&self, code: u16, systemcode: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFMediaKeySessionNotify2_Impl for MediaFoundationContractMock_Impl {
    fn KeyMessage2(&self, emessagetype: MF_MEDIAKEYSESSION_MESSAGETYPE, destinationurl: &windows_core::BSTR, pbmessage: *const u8, cbmessage: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn KeyStatusChange(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFMediaKeySystemAccess_Impl for MediaFoundationContractMock_Impl {
    fn CreateMediaKeys(&self, pcdmcustomconfig: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>) -> windows_core::Result<IMFMediaKeys2> {
        self.not_implemented()
    }
    fn SupportedConfiguration(&self) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore> {
        self.not_implemented()
    }
    fn KeySystem(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IMFMediaKeys_Impl for MediaFoundationContractMock_Impl {
    fn CreateSession(&self, mimetype: &windows_core::BSTR, initdata: *const u8, cb: u32, customdata: *const u8, cbcustomdata: u32, notify: windows_core::Ref<'_, IMFMediaKeySessionNotify>) -> windows_core::Result<IMFMediaKeySession> {
        self.not_implemented()
    }
    fn KeySystem(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSuspendNotify(&self) -> windows_core::Result<IMFCdmSuspendNotify> {
        self.not_implemented()
    }
}

impl IMFMediaKeys2_Impl for MediaFoundationContractMock_Impl {
    fn CreateSession2(&self, esessiontype: MF_MEDIAKEYSESSION_TYPE, pmfmediakeysessionnotify2: windows_core::Ref<'_, IMFMediaKeySessionNotify2>) -> windows_core::Result<IMFMediaKeySession2> {
        self.not_implemented()
    }
    fn SetServerCertificate(&self, pbservercertificate: *const u8, cb: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDOMException(&self, systemcode: windows_core::HRESULT) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
}

impl IMFMediaSession_Impl for MediaFoundationContractMock_Impl {
    fn SetTopology(&self, dwsettopologyflags: u32, ptopology: windows_core::Ref<'_, IMFTopology>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearTopologies(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Start(&self, pguidtimeformat: *const windows_core::GUID, pvarstartposition: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClock(&self) -> windows_core::Result<IMFClock> {
        self.not_implemented()
    }
    fn GetSessionCapabilities(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFullTopology(&self, dwgetfulltopologyflags: u32, topoid: u64) -> windows_core::Result<IMFTopology> {
        self.not_implemented()
    }
}

impl IMFMediaSharingEngine_Impl for MediaFoundationContractMock_Impl {
    fn GetDevice(&self, pdevice: *mut DEVICE_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaSharingEngineClassFactory_Impl for MediaFoundationContractMock_Impl {
    fn CreateInstance(&self, dwflags: u32, pattr: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<IMFMediaSharingEngine> {
        self.not_implemented()
    }
}

impl IMFMediaSinkPreroll_Impl for MediaFoundationContractMock_Impl {
    fn NotifyPreroll(&self, hnsupcomingstarttime: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaSource_Impl for MediaFoundationContractMock_Impl {
    fn GetCharacteristics(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CreatePresentationDescriptor(&self) -> windows_core::Result<IMFPresentationDescriptor> {
        self.not_implemented()
    }
    fn Start(&self, ppresentationdescriptor: windows_core::Ref<'_, IMFPresentationDescriptor>, pguidtimeformat: *const windows_core::GUID, pvarstartposition: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaSource2_Impl for MediaFoundationContractMock_Impl {
    fn SetMediaType(&self, dwstreamid: u32, pmediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaSourceEx_Impl for MediaFoundationContractMock_Impl {
    fn GetSourceAttributes(&self) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn GetStreamAttributes(&self, dwstreamidentifier: u32) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn SetD3DManager(&self, pmanager: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaSourceExtension_Impl for MediaFoundationContractMock_Impl {
    fn GetSourceBuffers(&self) -> Option<IMFSourceBufferList> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetActiveSourceBuffers(&self) -> Option<IMFSourceBufferList> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetReadyState(&self) -> MF_MSE_READY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetDuration(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetDuration(&self, duration: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSourceBuffer(&self, r#type: &windows_core::BSTR, pnotify: windows_core::Ref<'_, IMFSourceBufferNotify>) -> windows_core::Result<IMFSourceBuffer> {
        self.not_implemented()
    }
    fn RemoveSourceBuffer(&self, psourcebuffer: windows_core::Ref<'_, IMFSourceBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEndOfStream(&self, error: MF_MSE_ERROR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTypeSupported(&self, r#type: &windows_core::BSTR) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetSourceBuffer(&self, dwstreamindex: u32) -> Option<IMFSourceBuffer> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IMFMediaSourceExtensionLiveSeekableRange_Impl for MediaFoundationContractMock_Impl {
    fn SetLiveSeekableRange(&self, start: f64, end: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearLiveSeekableRange(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaSourceExtensionNotify_Impl for MediaFoundationContractMock_Impl {
    fn OnSourceOpen(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnSourceEnded(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnSourceClose(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFMediaSourcePresentationProvider_Impl for MediaFoundationContractMock_Impl {
    fn ForceEndOfPresentation(&self, ppresentationdescriptor: windows_core::Ref<'_, IMFPresentationDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaSourceTopologyProvider_Impl for MediaFoundationContractMock_Impl {
    fn GetMediaSourceTopology(&self, ppresentationdescriptor: windows_core::Ref<'_, IMFPresentationDescriptor>) -> windows_core::Result<IMFTopology> {
        self.not_implemented()
    }
}

impl IMFMediaStream_Impl for MediaFoundationContractMock_Impl {
    fn GetMediaSource(&self) -> windows_core::Result<IMFMediaSource> {
        self.not_implemented()
    }
    fn GetStreamDescriptor(&self) -> windows_core::Result<IMFStreamDescriptor> {
        self.not_implemented()
    }
    fn RequestSample(&self, ptoken: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaStream2_Impl for MediaFoundationContractMock_Impl {
    fn SetStreamState(&self, value: MF_STREAM_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamState(&self) -> windows_core::Result<MF_STREAM_STATE> {
        self.not_implemented()
    }
}

impl IMFMediaStreamSourceSampleRequest_Impl for MediaFoundationContractMock_Impl {
    fn SetSample(&self, value: windows_core::Ref<'_, IMFSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaTimeRange_Impl for MediaFoundationContractMock_Impl {
    fn GetLength(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetStart(&self, index: u32) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetEnd(&self, index: u32) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn ContainsTime(&self, time: f64) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddRange(&self, starttime: f64, endtime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFMediaTypeHandler_Impl for MediaFoundationContractMock_Impl {
    fn IsMediaTypeSupported(&self, pmediatype: windows_core::Ref<'_, IMFMediaType>, ppmediatype: windows_core::OutRef<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMediaTypeCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMediaTypeByIndex(&self, dwindex: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn SetCurrentMediaType(&self, pmediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentMediaType(&self) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn GetMajorType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IMFMetadata_Impl for MediaFoundationContractMock_Impl {
    fn SetLanguage(&self, pwszrfc1766: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLanguage(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetAllLanguages(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn SetProperty(&self, pwszname: &windows_core::PCWSTR, ppvvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(&self, pwszname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn DeleteProperty(&self, pwszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllPropertyNames(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
}

impl IMFMetadataProvider_Impl for MediaFoundationContractMock_Impl {
    fn GetMFMetadata(&self, ppresentationdescriptor: windows_core::Ref<'_, IMFPresentationDescriptor>, dwstreamidentifier: u32, dwflags: u32) -> windows_core::Result<IMFMetadata> {
        self.not_implemented()
    }
}

impl IMFMuxStreamAttributesManager_Impl for MediaFoundationContractMock_Impl {
    fn GetStreamCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAttributes(&self, dwmuxstreamindex: u32) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
}

impl IMFMuxStreamMediaTypeManager_Impl for MediaFoundationContractMock_Impl {
    fn GetStreamCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMediaType(&self, dwmuxstreamindex: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn GetStreamConfigurationCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddStreamConfiguration(&self, ullstreammask: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStreamConfiguration(&self, ullstreammask: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamConfiguration(&self, ulindex: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IMFMuxStreamSampleManager_Impl for MediaFoundationContractMock_Impl {
    fn GetStreamCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSample(&self, dwmuxstreamindex: u32) -> windows_core::Result<IMFSample> {
        self.not_implemented()
    }
    fn GetStreamConfiguration(&self) -> u64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IMFNetCredential_Impl for MediaFoundationContractMock_Impl {
    fn SetUser(&self, pbdata: *const u8, cbdata: u32, fdataisencrypted: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPassword(&self, pbdata: *const u8, cbdata: u32, fdataisencrypted: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUser(&self, pbdata: *mut u8, pcbdata: *mut u32, fencryptdata: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPassword(&self, pbdata: *mut u8, pcbdata: *mut u32, fencryptdata: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoggedOnUser(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IMFNetCredentialCache_Impl for MediaFoundationContractMock_Impl {
    fn GetCredential(&self, pszurl: &windows_core::PCWSTR, pszrealm: &windows_core::PCWSTR, dwauthenticationflags: u32, ppcred: windows_core::OutRef<'_, IMFNetCredential>, pdwrequirementsflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGood(&self, pcred: windows_core::Ref<'_, IMFNetCredential>, fgood: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUserOptions(&self, pcred: windows_core::Ref<'_, IMFNetCredential>, dwoptionsflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFNetCredentialManager_Impl for MediaFoundationContractMock_Impl {
    fn BeginGetCredentials(&self, pparam: *const MFNetCredentialManagerGetParam, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, pstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndGetCredentials(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<IMFNetCredential> {
        self.not_implemented()
    }
    fn SetGood(&self, pcred: windows_core::Ref<'_, IMFNetCredential>, fgood: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFNetCrossOriginSupport_Impl for MediaFoundationContractMock_Impl {
    fn GetCrossOriginPolicy(&self) -> windows_core::Result<MF_CROSS_ORIGIN_POLICY> {
        self.not_implemented()
    }
    fn GetSourceOrigin(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn IsSameOrigin(&self, wszurl: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IMFNetProxyLocator_Impl for MediaFoundationContractMock_Impl {
    fn FindFirstProxy(&self, pszhost: &windows_core::PCWSTR, pszurl: &windows_core::PCWSTR, freserved: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindNextProxy(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterProxyResult(&self, hrop: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProxy(&self, pszstr: windows_core::PWSTR, pcchstr: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IMFNetProxyLocator> {
        self.not_implemented()
    }
}

impl IMFNetProxyLocatorFactory_Impl for MediaFoundationContractMock_Impl {
    fn CreateProxyLocator(&self, pszprotocol: &windows_core::PCWSTR) -> windows_core::Result<IMFNetProxyLocator> {
        self.not_implemented()
    }
}

impl IMFNetResourceFilter_Impl for MediaFoundationContractMock_Impl {
    fn OnRedirect(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn OnSendingRequest(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFNetSchemeHandlerConfig_Impl for MediaFoundationContractMock_Impl {
    fn GetNumberOfSupportedProtocols(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSupportedProtocolType(&self, nprotocolindex: u32) -> windows_core::Result<MFNETSOURCE_PROTOCOL_TYPE> {
        self.not_implemented()
    }
    fn ResetProtocolRolloverSettings(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFObjectReferenceStream_Impl for MediaFoundationContractMock_Impl {
    fn SaveReference(&self, riid: *const windows_core::GUID, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadReference(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFOutputPolicy_Impl for MediaFoundationContractMock_Impl {
    fn GenerateRequiredSchemas(&self, dwattributes: u32, guidoutputsubtype: &windows_core::GUID, rgguidprotectionschemassupported: *const windows_core::GUID, cprotectionschemassupported: u32) -> windows_core::Result<IMFCollection> {
        self.not_implemented()
    }
    fn GetOriginatorID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetMinimumGRLVersion(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMFOutputSchema_Impl for MediaFoundationContractMock_Impl {
    fn GetSchemaType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetConfigurationData(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOriginatorID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IMFOutputTrustAuthority_Impl for MediaFoundationContractMock_Impl {
    fn GetAction(&self) -> windows_core::Result<MFPOLICYMANAGER_ACTION> {
        self.not_implemented()
    }
    fn SetPolicy(&self, pppolicy: *const Option<IMFOutputPolicy>, npolicy: u32, ppbticket: *mut *mut u8, pcbticket: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFPMPClient_Impl for MediaFoundationContractMock_Impl {
    fn SetPMPHost(&self, ppmphost: windows_core::Ref<'_, IMFPMPHost>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFPMPClientApp_Impl for MediaFoundationContractMock_Impl {
    fn SetPMPHost(&self, ppmphost: windows_core::Ref<'_, IMFPMPHostApp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFPMPHost_Impl for MediaFoundationContractMock_Impl {
    fn LockProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnlockProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateObjectByCLSID(&self, clsid: *const windows_core::GUID, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFPMPHostApp_Impl for MediaFoundationContractMock_Impl {
    fn LockProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnlockProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivateClassById(&self, id: &windows_core::PCWSTR, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFPMPServer_Impl for MediaFoundationContractMock_Impl {
    fn LockProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnlockProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateObjectByCLSID(&self, clsid: *const windows_core::GUID, riid: *const windows_core::GUID, ppobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFPMediaItem_Impl for MediaFoundationContractMock_Impl {
    fn GetMediaPlayer(&self) -> windows_core::Result<IMFPMediaPlayer> {
        self.not_implemented()
    }
    fn GetURL(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetObject(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetUserData(&self) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn SetUserData(&self, dwuserdata: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStartStopPosition(&self, pguidstartpositiontype: *mut windows_core::GUID, pvstartvalue: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pguidstoppositiontype: *mut windows_core::GUID, pvstopvalue: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStartStopPosition(&self, pguidstartpositiontype: *const windows_core::GUID, pvstartvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pguidstoppositiontype: *const windows_core::GUID, pvstopvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HasVideo(&self, pfhasvideo: *mut windows_core::BOOL, pfselected: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HasAudio(&self, pfhasaudio: *mut windows_core::BOOL, pfselected: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsProtected(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetDuration(&self, guidpositiontype: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn GetNumberOfStreams(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStreamSelection(&self, dwstreamindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetStreamSelection(&self, dwstreamindex: u32, fenabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamAttribute(&self, dwstreamindex: u32, guidmfattribute: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn GetPresentationAttribute(&self, guidmfattribute: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn GetCharacteristics(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetStreamSink(&self, dwstreamindex: u32, pmediasink: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMetadata(&self) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore> {
        self.not_implemented()
    }
}

impl IMFPMediaPlayer_Impl for MediaFoundationContractMock_Impl {
    fn Play(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FrameStep(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPosition(&self, guidpositiontype: *const windows_core::GUID, pvpositionvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPosition(&self, guidpositiontype: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn GetDuration(&self, guidpositiontype: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn SetRate(&self, flrate: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRate(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn GetSupportedRates(&self, fforwarddirection: windows_core::BOOL, pflslowestrate: *mut f32, pflfastestrate: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetState(&self) -> windows_core::Result<MFP_MEDIAPLAYER_STATE> {
        self.not_implemented()
    }
    fn CreateMediaItemFromURL(&self, pwszurl: &windows_core::PCWSTR, fsync: windows_core::BOOL, dwuserdata: usize, ppmediaitem: windows_core::OutRef<'_, IMFPMediaItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateMediaItemFromObject(&self, piunknownobj: windows_core::Ref<'_, windows_core::IUnknown>, fsync: windows_core::BOOL, dwuserdata: usize, ppmediaitem: windows_core::OutRef<'_, IMFPMediaItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMediaItem(&self, pimfpmediaitem: windows_core::Ref<'_, IMFPMediaItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearMediaItem(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMediaItem(&self) -> windows_core::Result<IMFPMediaItem> {
        self.not_implemented()
    }
    fn GetVolume(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetVolume(&self, flvolume: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBalance(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetBalance(&self, flbalance: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMute(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetMute(&self, fmute: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNativeVideoSize(&self, pszvideo: *mut windows::Win32::Foundation::SIZE, pszarvideo: *mut windows::Win32::Foundation::SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdealVideoSize(&self, pszmin: *mut windows::Win32::Foundation::SIZE, pszmax: *mut windows::Win32::Foundation::SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVideoSourceRect(&self, pnrcsource: *const MFVideoNormalizedRect) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoSourceRect(&self) -> windows_core::Result<MFVideoNormalizedRect> {
        self.not_implemented()
    }
    fn SetAspectRatioMode(&self, dwaspectratiomode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAspectRatioMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetVideoWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn UpdateVideo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBorderColor(&self, clr: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBorderColor(&self) -> windows_core::Result<windows::Win32::Foundation::COLORREF> {
        self.not_implemented()
    }
    fn InsertEffect(&self, peffect: windows_core::Ref<'_, windows_core::IUnknown>, foptional: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEffect(&self, peffect: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllEffects(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFPMediaPlayerCallback_Impl for MediaFoundationContractMock_Impl {
    fn OnMediaPlayerEvent(&self, peventheader: *const MFP_EVENT_HEADER) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFPluginControl_Impl for MediaFoundationContractMock_Impl {
    fn GetPreferredClsid(&self, plugintype: u32, selector: &windows_core::PCWSTR) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetPreferredClsidByIndex(&self, plugintype: u32, index: u32, selector: *mut windows_core::PWSTR, clsid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPreferredClsid(&self, plugintype: u32, selector: &windows_core::PCWSTR, clsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDisabled(&self, plugintype: u32, clsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisabledByIndex(&self, plugintype: u32, index: u32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetDisabled(&self, plugintype: u32, clsid: *const windows_core::GUID, disabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFPluginControl2_Impl for MediaFoundationContractMock_Impl {
    fn SetPolicy(&self, policy: MF_PLUGIN_CONTROL_POLICY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFPresentationClock_Impl for MediaFoundationContractMock_Impl {
    fn SetTimeSource(&self, ptimesource: windows_core::Ref<'_, IMFPresentationTimeSource>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTimeSource(&self) -> windows_core::Result<IMFPresentationTimeSource> {
        self.not_implemented()
    }
    fn GetTime(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn AddClockStateSink(&self, pstatesink: windows_core::Ref<'_, IMFClockStateSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveClockStateSink(&self, pstatesink: windows_core::Ref<'_, IMFClockStateSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Start(&self, llclockstartoffset: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFPresentationDescriptor_Impl for MediaFoundationContractMock_Impl {
    fn GetStreamDescriptorCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStreamDescriptorByIndex(&self, dwindex: u32, pfselected: *mut windows_core::BOOL, ppdescriptor: windows_core::OutRef<'_, IMFStreamDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectStream(&self, dwdescriptorindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeselectStream(&self, dwdescriptorindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IMFPresentationDescriptor> {
        self.not_implemented()
    }
}

impl IMFPresentationTimeSource_Impl for MediaFoundationContractMock_Impl {
    fn GetUnderlyingClock(&self) -> windows_core::Result<IMFClock> {
        self.not_implemented()
    }
}

impl IMFProtectedEnvironmentAccess_Impl for MediaFoundationContractMock_Impl {
    fn Call(&self, inputlength: u32, input: *const u8, outputlength: u32, output: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadGRL(&self, outputlength: *mut u32, output: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFQualityAdvise_Impl for MediaFoundationContractMock_Impl {
    fn SetDropMode(&self, edropmode: MF_QUALITY_DROP_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQualityLevel(&self, equalitylevel: MF_QUALITY_LEVEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDropMode(&self) -> windows_core::Result<MF_QUALITY_DROP_MODE> {
        self.not_implemented()
    }
    fn GetQualityLevel(&self) -> windows_core::Result<MF_QUALITY_LEVEL> {
        self.not_implemented()
    }
    fn DropTime(&self, hnsamounttodrop: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFQualityAdvise2_Impl for MediaFoundationContractMock_Impl {
    fn NotifyQualityEvent(&self, pevent: windows_core::Ref<'_, IMFMediaEvent>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMFQualityAdviseLimits_Impl for MediaFoundationContractMock_Impl {
    fn GetMaximumDropMode(&self) -> windows_core::Result<MF_QUALITY_DROP_MODE> {
        self.not_implemented()
    }
    fn GetMinimumQualityLevel(&self) -> windows_core::Result<MF_QUALITY_LEVEL> {
        self.not_implemented()
    }
}

impl IMFQualityManager_Impl for MediaFoundationContractMock_Impl {
    fn NotifyTopology(&self, ptopology: windows_core::Ref<'_, IMFTopology>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyPresentationClock(&self, pclock: windows_core::Ref<'_, IMFPresentationClock>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyProcessInput(&self, pnode: windows_core::Ref<'_, IMFTopologyNode>, linputindex: i32, psample: windows_core::Ref<'_, IMFSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyProcessOutput(&self, pnode: windows_core::Ref<'_, IMFTopologyNode>, loutputindex: i32, psample: windows_core::Ref<'_, IMFSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyQualityEvent(&self, pobject: windows_core::Ref<'_, windows_core::IUnknown>, pevent: windows_core::Ref<'_, IMFMediaEvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFRateControl_Impl for MediaFoundationContractMock_Impl {
    fn SetRate(&self, fthin: windows_core::BOOL, flrate: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRate(&self, pfthin: *mut windows_core::BOOL, pflrate: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFRateSupport_Impl for MediaFoundationContractMock_Impl {
    fn GetSlowestRate(&self, edirection: MFRATE_DIRECTION, fthin: windows_core::BOOL) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn GetFastestRate(&self, edirection: MFRATE_DIRECTION, fthin: windows_core::BOOL) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn IsRateSupported(&self, fthin: windows_core::BOOL, flrate: f32, pflnearestsupportedrate: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFReadWriteClassFactory_Impl for MediaFoundationContractMock_Impl {
    fn CreateInstanceFromURL(&self, clsid: *const windows_core::GUID, pwszurl: &windows_core::PCWSTR, pattributes: windows_core::Ref<'_, IMFAttributes>, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateInstanceFromObject(&self, clsid: *const windows_core::GUID, punkobject: windows_core::Ref<'_, windows_core::IUnknown>, pattributes: windows_core::Ref<'_, IMFAttributes>, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFRealTimeClient_Impl for MediaFoundationContractMock_Impl {
    fn RegisterThreads(&self, dwtaskindex: u32, wszclass: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterThreads(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWorkQueue(&self, dwworkqueueid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFRealTimeClientEx_Impl for MediaFoundationContractMock_Impl {
    fn RegisterThreadsEx(&self, pdwtaskindex: *mut u32, wszclassname: &windows_core::PCWSTR, lbasepriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterThreads(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWorkQueueEx(&self, dwmultithreadedworkqueueid: u32, lworkitembasepriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFRelativePanelReport_Impl for MediaFoundationContractMock_Impl {
    fn GetRelativePanel(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMFRelativePanelWatcher_Impl for MediaFoundationContractMock_Impl {
    fn BeginGetReport(&self, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, pstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndGetReport(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<IMFRelativePanelReport> {
        self.not_implemented()
    }
    fn GetReport(&self) -> windows_core::Result<IMFRelativePanelReport> {
        self.not_implemented()
    }
}

impl IMFShutdown_Impl for MediaFoundationContractMock_Impl {
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetShutdownStatus(&self) -> windows_core::Result<MFSHUTDOWN_STATUS> {
        self.not_implemented()
    }
}

impl IMFRemoteAsyncCallback_Impl for MediaFoundationContractMock_Impl {
    fn Invoke(&self, hr: windows_core::HRESULT, premoteresult: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFRemoteDesktopPlugin_Impl for MediaFoundationContractMock_Impl {
    fn UpdateTopology(&self, ptopology: windows_core::Ref<'_, IMFTopology>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFRemoteProxy_Impl for MediaFoundationContractMock_Impl {
    fn GetRemoteObject(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRemoteHost(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSAMIStyle_Impl for MediaFoundationContractMock_Impl {
    fn GetStyleCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStyles(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn SetSelectedStyle(&self, pwszstyle: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSelectedStyle(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IMFSSLCertificateManager_Impl for MediaFoundationContractMock_Impl {
    fn GetClientCertificate(&self, pszurl: &windows_core::PCWSTR, ppbdata: *mut *mut u8, pcbdata: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginGetClientCertificate(&self, pszurl: &windows_core::PCWSTR, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, pstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndGetClientCertificate(&self, presult: windows_core::Ref<'_, IMFAsyncResult>, ppbdata: *mut *mut u8, pcbdata: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCertificatePolicy(&self, pszurl: &windows_core::PCWSTR, pfoverrideautomaticcheck: *mut windows_core::BOOL, pfclientcertificateavailable: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnServerCertificate(&self, pszurl: &windows_core::PCWSTR, pbdata: *const u8, cbdata: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IMFSample_Impl for MediaFoundationContractMock_Impl {
    fn GetSampleFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSampleFlags(&self, dwsampleflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSampleTime(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn SetSampleTime(&self, hnssampletime: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSampleDuration(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn SetSampleDuration(&self, hnssampleduration: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBufferCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBufferByIndex(&self, dwindex: u32) -> windows_core::Result<IMFMediaBuffer> {
        self.not_implemented()
    }
    fn ConvertToContiguousBuffer(&self) -> windows_core::Result<IMFMediaBuffer> {
        self.not_implemented()
    }
    fn AddBuffer(&self, pbuffer: windows_core::Ref<'_, IMFMediaBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveBufferByIndex(&self, dwindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllBuffers(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTotalLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CopyToBuffer(&self, pbuffer: windows_core::Ref<'_, IMFMediaBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSampleAllocatorControl_Impl for MediaFoundationContractMock_Impl {
    fn SetDefaultAllocator(&self, dwoutputstreamid: u32, pallocator: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllocatorUsage(&self, dwoutputstreamid: u32, pdwinputstreamid: *mut u32, peusage: *mut MFSampleAllocatorUsage) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSampleGrabberSinkCallback_Impl for MediaFoundationContractMock_Impl {
    fn OnSetPresentationClock(&self, ppresentationclock: windows_core::Ref<'_, IMFPresentationClock>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnProcessSample(&self, guidmajormediatype: *const windows_core::GUID, dwsampleflags: u32, llsampletime: i64, llsampleduration: i64, psamplebuffer: *const u8, dwsamplesize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnShutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSampleGrabberSinkCallback2_Impl for MediaFoundationContractMock_Impl {
    fn OnProcessSampleEx(&self, guidmajormediatype: *const windows_core::GUID, dwsampleflags: u32, llsampletime: i64, llsampleduration: i64, psamplebuffer: *const u8, dwsamplesize: u32, pattributes: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSampleOutputStream_Impl for MediaFoundationContractMock_Impl {
    fn BeginWriteSample(&self, psample: windows_core::Ref<'_, IMFSample>, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndWriteSample(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSampleProtection_Impl for MediaFoundationContractMock_Impl {
    fn GetInputProtectionVersion(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputProtectionVersion(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProtectionCertificate(&self, dwversion: u32, ppcert: *mut *mut u8, pcbcert: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitOutputProtection(&self, dwversion: u32, dwoutputid: u32, pbcert: *const u8, cbcert: u32, ppbseed: *mut *mut u8, pcbseed: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitInputProtection(&self, dwversion: u32, dwinputid: u32, pbseed: *const u8, cbseed: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSaveJob_Impl for MediaFoundationContractMock_Impl {
    fn BeginSave(&self, pstream: windows_core::Ref<'_, IMFByteStream>, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, pstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSave(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelSave(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProgress(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMFSchemeHandler_Impl for MediaFoundationContractMock_Impl {
    fn BeginCreateObject(&self, pwszurl: &windows_core::PCWSTR, dwflags: u32, pprops: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>, ppiunknowncancelcookie: windows_core::OutRef<'_, windows_core::IUnknown>, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndCreateObject(&self, presult: windows_core::Ref<'_, IMFAsyncResult>, pobjecttype: *mut MF_OBJECT_TYPE, ppobject: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelObjectCreation(&self, piunknowncancelcookie: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSecureBuffer_Impl for MediaFoundationContractMock_Impl {
    fn GetIdentifier(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IMFSecureChannel_Impl for MediaFoundationContractMock_Impl {
    fn GetCertificate(&self, ppcert: *mut *mut u8, pcbcert: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetupSession(&self, pbencryptedsessionkey: *const u8, cbsessionkey: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSeekInfo_Impl for MediaFoundationContractMock_Impl {
    fn GetNearestKeyFrames(&self, pguidtimeformat: *const windows_core::GUID, pvarstartposition: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pvarpreviouskeyframe: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pvarnextkeyframe: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSensorActivitiesReport_Impl for MediaFoundationContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetActivityReport(&self, index: u32) -> windows_core::Result<IMFSensorActivityReport> {
        self.not_implemented()
    }
    fn GetActivityReportByDeviceName(&self, symbolicname: &windows_core::PCWSTR) -> windows_core::Result<IMFSensorActivityReport> {
        self.not_implemented()
    }
}

impl IMFSensorActivitiesReportCallback_Impl for MediaFoundationContractMock_Impl {
    fn OnActivitiesReport(&self, sensoractivitiesreport: windows_core::Ref<'_, IMFSensorActivitiesReport>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSensorActivityMonitor_Impl for MediaFoundationContractMock_Impl {
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSensorActivityReport_Impl for MediaFoundationContractMock_Impl {
    fn GetFriendlyName(&self, friendlyname: windows_core::PWSTR, cchfriendlyname: u32, pcchwritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolicLink(&self, symboliclink: windows_core::PWSTR, cchsymboliclink: u32, pcchwritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProcessActivity(&self, index: u32) -> windows_core::Result<IMFSensorProcessActivity> {
        self.not_implemented()
    }
}

impl IMFSensorDevice_Impl for MediaFoundationContractMock_Impl {
    fn GetDeviceId(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetDeviceType(&self) -> windows_core::Result<MFSensorDeviceType> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetSymbolicLink(&self, symboliclink: windows_core::PWSTR, cchsymboliclink: i32, pcchwritten: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeviceAttributes(&self) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn GetStreamAttributesCount(&self, etype: MFSensorStreamType) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStreamAttributes(&self, etype: MFSensorStreamType, dwindex: u32) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn SetSensorDeviceMode(&self, emode: MFSensorDeviceMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSensorDeviceMode(&self) -> windows_core::Result<MFSensorDeviceMode> {
        self.not_implemented()
    }
}

impl IMFSensorGroup_Impl for MediaFoundationContractMock_Impl {
    fn GetSymbolicLink(&self, symboliclink: windows_core::PWSTR, cchsymboliclink: i32, pcchwritten: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetSensorGroupAttributes(&self) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn GetSensorDeviceCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSensorDevice(&self, dwindex: u32) -> windows_core::Result<IMFSensorDevice> {
        self.not_implemented()
    }
    fn SetDefaultSensorDeviceIndex(&self, dwindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultSensorDeviceIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CreateMediaSource(&self) -> windows_core::Result<IMFMediaSource> {
        self.not_implemented()
    }
}

impl IMFSensorProcessActivity_Impl for MediaFoundationContractMock_Impl {
    fn GetProcessId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStreamingState(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetStreamingMode(&self) -> windows_core::Result<MFSensorDeviceMode> {
        self.not_implemented()
    }
    fn GetReportTime(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
}

impl IMFSensorProfile_Impl for MediaFoundationContractMock_Impl {
    fn GetProfileId(&self, pid: *mut SENSORPROFILEID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddProfileFilter(&self, streamid: u32, wzfiltersetstring: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsMediaTypeSupported(&self, streamid: u32, pmediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn AddBlockedControl(&self, wzblockedcontrol: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSensorProfileCollection_Impl for MediaFoundationContractMock_Impl {
    fn GetProfileCount(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetProfile(&self, index: u32) -> windows_core::Result<IMFSensorProfile> {
        self.not_implemented()
    }
    fn AddProfile(&self, pprofile: windows_core::Ref<'_, IMFSensorProfile>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindProfile(&self, profileid: *const SENSORPROFILEID) -> windows_core::Result<IMFSensorProfile> {
        self.not_implemented()
    }
    fn RemoveProfileByIndex(&self, index: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn RemoveProfile(&self, profileid: *const SENSORPROFILEID) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFSensorStream_Impl for MediaFoundationContractMock_Impl {
    fn GetMediaTypeCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMediaType(&self, dwindex: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn CloneSensorStream(&self) -> windows_core::Result<IMFSensorStream> {
        self.not_implemented()
    }
}

impl IMFSensorTransformFactory_Impl for MediaFoundationContractMock_Impl {
    fn GetFactoryAttributes(&self) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn InitializeFactory(&self, dwmaxtransformcount: u32, psensordevices: windows_core::Ref<'_, IMFCollection>, pattributes: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransformCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTransformInformation(&self, transformindex: u32, pguidtransformid: *mut windows_core::GUID, ppattributes: windows_core::OutRef<'_, IMFAttributes>, ppstreaminformation: windows_core::OutRef<'_, IMFCollection>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateTransform(&self, guidsensortransformid: *const windows_core::GUID, pattributes: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<IMFDeviceTransform> {
        self.not_implemented()
    }
}

impl IMFSequencerSource_Impl for MediaFoundationContractMock_Impl {
    fn AppendTopology(&self, ptopology: windows_core::Ref<'_, IMFTopology>, dwflags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DeleteTopology(&self, dwid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPresentationContext(&self, ppd: windows_core::Ref<'_, IMFPresentationDescriptor>, pid: *mut u32, pptopology: windows_core::OutRef<'_, IMFTopology>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateTopology(&self, dwid: u32, ptopology: windows_core::Ref<'_, IMFTopology>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateTopologyFlags(&self, dwid: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSharingEngineClassFactory_Impl for MediaFoundationContractMock_Impl {
    fn CreateInstance(&self, dwflags: u32, pattr: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMFSignedLibrary_Impl for MediaFoundationContractMock_Impl {
    fn GetProcedureAddress(&self, name: &windows_core::PCSTR, address: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSimpleAudioVolume_Impl for MediaFoundationContractMock_Impl {
    fn SetMasterVolume(&self, flevel: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMasterVolume(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetMute(&self, bmute: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMute(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IMFSinkWriter_Impl for MediaFoundationContractMock_Impl {
    fn AddStream(&self, ptargetmediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetInputMediaType(&self, dwstreamindex: u32, pinputmediatype: windows_core::Ref<'_, IMFMediaType>, pencodingparameters: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginWriting(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteSample(&self, dwstreamindex: u32, psample: windows_core::Ref<'_, IMFSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendStreamTick(&self, dwstreamindex: u32, lltimestamp: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlaceMarker(&self, dwstreamindex: u32, pvcontext: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyEndOfSegment(&self, dwstreamindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flush(&self, dwstreamindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finalize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetServiceForStream(&self, dwstreamindex: u32, guidservice: *const windows_core::GUID, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatistics(&self, dwstreamindex: u32, pstats: *mut MF_SINK_WRITER_STATISTICS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSinkWriterCallback_Impl for MediaFoundationContractMock_Impl {
    fn OnFinalize(&self, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnMarker(&self, dwstreamindex: u32, pvcontext: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSinkWriterCallback2_Impl for MediaFoundationContractMock_Impl {
    fn OnTransformChange(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStreamError(&self, dwstreamindex: u32, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSinkWriterEncoderConfig_Impl for MediaFoundationContractMock_Impl {
    fn SetTargetMediaType(&self, dwstreamindex: u32, ptargetmediatype: windows_core::Ref<'_, IMFMediaType>, pencodingparameters: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlaceEncodingParameters(&self, dwstreamindex: u32, pencodingparameters: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSinkWriterEx_Impl for MediaFoundationContractMock_Impl {
    fn GetTransformForStream(&self, dwstreamindex: u32, dwtransformindex: u32, pguidcategory: *mut windows_core::GUID, pptransform: windows_core::OutRef<'_, IMFTransform>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSourceBuffer_Impl for MediaFoundationContractMock_Impl {
    fn GetUpdating(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetBuffered(&self) -> windows_core::Result<IMFMediaTimeRange> {
        self.not_implemented()
    }
    fn GetTimeStampOffset(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetTimeStampOffset(&self, offset: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAppendWindowStart(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetAppendWindowStart(&self, time: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAppendWindowEnd(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetAppendWindowEnd(&self, time: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(&self, pdata: *const u8, len: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendByteStream(&self, pstream: windows_core::Ref<'_, IMFByteStream>, pmaxlen: *const u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, start: f64, end: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSourceBufferAppendMode_Impl for MediaFoundationContractMock_Impl {
    fn GetAppendMode(&self) -> MF_MSE_APPEND_MODE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetAppendMode(&self, mode: MF_MSE_APPEND_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSourceBufferList_Impl for MediaFoundationContractMock_Impl {
    fn GetLength(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetSourceBuffer(&self, index: u32) -> Option<IMFSourceBuffer> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IMFSourceBufferNotify_Impl for MediaFoundationContractMock_Impl {
    fn OnUpdateStart(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnAbort(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnError(&self, hr: windows_core::HRESULT) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnUpdate(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnUpdateEnd(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFSourceOpenMonitor_Impl for MediaFoundationContractMock_Impl {
    fn OnSourceEvent(&self, pevent: windows_core::Ref<'_, IMFMediaEvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSourceReader_Impl for MediaFoundationContractMock_Impl {
    fn GetStreamSelection(&self, dwstreamindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetStreamSelection(&self, dwstreamindex: u32, fselected: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNativeMediaType(&self, dwstreamindex: u32, dwmediatypeindex: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn GetCurrentMediaType(&self, dwstreamindex: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn SetCurrentMediaType(&self, dwstreamindex: u32, pdwreserved: *const u32, pmediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCurrentPosition(&self, guidtimeformat: *const windows_core::GUID, varposition: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadSample(&self, dwstreamindex: u32, dwcontrolflags: u32, pdwactualstreamindex: *mut u32, pdwstreamflags: *mut u32, plltimestamp: *mut i64, ppsample: windows_core::OutRef<'_, IMFSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flush(&self, dwstreamindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetServiceForStream(&self, dwstreamindex: u32, guidservice: *const windows_core::GUID, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPresentationAttribute(&self, dwstreamindex: u32, guidattribute: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
}

impl IMFSourceReaderCallback_Impl for MediaFoundationContractMock_Impl {
    fn OnReadSample(&self, hrstatus: windows_core::HRESULT, dwstreamindex: u32, dwstreamflags: u32, lltimestamp: i64, psample: windows_core::Ref<'_, IMFSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnFlush(&self, dwstreamindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEvent(&self, dwstreamindex: u32, pevent: windows_core::Ref<'_, IMFMediaEvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSourceReaderCallback2_Impl for MediaFoundationContractMock_Impl {
    fn OnTransformChange(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStreamError(&self, dwstreamindex: u32, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSourceReaderEx_Impl for MediaFoundationContractMock_Impl {
    fn SetNativeMediaType(&self, dwstreamindex: u32, pmediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddTransformForStream(&self, dwstreamindex: u32, ptransformoractivate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllTransformsForStream(&self, dwstreamindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransformForStream(&self, dwstreamindex: u32, dwtransformindex: u32, pguidcategory: *mut windows_core::GUID, pptransform: windows_core::OutRef<'_, IMFTransform>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSourceResolver_Impl for MediaFoundationContractMock_Impl {
    fn CreateObjectFromURL(&self, pwszurl: &windows_core::PCWSTR, dwflags: u32, pprops: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>, pobjecttype: *mut MF_OBJECT_TYPE, ppobject: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateObjectFromByteStream(&self, pbytestream: windows_core::Ref<'_, IMFByteStream>, pwszurl: &windows_core::PCWSTR, dwflags: u32, pprops: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>, pobjecttype: *mut MF_OBJECT_TYPE, ppobject: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginCreateObjectFromURL(&self, pwszurl: &windows_core::PCWSTR, dwflags: u32, pprops: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>, ppiunknowncancelcookie: windows_core::OutRef<'_, windows_core::IUnknown>, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndCreateObjectFromURL(&self, presult: windows_core::Ref<'_, IMFAsyncResult>, pobjecttype: *mut MF_OBJECT_TYPE, ppobject: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginCreateObjectFromByteStream(&self, pbytestream: windows_core::Ref<'_, IMFByteStream>, pwszurl: &windows_core::PCWSTR, dwflags: u32, pprops: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>, ppiunknowncancelcookie: windows_core::OutRef<'_, windows_core::IUnknown>, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndCreateObjectFromByteStream(&self, presult: windows_core::Ref<'_, IMFAsyncResult>, pobjecttype: *mut MF_OBJECT_TYPE, ppobject: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelObjectCreation(&self, piunknowncancelcookie: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSpatialAudioObjectBuffer_Impl for MediaFoundationContractMock_Impl {
    fn SetID(&self, u32id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetID(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetType(&self, r#type: windows::Win32::Media::Audio::AudioObjectType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetType(&self) -> windows_core::Result<windows::Win32::Media::Audio::AudioObjectType> {
        self.not_implemented()
    }
    fn GetMetadataItems(&self) -> windows_core::Result<windows::Win32::Media::Audio::ISpatialAudioMetadataItems> {
        self.not_implemented()
    }
}

impl IMFSpatialAudioSample_Impl for MediaFoundationContractMock_Impl {
    fn GetObjectCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddSpatialAudioObject(&self, paudioobjbuffer: windows_core::Ref<'_, IMFSpatialAudioObjectBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpatialAudioObjectByIndex(&self, dwindex: u32) -> windows_core::Result<IMFSpatialAudioObjectBuffer> {
        self.not_implemented()
    }
}

impl IMFStreamDescriptor_Impl for MediaFoundationContractMock_Impl {
    fn GetStreamIdentifier(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMediaTypeHandler(&self) -> windows_core::Result<IMFMediaTypeHandler> {
        self.not_implemented()
    }
}

impl IMFStreamSink_Impl for MediaFoundationContractMock_Impl {
    fn GetMediaSink(&self) -> windows_core::Result<IMFMediaSink> {
        self.not_implemented()
    }
    fn GetIdentifier(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMediaTypeHandler(&self) -> windows_core::Result<IMFMediaTypeHandler> {
        self.not_implemented()
    }
    fn ProcessSample(&self, psample: windows_core::Ref<'_, IMFSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlaceMarker(&self, emarkertype: MFSTREAMSINK_MARKER_TYPE, pvarmarkervalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pvarcontextvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFStreamingSinkConfig_Impl for MediaFoundationContractMock_Impl {
    fn StartStreaming(&self, fseekoffsetisbyteoffset: windows_core::BOOL, qwseekoffset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFSystemId_Impl for MediaFoundationContractMock_Impl {
    fn GetData(&self, size: *mut u32, data: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setup(&self, stage: u32, cbin: u32, pbin: *const u8, pcbout: *mut u32, ppbout: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTimecodeTranslate_Impl for MediaFoundationContractMock_Impl {
    fn BeginConvertTimecodeToHNS(&self, ppropvartimecode: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndConvertTimecodeToHNS(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn BeginConvertHNSToTimecode(&self, hnstime: i64, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndConvertHNSToTimecode(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
}

impl IMFTimedText_Impl for MediaFoundationContractMock_Impl {
    fn RegisterNotifications(&self, notify: windows_core::Ref<'_, IMFTimedTextNotify>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectTrack(&self, trackid: u32, selected: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDataSource(&self, bytestream: windows_core::Ref<'_, IMFByteStream>, label: &windows_core::PCWSTR, language: &windows_core::PCWSTR, kind: MF_TIMED_TEXT_TRACK_KIND, isdefault: windows_core::BOOL) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddDataSourceFromUrl(&self, url: &windows_core::PCWSTR, label: &windows_core::PCWSTR, language: &windows_core::PCWSTR, kind: MF_TIMED_TEXT_TRACK_KIND, isdefault: windows_core::BOOL) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddTrack(&self, label: &windows_core::PCWSTR, language: &windows_core::PCWSTR, kind: MF_TIMED_TEXT_TRACK_KIND) -> windows_core::Result<IMFTimedTextTrack> {
        self.not_implemented()
    }
    fn RemoveTrack(&self, track: windows_core::Ref<'_, IMFTimedTextTrack>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCueTimeOffset(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetCueTimeOffset(&self, offset: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTracks(&self) -> windows_core::Result<IMFTimedTextTrackList> {
        self.not_implemented()
    }
    fn GetActiveTracks(&self) -> windows_core::Result<IMFTimedTextTrackList> {
        self.not_implemented()
    }
    fn GetTextTracks(&self) -> windows_core::Result<IMFTimedTextTrackList> {
        self.not_implemented()
    }
    fn GetMetadataTracks(&self) -> windows_core::Result<IMFTimedTextTrackList> {
        self.not_implemented()
    }
    fn SetInBandEnabled(&self, enabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsInBandEnabled(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IMFTimedTextBinary_Impl for MediaFoundationContractMock_Impl {
    fn GetData(&self, data: *mut *mut u8, length: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTimedTextBouten_Impl for MediaFoundationContractMock_Impl {
    fn GetBoutenType(&self) -> windows_core::Result<MF_TIMED_TEXT_BOUTEN_TYPE> {
        self.not_implemented()
    }
    fn GetBoutenColor(&self) -> windows_core::Result<MFARGB> {
        self.not_implemented()
    }
    fn GetBoutenPosition(&self) -> windows_core::Result<MF_TIMED_TEXT_BOUTEN_POSITION> {
        self.not_implemented()
    }
}

impl IMFTimedTextCue_Impl for MediaFoundationContractMock_Impl {
    fn GetId(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetOriginalId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetCueKind(&self) -> MF_TIMED_TEXT_TRACK_KIND {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetStartTime(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetDuration(&self) -> f64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetTrackId(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetData(&self) -> windows_core::Result<IMFTimedTextBinary> {
        self.not_implemented()
    }
    fn GetRegion(&self) -> windows_core::Result<IMFTimedTextRegion> {
        self.not_implemented()
    }
    fn GetStyle(&self) -> windows_core::Result<IMFTimedTextStyle> {
        self.not_implemented()
    }
    fn GetLineCount(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetLine(&self, index: u32) -> windows_core::Result<IMFTimedTextFormattedText> {
        self.not_implemented()
    }
}

impl IMFTimedTextCueList_Impl for MediaFoundationContractMock_Impl {
    fn GetLength(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetCueByIndex(&self, index: u32) -> windows_core::Result<IMFTimedTextCue> {
        self.not_implemented()
    }
    fn GetCueById(&self, id: u32) -> windows_core::Result<IMFTimedTextCue> {
        self.not_implemented()
    }
    fn GetCueByOriginalId(&self, originalid: &windows_core::PCWSTR) -> windows_core::Result<IMFTimedTextCue> {
        self.not_implemented()
    }
    fn AddTextCue(&self, start: f64, duration: f64, text: &windows_core::PCWSTR, cue: windows_core::OutRef<'_, IMFTimedTextCue>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDataCue(&self, start: f64, duration: f64, data: *const u8, datasize: u32, cue: windows_core::OutRef<'_, IMFTimedTextCue>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveCue(&self, cue: windows_core::Ref<'_, IMFTimedTextCue>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTimedTextFormattedText_Impl for MediaFoundationContractMock_Impl {
    fn GetText(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetSubformattingCount(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetSubformatting(&self, index: u32, firstchar: *mut u32, charlength: *mut u32, style: windows_core::OutRef<'_, IMFTimedTextStyle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTimedTextNotify_Impl for MediaFoundationContractMock_Impl {
    fn TrackAdded(&self, trackid: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn TrackRemoved(&self, trackid: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn TrackSelected(&self, trackid: u32, selected: windows_core::BOOL) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn TrackReadyStateChanged(&self, trackid: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Error(&self, errorcode: MF_TIMED_TEXT_ERROR_CODE, extendederrorcode: windows_core::HRESULT, sourcetrackid: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Cue(&self, cueevent: MF_TIMED_TEXT_CUE_EVENT, currenttime: f64, cue: windows_core::Ref<'_, IMFTimedTextCue>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reset(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMFTimedTextRegion_Impl for MediaFoundationContractMock_Impl {
    fn GetName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetPosition(&self, px: *mut f64, py: *mut f64, unittype: *mut MF_TIMED_TEXT_UNIT_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtent(&self, pwidth: *mut f64, pheight: *mut f64, unittype: *mut MF_TIMED_TEXT_UNIT_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackgroundColor(&self) -> windows_core::Result<MFARGB> {
        self.not_implemented()
    }
    fn GetWritingMode(&self) -> windows_core::Result<MF_TIMED_TEXT_WRITING_MODE> {
        self.not_implemented()
    }
    fn GetDisplayAlignment(&self) -> windows_core::Result<MF_TIMED_TEXT_DISPLAY_ALIGNMENT> {
        self.not_implemented()
    }
    fn GetLineHeight(&self, plineheight: *mut f64, unittype: *mut MF_TIMED_TEXT_UNIT_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClipOverflow(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetPadding(&self, before: *mut f64, start: *mut f64, after: *mut f64, end: *mut f64, unittype: *mut MF_TIMED_TEXT_UNIT_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWrap(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetZIndex(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetScrollMode(&self) -> windows_core::Result<MF_TIMED_TEXT_SCROLL_MODE> {
        self.not_implemented()
    }
}

impl IMFTimedTextRuby_Impl for MediaFoundationContractMock_Impl {
    fn GetRubyText(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetRubyPosition(&self) -> windows_core::Result<MF_TIMED_TEXT_RUBY_POSITION> {
        self.not_implemented()
    }
    fn GetRubyAlign(&self) -> windows_core::Result<MF_TIMED_TEXT_RUBY_ALIGN> {
        self.not_implemented()
    }
    fn GetRubyReserve(&self) -> windows_core::Result<MF_TIMED_TEXT_RUBY_RESERVE> {
        self.not_implemented()
    }
}

impl IMFTimedTextStyle_Impl for MediaFoundationContractMock_Impl {
    fn GetName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn IsExternal(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetFontFamily(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetFontSize(&self, fontsize: *mut f64, unittype: *mut MF_TIMED_TEXT_UNIT_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColor(&self) -> windows_core::Result<MFARGB> {
        self.not_implemented()
    }
    fn GetBackgroundColor(&self) -> windows_core::Result<MFARGB> {
        self.not_implemented()
    }
    fn GetShowBackgroundAlways(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetFontStyle(&self) -> windows_core::Result<MF_TIMED_TEXT_FONT_STYLE> {
        self.not_implemented()
    }
    fn GetBold(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetRightToLeft(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetTextAlignment(&self) -> windows_core::Result<MF_TIMED_TEXT_ALIGNMENT> {
        self.not_implemented()
    }
    fn GetTextDecoration(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTextOutline(&self, color: *mut MFARGB, thickness: *mut f64, blurradius: *mut f64, unittype: *mut MF_TIMED_TEXT_UNIT_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTimedTextStyle2_Impl for MediaFoundationContractMock_Impl {
    fn GetRuby(&self) -> windows_core::Result<IMFTimedTextRuby> {
        self.not_implemented()
    }
    fn GetBouten(&self) -> windows_core::Result<IMFTimedTextBouten> {
        self.not_implemented()
    }
    fn IsTextCombined(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetFontAngleInDegrees(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
}

impl IMFTimedTextTrack_Impl for MediaFoundationContractMock_Impl {
    fn GetId(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetLabel(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetLabel(&self, label: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLanguage(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetTrackKind(&self) -> MF_TIMED_TEXT_TRACK_KIND {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn IsInBand(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetInBandMetadataTrackDispatchType(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn IsActive(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetErrorCode(&self) -> MF_TIMED_TEXT_ERROR_CODE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetExtendedErrorCode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDataFormat(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetReadyState(&self) -> MF_TIMED_TEXT_TRACK_READY_STATE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetCueList(&self) -> windows_core::Result<IMFTimedTextCueList> {
        self.not_implemented()
    }
}

impl IMFTimedTextTrackList_Impl for MediaFoundationContractMock_Impl {
    fn GetLength(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetTrack(&self, index: u32) -> windows_core::Result<IMFTimedTextTrack> {
        self.not_implemented()
    }
    fn GetTrackById(&self, trackid: u32) -> windows_core::Result<IMFTimedTextTrack> {
        self.not_implemented()
    }
}

impl IMFTimer_Impl for MediaFoundationContractMock_Impl {
    fn SetTimer(&self, dwflags: u32, llclocktime: i64, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn CancelTimer(&self, punkkey: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTopoLoader_Impl for MediaFoundationContractMock_Impl {
    fn Load(&self, pinputtopo: windows_core::Ref<'_, IMFTopology>, ppoutputtopo: windows_core::OutRef<'_, IMFTopology>, pcurrenttopo: windows_core::Ref<'_, IMFTopology>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTopology_Impl for MediaFoundationContractMock_Impl {
    fn GetTopologyID(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn AddNode(&self, pnode: windows_core::Ref<'_, IMFTopologyNode>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveNode(&self, pnode: windows_core::Ref<'_, IMFTopologyNode>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNodeCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetNode(&self, windex: u16) -> windows_core::Result<IMFTopologyNode> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloneFrom(&self, ptopology: windows_core::Ref<'_, IMFTopology>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNodeByID(&self, qwtoponodeid: u64) -> windows_core::Result<IMFTopologyNode> {
        self.not_implemented()
    }
    fn GetSourceNodeCollection(&self) -> windows_core::Result<IMFCollection> {
        self.not_implemented()
    }
    fn GetOutputNodeCollection(&self) -> windows_core::Result<IMFCollection> {
        self.not_implemented()
    }
}

impl IMFTopologyNode_Impl for MediaFoundationContractMock_Impl {
    fn SetObject(&self, pobject: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObject(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetNodeType(&self) -> windows_core::Result<MF_TOPOLOGY_TYPE> {
        self.not_implemented()
    }
    fn GetTopoNodeID(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetTopoNodeID(&self, ulltopoid: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ConnectOutput(&self, dwoutputindex: u32, pdownstreamnode: windows_core::Ref<'_, IMFTopologyNode>, dwinputindexondownstreamnode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisconnectOutput(&self, dwoutputindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInput(&self, dwinputindex: u32, ppupstreamnode: windows_core::OutRef<'_, IMFTopologyNode>, pdwoutputindexonupstreamnode: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutput(&self, dwoutputindex: u32, ppdownstreamnode: windows_core::OutRef<'_, IMFTopologyNode>, pdwinputindexondownstreamnode: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputPrefType(&self, dwoutputindex: u32, ptype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputPrefType(&self, dwoutputindex: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn SetInputPrefType(&self, dwinputindex: u32, ptype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputPrefType(&self, dwinputindex: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn CloneFrom(&self, pnode: windows_core::Ref<'_, IMFTopologyNode>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTopologyNodeAttributeEditor_Impl for MediaFoundationContractMock_Impl {
    fn UpdateNodeAttributes(&self, topoid: u64, cupdates: u32, pupdates: *const MFTOPONODE_ATTRIBUTE_UPDATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTopologyServiceLookup_Impl for MediaFoundationContractMock_Impl {
    fn LookupService(&self, r#type: MF_SERVICE_LOOKUP_TYPE, dwindex: u32, guidservice: *const windows_core::GUID, riid: *const windows_core::GUID, ppvobjects: *mut *mut core::ffi::c_void, pnobjects: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTopologyServiceLookupClient_Impl for MediaFoundationContractMock_Impl {
    fn InitServicePointers(&self, plookup: windows_core::Ref<'_, IMFTopologyServiceLookup>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseServicePointers(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTrackedSample_Impl for MediaFoundationContractMock_Impl {
    fn SetAllocator(&self, psampleallocator: windows_core::Ref<'_, IMFAsyncCallback>, punkstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTranscodeProfile_Impl for MediaFoundationContractMock_Impl {
    fn SetAudioAttributes(&self, pattrs: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAudioAttributes(&self) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn SetVideoAttributes(&self, pattrs: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoAttributes(&self) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn SetContainerAttributes(&self, pattrs: windows_core::Ref<'_, IMFAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContainerAttributes(&self) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
}

impl IMFTranscodeSinkInfoProvider_Impl for MediaFoundationContractMock_Impl {
    fn SetOutputFile(&self, pwszfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputByteStream(&self, pbytestreamactivate: windows_core::Ref<'_, IMFActivate>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProfile(&self, pprofile: windows_core::Ref<'_, IMFTranscodeProfile>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSinkInfo(&self) -> windows_core::Result<MF_TRANSCODE_SINK_INFO> {
        self.not_implemented()
    }
}

impl IMFTransform_Impl for MediaFoundationContractMock_Impl {
    fn GetStreamLimits(&self, pdwinputminimum: *mut u32, pdwinputmaximum: *mut u32, pdwoutputminimum: *mut u32, pdwoutputmaximum: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamCount(&self, pcinputstreams: *mut u32, pcoutputstreams: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamIDs(&self, dwinputidarraysize: u32, pdwinputids: *mut u32, dwoutputidarraysize: u32, pdwoutputids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputStreamInfo(&self, dwinputstreamid: u32, pstreaminfo: *mut MFT_INPUT_STREAM_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputStreamInfo(&self, dwoutputstreamid: u32) -> windows_core::Result<MFT_OUTPUT_STREAM_INFO> {
        self.not_implemented()
    }
    fn GetAttributes(&self) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn GetInputStreamAttributes(&self, dwinputstreamid: u32) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn GetOutputStreamAttributes(&self, dwoutputstreamid: u32) -> windows_core::Result<IMFAttributes> {
        self.not_implemented()
    }
    fn DeleteInputStream(&self, dwstreamid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddInputStreams(&self, cstreams: u32, adwstreamids: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputAvailableType(&self, dwinputstreamid: u32, dwtypeindex: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn GetOutputAvailableType(&self, dwoutputstreamid: u32, dwtypeindex: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn SetInputType(&self, dwinputstreamid: u32, ptype: windows_core::Ref<'_, IMFMediaType>, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputType(&self, dwoutputstreamid: u32, ptype: windows_core::Ref<'_, IMFMediaType>, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputCurrentType(&self, dwinputstreamid: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn GetOutputCurrentType(&self, dwoutputstreamid: u32) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn GetInputStatus(&self, dwinputstreamid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputBounds(&self, hnslowerbound: i64, hnsupperbound: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessEvent(&self, dwinputstreamid: u32, pevent: windows_core::Ref<'_, IMFMediaEvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessMessage(&self, emessage: MFT_MESSAGE_TYPE, ulparam: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessInput(&self, dwinputstreamid: u32, psample: windows_core::Ref<'_, IMFSample>, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessOutput(&self, dwflags: u32, coutputbuffercount: u32, poutputsamples: *mut MFT_OUTPUT_DATA_BUFFER, pdwstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFTrustedInput_Impl for MediaFoundationContractMock_Impl {
    fn GetInputTrustAuthority(&self, dwstreamid: u32, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMFTrustedOutput_Impl for MediaFoundationContractMock_Impl {
    fn GetOutputTrustAuthorityCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputTrustAuthorityByIndex(&self, dwindex: u32) -> windows_core::Result<IMFOutputTrustAuthority> {
        self.not_implemented()
    }
    fn IsFinal(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IMFVideoCaptureSampleAllocator_Impl for MediaFoundationContractMock_Impl {
    fn InitializeCaptureSampleAllocator(&self, cbsamplesize: u32, cbcapturemetadatasize: u32, cbalignment: u32, cminimumsamples: u32, pattributes: windows_core::Ref<'_, IMFAttributes>, pmediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFVideoSampleAllocator_Impl for MediaFoundationContractMock_Impl {
    fn SetDirectXManager(&self, pmanager: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UninitializeSampleAllocator(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeSampleAllocator(&self, crequestedframes: u32, pmediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllocateSample(&self) -> windows_core::Result<IMFSample> {
        self.not_implemented()
    }
}

impl IMFVideoDeviceID_Impl for MediaFoundationContractMock_Impl {
    fn GetDeviceID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IMFVideoDisplayControl_Impl for MediaFoundationContractMock_Impl {
    fn GetNativeVideoSize(&self, pszvideo: *mut windows::Win32::Foundation::SIZE, pszarvideo: *mut windows::Win32::Foundation::SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdealVideoSize(&self, pszmin: *mut windows::Win32::Foundation::SIZE, pszmax: *mut windows::Win32::Foundation::SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVideoPosition(&self, pnrcsource: *const MFVideoNormalizedRect, prcdest: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoPosition(&self, pnrcsource: *mut MFVideoNormalizedRect, prcdest: *mut windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAspectRatioMode(&self, dwaspectratiomode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAspectRatioMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetVideoWindow(&self, hwndvideo: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn RepaintVideo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentImage(&self, pbih: *mut windows::Win32::Graphics::Gdi::BITMAPINFOHEADER, pdib: *mut *mut u8, pcbdib: *mut u32, ptimestamp: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBorderColor(&self, clr: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBorderColor(&self) -> windows_core::Result<windows::Win32::Foundation::COLORREF> {
        self.not_implemented()
    }
    fn SetRenderingPrefs(&self, dwrenderflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRenderingPrefs(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFullscreen(&self, ffullscreen: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFullscreen(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IMFVideoMediaType_Impl for MediaFoundationContractMock_Impl {
    fn GetVideoFormat(&self) -> *mut MFVIDEOFORMAT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetVideoRepresentation(&self, guidrepresentation: &windows_core::GUID, ppvrepresentation: *mut *mut core::ffi::c_void, lstride: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFVideoMixerBitmap_Impl for MediaFoundationContractMock_Impl {
    fn SetAlphaBitmap(&self, pbmpparms: *const MFVideoAlphaBitmap) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearAlphaBitmap(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateAlphaBitmapParameters(&self, pbmpparms: *const MFVideoAlphaBitmapParams) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAlphaBitmapParameters(&self, pbmpparms: *mut MFVideoAlphaBitmapParams) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFVideoMixerControl_Impl for MediaFoundationContractMock_Impl {
    fn SetStreamZOrder(&self, dwstreamid: u32, dwz: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamZOrder(&self, dwstreamid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetStreamOutputRect(&self, dwstreamid: u32, pnrcoutput: *const MFVideoNormalizedRect) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamOutputRect(&self, dwstreamid: u32) -> windows_core::Result<MFVideoNormalizedRect> {
        self.not_implemented()
    }
}

impl IMFVideoMixerControl2_Impl for MediaFoundationContractMock_Impl {
    fn SetMixingPrefs(&self, dwmixflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMixingPrefs(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMFVideoPositionMapper_Impl for MediaFoundationContractMock_Impl {
    fn MapOutputCoordinateToInputStream(&self, xout: f32, yout: f32, dwoutputstreamindex: u32, dwinputstreamindex: u32, pxin: *mut f32, pyin: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFVideoPresenter_Impl for MediaFoundationContractMock_Impl {
    fn ProcessMessage(&self, emessage: MFVP_MESSAGE_TYPE, ulparam: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentMediaType(&self) -> windows_core::Result<IMFVideoMediaType> {
        self.not_implemented()
    }
}

impl IMFVideoProcessor_Impl for MediaFoundationContractMock_Impl {
    fn GetAvailableVideoProcessorModes(&self, lpdwnumprocessingmodes: *mut u32, ppvideoprocessingmodes: *mut *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorCaps(&self, lpvideoprocessormode: *const windows_core::GUID, lpvideoprocessorcaps: *mut DXVA2_VideoProcessorCaps) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVideoProcessorMode(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetVideoProcessorMode(&self, lpmode: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcAmpRange(&self, dwproperty: u32) -> windows_core::Result<DXVA2_ValueRange> {
        self.not_implemented()
    }
    fn GetProcAmpValues(&self, dwflags: u32) -> windows_core::Result<DXVA2_ProcAmpValues> {
        self.not_implemented()
    }
    fn SetProcAmpValues(&self, dwflags: u32, pvalues: *const DXVA2_ProcAmpValues) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFilteringRange(&self, dwproperty: u32) -> windows_core::Result<DXVA2_ValueRange> {
        self.not_implemented()
    }
    fn GetFilteringValue(&self, dwproperty: u32) -> windows_core::Result<DXVA2_Fixed32> {
        self.not_implemented()
    }
    fn SetFilteringValue(&self, dwproperty: u32, pvalue: *const DXVA2_Fixed32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackgroundColor(&self) -> windows_core::Result<windows::Win32::Foundation::COLORREF> {
        self.not_implemented()
    }
    fn SetBackgroundColor(&self, clrbkg: windows::Win32::Foundation::COLORREF) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFVideoProcessorControl_Impl for MediaFoundationContractMock_Impl {
    fn SetBorderColor(&self, pbordercolor: *const MFARGB) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSourceRectangle(&self, psrcrect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDestinationRectangle(&self, pdstrect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMirror(&self, emirror: MF_VIDEO_PROCESSOR_MIRROR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRotation(&self, erotation: MF_VIDEO_PROCESSOR_ROTATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetConstrictionSize(&self, pconstrictionsize: *const windows::Win32::Foundation::SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFVideoProcessorControl2_Impl for MediaFoundationContractMock_Impl {
    fn SetRotationOverride(&self, uirotation: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableHardwareEffects(&self, fenabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSupportedHardwareEffects(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMFVideoProcessorControl3_Impl for MediaFoundationContractMock_Impl {
    fn GetNaturalOutputType(&self) -> windows_core::Result<IMFMediaType> {
        self.not_implemented()
    }
    fn EnableSphericalVideoProcessing(&self, fenable: windows_core::BOOL, eformat: MFVideoSphericalFormat, eprojectionmode: MFVideoSphericalProjectionMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSphericalVideoProperties(&self, x: f32, y: f32, z: f32, w: f32, fieldofview: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputDevice(&self, poutputdevice: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFVideoRenderer_Impl for MediaFoundationContractMock_Impl {
    fn InitializeRenderer(&self, pvideomixer: windows_core::Ref<'_, IMFTransform>, pvideopresenter: windows_core::Ref<'_, IMFVideoPresenter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFVideoRendererEffectControl_Impl for MediaFoundationContractMock_Impl {
    fn OnAppServiceConnectionEstablished(&self, pappserviceconnection: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFVideoSampleAllocatorCallback_Impl for MediaFoundationContractMock_Impl {
    fn SetCallback(&self, pnotify: windows_core::Ref<'_, IMFVideoSampleAllocatorNotify>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFreeSampleCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IMFVideoSampleAllocatorEx_Impl for MediaFoundationContractMock_Impl {
    fn InitializeSampleAllocatorEx(&self, cinitialsamples: u32, cmaximumsamples: u32, pattributes: windows_core::Ref<'_, IMFAttributes>, pmediatype: windows_core::Ref<'_, IMFMediaType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFVideoSampleAllocatorNotify_Impl for MediaFoundationContractMock_Impl {
    fn NotifyRelease(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFVideoSampleAllocatorNotifyEx_Impl for MediaFoundationContractMock_Impl {
    fn NotifyPrune(&self, __midl__imfvideosampleallocatornotifyex0000: windows_core::Ref<'_, IMFSample>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFVirtualCamera_Impl for MediaFoundationContractMock_Impl {
    fn AddDeviceSourceInfo(&self, devicesourceinfo: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddProperty(&self, pkey: *const windows::Win32::Foundation::DEVPROPKEY, r#type: windows::Win32::Devices::Properties::DEVPROPTYPE, pbdata: *const u8, cbdata: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRegistryEntry(&self, entryname: &windows_core::PCWSTR, subkeypath: &windows_core::PCWSTR, dwregtype: u32, pbdata: *const u8, cbdata: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Start(&self, pcallback: windows_core::Ref<'_, IMFAsyncCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMediaSource(&self) -> windows_core::Result<IMFMediaSource> {
        self.not_implemented()
    }
    fn SendCameraProperty(&self, propertyset: *const windows_core::GUID, propertyid: u32, propertyflags: u32, propertypayload: *mut core::ffi::c_void, propertypayloadlength: u32, data: *mut core::ffi::c_void, datalength: u32, datawritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateSyncEvent(&self, kseventset: *const windows_core::GUID, kseventid: u32, kseventflags: u32, eventhandle: windows::Win32::Foundation::HANDLE) -> windows_core::Result<IMFCameraSyncObject> {
        self.not_implemented()
    }
    fn CreateSyncSemaphore(&self, kseventset: *const windows_core::GUID, kseventid: u32, kseventflags: u32, semaphorehandle: windows::Win32::Foundation::HANDLE, semaphoreadjustment: i32) -> windows_core::Result<IMFCameraSyncObject> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMFWorkQueueServices_Impl for MediaFoundationContractMock_Impl {
    fn BeginRegisterTopologyWorkQueuesWithMMCSS(&self, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, pstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndRegisterTopologyWorkQueuesWithMMCSS(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginUnregisterTopologyWorkQueuesWithMMCSS(&self, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, pstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndUnregisterTopologyWorkQueuesWithMMCSS(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTopologyWorkQueueMMCSSClass(&self, dwtopologyworkqueueid: u32, pwszclass: windows_core::PWSTR, pcchclass: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTopologyWorkQueueMMCSSTaskId(&self, dwtopologyworkqueueid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn BeginRegisterPlatformWorkQueueWithMMCSS(&self, dwplatformworkqueue: u32, wszclass: &windows_core::PCWSTR, dwtaskid: u32, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, pstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndRegisterPlatformWorkQueueWithMMCSS(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn BeginUnregisterPlatformWorkQueueWithMMCSS(&self, dwplatformworkqueue: u32, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, pstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndUnregisterPlatformWorkQueueWithMMCSS(&self, presult: windows_core::Ref<'_, IMFAsyncResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPlaftormWorkQueueMMCSSClass(&self, dwplatformworkqueueid: u32, pwszclass: windows_core::PWSTR, pcchclass: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPlatformWorkQueueMMCSSTaskId(&self, dwplatformworkqueueid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMFWorkQueueServicesEx_Impl for MediaFoundationContractMock_Impl {
    fn GetTopologyWorkQueueMMCSSPriority(&self, dwtopologyworkqueueid: u32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn BeginRegisterPlatformWorkQueueWithMMCSSEx(&self, dwplatformworkqueue: u32, wszclass: &windows_core::PCWSTR, dwtaskid: u32, lpriority: i32, pcallback: windows_core::Ref<'_, IMFAsyncCallback>, pstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPlatformWorkQueueMMCSSPriority(&self, dwplatformworkqueueid: u32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IOPMVideoOutput_Impl for MediaFoundationContractMock_Impl {
    fn StartInitialization(&self, prnrandomnumber: *mut OPM_RANDOM_NUMBER, ppbcertificate: *mut *mut u8, pulcertificatelength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FinishInitialization(&self, pparameters: *const OPM_ENCRYPTED_INITIALIZATION_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInformation(&self, pparameters: *const OPM_GET_INFO_PARAMETERS, prequestedinformation: *mut OPM_REQUESTED_INFORMATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn COPPCompatibleGetInformation(&self, pparameters: *const OPM_COPP_COMPATIBLE_GET_INFO_PARAMETERS, prequestedinformation: *mut OPM_REQUESTED_INFORMATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Configure(&self, pparameters: *const OPM_CONFIGURE_PARAMETERS, uladditionalparameterssize: u32, pbadditionalparameters: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPlayToControl_Impl for MediaFoundationContractMock_Impl {
    fn Connect(&self, pfactory: windows_core::Ref<'_, IMFSharingEngineClassFactory>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPlayToControlWithCapabilities_Impl for MediaFoundationContractMock_Impl {
    fn GetCapabilities(&self) -> windows_core::Result<PLAYTO_SOURCE_CREATEFLAGS> {
        self.not_implemented()
    }
}

impl IPlayToSourceClassFactory_Impl for MediaFoundationContractMock_Impl {
    fn CreateInstance(&self, dwflags: u32, pcontrol: windows_core::Ref<'_, IPlayToControl>) -> windows_core::Result<windows_core::IInspectable> {
        self.not_implemented()
    }
}

impl IToc_Impl for MediaFoundationContractMock_Impl {
    fn SetDescriptor(&self, pdescriptor: *mut TOC_DESCRIPTOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescriptor(&self, pdescriptor: *mut TOC_DESCRIPTOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDescription(&self, pwszdescription: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescription(&self, pwdescriptionsize: *mut u16, pwszdescription: windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetContext(&self, dwcontextsize: u32, pbtcontext: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContext(&self, pdwcontextsize: *mut u32, pbtcontext: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEntryListCount(&self, pwcount: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEntryListByIndex(&self, wentrylistindex: u16) -> windows_core::Result<ITocEntryList> {
        self.not_implemented()
    }
    fn AddEntryList(&self, pentrylist: windows_core::Ref<'_, ITocEntryList>, pwentrylistindex: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddEntryListByIndex(&self, wentrylistindex: u16, pentrylist: windows_core::Ref<'_, ITocEntryList>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEntryListByIndex(&self, wentrylistindex: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITocCollection_Impl for MediaFoundationContractMock_Impl {
    fn GetEntryCount(&self, pdwentrycount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEntryByIndex(&self, dwentryindex: u32) -> windows_core::Result<IToc> {
        self.not_implemented()
    }
    fn AddEntry(&self, ptoc: windows_core::Ref<'_, IToc>, pdwentryindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddEntryByIndex(&self, dwentryindex: u32, ptoc: windows_core::Ref<'_, IToc>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEntryByIndex(&self, dwentryindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITocEntry_Impl for MediaFoundationContractMock_Impl {
    fn SetTitle(&self, pwsztitle: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTitle(&self, pwtitlesize: *mut u16, pwsztitle: windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDescriptor(&self, pdescriptor: *mut TOC_ENTRY_DESCRIPTOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescriptor(&self, pdescriptor: *mut TOC_ENTRY_DESCRIPTOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSubEntries(&self, dwnumsubentries: u32, pwsubentryindices: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubEntries(&self, pdwnumsubentries: *mut u32, pwsubentryindices: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDescriptionData(&self, dwdescriptiondatasize: u32, pbtdescriptiondata: *mut u8, pguidtype: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescriptionData(&self, pdwdescriptiondatasize: *mut u32, pbtdescriptiondata: *mut u8, pguidtype: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITocEntryList_Impl for MediaFoundationContractMock_Impl {
    fn GetEntryCount(&self, pdwentrycount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEntryByIndex(&self, dwentryindex: u32) -> windows_core::Result<ITocEntry> {
        self.not_implemented()
    }
    fn AddEntry(&self, pentry: windows_core::Ref<'_, ITocEntry>, pdwentryindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddEntryByIndex(&self, dwentryindex: u32, pentry: windows_core::Ref<'_, ITocEntry>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEntryByIndex(&self, dwentryindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITocParser_Impl for MediaFoundationContractMock_Impl {
    fn Init(&self, pwszfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTocCount(&self, enumtocpostype: TOC_POS_TYPE, pdwtoccount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTocByIndex(&self, enumtocpostype: TOC_POS_TYPE, dwtocindex: u32) -> windows_core::Result<IToc> {
        self.not_implemented()
    }
    fn GetTocByType(&self, enumtocpostype: TOC_POS_TYPE, guidtoctype: &windows_core::GUID) -> windows_core::Result<ITocCollection> {
        self.not_implemented()
    }
    fn AddToc(&self, enumtocpostype: TOC_POS_TYPE, ptoc: windows_core::Ref<'_, IToc>, pdwtocindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTocByIndex(&self, enumtocpostype: TOC_POS_TYPE, dwtocindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTocByType(&self, enumtocpostype: TOC_POS_TYPE, guidtoctype: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IValidateBinding_Impl for MediaFoundationContractMock_Impl {
    fn GetIdentifier(&self, guidlicensorid: &windows_core::GUID, pbephemeron: *const u8, cbephemeron: u32, ppbblobvalidationid: *mut *mut u8, pcbblobsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMCodecLeakyBucket_Impl for MediaFoundationContractMock_Impl {
    fn SetBufferSizeBits(&self, ulbuffersize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBufferSizeBits(&self, pulbuffersize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBufferFullnessBits(&self, ulbufferfullness: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBufferFullnessBits(&self, pulbufferfullness: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMCodecOutputTimestamp_Impl for MediaFoundationContractMock_Impl {
    fn GetNextOutputTime(&self, prttime: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMCodecPrivateData_Impl for MediaFoundationContractMock_Impl {
    fn SetPartialOutputType(&self, pmt: *mut windows::Win32::Media::DxMediaObjects::DMO_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPrivateData(&self, pbdata: *mut u8, pcbdata: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMCodecProps_Impl for MediaFoundationContractMock_Impl {
    fn GetFormatProp(&self, pmt: *mut windows::Win32::Media::DxMediaObjects::DMO_MEDIA_TYPE, pszname: &windows_core::PCWSTR, ptype: *mut WMT_PROP_DATATYPE, pvalue: *mut u8, pdwsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodecProp(&self, dwformat: u32, pszname: &windows_core::PCWSTR, ptype: *mut WMT_PROP_DATATYPE, pvalue: *mut u8, pdwsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMCodecStrings_Impl for MediaFoundationContractMock_Impl {
    fn GetName(&self, pmt: *mut windows::Win32::Media::DxMediaObjects::DMO_MEDIA_TYPE, cchlength: u32, szname: windows_core::PWSTR, pcchlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescription(&self, pmt: *mut windows::Win32::Media::DxMediaObjects::DMO_MEDIA_TYPE, cchlength: u32, szdescription: windows_core::PWSTR, pcchlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMColorConvProps_Impl for MediaFoundationContractMock_Impl {
    fn SetMode(&self, lmode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFullCroppingParam(&self, lsrccropleft: i32, lsrccroptop: i32, ldstcropleft: i32, ldstcroptop: i32, lcropwidth: i32, lcropheight: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMColorLegalizerProps_Impl for MediaFoundationContractMock_Impl {
    fn SetColorLegalizerQuality(&self, lquality: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMFrameInterpProps_Impl for MediaFoundationContractMock_Impl {
    fn SetFrameRateIn(&self, lframerate: i32, lscale: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFrameRateOut(&self, lframerate: i32, lscale: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFrameInterpEnabled(&self, bfienabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetComplexityLevel(&self, icomplexity: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMInterlaceProps_Impl for MediaFoundationContractMock_Impl {
    fn SetProcessType(&self, iprocesstype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInitInverseTeleCinePattern(&self, iinitpattern: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLastFrame(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMResamplerProps_Impl for MediaFoundationContractMock_Impl {
    fn SetHalfFilterLength(&self, lhalffilterlen: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUserChannelMtx(&self, userchannelmtx: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMResizerProps_Impl for MediaFoundationContractMock_Impl {
    fn SetResizerQuality(&self, lquality: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInterlaceMode(&self, lmode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClipRegion(&self, lcliporixsrc: i32, lcliporiysrc: i32, lclipwidthsrc: i32, lclipheightsrc: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFullCropRegion(&self, lcliporixsrc: i32, lcliporiysrc: i32, lclipwidthsrc: i32, lclipheightsrc: i32, lcliporixdst: i32, lcliporiydst: i32, lclipwidthdst: i32, lclipheightdst: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFullCropRegion(&self, lcliporixsrc: *mut i32, lcliporiysrc: *mut i32, lclipwidthsrc: *mut i32, lclipheightsrc: *mut i32, lcliporixdst: *mut i32, lcliporiydst: *mut i32, lclipwidthdst: *mut i32, lclipheightdst: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMSampleExtensionSupport_Impl for MediaFoundationContractMock_Impl {
    fn SetUseSampleExtensions(&self, fuseextensions: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMValidate_Impl for MediaFoundationContractMock_Impl {
    fn SetIdentifier(&self, guidvalidationid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMVideoDecoderHurryup_Impl for MediaFoundationContractMock_Impl {
    fn SetHurryup(&self, lhurryup: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHurryup(&self, plhurryup: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMVideoDecoderReconBuffer_Impl for MediaFoundationContractMock_Impl {
    fn GetReconstructedVideoFrameSize(&self, pdwsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReconstructedVideoFrame(&self, pbuf: windows_core::Ref<'_, windows::Win32::Media::DxMediaObjects::IMediaBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetReconstructedVideoFrame(&self, pbuf: windows_core::Ref<'_, windows::Win32::Media::DxMediaObjects::IMediaBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMVideoForceKeyFrame_Impl for MediaFoundationContractMock_Impl {
    fn SetKeyFrame(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn media_foundation_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(MediaFoundationContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAdvancedMediaCapture>();
            let _ = (interface.vtable().GetAdvancedMediaCaptureSettings)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAdvancedMediaCaptureInitializationSettings>();
            let _ = (interface.vtable().SetDirectxDeviceManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAdvancedMediaCaptureSettings>();
            let _ = (interface.vtable().GetDirectxDeviceManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSourceProvider>();
            let _ = (interface.vtable().ProvideInput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IClusterDetector>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Detect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICodecAPI>();
            let _ = (interface.vtable().IsSupported)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsModifiable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParameterRange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParameterValues)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterForEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllDefaults)(interface.as_raw());
            let _ = (interface.vtable().SetValueWithNotify)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAllDefaultsWithNotify)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllSettingsWithNotify)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDecodeCommandList>();
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearState)(interface.as_raw());
            let _ = (interface.vtable().ResourceBarrier)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DiscardResource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginQuery)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndQuery)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveQueryData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPredication)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMarker)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndEvent)(interface.as_raw());
            let _ = (interface.vtable().DecodeFrame)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteBufferImmediate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12CommandList>();
            let _ = (interface.vtable().GetType)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ID3D12DeviceChild>();
            let _ = (interface.vtable().GetDevice)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12Object>();
            let _ = (interface.vtable().GetPrivateData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPrivateData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPrivateDataInterface)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDecodeCommandList1>();
            let _ = (interface.vtable().DecodeFrame1)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDecodeCommandList2>();
            let _ = (interface.vtable().SetProtectedResourceSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeExtensionCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteExtensionCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDecodeCommandList3>();
            let _ = (interface.vtable().Barrier)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDecoder>();
            let mut out_1 = core::mem::MaybeUninit::<D3D12_VIDEO_DECODER_DESC>::uninit();
            let _ = (interface.vtable().GetDesc)(interface.as_raw(), out_1.as_mut_ptr());
        }
        {
            let interface = object.as_interface::<ID3D12Pageable>();
        }
        {
            let interface = object.as_interface::<ID3D12VideoDecoder1>();
            let _ = (interface.vtable().GetProtectedResourceSession)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDecoderHeap>();
            let mut out_2 = core::mem::MaybeUninit::<D3D12_VIDEO_DECODER_HEAP_DESC>::uninit();
            let _ = (interface.vtable().GetDesc)(interface.as_raw(), out_2.as_mut_ptr());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDecoderHeap1>();
            let _ = (interface.vtable().GetProtectedResourceSession)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDevice>();
            let _ = (interface.vtable().CheckFeatureSupport)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoDecoder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoDecoderHeap)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoProcessor)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDevice1>();
            let _ = (interface.vtable().CreateVideoMotionEstimator)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoMotionVectorHeap)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDevice2>();
            let _ = (interface.vtable().CreateVideoDecoder1)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoDecoderHeap1)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoProcessor1)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoExtensionCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteExtensionCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDevice3>();
            let _ = (interface.vtable().CreateVideoEncoder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoEncoderHeap)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoEncodeCommandList>();
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearState)(interface.as_raw());
            let _ = (interface.vtable().ResourceBarrier)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DiscardResource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginQuery)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndQuery)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveQueryData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPredication)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMarker)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndEvent)(interface.as_raw());
            let _ = (interface.vtable().EstimateMotion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveMotionVectorHeap)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteBufferImmediate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProtectedResourceSession)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoEncodeCommandList1>();
            let _ = (interface.vtable().InitializeExtensionCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteExtensionCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoEncodeCommandList2>();
            let _ = (interface.vtable().EncodeFrame)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveEncoderOutputMetadata)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoEncodeCommandList3>();
            let _ = (interface.vtable().Barrier)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoEncoder>();
            let _ = (interface.vtable().GetNodeMask)(interface.as_raw());
            let _ = (interface.vtable().GetEncoderFlags)(interface.as_raw());
            let _ = (interface.vtable().GetCodec)(interface.as_raw());
            let _ = (interface.vtable().GetCodecProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodecConfiguration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputFormat)(interface.as_raw());
            let _ = (interface.vtable().GetMaxMotionEstimationPrecision)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ID3D12VideoEncoderHeap>();
            let _ = (interface.vtable().GetNodeMask)(interface.as_raw());
            let _ = (interface.vtable().GetEncoderHeapFlags)(interface.as_raw());
            let _ = (interface.vtable().GetCodec)(interface.as_raw());
            let _ = (interface.vtable().GetCodecProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodecLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetResolutionListCount)(interface.as_raw());
            let _ = (interface.vtable().GetResolutionList)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoExtensionCommand>();
            let mut out_3 = core::mem::MaybeUninit::<D3D12_VIDEO_EXTENSION_COMMAND_DESC>::uninit();
            let _ = (interface.vtable().GetDesc)(interface.as_raw(), out_3.as_mut_ptr());
            let _ = (interface.vtable().GetProtectedResourceSession)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoMotionEstimator>();
            let mut out_4 = core::mem::MaybeUninit::<D3D12_VIDEO_MOTION_ESTIMATOR_DESC>::uninit();
            let _ = (interface.vtable().GetDesc)(interface.as_raw(), out_4.as_mut_ptr());
            let _ = (interface.vtable().GetProtectedResourceSession)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoMotionVectorHeap>();
            let mut out_5 = core::mem::MaybeUninit::<D3D12_VIDEO_MOTION_VECTOR_HEAP_DESC>::uninit();
            let _ = (interface.vtable().GetDesc)(interface.as_raw(), out_5.as_mut_ptr());
            let _ = (interface.vtable().GetProtectedResourceSession)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoProcessCommandList>();
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearState)(interface.as_raw());
            let _ = (interface.vtable().ResourceBarrier)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DiscardResource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginQuery)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndQuery)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveQueryData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPredication)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMarker)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndEvent)(interface.as_raw());
            let _ = (interface.vtable().ProcessFrames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteBufferImmediate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoProcessCommandList1>();
            let _ = (interface.vtable().ProcessFrames1)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoProcessCommandList2>();
            let _ = (interface.vtable().SetProtectedResourceSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeExtensionCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteExtensionCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoProcessCommandList3>();
            let _ = (interface.vtable().Barrier)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoProcessor>();
            let _ = (interface.vtable().GetNodeMask)(interface.as_raw());
            let _ = (interface.vtable().GetNumInputStreamDescs)(interface.as_raw());
            let _ = (interface.vtable().GetInputStreamDescs)(interface.as_raw(), Default::default(), Default::default());
            let mut out_6 = core::mem::MaybeUninit::<D3D12_VIDEO_PROCESS_OUTPUT_STREAM_DESC>::uninit();
            let _ = (interface.vtable().GetOutputStreamDesc)(interface.as_raw(), out_6.as_mut_ptr());
        }
        {
            let interface = object.as_interface::<ID3D12VideoProcessor1>();
            let _ = (interface.vtable().GetProtectedResourceSession)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDXVAHD_Device>();
            let _ = (interface.vtable().CreateVideoSurface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorDeviceCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorOutputFormats)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorInputFormats)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorCaps)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorCustomRates)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorFilterRange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoProcessor)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDXVAHD_VideoProcessor>();
            let _ = (interface.vtable().SetVideoProcessBltState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessBltState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVideoProcessStreamState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessStreamState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().VideoProcessBltHD)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirect3D9ExOverlayExtension>();
            let _ = (interface.vtable().CheckDeviceOverlayType)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirect3DAuthenticatedChannel9>();
            let _ = (interface.vtable().GetCertificateSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCertificate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NegotiateKeyExchange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Query)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Configure)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirect3DCryptoSession9>();
            let _ = (interface.vtable().GetCertificateSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCertificate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NegotiateKeyExchange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EncryptionBlt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DecryptionBlt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSurfacePitch)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartSessionKeyRefresh)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FinishSessionKeyRefresh)(interface.as_raw());
            let _ = (interface.vtable().GetEncryptionBltKey)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirect3DDevice9Video>();
            let _ = (interface.vtable().GetContentProtectionCaps)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateAuthenticatedChannel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateCryptoSession)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirect3DDeviceManager9>();
            let _ = (interface.vtable().ResetDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenDeviceHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloseDeviceHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TestDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LockDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoService)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectXVideoAccelerationService>();
            let _ = (interface.vtable().CreateSurface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectXVideoDecoder>();
            let _ = (interface.vtable().GetVideoDecoderService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCreationParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginFrame)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectXVideoDecoderService>();
            let _ = (interface.vtable().GetDecoderDeviceGuids)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDecoderRenderTargets)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDecoderConfigurations)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoDecoder)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectXVideoMemoryConfiguration>();
            let _ = (interface.vtable().GetAvailableSurfaceTypeByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSurfaceType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectXVideoProcessor>();
            let _ = (interface.vtable().GetVideoProcessorService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCreationParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcAmpRange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFilterPropertyRange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().VideoProcessBlt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectXVideoProcessorService>();
            let _ = (interface.vtable().RegisterVideoProcessorSoftwareDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorDeviceGuids)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorRenderTargets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorSubStreamFormats)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorCaps)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcAmpRange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFilterPropertyRange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoProcessor)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEVRFilterConfig>();
            let _ = (interface.vtable().SetNumberOfStreams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOfStreams)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEVRFilterConfigEx>();
            let _ = (interface.vtable().SetConfigPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConfigPrefs)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEVRTrustedVideoPlugin>();
            let _ = (interface.vtable().IsInTrustedVideoMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanConstrict)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetConstriction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisableImageExport)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEVRVideoStreamControl>();
            let _ = (interface.vtable().SetStreamActiveState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamActiveState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileClient>();
            let _ = (interface.vtable().GetObjectDiskSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFileIo>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEndOfStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Seek)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMF2DBuffer>();
            let _ = (interface.vtable().Lock2D)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unlock2D)(interface.as_raw());
            let _ = (interface.vtable().GetScanline0AndPitch)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsContiguousFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContiguousLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContiguousCopyTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ContiguousCopyFrom)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMF2DBuffer2>();
            let _ = (interface.vtable().Lock2DSize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Copy2DTo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFASFContentInfo>();
            let _ = (interface.vtable().GetHeaderSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ParseHeader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GenerateHeader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GeneratePresentationDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEncodingConfigurationPropertyStore)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFASFIndexer>();
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIndexPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIndexByteStreams)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIndexByteStreamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIndexStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIndexStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSeekPositionForValue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GenerateIndexEntries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIndexWriteSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCompletedIndex)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFASFMultiplexer>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProcessSample)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextPacket)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Flush)(interface.as_raw());
            let _ = (interface.vtable().End)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatistics)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSyncTolerance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFASFMutualExclusion>();
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamsForRecord)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddStreamForRecord)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveStreamFromRecord)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveRecord)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddRecord)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFASFProfile>();
            let _ = (interface.vtable().GetStreamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamByNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMutualExclusionCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMutualExclusion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddMutualExclusion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveMutualExclusion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateMutualExclusion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamPrioritization)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddStreamPrioritization)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveStreamPrioritization)(interface.as_raw());
            let _ = (interface.vtable().CreateStreamPrioritization)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFAttributes>();
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CompareItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Compare)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUINT32)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUINT64)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDouble)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGUID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStringLength)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllocatedString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBlobSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBlob)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllocatedBlob)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUnknown)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteAllItems)(interface.as_raw());
            let _ = (interface.vtable().SetUINT32)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUINT64)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDouble)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGUID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBlob)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUnknown)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LockStore)(interface.as_raw());
            let _ = (interface.vtable().UnlockStore)(interface.as_raw());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyAllItems)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFASFSplitter>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectStreams)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSelectedStreams)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ParseData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextSample)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Flush)(interface.as_raw());
            let _ = (interface.vtable().GetLastSendTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFASFStreamConfig>();
            let _ = (interface.vtable().GetStreamType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamNumber)(interface.as_raw());
            let _ = (interface.vtable().SetStreamNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPayloadExtensionCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPayloadExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPayloadExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAllPayloadExtensions)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFASFStreamPrioritization>();
            let _ = (interface.vtable().GetStreamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFASFStreamSelector>();
            let _ = (interface.vtable().GetStreamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputStreamCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputStreamNumbers)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputFromStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputOverride)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputOverride)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputMutexCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputMutex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputMutexSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBandwidthStepCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBandwidthStep)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BitrateToStepNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStreamSelectorFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFActivate>();
            let _ = (interface.vtable().ActivateObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ShutdownObject)(interface.as_raw());
            let _ = (interface.vtable().DetachObject)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFAsyncCallback>();
            let _ = (interface.vtable().GetParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFAsyncCallbackLogging>();
            let _ = (interface.vtable().GetObjectPointer)(interface.as_raw());
            let _ = (interface.vtable().GetObjectTag)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFAsyncResult>();
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw());
            let _ = (interface.vtable().SetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStateNoAddRef)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFAudioMediaType>();
            let _ = (interface.vtable().GetAudioFormat)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFMediaType>();
            let _ = (interface.vtable().GetMajorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsCompressedFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEqual)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRepresentation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FreeRepresentation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFAudioPolicy>();
            let _ = (interface.vtable().SetGroupingParam)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGroupingParam)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIconPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIconPath)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFAudioStreamVolume>();
            let _ = (interface.vtable().GetChannelCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChannelVolume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChannelVolume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAllVolumes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllVolumes)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFBufferListNotify>();
            let _ = (interface.vtable().OnAddSourceBuffer)(interface.as_raw());
            let _ = (interface.vtable().OnRemoveSourceBuffer)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFByteStream>();
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEndOfStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginRead)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndRead)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginWrite)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndWrite)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Seek)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Flush)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFByteStreamBuffering>();
            let _ = (interface.vtable().SetBufferingParams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableBuffering)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopBuffering)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFByteStreamCacheControl>();
            let _ = (interface.vtable().StopBackgroundTransfer)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFByteStreamCacheControl2>();
            let _ = (interface.vtable().GetByteRanges)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCacheLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsBackgroundTransferActive)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFByteStreamHandler>();
            let _ = (interface.vtable().BeginCreateObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndCreateObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelObjectCreation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxNumberOfBytesRequiredForResolution)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFByteStreamProxyClassFactory>();
            let _ = (interface.vtable().CreateByteStreamProxy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFByteStreamTimeSeek>();
            let _ = (interface.vtable().IsTimeSeekSupported)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TimeSeek)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimeSeekResult)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCameraConfigurationManager>();
            let _ = (interface.vtable().LoadDefaults)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveDefaults)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFCameraControlDefaults>();
            let _ = (interface.vtable().GetType)(interface.as_raw());
            let _ = (interface.vtable().GetRangeInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LockControlData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockControlData)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFCameraControlDefaultsCollection>();
            let _ = (interface.vtable().GetControlCount)(interface.as_raw());
            let _ = (interface.vtable().GetControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOrAddExtendedControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOrAddControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAllControls)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFCameraControlMonitor>();
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().AddControlSubscription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveControlSubscription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFCameraControlNotify>();
            let _ = (interface.vtable().OnChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnError)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCameraOcclusionStateMonitor>();
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().GetSupportedStates)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFCameraOcclusionStateReport>();
            let _ = (interface.vtable().GetOcclusionState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCameraOcclusionStateReportCallback>();
            let _ = (interface.vtable().OnOcclusionStateReport)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCameraSyncObject>();
            let _ = (interface.vtable().WaitOnSignal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFCaptureEngine>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StartPreview)(interface.as_raw());
            let _ = (interface.vtable().StopPreview)(interface.as_raw());
            let _ = (interface.vtable().StartRecord)(interface.as_raw());
            let _ = (interface.vtable().StopRecord)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TakePhoto)(interface.as_raw());
            let _ = (interface.vtable().GetSink)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCaptureEngineClassFactory>();
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCaptureEngineOnEventCallback>();
            let _ = (interface.vtable().OnEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCaptureEngineOnSampleCallback>();
            let _ = (interface.vtable().OnSample)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCaptureEngineOnSampleCallback2>();
            let _ = (interface.vtable().OnSynchronizedEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCapturePhotoConfirmation>();
            let _ = (interface.vtable().SetPhotoConfirmationCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPixelFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPixelFormat)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCapturePhotoSink>();
            let _ = (interface.vtable().SetOutputFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSampleCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputByteStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCaptureSink>();
            let _ = (interface.vtable().GetOutputMediaType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetService)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Prepare)(interface.as_raw());
            let _ = (interface.vtable().RemoveAllStreams)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFCapturePreviewSink>();
            let _ = (interface.vtable().SetRenderHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRenderSurface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateVideo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSampleCallback)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMirrorState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMirrorState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRotation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRotation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCustomSink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCaptureRecordSink>();
            let _ = (interface.vtable().SetOutputByteStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSampleCallback)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCustomSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRotation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRotation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCaptureSink2>();
            let _ = (interface.vtable().SetOutputMediaType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCaptureSource>();
            let _ = (interface.vtable().GetCaptureDeviceSource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCaptureDeviceActivate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetService)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddEffect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveEffect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAllEffects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAvailableDeviceMediaType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCurrentDeviceMediaType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentDeviceMediaType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceStreamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceStreamCategory)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMirrorState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMirrorState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamIndexFromFriendlyName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCdmSuspendNotify>();
            let _ = (interface.vtable().Begin)(interface.as_raw());
            let _ = (interface.vtable().End)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFClock>();
            let _ = (interface.vtable().GetClockCharacteristics)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCorrelatedTime)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContinuityKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFClockConsumer>();
            let _ = (interface.vtable().SetPresentationClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPresentationClock)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFClockStateSink>();
            let _ = (interface.vtable().OnClockStart)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnClockStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnClockPause)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnClockRestart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnClockSetRate)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFCollection>();
            let _ = (interface.vtable().GetElementCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertElementAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAllElements)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFContentDecryptionModule>();
            let _ = (interface.vtable().SetContentEnabler)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSuspendNotify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPMPHostApp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateSession)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetServerCertificate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTrustedInput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProtectionSystemIds)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFContentDecryptionModuleAccess>();
            let _ = (interface.vtable().CreateContentDecryptionModule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConfiguration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeySystem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFContentDecryptionModuleFactory>();
            let _ = (interface.vtable().IsTypeSupported)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateContentDecryptionModuleAccess)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFContentDecryptionModuleSession>();
            let _ = (interface.vtable().GetSessionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpiration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeyStatuses)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GenerateRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Update)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Remove)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFContentDecryptionModuleSessionCallbacks>();
            let _ = (interface.vtable().KeyMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KeyStatusChanged)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFContentDecryptorContext>();
            let _ = (interface.vtable().InitializeHardwareKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFContentEnabler>();
            let _ = (interface.vtable().GetEnableType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnableURL)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEnableData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsAutomaticSupported)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutomaticEnable)(interface.as_raw());
            let _ = (interface.vtable().MonitorEnable)(interface.as_raw());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFContentProtectionDevice>();
            let _ = (interface.vtable().InvokeFunction)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPrivateDataByteCount)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFContentProtectionManager>();
            let _ = (interface.vtable().BeginEnableContent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndEnableContent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFD3D12SynchronizationObject>();
            let _ = (interface.vtable().SignalEventOnFinalResourceRelease)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFD3D12SynchronizationObjectCommands>();
            let _ = (interface.vtable().EnqueueResourceReady)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnqueueResourceReadyWait)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignalEventOnResourceReady)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnqueueResourceRelease)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFDLNASinkInit>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFDRMNetHelper>();
            let _ = (interface.vtable().ProcessLicenseRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChainedLicenseResponse)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFDXGIBuffer>();
            let _ = (interface.vtable().GetResource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSubresourceIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUnknown)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUnknown)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFDXGIDeviceManager>();
            let _ = (interface.vtable().CloseDeviceHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVideoService)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LockDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenDeviceHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResetDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TestDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnlockDevice)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFDXGIDeviceManagerSource>();
            let _ = (interface.vtable().GetManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFDesiredSample>();
            let _ = (interface.vtable().GetDesiredSampleTimeAndDuration)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDesiredSampleTimeAndDuration)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFDeviceTransform>();
            let _ = (interface.vtable().InitializeTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputAvailableType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputCurrentType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputStreamAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputAvailableType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputCurrentType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputStreamAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamIDs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessInput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessMessage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetInputStreamState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputStreamState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputStreamState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputStreamState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputStreamPreferredState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FlushInputStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FlushOutputStream)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFDeviceTransformCallback>();
            let _ = (interface.vtable().OnBufferSent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFExtendedCameraControl>();
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw());
            let _ = (interface.vtable().LockPayload)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockPayload)(interface.as_raw());
            let _ = (interface.vtable().CommitSettings)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFExtendedCameraController>();
            let _ = (interface.vtable().GetExtendedCameraControl)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFExtendedCameraIntrinsicModel>();
            let _ = (interface.vtable().GetModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDistortionModelType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFExtendedCameraIntrinsics>();
            let _ = (interface.vtable().InitializeFromBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBufferSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SerializeToBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIntrinsicModelCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIntrinsicModelByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddIntrinsicModel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFExtendedCameraIntrinsicsDistortionModel6KT>();
            let _ = (interface.vtable().GetDistortionModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDistortionModel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFExtendedCameraIntrinsicsDistortionModelArcTan>();
            let _ = (interface.vtable().GetDistortionModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDistortionModel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFExtendedDRMTypeSupport>();
            let _ = (interface.vtable().IsTypeSupportedEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFFieldOfUseMFTUnlock>();
            let _ = (interface.vtable().Unlock)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFFinalizableMediaSink>();
            let _ = (interface.vtable().BeginFinalize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndFinalize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaSink>();
            let _ = (interface.vtable().GetCharacteristics)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddStreamSink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveStreamSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamSinkCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamSinkByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamSinkById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPresentationClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPresentationClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFGetService>();
            let _ = (interface.vtable().GetService)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFHDCPStatus>();
            let _ = (interface.vtable().Query)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Set)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFHttpDownloadRequest>();
            let _ = (interface.vtable().AddHeader)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginSendRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndSendRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginReceiveResponse)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndReceiveResponse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginReadPayload)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndReadPayload)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryHeader)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HasNullSourceOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimeSeekResult)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHttpStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAtEndOfPayload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTotalLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRangeEndOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFHttpDownloadSession>();
            let _ = (interface.vtable().SetServer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFHttpDownloadSessionProvider>();
            let _ = (interface.vtable().CreateHttpDownloadSession)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFImageSharingEngine>();
            let _ = (interface.vtable().SetSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFImageSharingEngineClassFactory>();
            let _ = (interface.vtable().CreateInstanceFromUDN)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFInputTrustAuthority>();
            let _ = (interface.vtable().GetDecrypter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAccess)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPolicy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BindAccess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateAccess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFLocalMFTRegistration>();
            let _ = (interface.vtable().RegisterMFTs)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaBuffer>();
            let _ = (interface.vtable().Lock)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unlock)(interface.as_raw());
            let _ = (interface.vtable().GetCurrentLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxLength)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngine>();
            let _ = (interface.vtable().GetError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetErrorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourceElements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNetworkState)(interface.as_raw());
            let _ = (interface.vtable().GetPreload)(interface.as_raw());
            let _ = (interface.vtable().SetPreload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBuffered)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Load)(interface.as_raw());
            let _ = (interface.vtable().CanPlayType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReadyState)(interface.as_raw());
            let _ = (interface.vtable().IsSeeking)(interface.as_raw());
            let _ = (interface.vtable().GetCurrentTime)(interface.as_raw());
            let _ = (interface.vtable().SetCurrentTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStartTime)(interface.as_raw());
            let _ = (interface.vtable().GetDuration)(interface.as_raw());
            let _ = (interface.vtable().IsPaused)(interface.as_raw());
            let _ = (interface.vtable().GetDefaultPlaybackRate)(interface.as_raw());
            let _ = (interface.vtable().SetDefaultPlaybackRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPlaybackRate)(interface.as_raw());
            let _ = (interface.vtable().SetPlaybackRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPlayed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSeekable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEnded)(interface.as_raw());
            let _ = (interface.vtable().GetAutoPlay)(interface.as_raw());
            let _ = (interface.vtable().SetAutoPlay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLoop)(interface.as_raw());
            let _ = (interface.vtable().SetLoop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Play)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().GetMuted)(interface.as_raw());
            let _ = (interface.vtable().SetMuted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVolume)(interface.as_raw());
            let _ = (interface.vtable().SetVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HasVideo)(interface.as_raw());
            let _ = (interface.vtable().HasAudio)(interface.as_raw());
            let _ = (interface.vtable().GetNativeVideoSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoAspectRatio)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
            let _ = (interface.vtable().TransferVideoFrame)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnVideoStreamTick)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineAudioEndpointId>();
            let _ = (interface.vtable().SetAudioEndpointId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAudioEndpointId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineClassFactory>();
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTimeRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateError)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineClassFactory2>();
            let _ = (interface.vtable().CreateMediaKeys2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineClassFactory3>();
            let _ = (interface.vtable().CreateMediaKeySystemAccess)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineClassFactory4>();
            let _ = (interface.vtable().CreateContentDecryptionModuleFactory)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineClassFactoryEx>();
            let _ = (interface.vtable().CreateMediaSourceExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateMediaKeys)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsTypeSupported)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineEME>();
            let _ = (interface.vtable().Keys)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMediaKeys)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineEMENotify>();
            let _ = (interface.vtable().Encrypted)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WaitingForKey)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineEx>();
            let _ = (interface.vtable().SetSourceFromByteStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatistics)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateVideoStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBalance)(interface.as_raw());
            let _ = (interface.vtable().SetBalance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPlaybackRateSupported)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FrameStep)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetResourceCharacteristics)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPresentationAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberOfStreams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamSelection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStreamSelection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ApplyStreamSelections)(interface.as_raw());
            let _ = (interface.vtable().IsProtected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InsertVideoEffect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertAudioEffect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAllEffects)(interface.as_raw());
            let _ = (interface.vtable().SetTimelineMarkerTimer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimelineMarkerTimer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelTimelineMarkerTimer)(interface.as_raw());
            let _ = (interface.vtable().IsStereo3D)(interface.as_raw());
            let _ = (interface.vtable().GetStereo3DFramePackingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStereo3DFramePackingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStereo3DRenderMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStereo3DRenderMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableWindowlessSwapchainMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVideoSwapchainHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableHorizontalMirrorMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAudioStreamCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAudioStreamCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAudioEndpointRole)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAudioEndpointRole)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRealTimeMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRealTimeMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentTimeEx)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnableTimeUpdateTimer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineExtension>();
            let _ = (interface.vtable().CanPlayType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginCreateObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelObjectCreation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndCreateObject)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineNeedKeyNotify>();
            let _ = (interface.vtable().NeedKey)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineNotify>();
            let _ = (interface.vtable().EventNotify)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineOPMInfo>();
            let _ = (interface.vtable().GetOPMInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineProtectedContent>();
            let _ = (interface.vtable().ShareResources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRequiredProtections)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOPMWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransferVideoFrame)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetContentProtectionManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplicationCertificate)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineSrcElements>();
            let _ = (interface.vtable().GetLength)(interface.as_raw());
            let _ = (interface.vtable().GetURL)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMedia)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddElement)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAllElements)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineSrcElementsEx>();
            let _ = (interface.vtable().AddElementEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeySystem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineSupportsSourceTransfer>();
            let _ = (interface.vtable().ShouldTransferSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DetachMediaSource)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachMediaSource)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineTransferSource>();
            let _ = (interface.vtable().TransferSourceToMediaEngine)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineWebSupport>();
            let _ = (interface.vtable().ShouldDelayTheLoadEvent)(interface.as_raw());
            let _ = (interface.vtable().ConnectWebAudio)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectWebAudio)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFMediaError>();
            let _ = (interface.vtable().GetErrorCode)(interface.as_raw());
            let _ = (interface.vtable().GetExtendedErrorCode)(interface.as_raw());
            let _ = (interface.vtable().SetErrorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExtendedErrorCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEvent>();
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtendedType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEventGenerator>();
            let _ = (interface.vtable().GetEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginGetEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndGetEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueueEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEventQueue>();
            let _ = (interface.vtable().GetEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginGetEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndGetEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueueEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueueEventParamVar)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueueEventParamUnk)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFMediaKeySession>();
            let _ = (interface.vtable().GetError)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().KeySystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Update)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFMediaKeySession2>();
            let _ = (interface.vtable().get_KeyStatuses)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GenerateRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Expiration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFMediaKeySessionNotify>();
            let _ = (interface.vtable().KeyMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KeyAdded)(interface.as_raw());
            let _ = (interface.vtable().KeyError)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaKeySessionNotify2>();
            let _ = (interface.vtable().KeyMessage2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KeyStatusChange)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFMediaKeySystemAccess>();
            let _ = (interface.vtable().CreateMediaKeys)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SupportedConfiguration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeySystem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaKeys>();
            let _ = (interface.vtable().CreateSession)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KeySystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
            let _ = (interface.vtable().GetSuspendNotify)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaKeys2>();
            let _ = (interface.vtable().CreateSession2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetServerCertificate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDOMException)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaSession>();
            let _ = (interface.vtable().SetTopology)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearTopologies)(interface.as_raw());
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
            let _ = (interface.vtable().GetClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSessionCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFullTopology)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaSharingEngine>();
            let _ = (interface.vtable().GetDevice)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaSharingEngineClassFactory>();
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaSinkPreroll>();
            let _ = (interface.vtable().NotifyPreroll)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaSource>();
            let _ = (interface.vtable().GetCharacteristics)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreatePresentationDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFMediaSource2>();
            let _ = (interface.vtable().SetMediaType)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaSourceEx>();
            let _ = (interface.vtable().GetSourceAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetD3DManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaSourceExtension>();
            let _ = (interface.vtable().GetSourceBuffers)(interface.as_raw());
            let _ = (interface.vtable().GetActiveSourceBuffers)(interface.as_raw());
            let _ = (interface.vtable().GetReadyState)(interface.as_raw());
            let _ = (interface.vtable().GetDuration)(interface.as_raw());
            let _ = (interface.vtable().SetDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSourceBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSourceBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEndOfStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsTypeSupported)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourceBuffer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaSourceExtensionLiveSeekableRange>();
            let _ = (interface.vtable().SetLiveSeekableRange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearLiveSeekableRange)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFMediaSourceExtensionNotify>();
            let _ = (interface.vtable().OnSourceOpen)(interface.as_raw());
            let _ = (interface.vtable().OnSourceEnded)(interface.as_raw());
            let _ = (interface.vtable().OnSourceClose)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFMediaSourcePresentationProvider>();
            let _ = (interface.vtable().ForceEndOfPresentation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaSourceTopologyProvider>();
            let _ = (interface.vtable().GetMediaSourceTopology)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaStream>();
            let _ = (interface.vtable().GetMediaSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestSample)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaStream2>();
            let _ = (interface.vtable().SetStreamState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaStreamSourceSampleRequest>();
            let _ = (interface.vtable().SetSample)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaTimeRange>();
            let _ = (interface.vtable().GetLength)(interface.as_raw());
            let _ = (interface.vtable().GetStart)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEnd)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ContainsTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddRange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFMediaTypeHandler>();
            let _ = (interface.vtable().IsMediaTypeSupported)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMediaTypeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMediaTypeByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCurrentMediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentMediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMajorType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMetadata>();
            let _ = (interface.vtable().SetLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAllLanguages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAllPropertyNames)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMetadataProvider>();
            let _ = (interface.vtable().GetMFMetadata)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMuxStreamAttributesManager>();
            let _ = (interface.vtable().GetStreamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttributes)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMuxStreamMediaTypeManager>();
            let _ = (interface.vtable().GetStreamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMediaType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamConfigurationCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddStreamConfiguration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveStreamConfiguration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamConfiguration)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMuxStreamSampleManager>();
            let _ = (interface.vtable().GetStreamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSample)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamConfiguration)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFNetCredential>();
            let _ = (interface.vtable().SetUser)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPassword)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUser)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPassword)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LoggedOnUser)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFNetCredentialCache>();
            let _ = (interface.vtable().GetCredential)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGood)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUserOptions)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFNetCredentialManager>();
            let _ = (interface.vtable().BeginGetCredentials)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndGetCredentials)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGood)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFNetCrossOriginSupport>();
            let _ = (interface.vtable().GetCrossOriginPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourceOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSameOrigin)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFNetProxyLocator>();
            let _ = (interface.vtable().FindFirstProxy)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindNextProxy)(interface.as_raw());
            let _ = (interface.vtable().RegisterProxyResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentProxy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFNetProxyLocatorFactory>();
            let _ = (interface.vtable().CreateProxyLocator)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFNetResourceFilter>();
            let _ = (interface.vtable().OnRedirect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnSendingRequest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFNetSchemeHandlerConfig>();
            let _ = (interface.vtable().GetNumberOfSupportedProtocols)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedProtocolType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetProtocolRolloverSettings)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFObjectReferenceStream>();
            let _ = (interface.vtable().SaveReference)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadReference)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFOutputPolicy>();
            let _ = (interface.vtable().GenerateRequiredSchemas)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOriginatorID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMinimumGRLVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFOutputSchema>();
            let _ = (interface.vtable().GetSchemaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConfigurationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginatorID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFOutputTrustAuthority>();
            let _ = (interface.vtable().GetAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPolicy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFPMPClient>();
            let _ = (interface.vtable().SetPMPHost)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFPMPClientApp>();
            let _ = (interface.vtable().SetPMPHost)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFPMPHost>();
            let _ = (interface.vtable().LockProcess)(interface.as_raw());
            let _ = (interface.vtable().UnlockProcess)(interface.as_raw());
            let _ = (interface.vtable().CreateObjectByCLSID)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFPMPHostApp>();
            let _ = (interface.vtable().LockProcess)(interface.as_raw());
            let _ = (interface.vtable().UnlockProcess)(interface.as_raw());
            let _ = (interface.vtable().ActivateClassById)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFPMPServer>();
            let _ = (interface.vtable().LockProcess)(interface.as_raw());
            let _ = (interface.vtable().UnlockProcess)(interface.as_raw());
            let _ = (interface.vtable().CreateObjectByCLSID)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFPMediaItem>();
            let _ = (interface.vtable().GetMediaPlayer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStartStopPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStartStopPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HasVideo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HasAudio)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsProtected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDuration)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberOfStreams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamSelection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStreamSelection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPresentationAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCharacteristics)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStreamSink)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMetadata)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFPMediaPlayer>();
            let _ = (interface.vtable().Play)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().FrameStep)(interface.as_raw());
            let _ = (interface.vtable().SetPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDuration)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedRates)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateMediaItemFromURL)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateMediaItemFromObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMediaItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearMediaItem)(interface.as_raw());
            let _ = (interface.vtable().GetMediaItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBalance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBalance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNativeVideoSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIdealVideoSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVideoSourceRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVideoSourceRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAspectRatioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAspectRatioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVideoWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateVideo)(interface.as_raw());
            let _ = (interface.vtable().SetBorderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBorderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InsertEffect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAllEffects)(interface.as_raw());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFPMediaPlayerCallback>();
            let _ = (interface.vtable().OnMediaPlayerEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFPluginControl>();
            let _ = (interface.vtable().GetPreferredClsid)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreferredClsidByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPreferredClsid)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsDisabled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisabledByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDisabled)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFPluginControl2>();
            let _ = (interface.vtable().SetPolicy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFPresentationClock>();
            let _ = (interface.vtable().SetTimeSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimeSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddClockStateSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveClockStateSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFPresentationDescriptor>();
            let _ = (interface.vtable().GetStreamDescriptorCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeselectStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFPresentationTimeSource>();
            let _ = (interface.vtable().GetUnderlyingClock)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFProtectedEnvironmentAccess>();
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadGRL)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFQualityAdvise>();
            let _ = (interface.vtable().SetDropMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQualityLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDropMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQualityLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DropTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFQualityAdvise2>();
            let _ = (interface.vtable().NotifyQualityEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFQualityAdviseLimits>();
            let _ = (interface.vtable().GetMaximumDropMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMinimumQualityLevel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFQualityManager>();
            let _ = (interface.vtable().NotifyTopology)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyPresentationClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyProcessInput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyProcessOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyQualityEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFRateControl>();
            let _ = (interface.vtable().SetRate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRate)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFRateSupport>();
            let _ = (interface.vtable().GetSlowestRate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFastestRate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsRateSupported)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFReadWriteClassFactory>();
            let _ = (interface.vtable().CreateInstanceFromURL)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateInstanceFromObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFRealTimeClient>();
            let _ = (interface.vtable().RegisterThreads)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterThreads)(interface.as_raw());
            let _ = (interface.vtable().SetWorkQueue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFRealTimeClientEx>();
            let _ = (interface.vtable().RegisterThreadsEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterThreads)(interface.as_raw());
            let _ = (interface.vtable().SetWorkQueueEx)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFRelativePanelReport>();
            let _ = (interface.vtable().GetRelativePanel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFRelativePanelWatcher>();
            let _ = (interface.vtable().BeginGetReport)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndGetReport)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReport)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFShutdown>();
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
            let _ = (interface.vtable().GetShutdownStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFRemoteAsyncCallback>();
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFRemoteDesktopPlugin>();
            let _ = (interface.vtable().UpdateTopology)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFRemoteProxy>();
            let _ = (interface.vtable().GetRemoteObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRemoteHost)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSAMIStyle>();
            let _ = (interface.vtable().GetStyleCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStyles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelectedStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectedStyle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSSLCertificateManager>();
            let _ = (interface.vtable().GetClientCertificate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginGetClientCertificate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndGetClientCertificate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCertificatePolicy)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnServerCertificate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSample>();
            let _ = (interface.vtable().GetSampleFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSampleFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSampleTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSampleTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSampleDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSampleDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBufferCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBufferByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertToContiguousBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveBufferByIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAllBuffers)(interface.as_raw());
            let _ = (interface.vtable().GetTotalLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyToBuffer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSampleAllocatorControl>();
            let _ = (interface.vtable().SetDefaultAllocator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllocatorUsage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSampleGrabberSinkCallback>();
            let _ = (interface.vtable().OnSetPresentationClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnProcessSample)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnShutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFSampleGrabberSinkCallback2>();
            let _ = (interface.vtable().OnProcessSampleEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSampleOutputStream>();
            let _ = (interface.vtable().BeginWriteSample)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndWriteSample)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFSampleProtection>();
            let _ = (interface.vtable().GetInputProtectionVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputProtectionVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProtectionCertificate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InitOutputProtection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InitInputProtection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSaveJob>();
            let _ = (interface.vtable().BeginSave)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndSave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelSave)(interface.as_raw());
            let _ = (interface.vtable().GetProgress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSchemeHandler>();
            let _ = (interface.vtable().BeginCreateObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndCreateObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelObjectCreation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSecureBuffer>();
            let _ = (interface.vtable().GetIdentifier)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSecureChannel>();
            let _ = (interface.vtable().GetCertificate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetupSession)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSeekInfo>();
            let _ = (interface.vtable().GetNearestKeyFrames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSensorActivitiesReport>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActivityReport)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActivityReportByDeviceName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSensorActivitiesReportCallback>();
            let _ = (interface.vtable().OnActivitiesReport)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSensorActivityMonitor>();
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFSensorActivityReport>();
            let _ = (interface.vtable().GetFriendlyName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolicLink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessActivity)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSensorDevice>();
            let _ = (interface.vtable().GetDeviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolicLink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamAttributesCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSensorDeviceMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSensorDeviceMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSensorGroup>();
            let _ = (interface.vtable().GetSymbolicLink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSensorGroupAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSensorDeviceCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSensorDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultSensorDeviceIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultSensorDeviceIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateMediaSource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSensorProcessActivity>();
            let _ = (interface.vtable().GetProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamingState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReportTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSensorProfile>();
            let _ = (interface.vtable().GetProfileId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProfileFilter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsMediaTypeSupported)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBlockedControl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSensorProfileCollection>();
            let _ = (interface.vtable().GetProfileCount)(interface.as_raw());
            let _ = (interface.vtable().GetProfile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindProfile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveProfileByIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveProfile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSensorStream>();
            let _ = (interface.vtable().GetMediaTypeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMediaType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloneSensorStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSensorTransformFactory>();
            let _ = (interface.vtable().GetFactoryAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeFactory)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTransformCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransformInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTransform)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSequencerSource>();
            let _ = (interface.vtable().AppendTopology)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteTopology)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPresentationContext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateTopology)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateTopologyFlags)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSharingEngineClassFactory>();
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSignedLibrary>();
            let _ = (interface.vtable().GetProcedureAddress)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSimpleAudioVolume>();
            let _ = (interface.vtable().SetMasterVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMasterVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMute)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSinkWriter>();
            let _ = (interface.vtable().AddStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetInputMediaType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginWriting)(interface.as_raw());
            let _ = (interface.vtable().WriteSample)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendStreamTick)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PlaceMarker)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyEndOfSegment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flush)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finalize)(interface.as_raw());
            let _ = (interface.vtable().GetServiceForStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatistics)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSinkWriterCallback>();
            let _ = (interface.vtable().OnFinalize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnMarker)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSinkWriterCallback2>();
            let _ = (interface.vtable().OnTransformChange)(interface.as_raw());
            let _ = (interface.vtable().OnStreamError)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSinkWriterEncoderConfig>();
            let _ = (interface.vtable().SetTargetMediaType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlaceEncodingParameters)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSinkWriterEx>();
            let _ = (interface.vtable().GetTransformForStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSourceBuffer>();
            let _ = (interface.vtable().GetUpdating)(interface.as_raw());
            let _ = (interface.vtable().GetBuffered)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimeStampOffset)(interface.as_raw());
            let _ = (interface.vtable().SetTimeStampOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAppendWindowStart)(interface.as_raw());
            let _ = (interface.vtable().SetAppendWindowStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAppendWindowEnd)(interface.as_raw());
            let _ = (interface.vtable().SetAppendWindowEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AppendByteStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSourceBufferAppendMode>();
            let _ = (interface.vtable().GetAppendMode)(interface.as_raw());
            let _ = (interface.vtable().SetAppendMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSourceBufferList>();
            let _ = (interface.vtable().GetLength)(interface.as_raw());
            let _ = (interface.vtable().GetSourceBuffer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSourceBufferNotify>();
            let _ = (interface.vtable().OnUpdateStart)(interface.as_raw());
            let _ = (interface.vtable().OnAbort)(interface.as_raw());
            let _ = (interface.vtable().OnError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnUpdate)(interface.as_raw());
            let _ = (interface.vtable().OnUpdateEnd)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFSourceOpenMonitor>();
            let _ = (interface.vtable().OnSourceEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSourceReader>();
            let _ = (interface.vtable().GetStreamSelection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStreamSelection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNativeMediaType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentMediaType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCurrentMediaType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCurrentPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadSample)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Flush)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceForStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPresentationAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSourceReaderCallback>();
            let _ = (interface.vtable().OnReadSample)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnFlush)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSourceReaderCallback2>();
            let _ = (interface.vtable().OnTransformChange)(interface.as_raw());
            let _ = (interface.vtable().OnStreamError)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSourceReaderEx>();
            let _ = (interface.vtable().SetNativeMediaType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddTransformForStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAllTransformsForStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransformForStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSourceResolver>();
            let _ = (interface.vtable().CreateObjectFromURL)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateObjectFromByteStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginCreateObjectFromURL)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndCreateObjectFromURL)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginCreateObjectFromByteStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndCreateObjectFromByteStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelObjectCreation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSpatialAudioObjectBuffer>();
            let _ = (interface.vtable().SetID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMetadataItems)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSpatialAudioSample>();
            let _ = (interface.vtable().GetObjectCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSpatialAudioObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSpatialAudioObjectByIndex)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFStreamDescriptor>();
            let _ = (interface.vtable().GetStreamIdentifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMediaTypeHandler)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFStreamSink>();
            let _ = (interface.vtable().GetMediaSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMediaTypeHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProcessSample)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlaceMarker)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Flush)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFStreamingSinkConfig>();
            let _ = (interface.vtable().StartStreaming)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFSystemId>();
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Setup)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimecodeTranslate>();
            let _ = (interface.vtable().BeginConvertTimecodeToHNS)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndConvertTimecodeToHNS)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginConvertHNSToTimecode)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndConvertHNSToTimecode)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimedText>();
            let _ = (interface.vtable().RegisterNotifications)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectTrack)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDataSource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDataSourceFromUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddTrack)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTrack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCueTimeOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCueTimeOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTracks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActiveTracks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextTracks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMetadataTracks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInBandEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsInBandEnabled)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFTimedTextBinary>();
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimedTextBouten>();
            let _ = (interface.vtable().GetBoutenType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBoutenColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBoutenPosition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimedTextCue>();
            let _ = (interface.vtable().GetId)(interface.as_raw());
            let _ = (interface.vtable().GetOriginalId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCueKind)(interface.as_raw());
            let _ = (interface.vtable().GetStartTime)(interface.as_raw());
            let _ = (interface.vtable().GetDuration)(interface.as_raw());
            let _ = (interface.vtable().GetTrackId)(interface.as_raw());
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRegion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLineCount)(interface.as_raw());
            let _ = (interface.vtable().GetLine)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimedTextCueList>();
            let _ = (interface.vtable().GetLength)(interface.as_raw());
            let _ = (interface.vtable().GetCueByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCueById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCueByOriginalId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddTextCue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDataCue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveCue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimedTextFormattedText>();
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubformattingCount)(interface.as_raw());
            let _ = (interface.vtable().GetSubformatting)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimedTextNotify>();
            let _ = (interface.vtable().TrackAdded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TrackRemoved)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TrackSelected)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TrackReadyStateChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Error)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Cue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFTimedTextRegion>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWritingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLineHeight)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetClipOverflow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPadding)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetZIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScrollMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimedTextRuby>();
            let _ = (interface.vtable().GetRubyText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRubyPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRubyAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRubyReserve)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimedTextStyle>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsExternal)(interface.as_raw());
            let _ = (interface.vtable().GetFontFamily)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFontSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetShowBackgroundAlways)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFontStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRightToLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextDecoration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextOutline)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimedTextStyle2>();
            let _ = (interface.vtable().GetRuby)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBouten)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsTextCombined)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFontAngleInDegrees)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimedTextTrack>();
            let _ = (interface.vtable().GetId)(interface.as_raw());
            let _ = (interface.vtable().GetLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTrackKind)(interface.as_raw());
            let _ = (interface.vtable().IsInBand)(interface.as_raw());
            let _ = (interface.vtable().GetInBandMetadataTrackDispatchType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsActive)(interface.as_raw());
            let _ = (interface.vtable().GetErrorCode)(interface.as_raw());
            let _ = (interface.vtable().GetExtendedErrorCode)(interface.as_raw());
            let _ = (interface.vtable().GetDataFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReadyState)(interface.as_raw());
            let _ = (interface.vtable().GetCueList)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimedTextTrackList>();
            let _ = (interface.vtable().GetLength)(interface.as_raw());
            let _ = (interface.vtable().GetTrack)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTrackById)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTimer>();
            let _ = (interface.vtable().SetTimer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelTimer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTopoLoader>();
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTopology>();
            let _ = (interface.vtable().GetTopologyID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNodeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().CloneFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNodeByID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceNodeCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputNodeCollection)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTopologyNode>();
            let _ = (interface.vtable().SetObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNodeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTopoNodeID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTopoNodeID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectOutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputPrefType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputPrefType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetInputPrefType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputPrefType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloneFrom)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTopologyNodeAttributeEditor>();
            let _ = (interface.vtable().UpdateNodeAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTopologyServiceLookup>();
            let _ = (interface.vtable().LookupService)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTopologyServiceLookupClient>();
            let _ = (interface.vtable().InitServicePointers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseServicePointers)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFTrackedSample>();
            let _ = (interface.vtable().SetAllocator)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTranscodeProfile>();
            let _ = (interface.vtable().SetAudioAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAudioAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVideoAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVideoAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContainerAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContainerAttributes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTranscodeSinkInfoProvider>();
            let _ = (interface.vtable().SetOutputFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputByteStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSinkInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTransform>();
            let _ = (interface.vtable().GetStreamLimits)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamIDs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputStreamInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputStreamInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputStreamAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputStreamAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteInputStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddInputStreams)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputAvailableType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputAvailableType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetInputType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputCurrentType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputCurrentType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputBounds)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessMessage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessInput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTrustedInput>();
            let _ = (interface.vtable().GetInputTrustAuthority)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFTrustedOutput>();
            let _ = (interface.vtable().GetOutputTrustAuthorityCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputTrustAuthorityByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsFinal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoCaptureSampleAllocator>();
            let _ = (interface.vtable().InitializeCaptureSampleAllocator)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoSampleAllocator>();
            let _ = (interface.vtable().SetDirectXManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UninitializeSampleAllocator)(interface.as_raw());
            let _ = (interface.vtable().InitializeSampleAllocator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AllocateSample)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoDeviceID>();
            let _ = (interface.vtable().GetDeviceID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoDisplayControl>();
            let _ = (interface.vtable().GetNativeVideoSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIdealVideoSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVideoPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAspectRatioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAspectRatioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVideoWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVideoWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RepaintVideo)(interface.as_raw());
            let _ = (interface.vtable().GetCurrentImage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBorderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBorderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRenderingPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRenderingPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFullscreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFullscreen)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoMediaType>();
            let _ = (interface.vtable().GetVideoFormat)(interface.as_raw());
            let _ = (interface.vtable().GetVideoRepresentation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoMixerBitmap>();
            let _ = (interface.vtable().SetAlphaBitmap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearAlphaBitmap)(interface.as_raw());
            let _ = (interface.vtable().UpdateAlphaBitmapParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlphaBitmapParameters)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoMixerControl>();
            let _ = (interface.vtable().SetStreamZOrder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamZOrder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStreamOutputRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamOutputRect)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoMixerControl2>();
            let _ = (interface.vtable().SetMixingPrefs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMixingPrefs)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoPositionMapper>();
            let _ = (interface.vtable().MapOutputCoordinateToInputStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoPresenter>();
            let _ = (interface.vtable().ProcessMessage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentMediaType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoProcessor>();
            let _ = (interface.vtable().GetAvailableVideoProcessorModes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorCaps)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVideoProcessorMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVideoProcessorMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcAmpRange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcAmpValues)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProcAmpValues)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFilteringRange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFilteringValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFilteringValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackgroundColor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoProcessorControl>();
            let _ = (interface.vtable().SetBorderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourceRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDestinationRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMirror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRotation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetConstrictionSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoProcessorControl2>();
            let _ = (interface.vtable().SetRotationOverride)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableHardwareEffects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedHardwareEffects)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoProcessorControl3>();
            let _ = (interface.vtable().GetNaturalOutputType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableSphericalVideoProcessing)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSphericalVideoProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputDevice)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoRenderer>();
            let _ = (interface.vtable().InitializeRenderer)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoRendererEffectControl>();
            let _ = (interface.vtable().OnAppServiceConnectionEstablished)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoSampleAllocatorCallback>();
            let _ = (interface.vtable().SetCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFreeSampleCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoSampleAllocatorEx>();
            let _ = (interface.vtable().InitializeSampleAllocatorEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVideoSampleAllocatorNotify>();
            let _ = (interface.vtable().NotifyRelease)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFVideoSampleAllocatorNotifyEx>();
            let _ = (interface.vtable().NotifyPrune)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFVirtualCamera>();
            let _ = (interface.vtable().AddDeviceSourceInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddRegistryEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Remove)(interface.as_raw());
            let _ = (interface.vtable().GetMediaSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendCameraProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSyncEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSyncSemaphore)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMFWorkQueueServices>();
            let _ = (interface.vtable().BeginRegisterTopologyWorkQueuesWithMMCSS)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndRegisterTopologyWorkQueuesWithMMCSS)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginUnregisterTopologyWorkQueuesWithMMCSS)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndUnregisterTopologyWorkQueuesWithMMCSS)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTopologyWorkQueueMMCSSClass)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTopologyWorkQueueMMCSSTaskId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginRegisterPlatformWorkQueueWithMMCSS)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndRegisterPlatformWorkQueueWithMMCSS)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginUnregisterPlatformWorkQueueWithMMCSS)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndUnregisterPlatformWorkQueueWithMMCSS)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPlaftormWorkQueueMMCSSClass)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPlatformWorkQueueMMCSSTaskId)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFWorkQueueServicesEx>();
            let _ = (interface.vtable().GetTopologyWorkQueueMMCSSPriority)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginRegisterPlatformWorkQueueWithMMCSSEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPlatformWorkQueueMMCSSPriority)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOPMVideoOutput>();
            let _ = (interface.vtable().StartInitialization)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FinishInitialization)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().COPPCompatibleGetInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Configure)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPlayToControl>();
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPlayToControlWithCapabilities>();
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPlayToSourceClassFactory>();
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IToc>();
            let _ = (interface.vtable().SetDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEntryListCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEntryListByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddEntryList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddEntryListByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveEntryListByIndex)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITocCollection>();
            let _ = (interface.vtable().GetEntryCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEntryByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddEntry)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddEntryByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveEntryByIndex)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITocEntry>();
            let _ = (interface.vtable().SetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTitle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubEntries)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSubEntries)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDescriptionData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDescriptionData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITocEntryList>();
            let _ = (interface.vtable().GetEntryCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEntryByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddEntry)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddEntryByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveEntryByIndex)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITocParser>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTocCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTocByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTocByType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddToc)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTocByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTocByType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IValidateBinding>();
            let _ = (interface.vtable().GetIdentifier)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMCodecLeakyBucket>();
            let _ = (interface.vtable().SetBufferSizeBits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBufferSizeBits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBufferFullnessBits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBufferFullnessBits)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMCodecOutputTimestamp>();
            let _ = (interface.vtable().GetNextOutputTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMCodecPrivateData>();
            let _ = (interface.vtable().SetPartialOutputType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrivateData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMCodecProps>();
            let _ = (interface.vtable().GetFormatProp)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCodecProp)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMCodecStrings>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMColorConvProps>();
            let _ = (interface.vtable().SetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFullCroppingParam)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMColorLegalizerProps>();
            let _ = (interface.vtable().SetColorLegalizerQuality)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMFrameInterpProps>();
            let _ = (interface.vtable().SetFrameRateIn)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFrameRateOut)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFrameInterpEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetComplexityLevel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMInterlaceProps>();
            let _ = (interface.vtable().SetProcessType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitInverseTeleCinePattern)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLastFrame)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMResamplerProps>();
            let _ = (interface.vtable().SetHalfFilterLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserChannelMtx)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMResizerProps>();
            let _ = (interface.vtable().SetResizerQuality)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterlaceMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClipRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFullCropRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFullCropRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMSampleExtensionSupport>();
            let _ = (interface.vtable().SetUseSampleExtensions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMValidate>();
            let _ = (interface.vtable().SetIdentifier)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMVideoDecoderHurryup>();
            let _ = (interface.vtable().SetHurryup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHurryup)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMVideoDecoderReconBuffer>();
            let _ = (interface.vtable().GetReconstructedVideoFrameSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReconstructedVideoFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReconstructedVideoFrame)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMVideoForceKeyFrame>();
            let _ = (interface.vtable().SetKeyFrame)(interface.as_raw());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1607,
        "every cataloged Windows.Win32.Media.MediaFoundation COM method and required base vtable slot was dispatched"
    );
}
