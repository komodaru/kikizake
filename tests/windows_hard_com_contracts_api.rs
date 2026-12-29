#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use win32_contract_bindings::Windows::Win32::Devices::DeviceAccess::*;
use win32_contract_bindings::Windows::Win32::Devices::Display::*;
use win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::*;
use win32_contract_bindings::Windows::Win32::Media::Audio::Apo::*;
use win32_contract_bindings::Windows::Win32::Media::DirectShow::Xml::*;
use win32_contract_bindings::Windows::Win32::Media::MediaFoundation::*;
use win32_contract_bindings::Windows::Win32::Media::Speech::*;
use win32_contract_bindings::Windows::Win32::Networking::DeliveryOptimization::*;
use win32_contract_bindings::Windows::Win32::Networking::WinInet::*;
use win32_contract_bindings::Windows::Win32::Networking::WindowsWebServices::*;
use win32_contract_bindings::Windows::Win32::Security::Authentication::Identity::*;
use win32_contract_bindings::Windows::Win32::Security::Authentication::WebAuthn::*;
use win32_contract_bindings::Windows::Win32::Security::Authorization::UI::*;
use win32_contract_bindings::Windows::Win32::Security::ConfigurationSnapin::*;
use win32_contract_bindings::Windows::Win32::Security::Isolation::*;
use win32_contract_bindings::Windows::Win32::Security::Tpm::*;
use win32_contract_bindings::Windows::Win32::Storage::IndexServer::*;
use win32_contract_bindings::Windows::Win32::Storage::Packaging::Appx::*;
use win32_contract_bindings::Windows::Win32::Storage::Vss::*;
use win32_contract_bindings::Windows::Win32::System::Com::*;
use win32_contract_bindings::Windows::Win32::System::Com::Marshal::*;
use win32_contract_bindings::Windows::Win32::System::Com::StructuredStorage::*;
use win32_contract_bindings::Windows::Win32::System::Com::UI::*;
use win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::*;
use win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::WebApp::*;
use win32_contract_bindings::Windows::Win32::System::RemoteAssistance::*;
use win32_contract_bindings::Windows::Win32::System::RemoteDesktop::*;
use win32_contract_bindings::Windows::Win32::System::Search::*;
use win32_contract_bindings::Windows::Win32::System::ServerBackup::*;
use win32_contract_bindings::Windows::Win32::System::UpdateAgent::*;
use win32_contract_bindings::Windows::Win32::System::UpdateAssessment::*;
use win32_contract_bindings::Windows::Win32::System::WinRT::Graphics::Capture::*;
use win32_contract_bindings::Windows::Win32::System::WinRT::Metadata::*;
use win32_contract_bindings::Windows::Win32::System::WinRT::Xaml::*;
use win32_contract_bindings::Windows::Win32::UI::Accessibility::*;
use win32_contract_bindings::Windows::Win32::UI::Controls::Dialogs::*;
use win32_contract_bindings::Windows::Win32::UI::Input::GameInput::*;
use win32_contract_bindings::Windows::Win32::UI::Input::Radial::*;
use win32_contract_bindings::Windows::Win32::UI::Notifications::*;
use win32_contract_bindings::Windows::Win32::UI::Shell::*;
use win32_contract_bindings::Windows::Win32::UI::Shell::Common::*;
use win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::*;
use win32_contract_bindings::Windows::Win32::Web::InternetExplorer::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    ICreateDeviceAccessAsync,
    IDeviceIoControl,
    IDeviceRequestCompletionCallback,
    ICloneViewHelper,
    IViewHelper,
    IApoAcousticEchoCancellation2,
    IApoAcousticEchoCancellation,
    IAudioProcessingObjectPreferredFormatSupport,
    IXMLGraphBuilder,
    ID3D12VideoDevice4,
    ID3D12VideoDevice3,
    ID3D12VideoDevice2,
    ID3D12VideoDevice1,
    ID3D12VideoDevice,
    ID3D12VideoEncodeCommandList4,
    ID3D12VideoEncodeCommandList3,
    ID3D12VideoEncodeCommandList2,
    ID3D12VideoEncodeCommandList1,
    ID3D12VideoEncodeCommandList,
    ID3D12CommandList,
    ID3D12DeviceChild,
    ID3D12Object,
    ID3D12VideoEncoderHeap1,
    ID3D12VideoEncoderHeap,
    ID3D12Pageable,
    IMFDXGICrossAdapterBuffer,
    IMFDeviceTransform2,
    IMFDeviceTransform,
    IMFFaceDetectionTransform,
    IMFFaceDetectionTransformCallback,
    IMFMediaEngineVideoRendererEffect,
    IDODownload,
    IDODownloadStatusCallback,
    IDOManager,
    IProofOfPossessionCookieInfoManager3,
    IProofOfPossessionCookieInfoManager4,
    IContentPrefetcherTaskTrigger,
    ICcgDomainAuthCredentials,
    EXPERIMENTAL_IPluginAuthenticator,
    IPluginAuthenticator,
    IEffectivePermission,
    IEffectivePermission2,
    ISecurityInformation,
    ISecurityInformation2,
    ISecurityInformation3,
    ISecurityInformation4,
    ISecurityObjectTypeInfo,
    ISceSvcAttachmentData,
    ISceSvcAttachmentPersistInfo,
    IIsolatedAppLauncher,
    IIsolatedProcessLauncher,
    IIsolatedProcessLauncher2,
    ITpmVirtualSmartCardManager,
    ITpmVirtualSmartCardManager2,
    ITpmVirtualSmartCardManager3,
    ITpmVirtualSmartCardManagerStatusCallback,
    IFilter,
    IPhraseSink,
    IPixelFilter,
    IAppxBlockMapFile2,
    IAppxBlockMapFile,
    IAppxBundleFactory3,
    IAppxBundleReader2,
    IAppxFactory4,
    IAppxFile2,
    IAppxFile,
    IVssBackupComponents,
    IVssBackupComponentsEx,
    IVssBackupComponentsEx2,
    IVssBackupComponentsEx3,
    IVssBackupComponentsEx4,
    IVssExamineWriterMetadata,
    IVssExamineWriterMetadataEx,
    IVssExamineWriterMetadataEx2,
    IVssWMComponent,
    IPackagedComSyntaxSupport,
    IMarshal,
    IMarshalingStream,
    IStream,
    ISequentialStream,
    IDummyHICONIncluder,
    IThumbnailExtractor,
    IActionEnumerator,
    IActionQueryConcept,
    IActionableConcept,
    IConstructableConcept,
    IDataModelManager3,
    IDataModelManager2,
    IDataModelManager,
    IDataModelManager4,
    IDataModelScript2,
    IDataModelScript,
    IDebugClient9,
    IDebugHostBaseClass2,
    IDebugHostBaseClass,
    IDebugHostSymbol,
    IDebugHostContext2,
    IDebugHostContext,
    IDebugHostContextAlternator,
    IDebugHostContextControl,
    IDebugHostContextExtensibility,
    IDebugHostContextExtension,
    IDebugHostContextTargetComposition,
    IDebugHostEvaluator3,
    IDebugHostEvaluator2,
    IDebugHostEvaluator,
    IDebugHostExtensibility2,
    IDebugHostExtensibility,
    IDebugHostExtensibility3,
    IDebugHostField2,
    IDebugHostField,
    IDebugHostFunctionIntrospection,
    IDebugHostFunctionIntrospection2,
    IDebugHostFunctionIntrospection3,
    IDebugHostFunctionIntrospection4,
    IDebugHostFunctionLocalDetails,
    IDebugHostFunctionLocalDetails2,
    IDebugHostFunctionLocalDetailsEnumerator,
    IDebugHostFunctionLocalStorage,
    IDebugHostFunctionLocalStorage2,
    IDebugHostFunctionLocalStorageEnumerator,
    IDebugHostMemory3,
    IDebugHostMemory2,
    IDebugHostMemory,
    IDebugHostMemory4,
    IDebugHostMemory5,
    IDebugHostModule3,
    IDebugHostModule2,
    IDebugHostModule,
    IDebugHostModule4,
    IDebugHostModule5,
    IDebugHostModule6,
    IDebugHostStatus2,
    IDebugHostStatus,
    IDebugHostSymbol3,
    IDebugHostSymbol2,
    IDebugHostSymbolSubstitutionEnumerator,
    IDebugHostSymbolEnumerator,
    IDebugHostSymbols2,
    IDebugHostSymbols,
    IDebugHostSymbols3,
    IDebugHostSymbolsTargetComposition,
    IDebugHostTaggedUnionRangeEnumerator,
    IDebugHostType3,
    IDebugHostType2,
    IDebugHostType,
    IDebugHostType4,
    IDebugHostType5,
    IDebugHostType6,
    IDeconstructableConcept,
    IFilteredNamespacePropertyToken,
    IModelObject2,
    IModelObject,
    INamedModelsEnumerator,
    IObjectWrapperConcept,
    IWebApplicationActivation,
    IWebApplicationAuthoringMode,
    IServiceProvider,
    IWebApplicationHost,
    IWebApplicationNavigationEvents,
    IWebApplicationScriptEvents,
    IWebApplicationUIEvents,
    IWebApplicationUpdateEvents,
    IRendezvousApplication,
    IRendezvousSession,
    IWRdsProtocolConnection2,
    IWRdsProtocolConnection,
    IWRdsProtocolConnection3_Experimental,
    IWTSWindowChangedCallback,
    IWTSWindowInfoService,
    ISearchCatalogManager3,
    ISearchCatalogManager2,
    ISearchCatalogManager,
    IWsbApplicationAsync,
    IWsbApplicationBackupSupport,
    IWsbApplicationRestoreSupport,
    IUpdateDownloaderEx,
    IUpdateDownloader,
    IDispatch,
    IUpdateEx,
    IUpdate5,
    IUpdate4,
    IUpdate3,
    IUpdate2,
    IUpdate,
    IWaaSAssessor,
    IMonitorGraphicsCaptureItemInterop,
    IWindowGraphicsCaptureItemInterop,
    IDesktopWindowXamlSourceNative,
    IDesktopWindowXamlSourceNative2,
    IFindReferenceTargetsCallback,
    IReferenceTracker,
    IReferenceTrackerHost,
    IReferenceTrackerManager,
    IReferenceTrackerTarget,
    ISurfaceImageSourceManagerNative,
    ISurfaceImageSourceNative,
    ISurfaceImageSourceNativeWithD2D,
    ISwapChainBackgroundPanelNative,
    ISwapChainPanelNative,
    ISwapChainPanelNative2,
    ITrackerOwner,
    IVirtualSurfaceImageSourceNative,
    IVirtualSurfaceUpdatesCallbackNative,
    IUIAutomationClientConnectionCallback,
    IUIAutomationClientInfo,
    IUIAutomationClientInfoSource,
    IPrintDialogCallback,
    IPrintDialogServices,
    IGameInput,
    IGameInputDevice,
    IGameInputDispatcher,
    IGameInputForceFeedbackEffect,
    IGameInputRawDeviceReport,
    IGameInputReading,
    IRadialControllerConfigurationInterop,
    IRadialControllerIndependentInputSourceInterop,
    IRadialControllerInterop,
    INotificationActivationCallback,
    IAttachmentExecute2,
    IAttachmentExecute,
    IObjectWithPackageFullName,
    IStaticVerbProvider,
    IObjectArray,
    IObjectCollection,
    IBitmapData,
    IVisualTreeService,
    IVisualTreeService2,
    IVisualTreeService3,
    IVisualTreeServiceCallback,
    IVisualTreeServiceCallback2,
    IXamlDiagnostics,
    IDocObjectService,
    IExtensionValidation,
    ITridentTouchInputSite,
    IViewObjectPresentFlipSite
)]
#[derive(Default)]
struct HardContractMock {
    invocations: AtomicUsize,
}

impl HardContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl ICreateDeviceAccessAsync_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Wait(&self, timeout: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetResult(&self, riid: *const windows_core::GUID, deviceaccess: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IDeviceIoControl_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn DeviceIoControlSync(&self, iocontrolcode: u32, inputbuffer: *const u8, inputbuffersize: u32, outputbuffer: *mut u8, outputbuffersize: u32, bytesreturned: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeviceIoControlAsync(&self, iocontrolcode: u32, inputbuffer: *const u8, inputbuffersize: u32, outputbuffer: *mut u8, outputbuffersize: u32, requestcompletioncallback: windows_core::Ref<'_, IDeviceRequestCompletionCallback>, cancelcontext: *mut usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CancelOperation(&self, cancelcontext: usize) -> windows_core::Result<()>;);
}

impl IDeviceRequestCompletionCallback_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Invoke(&self, requestresult: windows_core::HRESULT, bytesreturned: u32) -> windows_core::Result<()>;);
}

impl ICloneViewHelper_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetConnectedIDs(&self, wszadaptorname: &windows_core::PCWSTR, pulcount: *mut u32, pulid: *mut u32, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetActiveTopology(&self, wszadaptorname: &windows_core::PCWSTR, ulsourceid: u32, pulcount: *mut u32, pultargetid: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetActiveTopology(&self, wszadaptorname: &windows_core::PCWSTR, ulsourceid: u32, ulcount: u32, pultargetid: *const u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Commit(&self, ffinalcall: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IViewHelper_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetConnectedIDs(&self, wszadaptorname: &windows_core::PCWSTR, pulcount: *mut u32, pulid: *mut u32, ulflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetActiveTopology(&self, wszadaptorname: &windows_core::PCWSTR, ulsourceid: u32, pulcount: *mut u32, pultargetid: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetActiveTopology(&self, wszadaptorname: &windows_core::PCWSTR, ulsourceid: u32, ulcount: u32, pultargetid: *const u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Commit(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetConfiguration(&self, pistream: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IStream>) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetProceedOnNewConfiguration(&self) -> windows_core::Result<()>;);
}

impl IApoAcousticEchoCancellation2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetDesiredReferenceStreamProperties(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Media::Audio::Apo::APO_REFERENCE_STREAM_PROPERTIES>;);
}

impl IApoAcousticEchoCancellation_Impl for HardContractMock_Impl {
}

impl IAudioProcessingObjectPreferredFormatSupport_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetPreferredInputFormat(&self, outputformat: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Media::Audio::Apo::IAudioMediaType>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Media::Audio::Apo::IAudioMediaType>;);
    impl_com_contract_result_method!(fn GetPreferredOutputFormat(&self, inputformat: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Media::Audio::Apo::IAudioMediaType>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Media::Audio::Apo::IAudioMediaType>;);
}

impl IXMLGraphBuilder_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn BuildFromXML(&self, pgraph: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Media::DirectShow::IGraphBuilder>, pxml: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Data::Xml::MsXml::IXMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveToXML(&self, pgraph: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Media::DirectShow::IGraphBuilder>, pbstrxml: *mut windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BuildFromXMLFile(&self, pgraph: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Media::DirectShow::IGraphBuilder>, wszfilename: &windows_core::PCWSTR, wszbaseurl: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl ID3D12VideoDevice4_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateVideoEncoderHeap1(&self, pdesc: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_HEAP_DESC1, riid: *const windows_core::GUID, ppvideoencoderheap: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ID3D12VideoDevice3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateVideoEncoder(&self, pdesc: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_DESC, riid: *const windows_core::GUID, ppvideoencoder: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateVideoEncoderHeap(&self, pdesc: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_HEAP_DESC, riid: *const windows_core::GUID, ppvideoencoderheap: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ID3D12VideoDevice2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateVideoDecoder1(&self, pdesc: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_DECODER_DESC, pprotectedresourcesession: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>, riid: *const windows_core::GUID, ppvideodecoder: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateVideoDecoderHeap1(&self, pvideodecoderheapdesc: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_DECODER_HEAP_DESC, pprotectedresourcesession: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>, riid: *const windows_core::GUID, ppvideodecoderheap: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateVideoProcessor1(&self, nodemask: u32, poutputstreamdesc: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_PROCESS_OUTPUT_STREAM_DESC, numinputstreamdescs: u32, pinputstreamdescs: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_PROCESS_INPUT_STREAM_DESC, pprotectedresourcesession: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>, riid: *const windows_core::GUID, ppvideoprocessor: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateVideoExtensionCommand(&self, pdesc: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_EXTENSION_COMMAND_DESC, pcreationparameters: *const core::ffi::c_void, creationparametersdatasizeinbytes: usize, pprotectedresourcesession: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>, riid: *const windows_core::GUID, ppvideoextensioncommand: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ExecuteExtensionCommand(&self, pextensioncommand: windows_core::Ref<'_, ID3D12VideoExtensionCommand>, pexecutionparameters: *const core::ffi::c_void, executionparameterssizeinbytes: usize, poutputdata: *mut core::ffi::c_void, outputdatasizeinbytes: usize) -> windows_core::Result<()>;);
}

impl ID3D12VideoDevice1_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateVideoMotionEstimator(&self, pdesc: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_MOTION_ESTIMATOR_DESC, pprotectedresourcesession: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>, riid: *const windows_core::GUID, ppvideomotionestimator: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateVideoMotionVectorHeap(&self, pdesc: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_MOTION_VECTOR_HEAP_DESC, pprotectedresourcesession: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>, riid: *const windows_core::GUID, ppvideomotionvectorheap: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ID3D12VideoDevice_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CheckFeatureSupport(&self, featurevideo: win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_FEATURE_VIDEO, pfeaturesupportdata: *mut core::ffi::c_void, featuresupportdatasize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateVideoDecoder(&self, pdesc: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_DECODER_DESC, riid: *const windows_core::GUID, ppvideodecoder: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateVideoDecoderHeap(&self, pvideodecoderheapdesc: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_DECODER_HEAP_DESC, riid: *const windows_core::GUID, ppvideodecoderheap: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateVideoProcessor(&self, nodemask: u32, poutputstreamdesc: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_PROCESS_OUTPUT_STREAM_DESC, numinputstreamdescs: u32, pinputstreamdescs: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_PROCESS_INPUT_STREAM_DESC, riid: *const windows_core::GUID, ppvideoprocessor: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ID3D12VideoEncodeCommandList4_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn EncodeFrame1(&self, pencoder: windows_core::Ref<'_, ID3D12VideoEncoder>, pheap: windows_core::Ref<'_, ID3D12VideoEncoderHeap1>, pinputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_ENCODEFRAME_INPUT_ARGUMENTS1, poutputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_ENCODEFRAME_OUTPUT_ARGUMENTS1););
    impl_com_contract_default_method!(fn ResolveEncoderOutputMetadata1(&self, pinputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_RESOLVE_METADATA_INPUT_ARGUMENTS1, poutputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_RESOLVE_METADATA_OUTPUT_ARGUMENTS1););
    impl_com_contract_default_method!(fn ResolveInputParamLayout(&self, pinputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_RESOLVE_INPUT_PARAM_LAYOUT_INPUT_ARGUMENTS, poutputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_RESOLVE_INPUT_PARAM_LAYOUT_OUTPUT_ARGUMENTS););
}

impl ID3D12VideoEncodeCommandList3_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn Barrier(&self, numbarriergroups: u32, pbarriergroups: *const win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::D3D12_BARRIER_GROUP););
}

impl ID3D12VideoEncodeCommandList2_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn EncodeFrame(&self, pencoder: windows_core::Ref<'_, ID3D12VideoEncoder>, pheap: windows_core::Ref<'_, ID3D12VideoEncoderHeap>, pinputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_ENCODEFRAME_INPUT_ARGUMENTS, poutputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_ENCODEFRAME_OUTPUT_ARGUMENTS););
    impl_com_contract_default_method!(fn ResolveEncoderOutputMetadata(&self, pinputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_RESOLVE_METADATA_INPUT_ARGUMENTS, poutputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_RESOLVE_METADATA_OUTPUT_ARGUMENTS););
}

impl ID3D12VideoEncodeCommandList1_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn InitializeExtensionCommand(&self, pextensioncommand: windows_core::Ref<'_, ID3D12VideoExtensionCommand>, pinitializationparameters: *const core::ffi::c_void, initializationparameterssizeinbytes: usize););
    impl_com_contract_default_method!(fn ExecuteExtensionCommand(&self, pextensioncommand: windows_core::Ref<'_, ID3D12VideoExtensionCommand>, pexecutionparameters: *const core::ffi::c_void, executionparameterssizeinbytes: usize););
}

impl ID3D12VideoEncodeCommandList_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self, pallocator: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12CommandAllocator>) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn ClearState(&self););
    impl_com_contract_default_method!(fn ResourceBarrier(&self, numbarriers: u32, pbarriers: *const win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_BARRIER););
    impl_com_contract_default_method!(fn DiscardResource(&self, presource: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12Resource>, pregion: *const win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::D3D12_DISCARD_REGION););
    impl_com_contract_default_method!(fn BeginQuery(&self, pqueryheap: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12QueryHeap>, r#type: win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::D3D12_QUERY_TYPE, index: u32););
    impl_com_contract_default_method!(fn EndQuery(&self, pqueryheap: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12QueryHeap>, r#type: win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::D3D12_QUERY_TYPE, index: u32););
    impl_com_contract_default_method!(fn ResolveQueryData(&self, pqueryheap: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12QueryHeap>, r#type: win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::D3D12_QUERY_TYPE, startindex: u32, numqueries: u32, pdestinationbuffer: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12Resource>, aligneddestinationbufferoffset: u64););
    impl_com_contract_default_method!(fn SetPredication(&self, pbuffer: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12Resource>, alignedbufferoffset: u64, operation: win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::D3D12_PREDICATION_OP););
    impl_com_contract_default_method!(fn SetMarker(&self, metadata: u32, pdata: *const core::ffi::c_void, size: u32););
    impl_com_contract_default_method!(fn BeginEvent(&self, metadata: u32, pdata: *const core::ffi::c_void, size: u32););
    impl_com_contract_default_method!(fn EndEvent(&self););
    impl_com_contract_default_method!(fn EstimateMotion(&self, pmotionestimator: windows_core::Ref<'_, ID3D12VideoMotionEstimator>, poutputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_MOTION_ESTIMATOR_OUTPUT, pinputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_MOTION_ESTIMATOR_INPUT););
    impl_com_contract_default_method!(fn ResolveMotionVectorHeap(&self, poutputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_RESOLVE_VIDEO_MOTION_VECTOR_HEAP_OUTPUT, pinputarguments: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_RESOLVE_VIDEO_MOTION_VECTOR_HEAP_INPUT););
    impl_com_contract_default_method!(fn WriteBufferImmediate(&self, count: u32, pparams: *const win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::D3D12_WRITEBUFFERIMMEDIATE_PARAMETER, pmodes: *const win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::D3D12_WRITEBUFFERIMMEDIATE_MODE););
    impl_com_contract_default_method!(fn SetProtectedResourceSession(&self, pprotectedresourcesession: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::ID3D12ProtectedResourceSession>););
}

impl ID3D12CommandList_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn GetType(&self) -> win32_contract_bindings::Windows::Win32::Graphics::Direct3D12::D3D12_COMMAND_LIST_TYPE;);
}

impl ID3D12DeviceChild_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetDevice(&self, riid: *const windows_core::GUID, ppvdevice: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ID3D12Object_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetPrivateData(&self, guid: *const windows_core::GUID, pdatasize: *mut u32, pdata: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPrivateData(&self, guid: *const windows_core::GUID, datasize: u32, pdata: *const core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPrivateDataInterface(&self, guid: *const windows_core::GUID, pdata: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetName(&self, name: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl ID3D12VideoEncoderHeap1_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn GetPow2DownscaleFactor(&self) -> u32;);
}

impl ID3D12VideoEncoderHeap_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn GetNodeMask(&self) -> u32;);
    impl_com_contract_default_method!(fn GetEncoderHeapFlags(&self) -> win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_HEAP_FLAGS;);
    impl_com_contract_default_method!(fn GetCodec(&self) -> win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_CODEC;);
    impl_com_contract_result_method!(fn GetCodecProfile(&self, dstprofile: &win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_PROFILE_DESC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCodecLevel(&self, dstlevel: &win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_LEVEL_SETTING) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn GetResolutionListCount(&self) -> u32;);
    impl_com_contract_result_method!(fn GetResolutionList(&self, resolutionslistcount: u32, presolutionlist: *mut win32_contract_bindings::Windows::Win32::Media::MediaFoundation::D3D12_VIDEO_ENCODER_PICTURE_RESOLUTION_DESC) -> windows_core::Result<()>;);
}

impl ID3D12Pageable_Impl for HardContractMock_Impl {
}

impl IMFDXGICrossAdapterBuffer_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetResourceForDevice(&self, punkdevice: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSubresourceIndexForDevice(&self, punkdevice: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetUnknownForDevice(&self, punkdevice: windows_core::Ref<'_, windows_core::IUnknown>, guid: *const windows_core::GUID, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetUnknownForDevice(&self, punkdevice: windows_core::Ref<'_, windows_core::IUnknown>, guid: *const windows_core::GUID, punkdata: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl IMFDeviceTransform2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetTransformAttributes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Media::MediaFoundation::IMFAttributes>;);
}

impl IMFDeviceTransform_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn InitializeTransform(&self, pattributes: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Media::MediaFoundation::IMFAttributes>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInputAvailableType(&self, dwinputstreamid: u32, dwtypeindex: u32) -> windows_core::Result<IMFMediaType>;);
    impl_com_contract_result_method!(fn GetInputCurrentType(&self, dwinputstreamid: u32) -> windows_core::Result<IMFMediaType>;);
    impl_com_contract_result_method!(fn GetInputStreamAttributes(&self, dwinputstreamid: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Media::MediaFoundation::IMFAttributes>;);
    impl_com_contract_result_method!(fn GetOutputAvailableType(&self, dwoutputstreamid: u32, dwtypeindex: u32) -> windows_core::Result<IMFMediaType>;);
    impl_com_contract_result_method!(fn GetOutputCurrentType(&self, dwoutputstreamid: u32) -> windows_core::Result<IMFMediaType>;);
    impl_com_contract_result_method!(fn GetOutputStreamAttributes(&self, dwoutputstreamid: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Media::MediaFoundation::IMFAttributes>;);
    impl_com_contract_result_method!(fn GetStreamCount(&self, pcinputstreams: *mut u32, pcoutputstreams: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStreamIDs(&self, dwinputidarraysize: u32, pdwinputstreamids: *mut u32, dwoutputidarraysize: u32, pdwoutputstreamids: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessEvent(&self, dwinputstreamid: u32, pevent: windows_core::Ref<'_, IMFMediaEvent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessInput(&self, dwinputstreamid: u32, psample: windows_core::Ref<'_, IMFSample>, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessMessage(&self, emessage: win32_contract_bindings::Windows::Win32::Media::MediaFoundation::MFT_MESSAGE_TYPE, ulparam: usize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessOutput(&self, dwflags: u32, coutputbuffercount: u32, poutputsample: *mut win32_contract_bindings::Windows::Win32::Media::MediaFoundation::MFT_OUTPUT_DATA_BUFFER, pdwstatus: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetInputStreamState(&self, dwstreamid: u32, pmediatype: windows_core::Ref<'_, IMFMediaType>, value: win32_contract_bindings::Windows::Win32::Media::MediaFoundation::DeviceStreamState, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInputStreamState(&self, dwstreamid: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Media::MediaFoundation::DeviceStreamState>;);
    impl_com_contract_result_method!(fn SetOutputStreamState(&self, dwstreamid: u32, pmediatype: windows_core::Ref<'_, IMFMediaType>, value: win32_contract_bindings::Windows::Win32::Media::MediaFoundation::DeviceStreamState, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputStreamState(&self, dwstreamid: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Media::MediaFoundation::DeviceStreamState>;);
    impl_com_contract_result_method!(fn GetInputStreamPreferredState(&self, dwstreamid: u32, value: *mut win32_contract_bindings::Windows::Win32::Media::MediaFoundation::DeviceStreamState, ppmediatype: windows_core::OutRef<'_, IMFMediaType>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FlushInputStream(&self, dwstreamindex: u32, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FlushOutputStream(&self, dwstreamindex: u32, dwflags: u32) -> windows_core::Result<()>;);
}

impl IMFFaceDetectionTransform_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SetDetectionCallback(&self, callback: windows_core::Ref<'_, IMFFaceDetectionTransformCallback>, callbacktoken: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ClearDetectionCallback(&self, callbacktoken: *const core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IMFFaceDetectionTransformCallback_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn OnFaceDetectionResult(&self, countofbounds: u32, detectedfacebounds: *const win32_contract_bindings::Windows::Win32::Media::MediaFoundation::DetectedFaceBound););
}

impl IMFMediaEngineVideoRendererEffect_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SetEffect(&self, peffect: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ClearEffect(&self) -> windows_core::Result<()>;);
}

impl IDODownload_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Start(&self, ranges: *const win32_contract_bindings::Windows::Win32::Networking::DeliveryOptimization::DO_DOWNLOAD_RANGES_INFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Pause(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Abort(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Finalize(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStatus(&self, status: *mut win32_contract_bindings::Windows::Win32::Networking::DeliveryOptimization::DO_DOWNLOAD_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, propid: win32_contract_bindings::Windows::Win32::Networking::DeliveryOptimization::DODownloadProperty) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetProperty(&self, propid: win32_contract_bindings::Windows::Win32::Networking::DeliveryOptimization::DODownloadProperty, propval: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl IDODownloadStatusCallback_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn OnStatusChange(&self, download: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Networking::DeliveryOptimization::IDODownload>, status: *const win32_contract_bindings::Windows::Win32::Networking::DeliveryOptimization::DO_DOWNLOAD_STATUS) -> windows_core::Result<()>;);
}

impl IDOManager_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateDownload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Networking::DeliveryOptimization::IDODownload>;);
    impl_com_contract_result_method!(fn EnumDownloads(&self, category: *const win32_contract_bindings::Windows::Win32::Networking::DeliveryOptimization::DO_DOWNLOAD_ENUM_CATEGORY) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IEnumUnknown>;);
}

impl IProofOfPossessionCookieInfoManager3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetCookieInfoForUriWithOptions(&self, uri: &windows_core::PCWSTR, options: u32, cookieinfocount: *mut u32, cookieinfo: *mut *mut win32_contract_bindings::Windows::Win32::Networking::WinInet::ProofOfPossessionCookieInfo) -> windows_core::Result<()>;);
}

impl IProofOfPossessionCookieInfoManager4_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetCookieInfoForUriWithUserAgentId(&self, uri: &windows_core::PCWSTR, uaclientid: &windows_core::PCWSTR, cookieinfocount: *mut u32, cookieinfo: *mut *mut win32_contract_bindings::Windows::Win32::Networking::WinInet::ProofOfPossessionCookieInfo) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCookieInfoWithUriAndUserAgentIdForAccount(&self, webaccount: windows_core::Ref<'_, windows_core::IInspectable>, uri: &windows_core::PCWSTR, uaclientid: &windows_core::PCWSTR, cookieinfocount: *mut u32, cookieinfo: *mut *mut win32_contract_bindings::Windows::Win32::Networking::WinInet::ProofOfPossessionCookieInfo) -> windows_core::Result<()>;);
}

impl IContentPrefetcherTaskTrigger_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn TriggerContentPrefetcherTask(&self, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsRegisteredForContentPrefetch(&self, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<u8>;);
}

impl ICcgDomainAuthCredentials_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetPasswordCredentials(&self, plugininput: &windows_core::PCWSTR, domainname: *mut windows_core::PWSTR, username: *mut windows_core::PWSTR, password: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
}

impl EXPERIMENTAL_IPluginAuthenticator_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn EXPERIMENTAL_PluginMakeCredential(&self, request: *const win32_contract_bindings::Windows::Win32::Security::Authentication::WebAuthn::EXPERIMENTAL_WEBAUTHN_PLUGIN_OPERATION_REQUEST) -> windows_core::Result<*mut win32_contract_bindings::Windows::Win32::Security::Authentication::WebAuthn::EXPERIMENTAL_WEBAUTHN_PLUGIN_OPERATION_RESPONSE>;);
    impl_com_contract_result_method!(fn EXPERIMENTAL_PluginGetAssertion(&self, request: *const win32_contract_bindings::Windows::Win32::Security::Authentication::WebAuthn::EXPERIMENTAL_WEBAUTHN_PLUGIN_OPERATION_REQUEST) -> windows_core::Result<*mut win32_contract_bindings::Windows::Win32::Security::Authentication::WebAuthn::EXPERIMENTAL_WEBAUTHN_PLUGIN_OPERATION_RESPONSE>;);
    impl_com_contract_result_method!(fn EXPERIMENTAL_PluginCancelOperation(&self, request: *const win32_contract_bindings::Windows::Win32::Security::Authentication::WebAuthn::EXPERIMENTAL_WEBAUTHN_PLUGIN_CANCEL_OPERATION_REQUEST) -> windows_core::Result<()>;);
}

impl IPluginAuthenticator_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn MakeCredential(&self, request: *const win32_contract_bindings::Windows::Win32::Security::Authentication::WebAuthn::WEBAUTHN_PLUGIN_OPERATION_REQUEST) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Security::Authentication::WebAuthn::WEBAUTHN_PLUGIN_OPERATION_RESPONSE>;);
    impl_com_contract_result_method!(fn GetAssertion(&self, request: *const win32_contract_bindings::Windows::Win32::Security::Authentication::WebAuthn::WEBAUTHN_PLUGIN_OPERATION_REQUEST) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Security::Authentication::WebAuthn::WEBAUTHN_PLUGIN_OPERATION_RESPONSE>;);
    impl_com_contract_result_method!(fn CancelOperation(&self, request: *const win32_contract_bindings::Windows::Win32::Security::Authentication::WebAuthn::WEBAUTHN_PLUGIN_CANCEL_OPERATION_REQUEST) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLockStatus(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Security::Authentication::WebAuthn::PLUGIN_LOCK_STATUS>;);
}

impl IEffectivePermission_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetEffectivePermission(&self, pguidobjecttype: *const windows_core::GUID, pusersid: win32_contract_bindings::Windows::Win32::Security::PSID, pszservername: &windows_core::PCWSTR, psd: win32_contract_bindings::Windows::Win32::Security::PSECURITY_DESCRIPTOR, ppobjecttypelist: *mut *mut win32_contract_bindings::Windows::Win32::Security::OBJECT_TYPE_LIST, pcobjecttypelistlength: *mut u32, ppgrantedaccesslist: *mut *mut u32, pcgrantedaccesslistlength: *mut u32) -> windows_core::Result<()>;);
}

impl IEffectivePermission2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn ComputeEffectivePermissionWithSecondarySecurity(&self, psid: win32_contract_bindings::Windows::Win32::Security::PSID, pdevicesid: win32_contract_bindings::Windows::Win32::Security::PSID, pszservername: &windows_core::PCWSTR, psecurityobjects: *mut win32_contract_bindings::Windows::Win32::Security::Authorization::UI::SECURITY_OBJECT, dwsecurityobjectcount: u32, pusergroups: *const win32_contract_bindings::Windows::Win32::Security::TOKEN_GROUPS, pauthzusergroupsoperations: *const win32_contract_bindings::Windows::Win32::Security::Authorization::AUTHZ_SID_OPERATION, pdevicegroups: *const win32_contract_bindings::Windows::Win32::Security::TOKEN_GROUPS, pauthzdevicegroupsoperations: *const win32_contract_bindings::Windows::Win32::Security::Authorization::AUTHZ_SID_OPERATION, pauthzuserclaims: *const win32_contract_bindings::Windows::Win32::Security::Authorization::AUTHZ_SECURITY_ATTRIBUTES_INFORMATION, pauthzuserclaimsoperations: *const win32_contract_bindings::Windows::Win32::Security::Authorization::AUTHZ_SECURITY_ATTRIBUTE_OPERATION, pauthzdeviceclaims: *const win32_contract_bindings::Windows::Win32::Security::Authorization::AUTHZ_SECURITY_ATTRIBUTES_INFORMATION, pauthzdeviceclaimsoperations: *const win32_contract_bindings::Windows::Win32::Security::Authorization::AUTHZ_SECURITY_ATTRIBUTE_OPERATION, peffpermresultlists: *mut win32_contract_bindings::Windows::Win32::Security::Authorization::UI::EFFPERM_RESULT_LIST) -> windows_core::Result<()>;);
}

impl ISecurityInformation_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetObjectInformation(&self, pobjectinfo: *mut win32_contract_bindings::Windows::Win32::Security::Authorization::UI::SI_OBJECT_INFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSecurity(&self, requestedinformation: win32_contract_bindings::Windows::Win32::Security::OBJECT_SECURITY_INFORMATION, ppsecuritydescriptor: *mut win32_contract_bindings::Windows::Win32::Security::PSECURITY_DESCRIPTOR, fdefault: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSecurity(&self, securityinformation: win32_contract_bindings::Windows::Win32::Security::OBJECT_SECURITY_INFORMATION, psecuritydescriptor: win32_contract_bindings::Windows::Win32::Security::PSECURITY_DESCRIPTOR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAccessRights(&self, pguidobjecttype: *const windows_core::GUID, dwflags: win32_contract_bindings::Windows::Win32::Security::Authorization::UI::SECURITY_INFO_PAGE_FLAGS, ppaccess: *mut *mut win32_contract_bindings::Windows::Win32::Security::Authorization::UI::SI_ACCESS, pcaccesses: *mut u32, pidefaultaccess: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MapGeneric(&self, pguidobjecttype: *const windows_core::GUID, paceflags: *mut u8, pmask: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInheritTypes(&self, ppinherittypes: *mut *mut win32_contract_bindings::Windows::Win32::Security::Authorization::UI::SI_INHERIT_TYPE, pcinherittypes: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PropertySheetPageCallback(&self, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, umsg: win32_contract_bindings::Windows::Win32::UI::Controls::PSPCB_MESSAGE, upage: win32_contract_bindings::Windows::Win32::Security::Authorization::UI::SI_PAGE_TYPE) -> windows_core::Result<()>;);
}

impl ISecurityInformation2_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn IsDaclCanonical(&self, pdacl: *const win32_contract_bindings::Windows::Win32::Security::ACL) -> windows_core::BOOL;);
    impl_com_contract_result_method!(fn LookupSids(&self, csids: u32, rgpsids: *const win32_contract_bindings::Windows::Win32::Security::PSID) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDataObject>;);
}

impl ISecurityInformation3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetFullResourceName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn OpenElevatedEditor(&self, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, upage: win32_contract_bindings::Windows::Win32::Security::Authorization::UI::SI_PAGE_TYPE) -> windows_core::Result<()>;);
}

impl ISecurityInformation4_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetSecondarySecurity(&self, psecurityobjects: *mut *mut win32_contract_bindings::Windows::Win32::Security::Authorization::UI::SECURITY_OBJECT, psecurityobjectcount: *mut u32) -> windows_core::Result<()>;);
}

impl ISecurityObjectTypeInfo_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetInheritSource(&self, si: u32, pacl: *mut win32_contract_bindings::Windows::Win32::Security::ACL, ppinheritarray: *mut *mut win32_contract_bindings::Windows::Win32::Security::Authorization::INHERITED_FROMA) -> windows_core::Result<()>;);
}

impl ISceSvcAttachmentData_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetData(&self, scesvchandle: *mut core::ffi::c_void, scetype: win32_contract_bindings::Windows::Win32::Security::ConfigurationSnapin::SCESVC_INFO_TYPE, ppvdata: *mut *mut core::ffi::c_void, psceenumhandle: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Initialize(&self, lpservicename: *mut i8, lptemplatename: *mut i8, lpscesvcpersistinfo: windows_core::Ref<'_, ISceSvcAttachmentPersistInfo>, pscesvchandle: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FreeBuffer(&self, pvdata: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CloseHandle(&self, scesvchandle: *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl ISceSvcAttachmentPersistInfo_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Save(&self, lptemplatename: *mut i8, scesvchandle: *mut *mut core::ffi::c_void, ppvdata: *mut *mut core::ffi::c_void, pboverwriteall: *mut windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn IsDirty(&self, lptemplatename: *mut i8) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn FreeBuffer(&self, pvdata: *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IIsolatedAppLauncher_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Launch(&self, appusermodelid: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR, telemetryparameters: *const win32_contract_bindings::Windows::Win32::Security::Isolation::IsolatedAppLauncherTelemetryParameters) -> windows_core::Result<()>;);
}

impl IIsolatedProcessLauncher_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn LaunchProcess(&self, process: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR, workingdirectory: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShareDirectory(&self, hostpath: &windows_core::PCWSTR, containerpath: &windows_core::PCWSTR, readonly: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetContainerGuid(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn AllowSetForegroundAccess(&self, pid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsContainerRunning(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IIsolatedProcessLauncher2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn LaunchProcess2(&self, process: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR, workingdirectory: &windows_core::PCWSTR, correlationguid: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl ITpmVirtualSmartCardManager_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateVirtualSmartCard(&self, pszfriendlyname: &windows_core::PCWSTR, badminalgid: u8, pbadminkey: *const u8, cbadminkey: u32, pbadminkcv: *const u8, cbadminkcv: u32, pbpuk: *const u8, cbpuk: u32, pbpin: *const u8, cbpin: u32, fgenerate: windows_core::BOOL, pstatuscallback: windows_core::Ref<'_, ITpmVirtualSmartCardManagerStatusCallback>, ppszinstanceid: *mut windows_core::PWSTR, pfneedreboot: *mut windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DestroyVirtualSmartCard(&self, pszinstanceid: &windows_core::PCWSTR, pstatuscallback: windows_core::Ref<'_, ITpmVirtualSmartCardManagerStatusCallback>) -> windows_core::Result<windows_core::BOOL>;);
}

impl ITpmVirtualSmartCardManager2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateVirtualSmartCardWithPinPolicy(&self, pszfriendlyname: &windows_core::PCWSTR, badminalgid: u8, pbadminkey: *const u8, cbadminkey: u32, pbadminkcv: *const u8, cbadminkcv: u32, pbpuk: *const u8, cbpuk: u32, pbpin: *const u8, cbpin: u32, pbpinpolicy: *const u8, cbpinpolicy: u32, fgenerate: windows_core::BOOL, pstatuscallback: windows_core::Ref<'_, ITpmVirtualSmartCardManagerStatusCallback>, ppszinstanceid: *mut windows_core::PWSTR, pfneedreboot: *mut windows_core::BOOL) -> windows_core::Result<()>;);
}

impl ITpmVirtualSmartCardManager3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateVirtualSmartCardWithAttestation(&self, pszfriendlyname: &windows_core::PCWSTR, badminalgid: u8, pbadminkey: *const u8, cbadminkey: u32, pbadminkcv: *const u8, cbadminkcv: u32, pbpuk: *const u8, cbpuk: u32, pbpin: *const u8, cbpin: u32, pbpinpolicy: *const u8, cbpinpolicy: u32, attestationtype: win32_contract_bindings::Windows::Win32::Security::Tpm::TPMVSC_ATTESTATION_TYPE, fgenerate: windows_core::BOOL, pstatuscallback: windows_core::Ref<'_, ITpmVirtualSmartCardManagerStatusCallback>) -> windows_core::Result<windows_core::PWSTR>;);
}

impl ITpmVirtualSmartCardManagerStatusCallback_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn ReportProgress(&self, status: win32_contract_bindings::Windows::Win32::Security::Tpm::TPMVSCMGR_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReportError(&self, error: win32_contract_bindings::Windows::Win32::Security::Tpm::TPMVSCMGR_ERROR) -> windows_core::Result<()>;);
}

impl IFilter_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn Init(&self, grfflags: u32, cattributes: u32, aattributes: *const win32_contract_bindings::Windows::Win32::Storage::IndexServer::FULLPROPSPEC, pflags: *mut u32) -> i32;);
    impl_com_contract_default_method!(fn GetChunk(&self, pstat: *mut win32_contract_bindings::Windows::Win32::Storage::IndexServer::STAT_CHUNK) -> i32;);
    impl_com_contract_default_method!(fn GetText(&self, pcwcbuffer: *mut u32, awcbuffer: windows_core::PWSTR) -> i32;);
    impl_com_contract_default_method!(fn GetValue(&self, pppropvalue: *mut *mut win32_contract_bindings::Windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> i32;);
    impl_com_contract_default_method!(fn BindRegion(&self, origpos: &win32_contract_bindings::Windows::Win32::Storage::IndexServer::FILTERREGION, riid: *const windows_core::GUID, ppunk: *mut *mut core::ffi::c_void) -> i32;);
}

impl IPhraseSink_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn PutSmallPhrase(&self, pwcnoun: &windows_core::PCWSTR, cwcnoun: u32, pwcmodifier: &windows_core::PCWSTR, cwcmodifier: u32, ulattachmenttype: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PutPhrase(&self, pwcphrase: &windows_core::PCWSTR, cwcphrase: u32) -> windows_core::Result<()>;);
}

impl IPixelFilter_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetImageInfo(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::IndexServer::IMAGE_INFO>;);
    impl_com_contract_result_method!(fn GetPixelsForImage(&self, scalingfactor: f32, sourcerect: *const win32_contract_bindings::Windows::Win32::Foundation::RECT, pixelbuffersize: u32, pixelbuffer: *mut u8) -> windows_core::Result<()>;);
}

impl IAppxBlockMapFile2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetBlockSize(&self) -> windows_core::Result<u64>;);
}

impl IAppxBlockMapFile_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetBlocks(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Packaging::Appx::IAppxBlockMapBlocksEnumerator>;);
    impl_com_contract_result_method!(fn GetLocalFileHeaderSize(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetUncompressedSize(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn ValidateFileHash(&self, filestream: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IStream>) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxBundleFactory3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateBundleReaderFromSourceUri(&self, uri: &windows_core::PCWSTR, expecteddigest: &windows_core::PCWSTR) -> windows_core::Result<IAppxBundleReader>;);
}

impl IAppxBundleReader2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetPayloadPackageReader(&self, filename: &windows_core::PCWSTR) -> windows_core::Result<IAppxPackageReader>;);
}

impl IAppxFactory4_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreatePackageReaderFromSourceUri(&self, uri: &windows_core::PCWSTR, expecteddigest: &windows_core::PCWSTR) -> windows_core::Result<IAppxPackageReader>;);
}

impl IAppxFile2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetBlockSize(&self) -> windows_core::Result<u64>;);
}

impl IAppxFile_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetCompressionOption(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Packaging::Appx::APPX_COMPRESSION_OPTION>;);
    impl_com_contract_result_method!(fn GetContentType(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetSize(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetStream(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IStream>;);
}

impl IVssBackupComponents_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetWriterComponentsCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetWriterComponents(&self, iwriter: u32) -> windows_core::Result<IVssWriterComponentsExt>;);
    impl_com_contract_result_method!(fn InitializeForBackup(&self, bstrxml: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetBackupState(&self, bselectcomponents: u8, bbackupbootablesystemstate: u8, backuptype: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_BACKUP_TYPE, bpartialfilesupport: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InitializeForRestore(&self, bstrxml: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetRestoreState(&self, restoretype: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_RESTORE_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GatherWriterMetadata(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
    impl_com_contract_result_method!(fn GetWriterMetadataCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetWriterMetadata(&self, iwriter: u32, pidinstance: *mut windows_core::GUID, ppmetadata: windows_core::OutRef<'_, IVssExamineWriterMetadata>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FreeWriterMetadata(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddComponent(&self, instanceid: &windows_core::GUID, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PrepareForBackup(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
    impl_com_contract_result_method!(fn AbortBackup(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GatherWriterStatus(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
    impl_com_contract_result_method!(fn GetWriterStatusCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn FreeWriterStatus(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetWriterStatus(&self, iwriter: u32, pidinstance: *mut windows_core::GUID, pidwriter: *mut windows_core::GUID, pbstrwriter: *mut windows_core::BSTR, pnstatus: *mut win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_WRITER_STATE, phresultfailure: *mut windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetBackupSucceeded(&self, instanceid: &windows_core::GUID, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, bsucceded: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetBackupOptions(&self, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, wszbackupoptions: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSelectedForRestore(&self, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, bselectedforrestore: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetRestoreOptions(&self, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, wszrestoreoptions: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetAdditionalRestores(&self, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, badditionalrestores: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPreviousBackupStamp(&self, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, wszpreviousbackupstamp: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveAsXML(&self, pbstrxml: *const windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BackupComplete(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
    impl_com_contract_result_method!(fn AddAlternativeLocationMapping(&self, writerid: &windows_core::GUID, componenttype: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, wszpath: &windows_core::PCWSTR, wszfilespec: &windows_core::PCWSTR, brecursive: u8, wszdestination: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddRestoreSubcomponent(&self, writerid: &windows_core::GUID, componenttype: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, wszsubcomponentlogicalpath: &windows_core::PCWSTR, wszsubcomponentname: &windows_core::PCWSTR, brepair: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetFileRestoreStatus(&self, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, status: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_FILE_RESTORE_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddNewTarget(&self, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, wszpath: &windows_core::PCWSTR, wszfilename: &windows_core::PCWSTR, brecursive: u8, wszalternatepath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetRangesFilePath(&self, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, ipartialfile: u32, wszrangesfile: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PreRestore(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
    impl_com_contract_result_method!(fn PostRestore(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
    impl_com_contract_result_method!(fn SetContext(&self, lcontext: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartSnapshotSet(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn AddToSnapshotSet(&self, pwszvolumename: *const u16, providerid: &windows_core::GUID) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn DoSnapshotSet(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
    impl_com_contract_result_method!(fn DeleteSnapshots(&self, sourceobjectid: &windows_core::GUID, esourceobjecttype: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_OBJECT_TYPE, bforcedelete: windows_core::BOOL, pldeletedsnapshots: *const i32, pnondeletedsnapshotid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ImportSnapshots(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
    impl_com_contract_result_method!(fn BreakSnapshotSet(&self, snapshotsetid: &windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSnapshotProperties(&self, snapshotid: &windows_core::GUID, pprop: *mut win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_SNAPSHOT_PROP) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Query(&self, queriedobjectid: &windows_core::GUID, equeriedobjecttype: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_OBJECT_TYPE, ereturnedobjectstype: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_OBJECT_TYPE, ppenum: *const Option<IVssEnumObject>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsVolumeSupported(&self, providerid: &windows_core::GUID, pwszvolumename: *const u16, pbsupportedbythisprovider: *const windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisableWriterClasses(&self, rgwriterclassid: *const windows_core::GUID, cclassid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnableWriterClasses(&self, rgwriterclassid: *const windows_core::GUID, cclassid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisableWriterInstances(&self, rgwriterinstanceid: *const windows_core::GUID, cinstanceid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ExposeSnapshot(&self, snapshotid: &windows_core::GUID, wszpathfromroot: *const u16, lattributes: i32, wszexpose: *const u16) -> windows_core::Result<*mut u16>;);
    impl_com_contract_result_method!(fn RevertToSnapshot(&self, snapshotid: &windows_core::GUID, bforcedismount: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryRevertStatus(&self, pwszvolume: *const u16) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
}

impl IVssBackupComponentsEx_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetWriterMetadataEx(&self, iwriter: u32, pidinstance: *mut windows_core::GUID, ppmetadata: windows_core::OutRef<'_, IVssExamineWriterMetadataEx>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSelectedForRestoreEx(&self, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, bselectedforrestore: u8, instanceid: &windows_core::GUID) -> windows_core::Result<()>;);
}

impl IVssBackupComponentsEx2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn UnexposeSnapshot(&self, snapshotid: &windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetAuthoritativeRestore(&self, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, bauth: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetRollForward(&self, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, rolltype: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_ROLLFORWARD_TYPE, wszrollforwardpoint: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetRestoreName(&self, writerid: &windows_core::GUID, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, wszrestorename: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BreakSnapshotSetEx(&self, snapshotsetid: &windows_core::GUID, dwbreakflags: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
    impl_com_contract_result_method!(fn PreFastRecovery(&self, snapshotsetid: &windows_core::GUID, dwprefastrecoveryflags: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
    impl_com_contract_result_method!(fn FastRecovery(&self, snapshotsetid: &windows_core::GUID, dwfastrecoveryflags: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
}

impl IVssBackupComponentsEx3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetWriterStatusEx(&self, iwriter: u32, pidinstance: *mut windows_core::GUID, pidwriter: *mut windows_core::GUID, pbstrwriter: *mut windows_core::BSTR, pnstatus: *mut win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_WRITER_STATE, phrfailurewriter: *mut windows_core::HRESULT, phrapplication: *mut windows_core::HRESULT, pbstrapplicationmessage: *mut windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddSnapshotToRecoverySet(&self, snapshotid: &windows_core::GUID, dwflags: u32, pwszdestinationvolume: *const u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RecoverSet(&self, dwflags: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssAsync>;);
    impl_com_contract_result_method!(fn GetSessionId(&self) -> windows_core::Result<windows_core::GUID>;);
}

impl IVssBackupComponentsEx4_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetRootAndLogicalPrefixPaths(&self, pwszfilepath: *const u16, ppwszrootpath: *mut *mut u16, ppwszlogicalprefix: *mut *mut u16, bnormalizefqdnforrootpath: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IVssExamineWriterMetadata_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetIdentity(&self, pidinstance: *mut windows_core::GUID, pidwriter: *mut windows_core::GUID, pbstrwritername: *mut windows_core::BSTR, pusage: *mut win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_USAGE_TYPE, psource: *mut win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_SOURCE_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFileCounts(&self, pcincludefiles: *mut u32, pcexcludefiles: *mut u32, pccomponents: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIncludeFile(&self, ifile: u32) -> windows_core::Result<IVssWMFiledesc>;);
    impl_com_contract_result_method!(fn GetExcludeFile(&self, ifile: u32) -> windows_core::Result<IVssWMFiledesc>;);
    impl_com_contract_result_method!(fn GetComponent(&self, icomponent: u32) -> windows_core::Result<IVssWMComponent>;);
    impl_com_contract_result_method!(fn GetRestoreMethod(&self, pmethod: *mut win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_RESTOREMETHOD_ENUM, pbstrservice: *mut windows_core::BSTR, pbstruserprocedure: *mut windows_core::BSTR, pwriterrestore: *mut win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_WRITERRESTORE_ENUM, pbrebootrequired: *mut bool, pcmappings: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAlternateLocationMapping(&self, imapping: u32) -> windows_core::Result<IVssWMFiledesc>;);
    impl_com_contract_result_method!(fn GetBackupSchema(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetDocument(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Data::Xml::MsXml::IXMLDOMDocument>;);
    impl_com_contract_result_method!(fn SaveAsXML(&self, pbstrxml: *const windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LoadFromXML(&self, bstrxml: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IVssExamineWriterMetadataEx_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetIdentityEx(&self, pidinstance: *mut windows_core::GUID, pidwriter: *mut windows_core::GUID, pbstrwritername: *mut windows_core::BSTR, pbstrinstancename: *mut windows_core::BSTR, pusage: *mut win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_USAGE_TYPE, psource: *mut win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_SOURCE_TYPE) -> windows_core::Result<()>;);
}

impl IVssExamineWriterMetadataEx2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetVersion(&self, pdwmajorversion: *mut u32, pdwminorversion: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetExcludeFromSnapshotCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetExcludeFromSnapshotFile(&self, ifile: u32) -> windows_core::Result<IVssWMFiledesc>;);
}

impl IVssWMComponent_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetComponentInfo(&self) -> windows_core::Result<*mut win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENTINFO>;);
    impl_com_contract_result_method!(fn FreeComponentInfo(&self, pinfo: *const win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENTINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFile(&self, ifile: u32) -> windows_core::Result<IVssWMFiledesc>;);
    impl_com_contract_result_method!(fn GetDatabaseFile(&self, idbfile: u32) -> windows_core::Result<IVssWMFiledesc>;);
    impl_com_contract_result_method!(fn GetDatabaseLogFile(&self, idblogfile: u32) -> windows_core::Result<IVssWMFiledesc>;);
    impl_com_contract_result_method!(fn GetDependency(&self, idependency: u32) -> windows_core::Result<IVssWMDependency>;);
}

impl IPackagedComSyntaxSupport_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetSupportedVersion(&self) -> windows_core::Result<u32>;);
}

impl IMarshal_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetUnmarshalClass(&self, riid: *const windows_core::GUID, pv: *const core::ffi::c_void, dwdestcontext: u32, pvdestcontext: *const core::ffi::c_void, mshlflags: u32) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetMarshalSizeMax(&self, riid: *const windows_core::GUID, pv: *const core::ffi::c_void, dwdestcontext: u32, pvdestcontext: *const core::ffi::c_void, mshlflags: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn MarshalInterface(&self, pstm: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IStream>, riid: *const windows_core::GUID, pv: *const core::ffi::c_void, dwdestcontext: u32, pvdestcontext: *const core::ffi::c_void, mshlflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnmarshalInterface(&self, pstm: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IStream>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReleaseMarshalData(&self, pstm: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisconnectObject(&self, dwreserved: u32) -> windows_core::Result<()>;);
}

impl IMarshalingStream_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetMarshalingContextAttribute(&self, attribute: win32_contract_bindings::Windows::Win32::System::Com::CO_MARSHALING_CONTEXT_ATTRIBUTES) -> windows_core::Result<usize>;);
}

impl IStream_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Seek(&self, dlibmove: i64, dworigin: win32_contract_bindings::Windows::Win32::System::Com::STREAM_SEEK, plibnewposition: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSize(&self, libnewsize: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CopyTo(&self, pstm: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IStream>, cb: u64, pcbread: *mut u64, pcbwritten: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Commit(&self, grfcommitflags: &win32_contract_bindings::Windows::Win32::System::Com::STGC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Revert(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LockRegion(&self, liboffset: u64, cb: u64, dwlocktype: &win32_contract_bindings::Windows::Win32::System::Com::LOCKTYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnlockRegion(&self, liboffset: u64, cb: u64, dwlocktype: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Stat(&self, pstatstg: *mut win32_contract_bindings::Windows::Win32::System::Com::STATSTG, grfstatflag: &win32_contract_bindings::Windows::Win32::System::Com::STATFLAG) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IStream>;);
}

impl ISequentialStream_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn Read(&self, pv: *mut core::ffi::c_void, cb: u32, pcbread: *mut u32) -> windows_core::HRESULT;);
    impl_com_contract_default_method!(fn Write(&self, pv: *const core::ffi::c_void, cb: u32, pcbwritten: *mut u32) -> windows_core::HRESULT;);
}

impl IDummyHICONIncluder_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Dummy(&self, h1: win32_contract_bindings::Windows::Win32::UI::WindowsAndMessaging::HICON, h2: win32_contract_bindings::Windows::Win32::Graphics::Gdi::HDC) -> windows_core::Result<()>;);
}

impl IThumbnailExtractor_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn ExtractThumbnail(&self, pstg: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::StructuredStorage::IStorage>, ullength: u32, ulheight: u32, puloutputlength: *mut u32, puloutputheight: *mut u32, phoutputbitmap: *mut win32_contract_bindings::Windows::Win32::Graphics::Gdi::HBITMAP) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnFileUpdated(&self, pstg: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::StructuredStorage::IStorage>) -> windows_core::Result<()>;);
}

impl IActionEnumerator_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNext(&self, keyname: *mut windows_core::BSTR, actionname: *mut windows_core::BSTR, actiondescription: *mut windows_core::BSTR, actionisdefault: *mut bool, actionmethod: windows_core::OutRef<'_, IModelObject>, metadta: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()>;);
}

impl IActionQueryConcept_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn EnumerateActions(&self, contextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IActionEnumerator>;);
}

impl IActionableConcept_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn EnumerateActions(&self, contextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IActionEnumerator>;);
}

impl IConstructableConcept_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateInstance(&self, argcount: u64, pparguments: *const Option<IModelObject>) -> windows_core::Result<IModelObject>;);
}

impl IDataModelManager3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn AcquireFilteredSubNamespace(&self, modelname: &windows_core::PCWSTR, subnamespacemodelname: &windows_core::PCWSTR, accessname: &windows_core::PCWSTR, metadata: windows_core::Ref<'_, IKeyStore>, filter: windows_core::Ref<'_, IModelMethod>, namespacemodelobject: windows_core::OutRef<'_, IModelObject>, token: windows_core::OutRef<'_, IFilteredNamespacePropertyToken>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumerateNamedModels(&self) -> windows_core::Result<INamedModelsEnumerator>;);
}

impl IDataModelManager2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn AcquireSubNamespace(&self, modelname: &windows_core::PCWSTR, subnamespacemodelname: &windows_core::PCWSTR, accessname: &windows_core::PCWSTR, metadata: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<IModelObject>;);
    impl_com_contract_result_method!(fn CreateTypedIntrinsicObjectEx(&self, context: windows_core::Ref<'_, IDebugHostContext>, intrinsicdata: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, r#type: windows_core::Ref<'_, IDebugHostType>) -> windows_core::Result<IModelObject>;);
}

impl IDataModelManager_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateNoValue(&self) -> windows_core::Result<IModelObject>;);
    impl_com_contract_result_method!(fn CreateErrorObject(&self, hrerror: windows_core::HRESULT, pwszmessage: &windows_core::PCWSTR) -> windows_core::Result<IModelObject>;);
    impl_com_contract_result_method!(fn CreateTypedObject(&self, context: windows_core::Ref<'_, IDebugHostContext>, objectlocation: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, objecttype: windows_core::Ref<'_, IDebugHostType>) -> windows_core::Result<IModelObject>;);
    impl_com_contract_result_method!(fn CreateTypedObjectReference(&self, context: windows_core::Ref<'_, IDebugHostContext>, objectlocation: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, objecttype: windows_core::Ref<'_, IDebugHostType>) -> windows_core::Result<IModelObject>;);
    impl_com_contract_result_method!(fn CreateSyntheticObject(&self, context: windows_core::Ref<'_, IDebugHostContext>) -> windows_core::Result<IModelObject>;);
    impl_com_contract_result_method!(fn CreateDataModelObject(&self, datamodel: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDataModelConcept>) -> windows_core::Result<IModelObject>;);
    impl_com_contract_result_method!(fn CreateIntrinsicObject(&self, objectkind: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::ModelObjectKind, intrinsicdata: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IModelObject>;);
    impl_com_contract_result_method!(fn CreateTypedIntrinsicObject(&self, intrinsicdata: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, r#type: windows_core::Ref<'_, IDebugHostType>) -> windows_core::Result<IModelObject>;);
    impl_com_contract_result_method!(fn GetModelForTypeSignature(&self, typesignature: windows_core::Ref<'_, IDebugHostTypeSignature>) -> windows_core::Result<IModelObject>;);
    impl_com_contract_result_method!(fn GetModelForType(&self, r#type: windows_core::Ref<'_, IDebugHostType>, datamodel: windows_core::OutRef<'_, IModelObject>, typesignature: windows_core::OutRef<'_, IDebugHostTypeSignature>, wildcardmatches: windows_core::OutRef<'_, IDebugHostSymbolEnumerator>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterModelForTypeSignature(&self, typesignature: windows_core::Ref<'_, IDebugHostTypeSignature>, datamodel: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterModelForTypeSignature(&self, datamodel: windows_core::Ref<'_, IModelObject>, typesignature: windows_core::Ref<'_, IDebugHostTypeSignature>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterExtensionForTypeSignature(&self, typesignature: windows_core::Ref<'_, IDebugHostTypeSignature>, datamodel: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterExtensionForTypeSignature(&self, datamodel: windows_core::Ref<'_, IModelObject>, typesignature: windows_core::Ref<'_, IDebugHostTypeSignature>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateMetadataStore(&self, parentstore: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<IKeyStore>;);
    impl_com_contract_result_method!(fn GetRootNamespace(&self) -> windows_core::Result<IModelObject>;);
    impl_com_contract_result_method!(fn RegisterNamedModel(&self, modelname: &windows_core::PCWSTR, modeobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterNamedModel(&self, modelname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AcquireNamedModel(&self, modelname: &windows_core::PCWSTR) -> windows_core::Result<IModelObject>;);
}

impl IDataModelManager4_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateSyntheticObjectFromKeyStore(&self, context: windows_core::Ref<'_, IDebugHostContext>, parentstore: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<IModelObject>;);
}

impl IDataModelScript2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetScriptFullFilePathName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetScriptFullFilePathName(&self, scriptfullpathname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IDataModelScript_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Rename(&self, scriptname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Populate(&self, contentstream: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Execute(&self, client: windows_core::Ref<'_, IDataModelScriptClient>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unlink(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsInvocable(&self) -> windows_core::Result<bool>;);
    impl_com_contract_result_method!(fn InvokeMain(&self, client: windows_core::Ref<'_, IDataModelScriptClient>) -> windows_core::Result<()>;);
}

impl IDebugClient9_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn AttachKernel(&self, flags: u32, connectoptions: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetKernelConnectionOptions(&self, buffer: windows_core::PSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetKernelConnectionOptions(&self, options: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartProcessServer(&self, flags: u32, options: &windows_core::PCSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConnectProcessServer(&self, remoteoptions: &windows_core::PCSTR) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn DisconnectProcessServer(&self, server: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRunningProcessSystemIds(&self, server: u64, ids: *mut u32, count: u32, actualcount: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRunningProcessSystemIdByExecutableName(&self, server: u64, exename: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetRunningProcessDescription(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AttachProcess(&self, server: u64, processid: u32, attachflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateProcessA(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateProcessAndAttach(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProcessOptions(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn AddProcessOptions(&self, options: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveProcessOptions(&self, options: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProcessOptions(&self, options: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OpenDumpFile(&self, dumpfile: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteDumpFile(&self, dumpfile: &windows_core::PCSTR, qualifier: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConnectSession(&self, flags: u32, historylimit: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartServer(&self, options: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OutputServers(&self, outputcontrol: u32, machine: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TerminateProcesses(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DetachProcesses(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndSession(&self, flags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetExitCode(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn DispatchCallbacks(&self, timeout: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ExitDispatch(&self, client: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugClient>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateClient(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugClient>;);
    impl_com_contract_result_method!(fn GetInputCallbacks(&self) -> windows_core::Result<IDebugInputCallbacks>;);
    impl_com_contract_result_method!(fn SetInputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugInputCallbacks>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputCallbacks(&self) -> windows_core::Result<IDebugOutputCallbacks>;);
    impl_com_contract_result_method!(fn SetOutputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacks>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputMask(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetOutputMask(&self, mask: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOtherOutputMask(&self, client: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugClient>) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetOtherOutputMask(&self, client: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugClient>, mask: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputWidth(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetOutputWidth(&self, columns: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputLinePrefix(&self, buffer: windows_core::PSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetOutputLinePrefix(&self, prefix: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIdentity(&self, buffer: windows_core::PSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OutputIdentity(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEventCallbacks(&self) -> windows_core::Result<IDebugEventCallbacks>;);
    impl_com_contract_result_method!(fn SetEventCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacks>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FlushCallbacks(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteDumpFile2(&self, dumpfile: &windows_core::PCSTR, qualifier: u32, formatflags: u32, comment: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddDumpInformationFile(&self, infofile: &windows_core::PCSTR, r#type: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndProcessServer(&self, server: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WaitForProcessServerEnd(&self, timeout: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsKernelDebuggerEnabled(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TerminateCurrentProcess(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DetachCurrentProcess(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AbandonCurrentProcess(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRunningProcessSystemIdByExecutableNameWide(&self, server: u64, exename: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetRunningProcessDescriptionWide(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PWSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PWSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateProcessWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateProcessAndAttachWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OpenDumpFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteDumpFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64, qualifier: u32, formatflags: u32, comment: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddDumpInformationFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64, r#type: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNumberDumpFiles(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetDumpFile(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32, handle: *mut u64, r#type: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDumpFileWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32, handle: *mut u64, r#type: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AttachKernelWide(&self, flags: u32, connectoptions: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetKernelConnectionOptionsWide(&self, buffer: windows_core::PWSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetKernelConnectionOptionsWide(&self, options: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartProcessServerWide(&self, flags: u32, options: &windows_core::PCWSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConnectProcessServerWide(&self, remoteoptions: &windows_core::PCWSTR) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn StartServerWide(&self, options: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OutputServersWide(&self, outputcontrol: u32, machine: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputCallbacksWide(&self) -> windows_core::Result<IDebugOutputCallbacksWide>;);
    impl_com_contract_result_method!(fn SetOutputCallbacksWide(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacksWide>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputLinePrefixWide(&self, buffer: windows_core::PWSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetOutputLinePrefixWide(&self, prefix: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIdentityWide(&self, buffer: windows_core::PWSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OutputIdentityWide(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEventCallbacksWide(&self) -> windows_core::Result<IDebugEventCallbacksWide>;);
    impl_com_contract_result_method!(fn SetEventCallbacksWide(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacksWide>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateProcess2(&self, server: u64, commandline: &windows_core::PCSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCSTR, environment: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateProcess2Wide(&self, server: u64, commandline: &windows_core::PCWSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCWSTR, environment: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateProcessAndAttach2(&self, server: u64, commandline: &windows_core::PCSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCSTR, environment: &windows_core::PCSTR, processid: u32, attachflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateProcessAndAttach2Wide(&self, server: u64, commandline: &windows_core::PCWSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCWSTR, environment: &windows_core::PCWSTR, processid: u32, attachflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PushOutputLinePrefix(&self, newprefix: &windows_core::PCSTR) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn PushOutputLinePrefixWide(&self, newprefix: &windows_core::PCWSTR) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn PopOutputLinePrefix(&self, handle: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNumberInputCallbacks(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetNumberOutputCallbacks(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetNumberEventCallbacks(&self, eventflags: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetQuitLockString(&self, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetQuitLockString(&self, string: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetQuitLockStringWide(&self, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetQuitLockStringWide(&self, string: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEventContextCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventContextCallbacks>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetClientContext(&self, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OpenDumpFileWide2(&self, filename: &windows_core::PCWSTR, filehandle: u64, alternatearch: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OpenDumpDirectoryWide(&self, dirname: &windows_core::PCWSTR, alternatearch: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OpenDumpDirectory(&self, dumpdir: &windows_core::PCSTR, alternativearch: u32) -> windows_core::Result<()>;);
}

impl IDebugHostBaseClass2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn IsVirtual(&self) -> windows_core::Result<bool>;);
    impl_com_contract_result_method!(fn GetVirtualBaseOffsetLocation(&self, ptableoffset: *mut i64, pslotoffset: *mut i64, pslotsize: *mut u64, pslotissigned: *mut bool) -> windows_core::Result<()>;);
}

impl IDebugHostBaseClass_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetOffset(&self) -> windows_core::Result<u64>;);
}

impl IDebugHostSymbol_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetContext(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>;);
    impl_com_contract_result_method!(fn EnumerateChildren(&self, kind: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::SymbolKind, name: &windows_core::PCWSTR) -> windows_core::Result<IDebugHostSymbolEnumerator>;);
    impl_com_contract_result_method!(fn GetSymbolKind(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::SymbolKind>;);
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetType(&self) -> windows_core::Result<IDebugHostType>;);
    impl_com_contract_result_method!(fn GetContainingModule(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostModule>;);
    impl_com_contract_result_method!(fn CompareAgainst(&self, pcomparisonsymbol: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostSymbol>, comparisonflags: u32) -> windows_core::Result<bool>;);
}

impl IDebugHostContext2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetAddressSpaceRelation(&self, pcontext: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext2>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::AddressSpaceRelation>;);
}

impl IDebugHostContext_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn IsEqualTo(&self, pcontext: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>) -> windows_core::Result<bool>;);
}

impl IDebugHostContextAlternator_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SwitchTo(&self, fullswitch: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SwitchBack(&self) -> windows_core::Result<()>;);
}

impl IDebugHostContextControl_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SwitchTo(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetContextAlternator(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContextAlternator>;);
}

impl IDebugHostContextExtensibility_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn HasExtensionData(&self, blobid: u32) -> bool;);
    impl_com_contract_result_method!(fn ReadExtensionData(&self, blobid: u32, buffersize: u32, buffer: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CloneContextForModification(&self) -> windows_core::Result<IDebugHostContextExtension>;);
    impl_com_contract_result_method!(fn CloneContextWithModification(&self, blobid: u32, datasize: u32, data: *const core::ffi::c_void) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>;);
}

impl IDebugHostContextExtension_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn AddExtensionData(&self, blobid: u32, datasize: u32, data: *const core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FinalizeContext(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>;);
}

impl IDebugHostContextTargetComposition_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetServiceManager(&self) -> windows_core::Result<*mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugServiceManager>;);
    impl_com_contract_result_method!(fn GetServiceProcess(&self) -> windows_core::Result<*mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::ISvcProcess>;);
    impl_com_contract_result_method!(fn GetServiceThread(&self) -> windows_core::Result<*mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::ISvcThread>;);
}

impl IDebugHostEvaluator3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Compare(&self, pleft: windows_core::Ref<'_, IModelObject>, pright: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<IModelObject>;);
}

impl IDebugHostEvaluator2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn AssignTo(&self, assignmentreference: windows_core::Ref<'_, IModelObject>, assignmentvalue: windows_core::Ref<'_, IModelObject>, assignmentresult: windows_core::OutRef<'_, IModelObject>, assignmentmetadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()>;);
}

impl IDebugHostEvaluator_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn EvaluateExpression(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, expression: &windows_core::PCWSTR, bindingcontext: windows_core::Ref<'_, IModelObject>, result: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EvaluateExtendedExpression(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, expression: &windows_core::PCWSTR, bindingcontext: windows_core::Ref<'_, IModelObject>, result: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()>;);
}

impl IDebugHostExtensibility2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateFunctionAliasWithMetadata(&self, aliasname: &windows_core::PCWSTR, functionobject: windows_core::Ref<'_, IModelObject>, metadata: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<()>;);
}

impl IDebugHostExtensibility_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateFunctionAlias(&self, aliasname: &windows_core::PCWSTR, functionobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DestroyFunctionAlias(&self, aliasname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IDebugHostExtensibility3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn ExtendHostContext(&self, blobsize: u32, identifier: *const windows_core::GUID) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn QueryHostContextExtension(&self, identifier: *const windows_core::GUID, blobid: *mut u32, blobsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReleaseHostContextExtension(&self, blobid: u32) -> windows_core::Result<()>;);
}

impl IDebugHostField2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetContainingType(&self) -> windows_core::Result<IDebugHostType3>;);
}

impl IDebugHostField_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetLocationKind(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::LocationKind>;);
    impl_com_contract_result_method!(fn GetOffset(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetLocation(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location>;);
    impl_com_contract_result_method!(fn GetValue(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IDebugHostFunctionIntrospection_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn EnumerateLocalsDetails(&self) -> windows_core::Result<IDebugHostFunctionLocalDetailsEnumerator>;);
    impl_com_contract_result_method!(fn EnumerateInlineFunctionsByRVA(&self, rva: u64) -> windows_core::Result<IDebugHostSymbolEnumerator>;);
    impl_com_contract_result_method!(fn FindContainingCodeRangeByRVA(&self, rva: u64, rangestart: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, rangeend: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindSourceLocationByRVA(&self, rva: u64, sourcefile: *mut windows_core::BSTR, sourceline: *mut u64) -> windows_core::Result<()>;);
}

impl IDebugHostFunctionIntrospection2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn EnumerateLocalsDetailsEx(&self, enumerateinlinedlocals: u8) -> windows_core::Result<IDebugHostFunctionLocalDetailsEnumerator>;);
}

impl IDebugHostFunctionIntrospection3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn IsNoReturnFunction(&self) -> windows_core::Result<bool>;);
}

impl IDebugHostFunctionIntrospection4_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetPrologueRange(&self, pprologuestart: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, pprologueend: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEpilogueRange(&self, pepiloguestart: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, pepilogueend: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location) -> windows_core::Result<()>;);
}

impl IDebugHostFunctionLocalDetails_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetType(&self) -> windows_core::Result<IDebugHostType>;);
    impl_com_contract_result_method!(fn EnumerateStorage(&self) -> windows_core::Result<IDebugHostFunctionLocalStorageEnumerator>;);
    impl_com_contract_result_method!(fn GetLocalKind(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::LocalKind>;);
    impl_com_contract_result_method!(fn GetArgumentPosition(&self) -> windows_core::Result<u64>;);
}

impl IDebugHostFunctionLocalDetails2_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn IsInlineScope(&self) -> bool;);
    impl_com_contract_result_method!(fn GetInlinedFunction(&self) -> windows_core::Result<IDebugHostSymbol>;);
}

impl IDebugHostFunctionLocalDetailsEnumerator_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNext(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostFunctionLocalDetails>;);
}

impl IDebugHostFunctionLocalStorage_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetValidRange(&self, start: *mut u64, end: *mut u64, guaranteed: *mut bool) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStorageKind(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::StorageKind>;);
    impl_com_contract_result_method!(fn GetRegister(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetOffset(&self) -> windows_core::Result<i64>;);
}

impl IDebugHostFunctionLocalStorage2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetExtendedRegisterAddressInfo(&self, registerid: *mut u32, offset: *mut i64, isindirectaccess: *mut bool, indirectoffset: *mut i32) -> windows_core::Result<()>;);
}

impl IDebugHostFunctionLocalStorageEnumerator_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNext(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostFunctionLocalStorage>;);
}

impl IDebugHostMemory3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CanonicalizeLocation(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, location: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location>;);
}

impl IDebugHostMemory2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn LinearizeLocation(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, location: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location>;);
}

impl IDebugHostMemory_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn ReadBytes(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, location: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, buffer: *mut core::ffi::c_void, buffersize: u64, bytesread: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteBytes(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, location: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, buffer: *const core::ffi::c_void, buffersize: u64, byteswritten: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReadPointers(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, location: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, count: u64, pointers: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WritePointers(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, location: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, count: u64, pointers: *const u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDisplayStringForLocation(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, location: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, verbose: u8) -> windows_core::Result<windows_core::BSTR>;);
}

impl IDebugHostMemory4_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetPhysicalAddressLocation(&self, physaddr: u64) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location>;);
    impl_com_contract_default_method!(fn IsPhysicalAddressLocation(&self, plocation: *const win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location) -> bool;);
}

impl IDebugHostMemory5_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn ReadIntrinsics(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, location: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, vt: u16, count: u64, vals: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, intrinsicsread: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReadOrdinalIntrinsics(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, location: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, ordinalsize: u64, ordinalissigned: u8, count: u64, vals: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, intrinsicsread: *mut u64) -> windows_core::Result<()>;);
}

impl IDebugHostModule3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetRange(&self, modulestart: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, moduleend: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location) -> windows_core::Result<()>;);
}

impl IDebugHostModule2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn FindContainingSymbolByRVA(&self, rva: u64, symbol: windows_core::OutRef<'_, IDebugHostSymbol>, offset: *mut u64) -> windows_core::Result<()>;);
}

impl IDebugHostModule_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetImageName(&self, allowpath: u8) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetBaseLocation(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location>;);
    impl_com_contract_result_method!(fn GetVersion(&self, fileversion: *mut u64, productversion: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindTypeByName(&self, typename: &windows_core::PCWSTR) -> windows_core::Result<IDebugHostType>;);
    impl_com_contract_result_method!(fn FindSymbolByRVA(&self, rva: u64) -> windows_core::Result<IDebugHostSymbol>;);
    impl_com_contract_result_method!(fn FindSymbolByName(&self, symbolname: &windows_core::PCWSTR) -> windows_core::Result<IDebugHostSymbol>;);
}

impl IDebugHostModule4_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn FindTypeByName2(&self, penclosingsymbol: windows_core::Ref<'_, IDebugHostSymbol>, typename: &windows_core::PCWSTR) -> windows_core::Result<IDebugHostType>;);
}

impl IDebugHostModule5_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetPrimaryCompilerInformation(&self, pcompilerid: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::KnownCompiler, pprimarycompilerstring: *mut windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IDebugHostModule6_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetArchitectureByRVA(&self, rva: u64, pmachinearchitecture: *mut u32, prangervastart: *mut u64, prangervaend: *mut u64) -> windows_core::Result<()>;);
}

impl IDebugHostStatus2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SetUserInterrupt(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ClearUserInterrupt(&self) -> windows_core::Result<()>;);
}

impl IDebugHostStatus_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn PollUserInterrupt(&self) -> windows_core::Result<bool>;);
}

impl IDebugHostSymbol3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetCompilerInformation(&self, pcompilerid: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::KnownCompiler, pcompilerstring: *mut windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IDebugHostSymbol2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetLanguage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::LanguageKind>;);
}

impl IDebugHostSymbolSubstitutionEnumerator_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetNextWithSubstitutionText(&self, symbol: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostSymbol>, symboltext: *mut windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IDebugHostSymbolEnumerator_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNext(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostSymbol>;);
}

impl IDebugHostSymbols2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn DemangleSymbolName(&self, psymbol: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostSymbol>, flags: u32) -> windows_core::Result<windows_core::BSTR>;);
}

impl IDebugHostSymbols_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateModuleSignature(&self, pwszmodulename: &windows_core::PCWSTR, pwszminversion: &windows_core::PCWSTR, pwszmaxversion: &windows_core::PCWSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostModuleSignature>;);
    impl_com_contract_result_method!(fn CreateTypeSignature(&self, signaturespecification: &windows_core::PCWSTR, module: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostModule>) -> windows_core::Result<IDebugHostTypeSignature>;);
    impl_com_contract_result_method!(fn CreateTypeSignatureForModuleRange(&self, signaturespecification: &windows_core::PCWSTR, modulename: &windows_core::PCWSTR, minversion: &windows_core::PCWSTR, maxversion: &windows_core::PCWSTR) -> windows_core::Result<IDebugHostTypeSignature>;);
    impl_com_contract_result_method!(fn EnumerateModules(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostSymbolEnumerator>;);
    impl_com_contract_result_method!(fn FindModuleByName(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, modulename: &windows_core::PCWSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostModule>;);
    impl_com_contract_result_method!(fn FindModuleByLocation(&self, context: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, modulelocation: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostModule>;);
    impl_com_contract_result_method!(fn GetMostDerivedObject(&self, pcontext: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>, location: &win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, objecttype: windows_core::Ref<'_, IDebugHostType>, derivedlocation: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, derivedtype: windows_core::OutRef<'_, IDebugHostType>) -> windows_core::Result<()>;);
}

impl IDebugHostSymbols3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateModuleSignature2(&self, pwszmodulename: &windows_core::PCWSTR, allowloosenamematch: u8, pwszminversion: &windows_core::PCWSTR, pwszmaxversion: &windows_core::PCWSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostModuleSignature>;);
    impl_com_contract_result_method!(fn CreateTypeSignatureForModuleRange2(&self, signaturespecification: &windows_core::PCWSTR, modulename: &windows_core::PCWSTR, allowloosenamematch: u8, minversion: &windows_core::PCWSTR, maxversion: &windows_core::PCWSTR) -> windows_core::Result<IDebugHostTypeSignature>;);
}

impl IDebugHostSymbolsTargetComposition_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetTypeForServiceType(&self, pservicemanager: *const win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugServiceManager, pmodule: *const win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::ISvcModule, ptype: *const win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::ISvcSymbolType) -> windows_core::Result<IDebugHostType>;);
}

impl IDebugHostTaggedUnionRangeEnumerator_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNext(&self, plow: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, phigh: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
}

impl IDebugHostType3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetContainingType(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType3>;);
}

impl IDebugHostType2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn IsTypedef(&self) -> windows_core::Result<bool>;);
    impl_com_contract_result_method!(fn GetTypedefBaseType(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType2>;);
    impl_com_contract_result_method!(fn GetTypedefFinalBaseType(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType2>;);
    impl_com_contract_result_method!(fn GetFunctionVarArgsKind(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::VarArgsKind>;);
    impl_com_contract_result_method!(fn GetFunctionInstancePointerType(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType2>;);
}

impl IDebugHostType_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetTypeKind(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::TypeKind>;);
    impl_com_contract_result_method!(fn GetSize(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetBaseType(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType>;);
    impl_com_contract_result_method!(fn GetHashCode(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetIntrinsicType(&self, intrinsickind: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IntrinsicKind, carriertype: *mut u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetBitField(&self, lsboffield: *mut u32, lengthoffield: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPointerKind(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::PointerKind>;);
    impl_com_contract_result_method!(fn GetMemberType(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType>;);
    impl_com_contract_result_method!(fn CreatePointerTo(&self, kind: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::PointerKind) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType>;);
    impl_com_contract_result_method!(fn GetArrayDimensionality(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetArrayDimensions(&self, dimensions: u64, pdimensions: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::ArrayDimension) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateArrayOf(&self, dimensions: u64, pdimensions: *const win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::ArrayDimension) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType>;);
    impl_com_contract_result_method!(fn GetFunctionCallingConvention(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::CallingConventionKind>;);
    impl_com_contract_result_method!(fn GetFunctionReturnType(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType>;);
    impl_com_contract_result_method!(fn GetFunctionParameterTypeCount(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetFunctionParameterTypeAt(&self, i: u64) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType>;);
    impl_com_contract_result_method!(fn IsGeneric(&self) -> windows_core::Result<bool>;);
    impl_com_contract_result_method!(fn GetGenericArgumentCount(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetGenericArgumentAt(&self, i: u64) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostSymbol>;);
}

impl IDebugHostType4_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetExtendedArrayHeaderSize(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetExtendedArrayDimensions(&self, dimensions: u64, pdimensions: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::ExtendedArrayDimension) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUDTKind(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::UDTKind>;);
}

impl IDebugHostType5_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn IsBaseTypeOf(&self, pothertype: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType>) -> windows_core::Result<bool>;);
}

impl IDebugHostType6_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetTaggedUnionTag(&self, ptagtype: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType>, ptagoffset: *mut u32, ptagmask: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetTaggedUnionTagRanges(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostTaggedUnionRangeEnumerator>;);
    impl_com_contract_result_method!(fn UpcastToTaggedUnionType(&self, ptaggeduniontype: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType>;);
}

impl IDeconstructableConcept_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetConstructableModelName(&self, contextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetConstructorArgumentCount(&self, contextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetConstructorArguments(&self, contextobject: windows_core::Ref<'_, IModelObject>, argcount: u64, constructorarguments: *mut Option<IModelObject>) -> windows_core::Result<()>;);
}

impl IFilteredNamespacePropertyToken_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn RemoveFilter(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFilter(&self) -> windows_core::Result<IModelMethod>;);
    impl_com_contract_result_method!(fn TrySetFilter(&self, pfilter: windows_core::Ref<'_, IModelMethod>) -> windows_core::Result<()>;);
}

impl IModelObject2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn EnumerateOwnKeyValues(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IKeyEnumerator>;);
    impl_com_contract_result_method!(fn EnumerateOwnKeys(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IKeyEnumerator>;);
    impl_com_contract_result_method!(fn EnumerateOwnKeyReferences(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IKeyEnumerator>;);
}

impl IModelObject_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetContext(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostContext>;);
    impl_com_contract_result_method!(fn GetKind(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::ModelObjectKind>;);
    impl_com_contract_result_method!(fn GetIntrinsicValue(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn GetIntrinsicValueAs(&self, vt: win32_contract_bindings::Windows::Win32::System::Variant::VARENUM) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn GetKeyValue(&self, key: &windows_core::PCWSTR, object: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>, metadata: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IKeyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetKeyValue(&self, key: &windows_core::PCWSTR, object: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumerateKeyValues(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IKeyEnumerator>;);
    impl_com_contract_result_method!(fn GetRawValue(&self, kind: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::SymbolKind, name: &windows_core::PCWSTR, searchflags: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>;);
    impl_com_contract_result_method!(fn EnumerateRawValues(&self, kind: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::SymbolKind, searchflags: u32) -> windows_core::Result<IRawEnumerator>;);
    impl_com_contract_result_method!(fn Dereference(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>;);
    impl_com_contract_result_method!(fn TryCastToRuntimeType(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>;);
    impl_com_contract_result_method!(fn GetConcept(&self, conceptid: *const windows_core::GUID, conceptinterface: windows_core::OutRef<'_, windows_core::IUnknown>, conceptmetadata: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IKeyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLocation(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location>;);
    impl_com_contract_result_method!(fn GetTypeInfo(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType>;);
    impl_com_contract_result_method!(fn GetTargetInfo(&self, location: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::Location, r#type: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IDebugHostType>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNumberOfParentModels(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetParentModel(&self, i: u64, model: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>, contextobject: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddParentModel(&self, model: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>, contextobject: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>, r#override: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveParentModel(&self, model: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetKey(&self, key: &windows_core::PCWSTR, object: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>, metadata: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IKeyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetKeyReference(&self, key: &windows_core::PCWSTR, objectreference: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>, metadata: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IKeyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetKey(&self, key: &windows_core::PCWSTR, object: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>, metadata: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IKeyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ClearKeys(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumerateKeys(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IKeyEnumerator>;);
    impl_com_contract_result_method!(fn EnumerateKeyReferences(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IKeyEnumerator>;);
    impl_com_contract_result_method!(fn SetConcept(&self, conceptid: *const windows_core::GUID, conceptinterface: windows_core::Ref<'_, windows_core::IUnknown>, conceptmetadata: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IKeyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ClearConcepts(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRawReference(&self, kind: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::SymbolKind, name: &windows_core::PCWSTR, searchflags: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>;);
    impl_com_contract_result_method!(fn EnumerateRawReferences(&self, kind: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::SymbolKind, searchflags: u32) -> windows_core::Result<IRawEnumerator>;);
    impl_com_contract_result_method!(fn SetContextForDataModel(&self, datamodelobject: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>, context: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetContextForDataModel(&self, datamodelobject: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn Compare(&self, other: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>, ppresult: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsEqualTo(&self, other: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>) -> windows_core::Result<bool>;);
}

impl INamedModelsEnumerator_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNext(&self, pmodelname: *mut windows_core::BSTR, ppmodel: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>) -> windows_core::Result<()>;);
}

impl IObjectWrapperConcept_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetWrappedObject(&self, pcontextobject: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>, wrappedobject: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::IModelObject>, pusagepreference: *mut win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::WrappedObjectPreference) -> windows_core::Result<()>;);
}

impl IWebApplicationActivation_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CancelPendingActivation(&self) -> windows_core::Result<()>;);
}

impl IWebApplicationAuthoringMode_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn AuthoringClientBinary(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IServiceProvider_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn QueryService(&self, guidservice: *const windows_core::GUID, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IWebApplicationHost_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn HWND(&self, hwnd: *mut win32_contract_bindings::Windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Document(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument2>;);
    impl_com_contract_result_method!(fn Refresh(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Advise(&self, interfaceid: *const windows_core::GUID, callback: windows_core::Ref<'_, windows_core::IUnknown>, cookie: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unadvise(&self, cookie: u32) -> windows_core::Result<()>;);
}

impl IWebApplicationNavigationEvents_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn BeforeNavigate(&self, htmlwindow: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>, url: &windows_core::PCWSTR, navigationflags: u32, targetframename: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NavigateComplete(&self, htmlwindow: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>, url: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NavigateError(&self, htmlwindow: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>, url: &windows_core::PCWSTR, targetframename: &windows_core::PCWSTR, statuscode: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DocumentComplete(&self, htmlwindow: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>, url: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DownloadBegin(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DownloadComplete(&self) -> windows_core::Result<()>;);
}

impl IWebApplicationScriptEvents_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn BeforeScriptExecute(&self, htmlwindow: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ScriptError(&self, htmlwindow: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>, scripterror: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::ActiveScript::IActiveScriptError>, url: &windows_core::PCWSTR, errorhandled: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IWebApplicationUIEvents_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SecurityProblem(&self, securityproblem: u32, result: *mut windows_core::HRESULT) -> windows_core::Result<()>;);
}

impl IWebApplicationUpdateEvents_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn OnPaint(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnCssChanged(&self) -> windows_core::Result<()>;);
}

impl IRendezvousApplication_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SetRendezvousSession(&self, prendezvoussession: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl IRendezvousSession_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn State(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::RemoteAssistance::RENDEZVOUS_SESSION_STATE>;);
    impl_com_contract_result_method!(fn RemoteUser(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Flags(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SendContextData(&self, bstrdata: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Terminate(&self, hr: windows_core::HRESULT, bstrappdata: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IWRdsProtocolConnection2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetSerializedUserCredential(&self) -> windows_core::Result<*mut win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WTS_SERIALIZED_USER_CREDENTIAL>;);
}

impl IWRdsProtocolConnection_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetLogonErrorRedirector(&self) -> windows_core::Result<IWRdsProtocolLogonErrorRedirector>;);
    impl_com_contract_result_method!(fn AcceptConnection(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetClientData(&self, pclientdata: *mut win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WTS_CLIENT_DATA) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetClientMonitorData(&self, pnummonitors: *mut u32, pprimarymonitor: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUserCredentials(&self, pusercreds: *mut win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WTS_USER_CREDENTIAL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLicenseConnection(&self) -> windows_core::Result<IWRdsProtocolLicenseConnection>;);
    impl_com_contract_result_method!(fn AuthenticateClientToSession(&self, sessionid: *mut win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WTS_SESSION_ID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NotifySessionId(&self, sessionid: *const win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WTS_SESSION_ID, sessionhandle: win32_contract_bindings::Windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInputHandles(&self, pkeyboardhandle: *mut win32_contract_bindings::Windows::Win32::Foundation::HANDLE_PTR, pmousehandle: *mut win32_contract_bindings::Windows::Win32::Foundation::HANDLE_PTR, pbeephandle: *mut win32_contract_bindings::Windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetVideoHandle(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::HANDLE_PTR>;);
    impl_com_contract_result_method!(fn ConnectNotify(&self, sessionid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsUserAllowedToLogon(&self, sessionid: u32, usertoken: win32_contract_bindings::Windows::Win32::Foundation::HANDLE_PTR, pdomainname: &windows_core::PCWSTR, pusername: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SessionArbitrationEnumeration(&self, husertoken: win32_contract_bindings::Windows::Win32::Foundation::HANDLE_PTR, bsinglesessionperuserenabled: windows_core::BOOL, psessionidarray: *mut u32, pdwsessionidentifiercount: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LogonNotify(&self, hclienttoken: win32_contract_bindings::Windows::Win32::Foundation::HANDLE_PTR, wszusername: &windows_core::PCWSTR, wszdomainname: &windows_core::PCWSTR, sessionid: *const win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WTS_SESSION_ID, pwrdsconnectionsettings: *mut win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WRDS_CONNECTION_SETTINGS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PreDisconnect(&self, disconnectreason: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisconnectNotify(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProtocolStatus(&self, pprotocolstatus: *mut win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WTS_PROTOCOL_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLastInputTime(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn SetErrorInfo(&self, ulerror: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateVirtualChannel(&self, szendpointname: &windows_core::PCSTR, bstatic: windows_core::BOOL, requestedpriority: u32) -> windows_core::Result<usize>;);
    impl_com_contract_result_method!(fn QueryProperty(&self, querytype: &windows_core::GUID, ulnumentriesin: u32, ulnumentriesout: u32, ppropertyentriesin: *const win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WTS_PROPERTY_VALUE, ppropertyentriesout: *mut win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WTS_PROPERTY_VALUE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetShadowConnection(&self) -> windows_core::Result<IWRdsProtocolShadowConnection>;);
    impl_com_contract_result_method!(fn NotifyCommandProcessCreated(&self, sessionid: u32) -> windows_core::Result<()>;);
}

impl IWRdsProtocolConnection3_Experimental_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetSerializedUserCredentialInteractively(&self, scenarioid: *const windows_core::GUID, usernamehint: &windows_core::PCWSTR) -> windows_core::Result<*mut win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WTS_SERIALIZED_USER_CREDENTIAL>;);
}

impl IWTSWindowChangedCallback_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn WindowChanged(&self, windowinfo: *const win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WTSWindowInfo) -> windows_core::Result<()>;);
}

impl IWTSWindowInfoService_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetWindowInfo(&self, remotehwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, windowinfo: *mut win32_contract_bindings::Windows::Win32::System::RemoteDesktop::WTSWindowInfo) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRdpClientProcessId(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetRdpSessionType(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::RemoteDesktop::RdpSessionType>;);
    impl_com_contract_result_method!(fn SubscribeWindowChanged(&self, remotehwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, windowchanged: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::RemoteDesktop::IWTSWindowChangedCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnsubscribeWindowChanged(&self, remotehwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, windowchanged: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::RemoteDesktop::IWTSWindowChangedCallback>) -> windows_core::Result<()>;);
}

impl ISearchCatalogManager3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn IsContainsSemanticSupported(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl ISearchCatalogManager2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn PrioritizeMatchingURLs(&self, pszpattern: &windows_core::PCWSTR, dwprioritizeflags: win32_contract_bindings::Windows::Win32::System::Search::PRIORITIZE_FLAGS) -> windows_core::Result<()>;);
}

impl ISearchCatalogManager_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Name(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetParameter(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<*mut win32_contract_bindings::Windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
    impl_com_contract_result_method!(fn SetParameter(&self, pszname: &windows_core::PCWSTR, pvalue: *const win32_contract_bindings::Windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCatalogStatus(&self, pstatus: *mut win32_contract_bindings::Windows::Win32::System::Search::CatalogStatus, ppausedreason: *mut win32_contract_bindings::Windows::Win32::System::Search::CatalogPausedReason) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reindex(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReindexMatchingURLs(&self, pszpattern: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReindexSearchRoot(&self, pszrooturl: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetConnectTimeout(&self, dwconnecttimeout: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConnectTimeout(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetDataTimeout(&self, dwdatatimeout: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DataTimeout(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn NumberOfItems(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn NumberOfItemsToIndex(&self, plincrementalcount: *mut i32, plnotificationqueue: *mut i32, plhighpriorityqueue: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn URLBeingIndexed(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetURLIndexingState(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetPersistentItemsChangedSink(&self) -> windows_core::Result<ISearchPersistentItemsChangedSink>;);
    impl_com_contract_result_method!(fn RegisterViewForNotification(&self, pszview: &windows_core::PCWSTR, pviewchangedsink: windows_core::Ref<'_, ISearchViewChangedSink>) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetItemsChangedSink(&self, pisearchnotifyinlinesite: windows_core::Ref<'_, ISearchNotifyInlineSite>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void, pguidcatalogresetsignature: *mut windows_core::GUID, pguidcheckpointsignature: *mut windows_core::GUID, pdwlastcheckpointnumber: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterViewForNotification(&self, dwcookie: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetExtensionClusion(&self, pszextension: &windows_core::PCWSTR, fexclude: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumerateExcludedExtensions(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IEnumString>;);
    impl_com_contract_result_method!(fn GetQueryHelper(&self) -> windows_core::Result<ISearchQueryHelper>;);
    impl_com_contract_result_method!(fn SetDiacriticSensitivity(&self, fdiacriticsensitive: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DiacriticSensitivity(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetCrawlScopeManager(&self) -> windows_core::Result<ISearchCrawlScopeManager>;);
}

impl IWsbApplicationAsync_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn QueryStatus(&self) -> windows_core::Result<windows_core::HRESULT>;);
    impl_com_contract_result_method!(fn Abort(&self) -> windows_core::Result<()>;);
}

impl IWsbApplicationBackupSupport_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CheckConsistency(&self, wszwritermetadata: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, wszcomponentlogicalpath: &windows_core::PCWSTR, cvolumes: u32, rgwszsourcevolumepath: *const windows_core::PCWSTR, rgwszsnapshotvolumepath: *const windows_core::PCWSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::ServerBackup::IWsbApplicationAsync>;);
}

impl IWsbApplicationRestoreSupport_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn PreRestore(&self, wszwritermetadata: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, wszcomponentlogicalpath: &windows_core::PCWSTR, bnorollforward: bool) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PostRestore(&self, wszwritermetadata: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, wszcomponentlogicalpath: &windows_core::PCWSTR, bnorollforward: bool) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OrderComponents(&self, ccomponents: u32, rgcomponentname: *const windows_core::PCWSTR, rgcomponentlogicalpaths: *const windows_core::PCWSTR, prgcomponentname: *mut *mut windows_core::PWSTR, prgcomponentlogicalpath: *mut *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsRollForwardSupported(&self) -> windows_core::Result<u8>;);
}

impl IUpdateDownloaderEx_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn BeginDownload2(&self, downloadtype: win32_contract_bindings::Windows::Win32::System::UpdateAgent::DownloadType, onprogresschanged: windows_core::Ref<'_, windows_core::IUnknown>, oncompleted: windows_core::Ref<'_, windows_core::IUnknown>, state: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IDownloadJob>;);
    impl_com_contract_result_method!(fn Download2(&self, downloadtype: win32_contract_bindings::Windows::Win32::System::UpdateAgent::DownloadType) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IDownloadResult>;);
}

impl IUpdateDownloader_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn ClientApplicationID(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetClientApplicationID(&self, value: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsForced(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetIsForced(&self, value: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Priority(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::DownloadPriority>;);
    impl_com_contract_result_method!(fn SetPriority(&self, value: win32_contract_bindings::Windows::Win32::System::UpdateAgent::DownloadPriority) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Updates(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IUpdateCollection>;);
    impl_com_contract_result_method!(fn SetUpdates(&self, value: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::UpdateAgent::IUpdateCollection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginDownload(&self, onprogresschanged: windows_core::Ref<'_, windows_core::IUnknown>, oncompleted: windows_core::Ref<'_, windows_core::IUnknown>, state: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IDownloadJob>;);
    impl_com_contract_result_method!(fn Download(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IDownloadResult>;);
    impl_com_contract_result_method!(fn EndDownload(&self, value: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::UpdateAgent::IDownloadJob>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IDownloadResult>;);
}

impl IDispatch_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetTypeInfoCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetTypeInfo(&self, itinfo: u32, lcid: u32) -> windows_core::Result<ITypeInfo>;);
    impl_com_contract_result_method!(fn GetIDsOfNames(&self, riid: *const windows_core::GUID, rgsznames: *const windows_core::PCWSTR, cnames: u32, lcid: u32, rgdispid: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Invoke(&self, dispidmember: i32, riid: *const windows_core::GUID, lcid: u32, wflags: win32_contract_bindings::Windows::Win32::System::Com::DISPATCH_FLAGS, pdispparams: *const win32_contract_bindings::Windows::Win32::System::Com::DISPPARAMS, pvarresult: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, pexcepinfo: *mut win32_contract_bindings::Windows::Win32::System::Com::EXCEPINFO, puargerr: *mut u32) -> windows_core::Result<()>;);
}

impl IUpdateEx_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn get_ExtendedStaticProperty(&self, propertyname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn EvaluateExtendedDynamicProperty(&self, propertyname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IUpdate5_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn AutoSelection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::AutoSelectionMode>;);
    impl_com_contract_result_method!(fn AutoDownload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::AutoDownloadMode>;);
}

impl IUpdate4_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn PerUser(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IUpdate3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn BrowseOnly(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IUpdate2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn RebootRequired(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn IsPresent(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn CveIDs(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IStringCollection>;);
    impl_com_contract_result_method!(fn CopyToCache(&self, pfiles: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::UpdateAgent::IStringCollection>) -> windows_core::Result<()>;);
}

impl IUpdate_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Title(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn AutoSelectOnWebSites(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn BundledUpdates(&self) -> windows_core::Result<IUpdateCollection>;);
    impl_com_contract_result_method!(fn CanRequireSource(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Categories(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::ICategoryCollection>;);
    impl_com_contract_result_method!(fn Deadline(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn DeltaCompressedContentAvailable(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn DeltaCompressedContentPreferred(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Description(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn EulaAccepted(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn EulaText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn HandlerID(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Identity(&self) -> windows_core::Result<IUpdateIdentity>;);
    impl_com_contract_result_method!(fn Image(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IImageInformation>;);
    impl_com_contract_result_method!(fn InstallationBehavior(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IInstallationBehavior>;);
    impl_com_contract_result_method!(fn IsBeta(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn IsDownloaded(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn IsHidden(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetIsHidden(&self, value: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsInstalled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn IsMandatory(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn IsUninstallable(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Languages(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IStringCollection>;);
    impl_com_contract_result_method!(fn LastDeploymentChangeTime(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn MaxDownloadSize(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::DECIMAL>;);
    impl_com_contract_result_method!(fn MinDownloadSize(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::DECIMAL>;);
    impl_com_contract_result_method!(fn MoreInfoUrls(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IStringCollection>;);
    impl_com_contract_result_method!(fn MsrcSeverity(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn RecommendedCpuSpeed(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn RecommendedHardDiskSpace(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn RecommendedMemory(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn ReleaseNotes(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SecurityBulletinIDs(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IStringCollection>;);
    impl_com_contract_result_method!(fn SupersededUpdateIDs(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IStringCollection>;);
    impl_com_contract_result_method!(fn SupportUrl(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Type(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::UpdateType>;);
    impl_com_contract_result_method!(fn UninstallationNotes(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn UninstallationBehavior(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IInstallationBehavior>;);
    impl_com_contract_result_method!(fn UninstallationSteps(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IStringCollection>;);
    impl_com_contract_result_method!(fn KBArticleIDs(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::IStringCollection>;);
    impl_com_contract_result_method!(fn AcceptEula(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeploymentAction(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::DeploymentAction>;);
    impl_com_contract_result_method!(fn CopyFromCache(&self, path: &windows_core::BSTR, toextractcabfiles: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DownloadPriority(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAgent::DownloadPriority>;);
    impl_com_contract_result_method!(fn DownloadContents(&self) -> windows_core::Result<IUpdateDownloadContentCollection>;);
}

impl IWaaSAssessor_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetOSUpdateAssessment(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::UpdateAssessment::OSUpdateAssessment>;);
}

impl IMonitorGraphicsCaptureItemInterop_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetMonitor(&self, monitor: *mut win32_contract_bindings::Windows::Win32::Graphics::Gdi::HMONITOR) -> windows_core::Result<()>;);
}

impl IWindowGraphicsCaptureItemInterop_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetWindow(&self, window: *mut win32_contract_bindings::Windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
}

impl IDesktopWindowXamlSourceNative_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn AttachToWindow(&self, parentwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WindowHandle(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::HWND>;);
}

impl IDesktopWindowXamlSourceNative2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn PreTranslateMessage(&self, message: *const win32_contract_bindings::Windows::Win32::UI::WindowsAndMessaging::MSG, result: *mut windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IFindReferenceTargetsCallback_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn FoundTrackerTarget(&self, target: windows_core::Ref<'_, IReferenceTrackerTarget>) -> windows_core::Result<()>;);
}

impl IReferenceTracker_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn ConnectFromTrackerSource(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisconnectFromTrackerSource(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindTrackerTargets(&self, callback: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::WinRT::Xaml::IFindReferenceTargetsCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetReferenceTrackerManager(&self) -> windows_core::Result<IReferenceTrackerManager>;);
    impl_com_contract_result_method!(fn AddRefFromTrackerSource(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReleaseFromTrackerSource(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PegFromTrackerSource(&self) -> windows_core::Result<()>;);
}

impl IReferenceTrackerHost_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn DisconnectUnusedReferenceSources(&self, options: win32_contract_bindings::Windows::Win32::System::WinRT::Xaml::XAML_REFERENCETRACKER_DISCONNECT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReleaseDisconnectedReferenceSources(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NotifyEndOfReferenceTrackingOnThread(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetTrackerTarget(&self, unknown: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<IReferenceTrackerTarget>;);
    impl_com_contract_result_method!(fn AddMemoryPressure(&self, bytesallocated: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveMemoryPressure(&self, bytesallocated: u64) -> windows_core::Result<()>;);
}

impl IReferenceTrackerManager_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn ReferenceTrackingStarted(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindTrackerTargetsCompleted(&self, findfailed: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReferenceTrackingCompleted(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetReferenceTrackerHost(&self, value: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::WinRT::Xaml::IReferenceTrackerHost>) -> windows_core::Result<()>;);
}

impl IReferenceTrackerTarget_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn AddRefFromReferenceTracker(&self) -> u32;);
    impl_com_contract_default_method!(fn ReleaseFromReferenceTracker(&self) -> u32;);
    impl_com_contract_result_method!(fn Peg(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unpeg(&self) -> windows_core::Result<()>;);
}

impl ISurfaceImageSourceManagerNative_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn FlushAllSurfacesWithDevice(&self, device: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl ISurfaceImageSourceNative_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SetDevice(&self, device: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Dxgi::IDXGIDevice>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginDraw(&self, updaterect: &win32_contract_bindings::Windows::Win32::Foundation::RECT, surface: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::Graphics::Dxgi::IDXGISurface>, offset: *mut win32_contract_bindings::Windows::Win32::Foundation::POINT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndDraw(&self) -> windows_core::Result<()>;);
}

impl ISurfaceImageSourceNativeWithD2D_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SetDevice(&self, device: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginDraw(&self, updaterect: *const win32_contract_bindings::Windows::Win32::Foundation::RECT, iid: *const windows_core::GUID, updateobject: *mut *mut core::ffi::c_void, offset: *mut win32_contract_bindings::Windows::Win32::Foundation::POINT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndDraw(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SuspendDraw(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ResumeDraw(&self) -> windows_core::Result<()>;);
}

impl ISwapChainBackgroundPanelNative_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SetSwapChain(&self, swapchain: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Dxgi::IDXGISwapChain>) -> windows_core::Result<()>;);
}

impl ISwapChainPanelNative_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SetSwapChain(&self, swapchain: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Graphics::Dxgi::IDXGISwapChain>) -> windows_core::Result<()>;);
}

impl ISwapChainPanelNative2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SetSwapChainHandle(&self, swapchainhandle: win32_contract_bindings::Windows::Win32::Foundation::HANDLE) -> windows_core::Result<()>;);
}

impl ITrackerOwner_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateTrackerHandle(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::WinRT::Xaml::TrackerHandle>;);
    impl_com_contract_result_method!(fn DeleteTrackerHandle(&self, handle: win32_contract_bindings::Windows::Win32::System::WinRT::Xaml::TrackerHandle) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetTrackerValue(&self, handle: win32_contract_bindings::Windows::Win32::System::WinRT::Xaml::TrackerHandle, value: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn TryGetSafeTrackerValue(&self, handle: win32_contract_bindings::Windows::Win32::System::WinRT::Xaml::TrackerHandle, returnvalue: windows_core::OutRef<'_, windows_core::IUnknown>) -> u8;);
}

impl IVirtualSurfaceImageSourceNative_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Invalidate(&self, updaterect: &win32_contract_bindings::Windows::Win32::Foundation::RECT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUpdateRectCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetUpdateRects(&self, updates: *mut win32_contract_bindings::Windows::Win32::Foundation::RECT, count: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetVisibleBounds(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::RECT>;);
    impl_com_contract_result_method!(fn RegisterForUpdatesNeeded(&self, callback: windows_core::Ref<'_, IVirtualSurfaceUpdatesCallbackNative>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Resize(&self, newwidth: i32, newheight: i32) -> windows_core::Result<()>;);
}

impl IVirtualSurfaceUpdatesCallbackNative_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn UpdatesNeeded(&self) -> windows_core::Result<()>;);
}

impl IUIAutomationClientConnectionCallback_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn OnConnected(&self, clientinfo: windows_core::Ref<'_, IUIAutomationClientInfo>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnDisconnected(&self, clientinfo: windows_core::Ref<'_, IUIAutomationClientInfo>) -> windows_core::Result<()>;);
}

impl IUIAutomationClientInfo_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn ProcessId(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn ProcessName(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IUIAutomationClientInfoSource_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn RegisterClientConnectionCallback(&self, callback: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::UI::Accessibility::IUIAutomationClientConnectionCallback>) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn UnregisterClientConnectionCallback(&self, handle: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConnectedClients(&self) -> windows_core::Result<*mut win32_contract_bindings::Windows::Win32::System::Com::SAFEARRAY>;);
}

impl IPrintDialogCallback_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn InitDone(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SelectionChange(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HandleMessage(&self, hdlg: win32_contract_bindings::Windows::Win32::Foundation::HWND, umsg: u32, wparam: win32_contract_bindings::Windows::Win32::Foundation::WPARAM, lparam: win32_contract_bindings::Windows::Win32::Foundation::LPARAM, presult: *mut win32_contract_bindings::Windows::Win32::Foundation::LRESULT) -> windows_core::Result<()>;);
}

impl IPrintDialogServices_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrentDevMode(&self, pdevmode: *mut win32_contract_bindings::Windows::Win32::Graphics::Gdi::DEVMODEA, pcbsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCurrentPrinterName(&self, pprintername: windows_core::PWSTR, pcchsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCurrentPortName(&self, pportname: windows_core::PWSTR, pcchsize: *mut u32) -> windows_core::Result<()>;);
}

impl IGameInput_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn GetCurrentTimestamp(&self) -> u64;);
    impl_com_contract_result_method!(fn GetCurrentReading(&self, inputkind: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputKind, device: windows_core::Ref<'_, IGameInputDevice>) -> windows_core::Result<IGameInputReading>;);
    impl_com_contract_result_method!(fn GetNextReading(&self, referencereading: windows_core::Ref<'_, IGameInputReading>, inputkind: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputKind, device: windows_core::Ref<'_, IGameInputDevice>) -> windows_core::Result<IGameInputReading>;);
    impl_com_contract_result_method!(fn GetPreviousReading(&self, referencereading: windows_core::Ref<'_, IGameInputReading>, inputkind: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputKind, device: windows_core::Ref<'_, IGameInputDevice>) -> windows_core::Result<IGameInputReading>;);
    impl_com_contract_result_method!(fn GetTemporalReading(&self, timestamp: u64, device: windows_core::Ref<'_, IGameInputDevice>) -> windows_core::Result<IGameInputReading>;);
    impl_com_contract_result_method!(fn RegisterReadingCallback(&self, device: windows_core::Ref<'_, IGameInputDevice>, inputkind: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputKind, analogthreshold: f32, context: *const core::ffi::c_void, callbackfunc: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputReadingCallback, callbacktoken: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterDeviceCallback(&self, device: windows_core::Ref<'_, IGameInputDevice>, inputkind: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputKind, statusfilter: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputDeviceStatus, enumerationkind: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputEnumerationKind, context: *const core::ffi::c_void, callbackfunc: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputDeviceCallback, callbacktoken: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterSystemButtonCallback(&self, device: windows_core::Ref<'_, IGameInputDevice>, buttonfilter: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputSystemButtons, context: *const core::ffi::c_void, callbackfunc: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputSystemButtonCallback, callbacktoken: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterKeyboardLayoutCallback(&self, device: windows_core::Ref<'_, IGameInputDevice>, context: *const core::ffi::c_void, callbackfunc: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputKeyboardLayoutCallback, callbacktoken: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn StopCallback(&self, callbacktoken: u64););
    impl_com_contract_default_method!(fn UnregisterCallback(&self, callbacktoken: u64, timeoutinmicroseconds: u64) -> bool;);
    impl_com_contract_result_method!(fn CreateDispatcher(&self) -> windows_core::Result<IGameInputDispatcher>;);
    impl_com_contract_result_method!(fn CreateAggregateDevice(&self, inputkind: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputKind) -> windows_core::Result<IGameInputDevice>;);
    impl_com_contract_result_method!(fn FindDeviceFromId(&self, value: *const win32_contract_bindings::Windows::Win32::Foundation::APP_LOCAL_DEVICE_ID) -> windows_core::Result<IGameInputDevice>;);
    impl_com_contract_result_method!(fn FindDeviceFromObject(&self, value: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<IGameInputDevice>;);
    impl_com_contract_result_method!(fn FindDeviceFromPlatformHandle(&self, value: win32_contract_bindings::Windows::Win32::Foundation::HANDLE) -> windows_core::Result<IGameInputDevice>;);
    impl_com_contract_result_method!(fn FindDeviceFromPlatformString(&self, value: &windows_core::PCWSTR) -> windows_core::Result<IGameInputDevice>;);
    impl_com_contract_result_method!(fn EnableOemDeviceSupport(&self, vendorid: u16, productid: u16, interfacenumber: u8, collectionnumber: u8) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn SetFocusPolicy(&self, policy: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputFocusPolicy););
}

impl IGameInputDevice_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn GetDeviceInfo(&self) -> *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputDeviceInfo;);
    impl_com_contract_default_method!(fn GetDeviceStatus(&self) -> win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputDeviceStatus;);
    impl_com_contract_default_method!(fn GetBatteryState(&self, state: *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputBatteryState););
    impl_com_contract_result_method!(fn CreateForceFeedbackEffect(&self, motorindex: u32, params: *const win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputForceFeedbackParams) -> windows_core::Result<IGameInputForceFeedbackEffect>;);
    impl_com_contract_default_method!(fn IsForceFeedbackMotorPoweredOn(&self, motorindex: u32) -> bool;);
    impl_com_contract_default_method!(fn SetForceFeedbackMotorGain(&self, motorindex: u32, mastergain: f32););
    impl_com_contract_result_method!(fn SetHapticMotorState(&self, motorindex: u32, params: *const win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputHapticFeedbackParams) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn SetRumbleState(&self, params: *const win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputRumbleParams););
    impl_com_contract_default_method!(fn SetInputSynchronizationState(&self, enabled: u8););
    impl_com_contract_default_method!(fn SendInputSynchronizationHint(&self););
    impl_com_contract_default_method!(fn PowerOff(&self););
    impl_com_contract_result_method!(fn CreateRawDeviceReport(&self, reportid: u32, reportkind: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputRawDeviceReportKind) -> windows_core::Result<IGameInputRawDeviceReport>;);
    impl_com_contract_result_method!(fn GetRawDeviceFeature(&self, reportid: u32) -> windows_core::Result<IGameInputRawDeviceReport>;);
    impl_com_contract_result_method!(fn SetRawDeviceFeature(&self, report: windows_core::Ref<'_, IGameInputRawDeviceReport>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendRawDeviceOutput(&self, report: windows_core::Ref<'_, IGameInputRawDeviceReport>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendRawDeviceOutputWithResponse(&self, requestreport: windows_core::Ref<'_, IGameInputRawDeviceReport>) -> windows_core::Result<IGameInputRawDeviceReport>;);
    impl_com_contract_result_method!(fn ExecuteRawDeviceIoControl(&self, controlcode: u32, inputbuffersize: usize, inputbuffer: *const core::ffi::c_void, outputbuffersize: usize, outputbuffer: *mut core::ffi::c_void, outputsize: *mut usize) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn AcquireExclusiveRawDeviceAccess(&self, timeoutinmicroseconds: u64) -> bool;);
    impl_com_contract_default_method!(fn ReleaseExclusiveRawDeviceAccess(&self););
}

impl IGameInputDispatcher_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn Dispatch(&self, quotainmicroseconds: u64) -> bool;);
    impl_com_contract_result_method!(fn OpenWaitHandle(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::HANDLE>;);
}

impl IGameInputForceFeedbackEffect_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn GetDevice(&self, device: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::UI::Input::GameInput::IGameInputDevice>););
    impl_com_contract_default_method!(fn GetMotorIndex(&self) -> u32;);
    impl_com_contract_default_method!(fn GetGain(&self) -> f32;);
    impl_com_contract_default_method!(fn SetGain(&self, gain: f32););
    impl_com_contract_default_method!(fn GetParams(&self, params: *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputForceFeedbackParams););
    impl_com_contract_default_method!(fn SetParams(&self, params: *const win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputForceFeedbackParams) -> bool;);
    impl_com_contract_default_method!(fn GetState(&self) -> win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputFeedbackEffectState;);
    impl_com_contract_default_method!(fn SetState(&self, state: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputFeedbackEffectState););
}

impl IGameInputRawDeviceReport_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn GetDevice(&self, device: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::UI::Input::GameInput::IGameInputDevice>););
    impl_com_contract_default_method!(fn GetReportInfo(&self) -> *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputRawDeviceReportInfo;);
    impl_com_contract_default_method!(fn GetRawDataSize(&self) -> usize;);
    impl_com_contract_default_method!(fn GetRawData(&self, buffersize: usize, buffer: *mut core::ffi::c_void) -> usize;);
    impl_com_contract_default_method!(fn SetRawData(&self, buffersize: usize, buffer: *const core::ffi::c_void) -> bool;);
    impl_com_contract_default_method!(fn GetItemValue(&self, itemindex: u32, value: *mut i64) -> bool;);
    impl_com_contract_default_method!(fn SetItemValue(&self, itemindex: u32, value: i64) -> bool;);
    impl_com_contract_default_method!(fn ResetItemValue(&self, itemindex: u32) -> bool;);
    impl_com_contract_default_method!(fn ResetAllItems(&self) -> bool;);
}

impl IGameInputReading_Impl for HardContractMock_Impl {
    impl_com_contract_default_method!(fn GetInputKind(&self) -> win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputKind;);
    impl_com_contract_default_method!(fn GetSequenceNumber(&self, inputkind: win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputKind) -> u64;);
    impl_com_contract_default_method!(fn GetTimestamp(&self) -> u64;);
    impl_com_contract_default_method!(fn GetDevice(&self, device: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::UI::Input::GameInput::IGameInputDevice>););
    impl_com_contract_default_method!(fn GetRawReport(&self, report: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::UI::Input::GameInput::IGameInputRawDeviceReport>) -> bool;);
    impl_com_contract_default_method!(fn GetControllerAxisCount(&self) -> u32;);
    impl_com_contract_default_method!(fn GetControllerAxisState(&self, statearraycount: u32, statearray: *mut f32) -> u32;);
    impl_com_contract_default_method!(fn GetControllerButtonCount(&self) -> u32;);
    impl_com_contract_default_method!(fn GetControllerButtonState(&self, statearraycount: u32, statearray: *mut bool) -> u32;);
    impl_com_contract_default_method!(fn GetControllerSwitchCount(&self) -> u32;);
    impl_com_contract_default_method!(fn GetControllerSwitchState(&self, statearraycount: u32, statearray: *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputSwitchPosition) -> u32;);
    impl_com_contract_default_method!(fn GetKeyCount(&self) -> u32;);
    impl_com_contract_default_method!(fn GetKeyState(&self, statearraycount: u32, statearray: *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputKeyState) -> u32;);
    impl_com_contract_default_method!(fn GetMouseState(&self, state: *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputMouseState) -> bool;);
    impl_com_contract_default_method!(fn GetTouchCount(&self) -> u32;);
    impl_com_contract_default_method!(fn GetTouchState(&self, statearraycount: u32, statearray: *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputTouchState) -> u32;);
    impl_com_contract_default_method!(fn GetMotionState(&self, state: *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputMotionState) -> bool;);
    impl_com_contract_default_method!(fn GetArcadeStickState(&self, state: *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputArcadeStickState) -> bool;);
    impl_com_contract_default_method!(fn GetFlightStickState(&self, state: *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputFlightStickState) -> bool;);
    impl_com_contract_default_method!(fn GetGamepadState(&self, state: *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputGamepadState) -> bool;);
    impl_com_contract_default_method!(fn GetRacingWheelState(&self, state: *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputRacingWheelState) -> bool;);
    impl_com_contract_default_method!(fn GetUiNavigationState(&self, state: *mut win32_contract_bindings::Windows::Win32::UI::Input::GameInput::GameInputUiNavigationState) -> bool;);
}

impl IRadialControllerConfigurationInterop_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetForWindow(&self, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IRadialControllerIndependentInputSourceInterop_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateForWindow(&self, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IRadialControllerInterop_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateForWindow(&self, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl INotificationActivationCallback_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Activate(&self, appusermodelid: &windows_core::PCWSTR, invokedargs: &windows_core::PCWSTR, data: *const win32_contract_bindings::Windows::Win32::UI::Notifications::NOTIFICATION_USER_INPUT_DATA, count: u32) -> windows_core::Result<()>;);
}

impl IAttachmentExecute2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SaveNoVirusCheck(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveWithUINoVirusCheck(&self, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
}

impl IAttachmentExecute_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SetClientTitle(&self, psztitle: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetClientGuid(&self, guid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetLocalPath(&self, pszlocalpath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetFileName(&self, pszfilename: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSource(&self, pszsource: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetReferrer(&self, pszreferrer: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CheckPolicy(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Prompt(&self, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, prompt: win32_contract_bindings::Windows::Win32::UI::Shell::ATTACHMENT_PROMPT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::UI::Shell::ATTACHMENT_ACTION>;);
    impl_com_contract_result_method!(fn Save(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Execute(&self, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, pszverb: &windows_core::PCWSTR, phprocess: *mut win32_contract_bindings::Windows::Win32::Foundation::HANDLE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveWithUI(&self, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ClearClientState(&self) -> windows_core::Result<()>;);
}

impl IObjectWithPackageFullName_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetPackageFullName(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IStaticVerbProvider_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn IsVerbSupported(&self, verbname: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL>;);
}

impl IObjectArray_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetAt(&self, uiindex: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IObjectCollection_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn AddObject(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddFromArray(&self, poasource: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::UI::Shell::Common::IObjectArray>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveObjectAt(&self, uiindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
}

impl IBitmapData_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CopyBytesTo(&self, sourceoffsetinbytes: u32, maxbytestocopy: u32, pvbytes: *mut u8, numberofbytescopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStride(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetBitmapDescription(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::BitmapDescription>;);
    impl_com_contract_result_method!(fn GetSourceBitmapDescription(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::BitmapDescription>;);
}

impl IVisualTreeService_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn AdviseVisualTreeChange(&self, pcallback: windows_core::Ref<'_, IVisualTreeServiceCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnadviseVisualTreeChange(&self, pcallback: windows_core::Ref<'_, IVisualTreeServiceCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEnums(&self, pcount: *mut u32, ppenums: *mut *mut win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::EnumType) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateInstance(&self, typename: &windows_core::BSTR, value: &windows_core::BSTR) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetPropertyValuesChain(&self, instancehandle: u64, psourcecount: *mut u32, pppropertysources: *mut *mut win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::PropertyChainSource, ppropertycount: *mut u32, pppropertyvalues: *mut *mut win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::PropertyChainValue) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProperty(&self, instancehandle: u64, value: u64, propertyindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ClearProperty(&self, instancehandle: u64, propertyindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCollectionCount(&self, instancehandle: u64) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetCollectionElements(&self, instancehandle: u64, startindex: u32, pelementcount: *mut u32, ppelementvalues: *mut *mut win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::CollectionElementValue) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddChild(&self, parent: u64, child: u64, index: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveChild(&self, parent: u64, index: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ClearChildren(&self, parent: u64) -> windows_core::Result<()>;);
}

impl IVisualTreeService2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetPropertyIndex(&self, object: u64, propertyname: &windows_core::PCWSTR) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetProperty(&self, object: u64, propertyindex: u32) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn ReplaceResource(&self, resourcedictionary: u64, key: u64, newvalue: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RenderTargetBitmap(&self, handle: u64, options: win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::RenderTargetBitmapOptions, maxpixelwidth: u32, maxpixelheight: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::IBitmapData>;);
}

impl IVisualTreeService3_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn ResolveResource(&self, resourcecontext: u64, resourcename: &windows_core::PCWSTR, resourcetype: win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::ResourceType, propertyindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDictionaryItem(&self, dictionaryhandle: u64, resourcename: &windows_core::PCWSTR, resourceisimplicitstyle: windows_core::BOOL) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn AddDictionaryItem(&self, dictionaryhandle: u64, resourcekey: u64, resourcehandle: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveDictionaryItem(&self, dictionaryhandle: u64, resourcekey: u64) -> windows_core::Result<()>;);
}

impl IVisualTreeServiceCallback_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn OnVisualTreeChange(&self, relation: &win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::ParentChildRelation, element: &win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::VisualElement, mutationtype: win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::VisualMutationType) -> windows_core::Result<()>;);
}

impl IVisualTreeServiceCallback2_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn OnElementStateChanged(&self, element: u64, elementstate: win32_contract_bindings::Windows::Win32::UI::Xaml::Diagnostics::VisualElementState, context: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IXamlDiagnostics_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn GetDispatcher(&self) -> windows_core::Result<windows_core::IInspectable>;);
    impl_com_contract_result_method!(fn GetUiLayer(&self) -> windows_core::Result<windows_core::IInspectable>;);
    impl_com_contract_result_method!(fn GetApplication(&self) -> windows_core::Result<windows_core::IInspectable>;);
    impl_com_contract_result_method!(fn GetIInspectableFromHandle(&self, instancehandle: u64) -> windows_core::Result<windows_core::IInspectable>;);
    impl_com_contract_result_method!(fn GetHandleFromIInspectable(&self, pinstance: windows_core::Ref<'_, windows_core::IInspectable>) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn HitTest(&self, rect: &win32_contract_bindings::Windows::Win32::Foundation::RECT, pcount: *mut u32, ppinstancehandles: *mut *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterInstance(&self, pinstance: windows_core::Ref<'_, windows_core::IInspectable>) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetInitializationData(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IDocObjectService_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn FireBeforeNavigate2(&self, pdispatch: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, lpszurl: &windows_core::PCWSTR, dwflags: u32, lpszframename: &windows_core::PCWSTR, ppostdata: *const u8, cbpostdata: u32, lpszheaders: &windows_core::PCWSTR, fplaynavsound: windows_core::BOOL) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn FireNavigateComplete2(&self, phtmlwindow2: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FireDownloadBegin(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FireDownloadComplete(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FireDocumentComplete(&self, phtmlwindow: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdateDesktopComponent(&self, phtmlwindow: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPendingUrl(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ActiveElementChanged(&self, phtmlelement: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUrlSearchComponent(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn IsErrorUrl(&self, lpszurl: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL>;);
}

impl IExtensionValidation_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn Validate(&self, extensionguid: *const windows_core::GUID, extensionmodulepath: &windows_core::PCWSTR, extensionfileversionms: u32, extensionfileversionls: u32, htmldocumenttop: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument2>, htmldocumentsubframe: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument2>, htmlelement: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>, contexts: win32_contract_bindings::Windows::Win32::Web::InternetExplorer::ExtensionValidationContexts) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::InternetExplorer::ExtensionValidationResults>;);
    impl_com_contract_result_method!(fn DisplayName(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl ITridentTouchInputSite_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn SetManipulationMode(&self, mstouchaction: win32_contract_bindings::Windows::Win32::Web::MsHtml::styleMsTouchAction) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ZoomToPoint(&self, x: i32, y: i32) -> windows_core::Result<()>;);
}

impl IViewObjectPresentFlipSite_Impl for HardContractMock_Impl {
    impl_com_contract_result_method!(fn CreateSurfacePresenterFlip(&self, pdevice: windows_core::Ref<'_, windows_core::IUnknown>, width: u32, height: u32, backbuffercount: u32, format: win32_contract_bindings::Windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT, mode: win32_contract_bindings::Windows::Win32::Web::MsHtml::VIEW_OBJECT_ALPHA_MODE) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::InternetExplorer::ISurfacePresenterFlip>;);
    impl_com_contract_result_method!(fn GetDeviceLuid(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::LUID>;);
    impl_com_contract_result_method!(fn EnterFullScreen(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ExitFullScreen(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsFullScreen(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetBoundingRect(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::RECT>;);
    impl_com_contract_result_method!(fn GetMetrics(&self, ppos: *mut win32_contract_bindings::Windows::Win32::Foundation::POINT, psize: *mut win32_contract_bindings::Windows::Win32::Foundation::SIZE, pscalex: *mut f32, pscaley: *mut f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFullScreenSize(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::SIZE>;);
}

#[derive(Default)]
struct ScopedHardContractMock {
    invocations: AtomicUsize,
}

impl ScopedHardContractMock {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl ISpNotifyCallback_Impl for ScopedHardContractMock {
    impl_com_contract_result_method!(fn NotifyCallback(&self, wparam: win32_contract_bindings::Windows::Win32::Foundation::WPARAM, lparam: win32_contract_bindings::Windows::Win32::Foundation::LPARAM) -> windows_core::Result<()>;);
}

impl ISpTask_Impl for ScopedHardContractMock {
    impl_com_contract_result_method!(fn Execute(&self, pvtaskdata: *mut core::ffi::c_void, pfcontinueprocessing: *const i32) -> windows_core::Result<()>;);
}

impl ISpThreadTask_Impl for ScopedHardContractMock {
    impl_com_contract_result_method!(fn InitThread(&self, pvtaskdata: *mut core::ffi::c_void, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ThreadProc(&self, pvtaskdata: *mut core::ffi::c_void, hexitthreadevent: win32_contract_bindings::Windows::Win32::Foundation::HANDLE, hnotifyevent: win32_contract_bindings::Windows::Win32::Foundation::HANDLE, hwndworker: win32_contract_bindings::Windows::Win32::Foundation::HWND, pfcontinueprocessing: *const i32) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn WindowMessage(&self, pvtaskdata: *mut core::ffi::c_void, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, msg: u32, wparam: win32_contract_bindings::Windows::Win32::Foundation::WPARAM, lparam: win32_contract_bindings::Windows::Win32::Foundation::LPARAM) -> win32_contract_bindings::Windows::Win32::Foundation::LRESULT;);
}

impl IVssCreateWriterMetadata_Impl for ScopedHardContractMock {
    impl_com_contract_result_method!(fn AddIncludeFiles(&self, wszpath: &windows_core::PCWSTR, wszfilespec: &windows_core::PCWSTR, brecursive: u8, wszalternatelocation: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddExcludeFiles(&self, wszpath: &windows_core::PCWSTR, wszfilespec: &windows_core::PCWSTR, brecursive: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddComponent(&self, ct: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, wszcaption: &windows_core::PCWSTR, pbicon: *const u8, cbicon: u32, brestoremetadata: u8, bnotifyonbackupcomplete: u8, bselectable: u8, bselectableforrestore: u8, dwcomponentflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddDatabaseFiles(&self, wszlogicalpath: &windows_core::PCWSTR, wszdatabasename: &windows_core::PCWSTR, wszpath: &windows_core::PCWSTR, wszfilespec: &windows_core::PCWSTR, dwbackuptypemask: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddDatabaseLogFiles(&self, wszlogicalpath: &windows_core::PCWSTR, wszdatabasename: &windows_core::PCWSTR, wszpath: &windows_core::PCWSTR, wszfilespec: &windows_core::PCWSTR, dwbackuptypemask: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddFilesToFileGroup(&self, wszlogicalpath: &windows_core::PCWSTR, wszgroupname: &windows_core::PCWSTR, wszpath: &windows_core::PCWSTR, wszfilespec: &windows_core::PCWSTR, brecursive: u8, wszalternatelocation: &windows_core::PCWSTR, dwbackuptypemask: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetRestoreMethod(&self, method: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_RESTOREMETHOD_ENUM, wszservice: &windows_core::PCWSTR, wszuserprocedure: &windows_core::PCWSTR, writerrestore: win32_contract_bindings::Windows::Win32::Storage::Vss::VSS_WRITERRESTORE_ENUM, brebootrequired: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddAlternateLocationMapping(&self, wszsourcepath: &windows_core::PCWSTR, wszsourcefilespec: &windows_core::PCWSTR, brecursive: u8, wszdestination: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddComponentDependency(&self, wszforlogicalpath: &windows_core::PCWSTR, wszforcomponentname: &windows_core::PCWSTR, onwriterid: &windows_core::GUID, wszonlogicalpath: &windows_core::PCWSTR, wszoncomponentname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetBackupSchema(&self, dwschemamask: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDocument(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Data::Xml::MsXml::IXMLDOMDocument>;);
    impl_com_contract_result_method!(fn SaveAsXML(&self, pbstrxml: *mut windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IVssWriterComponents_Impl for ScopedHardContractMock {
    impl_com_contract_result_method!(fn GetComponentCount(&self, pccomponents: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetWriterInfo(&self, pidinstance: *mut windows_core::GUID, pidwriter: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetComponent(&self, icomponent: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Storage::Vss::IVssComponent>;);
}

impl IMemoryAllocator_Impl for ScopedHardContractMock {
    impl_com_contract_default_method!(fn Allocate(&self, cbsize: u32) -> *mut core::ffi::c_void;);
    impl_com_contract_default_method!(fn Free(&self, pv: *mut core::ffi::c_void););
}

impl IDebugFAEntryTags_Impl for ScopedHardContractMock {
    impl_com_contract_default_method!(fn GetType(&self, tag: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::DEBUG_FLR_PARAM_TYPE) -> win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::FA_ENTRY_TYPE;);
    impl_com_contract_result_method!(fn SetType(&self, tag: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::DEBUG_FLR_PARAM_TYPE, entrytype: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::FA_ENTRY_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperties(&self, tag: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::DEBUG_FLR_PARAM_TYPE, name: windows_core::PSTR, namesize: *mut u32, description: windows_core::PSTR, descsize: *mut u32, flags: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProperties(&self, tag: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::DEBUG_FLR_PARAM_TYPE, name: &windows_core::PCSTR, description: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetTagByName(&self, pluginid: &windows_core::PCSTR, tagname: &windows_core::PCSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::DEBUG_FLR_PARAM_TYPE>;);
    impl_com_contract_default_method!(fn IsValidTagToSet(&self, tag: win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::Extensions::DEBUG_FLR_PARAM_TYPE) -> windows_core::BOOL;);
}

impl IUMS_Impl for ScopedHardContractMock {
    impl_com_contract_default_method!(fn SqlUmsSuspend(&self, ticks: u32););
    impl_com_contract_default_method!(fn SqlUmsYield(&self, ticks: u32););
    impl_com_contract_default_method!(fn SqlUmsSwitchPremptive(&self););
    impl_com_contract_default_method!(fn SqlUmsSwitchNonPremptive(&self););
    impl_com_contract_default_method!(fn SqlUmsFIsPremptive(&self) -> windows_core::BOOL;);
}

impl IRoMetaDataLocator_Impl for ScopedHardContractMock {
    impl_com_contract_result_method!(fn Locate(&self, nameelement: &windows_core::PCWSTR, metadatadestination: windows_core::Ref<'_, IRoSimpleMetaDataBuilder>) -> windows_core::Result<()>;);
}

impl IRoSimpleMetaDataBuilder_Impl for ScopedHardContractMock {
    impl_com_contract_result_method!(fn SetWinRtInterface(&self, iid: &windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDelegate(&self, iid: &windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetInterfaceGroupSimpleDefault(&self, name: &windows_core::PCWSTR, defaultinterfacename: &windows_core::PCWSTR, defaultinterfaceiid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetInterfaceGroupParameterizedDefault(&self, name: &windows_core::PCWSTR, elementcount: u32, defaultinterfacenameelements: *const windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetRuntimeClassSimpleDefault(&self, name: &windows_core::PCWSTR, defaultinterfacename: &windows_core::PCWSTR, defaultinterfaceiid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetRuntimeClassParameterizedDefault(&self, name: &windows_core::PCWSTR, elementcount: u32, defaultinterfacenameelements: *const windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetStruct(&self, name: &windows_core::PCWSTR, numfields: u32, fieldtypenames: *const windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEnum(&self, name: &windows_core::PCWSTR, basetype: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetParameterizedInterface(&self, piid: &windows_core::GUID, numargs: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetParameterizedDelegate(&self, piid: &windows_core::GUID, numargs: u32) -> windows_core::Result<()>;);
}

#[test]
fn hard_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(HardContractMock::default());
    let scoped = ScopedHardContractMock::default();
    unsafe {
        {
            let interface = object.as_interface::<windows_core::IUnknown>();
            let added = (interface.vtable().AddRef)(interface.as_raw());
            let released = (interface.vtable().Release)(interface.as_raw());
            assert!(added > 1 && released > 0);
        }
        {
            let interface = object.as_interface::<windows_core::IInspectable>();
            let mut iid_count = 0u32;
            let mut iid_values = core::ptr::null_mut::<windows_core::GUID>();
            assert_eq!(
                (interface.vtable().GetIids)(interface.as_raw(), &mut iid_count, &mut iid_values),
                windows_core::HRESULT(0)
            );
            let mut class_name = core::ptr::null_mut::<core::ffi::c_void>();
            assert_eq!(
                (interface.vtable().GetRuntimeClassName)(interface.as_raw(), &mut class_name),
                windows_core::HRESULT(0)
            );
            let mut trust_level = 0i32;
            assert_eq!(
                (interface.vtable().GetTrustLevel)(interface.as_raw(), &mut trust_level),
                windows_core::HRESULT(0)
            );
        }
        {
            let interface = object.as_interface::<ICreateDeviceAccessAsync>();
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Wait)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().GetResult)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDeviceIoControl>();
            let _ = (interface.vtable().DeviceIoControlSync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeviceIoControlAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelOperation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDeviceRequestCompletionCallback>();
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICloneViewHelper>();
            let _ = (interface.vtable().GetConnectedIDs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActiveTopology)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetActiveTopology)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewHelper>();
            let _ = (interface.vtable().GetConnectedIDs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActiveTopology)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetActiveTopology)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw());
            let _ = (interface.vtable().SetConfiguration)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProceedOnNewConfiguration)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IApoAcousticEchoCancellation2>();
            let _ = (interface.vtable().GetDesiredReferenceStreamProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IApoAcousticEchoCancellation>();
        }
        {
            let interface = object.as_interface::<IAudioProcessingObjectPreferredFormatSupport>();
            let _ = (interface.vtable().GetPreferredInputFormat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreferredOutputFormat)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLGraphBuilder>();
            let _ = (interface.vtable().BuildFromXML)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveToXML)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BuildFromXMLFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDevice4>();
            let _ = (interface.vtable().CreateVideoEncoderHeap1)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDevice3>();
            let _ = (interface.vtable().CreateVideoEncoder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoEncoderHeap)(interface.as_raw(), Default::default(), Default::default(), Default::default());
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
            let interface = object.as_interface::<ID3D12VideoDevice1>();
            let _ = (interface.vtable().CreateVideoMotionEstimator)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoMotionVectorHeap)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoDevice>();
            let _ = (interface.vtable().CheckFeatureSupport)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoDecoder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoDecoderHeap)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateVideoProcessor)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoEncodeCommandList4>();
            let _ = (interface.vtable().EncodeFrame1)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveEncoderOutputMetadata1)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveInputParamLayout)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoEncodeCommandList3>();
            let _ = (interface.vtable().Barrier)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoEncodeCommandList2>();
            let _ = (interface.vtable().EncodeFrame)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveEncoderOutputMetadata)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ID3D12VideoEncodeCommandList1>();
            let _ = (interface.vtable().InitializeExtensionCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteExtensionCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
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
            let interface = object.as_interface::<ID3D12VideoEncoderHeap1>();
            let _ = (interface.vtable().GetPow2DownscaleFactor)(interface.as_raw());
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
            let interface = object.as_interface::<ID3D12Pageable>();
        }
        {
            let interface = object.as_interface::<IMFDXGICrossAdapterBuffer>();
            let _ = (interface.vtable().GetResourceForDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSubresourceIndexForDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUnknownForDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUnknownForDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFDeviceTransform2>();
            let _ = (interface.vtable().GetTransformAttributes)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IMFFaceDetectionTransform>();
            let _ = (interface.vtable().SetDetectionCallback)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearDetectionCallback)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFFaceDetectionTransformCallback>();
            let _ = (interface.vtable().OnFaceDetectionResult)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMFMediaEngineVideoRendererEffect>();
            let _ = (interface.vtable().SetEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearEffect)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDODownload>();
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().Finalize)(interface.as_raw());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDODownloadStatusCallback>();
            let _ = (interface.vtable().OnStatusChange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOManager>();
            let _ = (interface.vtable().CreateDownload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumDownloads)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProofOfPossessionCookieInfoManager3>();
            let _ = (interface.vtable().GetCookieInfoForUriWithOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProofOfPossessionCookieInfoManager4>();
            let _ = (interface.vtable().GetCookieInfoForUriWithUserAgentId)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCookieInfoWithUriAndUserAgentIdForAccount)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IContentPrefetcherTaskTrigger>();
            let _ = (interface.vtable().TriggerContentPrefetcherTask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRegisteredForContentPrefetch)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICcgDomainAuthCredentials>();
            let _ = (interface.vtable().GetPasswordCredentials)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<EXPERIMENTAL_IPluginAuthenticator>();
            let _ = (interface.vtable().EXPERIMENTAL_PluginMakeCredential)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EXPERIMENTAL_PluginGetAssertion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EXPERIMENTAL_PluginCancelOperation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPluginAuthenticator>();
            let _ = (interface.vtable().MakeCredential)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAssertion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelOperation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLockStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEffectivePermission>();
            let _ = (interface.vtable().GetEffectivePermission)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEffectivePermission2>();
            let _ = (interface.vtable().ComputeEffectivePermissionWithSecondarySecurity)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISecurityInformation>();
            let _ = (interface.vtable().GetObjectInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSecurity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSecurity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAccessRights)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MapGeneric)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInheritTypes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PropertySheetPageCallback)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISecurityInformation2>();
            let _ = (interface.vtable().IsDaclCanonical)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LookupSids)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISecurityInformation3>();
            let _ = (interface.vtable().GetFullResourceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenElevatedEditor)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISecurityInformation4>();
            let _ = (interface.vtable().GetSecondarySecurity)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISecurityObjectTypeInfo>();
            let _ = (interface.vtable().GetInheritSource)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISceSvcAttachmentData>();
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FreeBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloseHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISceSvcAttachmentPersistInfo>();
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsDirty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeBuffer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsolatedAppLauncher>();
            let _ = (interface.vtable().Launch)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsolatedProcessLauncher>();
            let _ = (interface.vtable().LaunchProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShareDirectory)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContainerGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllowSetForegroundAccess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsContainerRunning)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsolatedProcessLauncher2>();
            let _ = (interface.vtable().LaunchProcess2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITpmVirtualSmartCardManager>();
            let _ = (interface.vtable().CreateVirtualSmartCard)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DestroyVirtualSmartCard)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITpmVirtualSmartCardManager2>();
            let _ = (interface.vtable().CreateVirtualSmartCardWithPinPolicy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITpmVirtualSmartCardManager3>();
            let _ = (interface.vtable().CreateVirtualSmartCardWithAttestation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITpmVirtualSmartCardManagerStatusCallback>();
            let _ = (interface.vtable().ReportProgress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportError)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFilter>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChunk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BindRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPhraseSink>();
            let _ = (interface.vtable().PutSmallPhrase)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PutPhrase)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPixelFilter>();
            let _ = (interface.vtable().GetImageInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPixelsForImage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBlockMapFile2>();
            let _ = (interface.vtable().GetBlockSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBlockMapFile>();
            let _ = (interface.vtable().GetBlocks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocalFileHeaderSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUncompressedSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ValidateFileHash)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleFactory3>();
            let _ = (interface.vtable().CreateBundleReaderFromSourceUri)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleReader2>();
            let _ = (interface.vtable().GetPayloadPackageReader)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxFactory4>();
            let _ = (interface.vtable().CreatePackageReaderFromSourceUri)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxFile2>();
            let _ = (interface.vtable().GetBlockSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxFile>();
            let _ = (interface.vtable().GetCompressionOption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssBackupComponents>();
            let _ = (interface.vtable().GetWriterComponentsCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWriterComponents)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeForBackup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackupState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeForRestore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRestoreState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GatherWriterMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWriterMetadataCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWriterMetadata)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FreeWriterMetadata)(interface.as_raw());
            let _ = (interface.vtable().AddComponent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PrepareForBackup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AbortBackup)(interface.as_raw());
            let _ = (interface.vtable().GatherWriterStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWriterStatusCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeWriterStatus)(interface.as_raw());
            let _ = (interface.vtable().GetWriterStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBackupSucceeded)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBackupOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSelectedForRestore)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRestoreOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAdditionalRestores)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPreviousBackupStamp)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveAsXML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackupComplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAlternativeLocationMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddRestoreSubcomponent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFileRestoreStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddNewTarget)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRangesFilePath)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreRestore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostRestore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartSnapshotSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddToSnapshotSet)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DoSnapshotSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteSnapshots)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ImportSnapshots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BreakSnapshotSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSnapshotProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Query)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsVolumeSupported)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisableWriterClasses)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnableWriterClasses)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisableWriterInstances)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ExposeSnapshot)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RevertToSnapshot)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryRevertStatus)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssBackupComponentsEx>();
            let _ = (interface.vtable().GetWriterMetadataEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSelectedForRestoreEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssBackupComponentsEx2>();
            let _ = (interface.vtable().UnexposeSnapshot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthoritativeRestore)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRollForward)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRestoreName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BreakSnapshotSetEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreFastRecovery)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FastRecovery)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssBackupComponentsEx3>();
            let _ = (interface.vtable().GetWriterStatusEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSnapshotToRecoverySet)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RecoverSet)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSessionId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssBackupComponentsEx4>();
            let _ = (interface.vtable().GetRootAndLogicalPrefixPaths)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssExamineWriterMetadata>();
            let _ = (interface.vtable().GetIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFileCounts)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIncludeFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExcludeFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetComponent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRestoreMethod)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAlternateLocationMapping)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBackupSchema)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveAsXML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadFromXML)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssExamineWriterMetadataEx>();
            let _ = (interface.vtable().GetIdentityEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssExamineWriterMetadataEx2>();
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExcludeFromSnapshotCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExcludeFromSnapshotFile)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssWMComponent>();
            let _ = (interface.vtable().GetComponentInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeComponentInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDatabaseFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDatabaseLogFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDependency)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPackagedComSyntaxSupport>();
            let _ = (interface.vtable().GetSupportedVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMarshal>();
            let _ = (interface.vtable().GetUnmarshalClass)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMarshalSizeMax)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MarshalInterface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnmarshalInterface)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseMarshalData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisconnectObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMarshalingStream>();
            let _ = (interface.vtable().GetMarshalingContextAttribute)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStream>();
            let _ = (interface.vtable().Seek)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyTo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Revert)(interface.as_raw());
            let _ = (interface.vtable().LockRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Stat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISequentialStream>();
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDummyHICONIncluder>();
            let _ = (interface.vtable().Dummy)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IThumbnailExtractor>();
            let _ = (interface.vtable().ExtractThumbnail)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnFileUpdated)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActionEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IActionQueryConcept>();
            let _ = (interface.vtable().EnumerateActions)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IActionableConcept>();
            let _ = (interface.vtable().EnumerateActions)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IConstructableConcept>();
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelManager3>();
            let _ = (interface.vtable().AcquireFilteredSubNamespace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateNamedModels)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelManager2>();
            let _ = (interface.vtable().AcquireSubNamespace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypedIntrinsicObjectEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelManager>();
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().CreateNoValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateErrorObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypedObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypedObjectReference)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSyntheticObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateDataModelObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateIntrinsicObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypedIntrinsicObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModelForTypeSignature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModelForType)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterModelForTypeSignature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterModelForTypeSignature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterExtensionForTypeSignature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterExtensionForTypeSignature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateMetadataStore)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRootNamespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterNamedModel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterNamedModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AcquireNamedModel)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelManager4>();
            let _ = (interface.vtable().CreateSyntheticObjectFromKeyStore)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScript2>();
            let _ = (interface.vtable().GetScriptFullFilePathName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScriptFullFilePathName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScript>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Populate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unlink)(interface.as_raw());
            let _ = (interface.vtable().IsInvocable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InvokeMain)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugClient9>();
            let _ = (interface.vtable().AttachKernel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIds)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenDumpFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteDumpFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectSession)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TerminateProcesses)(interface.as_raw());
            let _ = (interface.vtable().DetachProcesses)(interface.as_raw());
            let _ = (interface.vtable().EndSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExitCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DispatchCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExitDispatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FlushCallbacks)(interface.as_raw());
            let _ = (interface.vtable().WriteDumpFile2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitForProcessServerEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsKernelDebuggerEnabled)(interface.as_raw());
            let _ = (interface.vtable().TerminateCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().DetachCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().AbandonCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttachWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenDumpFileWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteDumpFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberDumpFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDumpFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDumpFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachKernelWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptionsWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptionsWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServerWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServerWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServerWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServersWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefixWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefixWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentityWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentityWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateProcess2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcess2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PushOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PushOutputLinePrefixWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PopOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberEventCallbacks)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetQuitLockString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuitLockString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuitLockStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuitLockStringWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventContextCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenDumpFileWide2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenDumpDirectoryWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenDumpDirectory)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostBaseClass2>();
            let _ = (interface.vtable().IsVirtual)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVirtualBaseOffsetLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostBaseClass>();
            let _ = (interface.vtable().GetOffset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbol>();
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateChildren)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContainingModule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompareAgainst)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostContext2>();
            let _ = (interface.vtable().GetAddressSpaceRelation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostContext>();
            let _ = (interface.vtable().IsEqualTo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostContextAlternator>();
            let _ = (interface.vtable().SwitchTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SwitchBack)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDebugHostContextControl>();
            let _ = (interface.vtable().SwitchTo)(interface.as_raw());
            let _ = (interface.vtable().GetContextAlternator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostContextExtensibility>();
            let _ = (interface.vtable().HasExtensionData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadExtensionData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CloneContextForModification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloneContextWithModification)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostContextExtension>();
            let _ = (interface.vtable().AddExtensionData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FinalizeContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostContextTargetComposition>();
            let _ = (interface.vtable().GetServiceManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceProcess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceThread)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostEvaluator3>();
            let _ = (interface.vtable().Compare)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostEvaluator2>();
            let _ = (interface.vtable().AssignTo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostEvaluator>();
            let _ = (interface.vtable().EvaluateExpression)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EvaluateExtendedExpression)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostExtensibility2>();
            let _ = (interface.vtable().CreateFunctionAliasWithMetadata)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostExtensibility>();
            let _ = (interface.vtable().CreateFunctionAlias)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DestroyFunctionAlias)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostExtensibility3>();
            let _ = (interface.vtable().ExtendHostContext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryHostContextExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseHostContextExtension)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostField2>();
            let _ = (interface.vtable().GetContainingType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostField>();
            let _ = (interface.vtable().GetLocationKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostFunctionIntrospection>();
            let _ = (interface.vtable().EnumerateLocalsDetails)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateInlineFunctionsByRVA)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindContainingCodeRangeByRVA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSourceLocationByRVA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostFunctionIntrospection2>();
            let _ = (interface.vtable().EnumerateLocalsDetailsEx)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostFunctionIntrospection3>();
            let _ = (interface.vtable().IsNoReturnFunction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostFunctionIntrospection4>();
            let _ = (interface.vtable().GetPrologueRange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEpilogueRange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostFunctionLocalDetails>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateStorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocalKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetArgumentPosition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostFunctionLocalDetails2>();
            let _ = (interface.vtable().IsInlineScope)(interface.as_raw());
            let _ = (interface.vtable().GetInlinedFunction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostFunctionLocalDetailsEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostFunctionLocalStorage>();
            let _ = (interface.vtable().GetValidRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStorageKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRegister)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostFunctionLocalStorage2>();
            let _ = (interface.vtable().GetExtendedRegisterAddressInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostFunctionLocalStorageEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostMemory3>();
            let _ = (interface.vtable().CanonicalizeLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostMemory2>();
            let _ = (interface.vtable().LinearizeLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostMemory>();
            let _ = (interface.vtable().ReadBytes)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteBytes)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadPointers)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePointers)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisplayStringForLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostMemory4>();
            let _ = (interface.vtable().GetPhysicalAddressLocation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsPhysicalAddressLocation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostMemory5>();
            let _ = (interface.vtable().ReadIntrinsics)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadOrdinalIntrinsics)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostModule3>();
            let _ = (interface.vtable().GetRange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostModule2>();
            let _ = (interface.vtable().FindContainingSymbolByRVA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostModule>();
            let _ = (interface.vtable().GetImageName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBaseLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindTypeByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSymbolByRVA)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSymbolByName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostModule4>();
            let _ = (interface.vtable().FindTypeByName2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostModule5>();
            let _ = (interface.vtable().GetPrimaryCompilerInformation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostModule6>();
            let _ = (interface.vtable().GetArchitectureByRVA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostStatus2>();
            let _ = (interface.vtable().SetUserInterrupt)(interface.as_raw());
            let _ = (interface.vtable().ClearUserInterrupt)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDebugHostStatus>();
            let _ = (interface.vtable().PollUserInterrupt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbol3>();
            let _ = (interface.vtable().GetCompilerInformation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbol2>();
            let _ = (interface.vtable().GetLanguage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbolSubstitutionEnumerator>();
            let _ = (interface.vtable().GetNextWithSubstitutionText)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbolEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbols2>();
            let _ = (interface.vtable().DemangleSymbolName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbols>();
            let _ = (interface.vtable().CreateModuleSignature)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypeSignature)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypeSignatureForModuleRange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateModules)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindModuleByName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindModuleByLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMostDerivedObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbols3>();
            let _ = (interface.vtable().CreateModuleSignature2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypeSignatureForModuleRange2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbolsTargetComposition>();
            let _ = (interface.vtable().GetTypeForServiceType)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostTaggedUnionRangeEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostType3>();
            let _ = (interface.vtable().GetContainingType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostType2>();
            let _ = (interface.vtable().IsTypedef)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypedefBaseType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypedefFinalBaseType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionVarArgsKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionInstancePointerType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostType>();
            let _ = (interface.vtable().GetTypeKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBaseType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHashCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIntrinsicType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBitField)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPointerKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMemberType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreatePointerTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetArrayDimensionality)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetArrayDimensions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateArrayOf)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionCallingConvention)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionReturnType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionParameterTypeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionParameterTypeAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsGeneric)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGenericArgumentCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGenericArgumentAt)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostType4>();
            let _ = (interface.vtable().GetExtendedArrayHeaderSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtendedArrayDimensions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUDTKind)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostType5>();
            let _ = (interface.vtable().IsBaseTypeOf)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostType6>();
            let _ = (interface.vtable().GetTaggedUnionTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTaggedUnionTagRanges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpcastToTaggedUnionType)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDeconstructableConcept>();
            let _ = (interface.vtable().GetConstructableModelName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConstructorArgumentCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConstructorArguments)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFilteredNamespacePropertyToken>();
            let _ = (interface.vtable().RemoveFilter)(interface.as_raw());
            let _ = (interface.vtable().GetFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TrySetFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IModelObject2>();
            let _ = (interface.vtable().EnumerateOwnKeyValues)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateOwnKeys)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateOwnKeyReferences)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IModelObject>();
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIntrinsicValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIntrinsicValueAs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeyValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKeyValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateKeyValues)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRawValue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateRawValues)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Dereference)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TryCastToRuntimeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConcept)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTargetInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberOfParentModels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParentModel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddParentModel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveParentModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeyReference)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearKeys)(interface.as_raw());
            let _ = (interface.vtable().EnumerateKeys)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateKeyReferences)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetConcept)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearConcepts)(interface.as_raw());
            let _ = (interface.vtable().GetRawReference)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateRawReferences)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetContextForDataModel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContextForDataModel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Compare)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsEqualTo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INamedModelsEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectWrapperConcept>();
            let _ = (interface.vtable().GetWrappedObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebApplicationActivation>();
            let _ = (interface.vtable().CancelPendingActivation)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWebApplicationAuthoringMode>();
            let _ = (interface.vtable().AuthoringClientBinary)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IServiceProvider>();
            let _ = (interface.vtable().QueryService)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebApplicationHost>();
            let _ = (interface.vtable().HWND)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Document)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebApplicationNavigationEvents>();
            let _ = (interface.vtable().BeforeNavigate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NavigateComplete)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NavigateError)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DocumentComplete)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DownloadBegin)(interface.as_raw());
            let _ = (interface.vtable().DownloadComplete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWebApplicationScriptEvents>();
            let _ = (interface.vtable().BeforeScriptExecute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScriptError)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebApplicationUIEvents>();
            let _ = (interface.vtable().SecurityProblem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebApplicationUpdateEvents>();
            let _ = (interface.vtable().OnPaint)(interface.as_raw());
            let _ = (interface.vtable().OnCssChanged)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRendezvousApplication>();
            let _ = (interface.vtable().SetRendezvousSession)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRendezvousSession>();
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoteUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendContextData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminate)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWRdsProtocolConnection2>();
            let _ = (interface.vtable().GetSerializedUserCredential)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IWRdsProtocolConnection3_Experimental>();
            let _ = (interface.vtable().GetSerializedUserCredentialInteractively)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSWindowChangedCallback>();
            let _ = (interface.vtable().WindowChanged)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWTSWindowInfoService>();
            let _ = (interface.vtable().GetWindowInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRdpClientProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRdpSessionType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubscribeWindowChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnsubscribeWindowChanged)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchCatalogManager3>();
            let _ = (interface.vtable().IsContainsSemanticSupported)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchCatalogManager2>();
            let _ = (interface.vtable().PrioritizeMatchingURLs)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchCatalogManager>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParameter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParameter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCatalogStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Reindex)(interface.as_raw());
            let _ = (interface.vtable().ReindexMatchingURLs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReindexSearchRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetConnectTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDataTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfItemsToIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().URLBeingIndexed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetURLIndexingState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPersistentItemsChangedSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterViewForNotification)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemsChangedSink)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterViewForNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExtensionClusion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateExcludedExtensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQueryHelper)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDiacriticSensitivity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiacriticSensitivity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCrawlScopeManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWsbApplicationAsync>();
            let _ = (interface.vtable().QueryStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWsbApplicationBackupSupport>();
            let _ = (interface.vtable().CheckConsistency)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWsbApplicationRestoreSupport>();
            let _ = (interface.vtable().PreRestore)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PostRestore)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OrderComponents)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsRollForwardSupported)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateDownloaderEx>();
            let _ = (interface.vtable().BeginDownload2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Download2)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateDownloader>();
            let _ = (interface.vtable().ClientApplicationID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientApplicationID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsForced)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsForced)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Updates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUpdates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginDownload)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Download)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndDownload)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateEx>();
            let _ = (interface.vtable().get_ExtendedStaticProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EvaluateExtendedDynamicProperty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdate5>();
            let _ = (interface.vtable().AutoSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoDownload)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdate4>();
            let _ = (interface.vtable().PerUser)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdate3>();
            let _ = (interface.vtable().BrowseOnly)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdate2>();
            let _ = (interface.vtable().RebootRequired)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPresent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CveIDs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyToCache)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdate>();
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoSelectOnWebSites)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BundledUpdates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanRequireSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Categories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Deadline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeltaCompressedContentAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeltaCompressedContentPreferred)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EulaAccepted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EulaText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HandlerID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Identity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Image)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InstallationBehavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsBeta)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDownloaded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsHidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsHidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsInstalled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsMandatory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUninstallable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Languages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastDeploymentChangeTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxDownloadSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinDownloadSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoreInfoUrls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MsrcSeverity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecommendedCpuSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecommendedHardDiskSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecommendedMemory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseNotes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SecurityBulletinIDs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupersededUpdateIDs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UninstallationNotes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UninstallationBehavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UninstallationSteps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KBArticleIDs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AcceptEula)(interface.as_raw());
            let _ = (interface.vtable().DeploymentAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyFromCache)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DownloadPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DownloadContents)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWaaSAssessor>();
            let _ = (interface.vtable().GetOSUpdateAssessment)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMonitorGraphicsCaptureItemInterop>();
            let _ = (interface.vtable().GetMonitor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowGraphicsCaptureItemInterop>();
            let _ = (interface.vtable().GetWindow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDesktopWindowXamlSourceNative>();
            let _ = (interface.vtable().AttachToWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WindowHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDesktopWindowXamlSourceNative2>();
            let _ = (interface.vtable().PreTranslateMessage)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFindReferenceTargetsCallback>();
            let _ = (interface.vtable().FoundTrackerTarget)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IReferenceTracker>();
            let _ = (interface.vtable().ConnectFromTrackerSource)(interface.as_raw());
            let _ = (interface.vtable().DisconnectFromTrackerSource)(interface.as_raw());
            let _ = (interface.vtable().FindTrackerTargets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReferenceTrackerManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddRefFromTrackerSource)(interface.as_raw());
            let _ = (interface.vtable().ReleaseFromTrackerSource)(interface.as_raw());
            let _ = (interface.vtable().PegFromTrackerSource)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IReferenceTrackerHost>();
            let _ = (interface.vtable().DisconnectUnusedReferenceSources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseDisconnectedReferenceSources)(interface.as_raw());
            let _ = (interface.vtable().NotifyEndOfReferenceTrackingOnThread)(interface.as_raw());
            let _ = (interface.vtable().GetTrackerTarget)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddMemoryPressure)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveMemoryPressure)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IReferenceTrackerManager>();
            let _ = (interface.vtable().ReferenceTrackingStarted)(interface.as_raw());
            let _ = (interface.vtable().FindTrackerTargetsCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReferenceTrackingCompleted)(interface.as_raw());
            let _ = (interface.vtable().SetReferenceTrackerHost)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IReferenceTrackerTarget>();
            let _ = (interface.vtable().AddRefFromReferenceTracker)(interface.as_raw());
            let _ = (interface.vtable().ReleaseFromReferenceTracker)(interface.as_raw());
            let _ = (interface.vtable().Peg)(interface.as_raw());
            let _ = (interface.vtable().Unpeg)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISurfaceImageSourceManagerNative>();
            let _ = (interface.vtable().FlushAllSurfacesWithDevice)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISurfaceImageSourceNative>();
            let _ = (interface.vtable().SetDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginDraw)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndDraw)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISurfaceImageSourceNativeWithD2D>();
            let _ = (interface.vtable().SetDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginDraw)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndDraw)(interface.as_raw());
            let _ = (interface.vtable().SuspendDraw)(interface.as_raw());
            let _ = (interface.vtable().ResumeDraw)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISwapChainBackgroundPanelNative>();
            let _ = (interface.vtable().SetSwapChain)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISwapChainPanelNative>();
            let _ = (interface.vtable().SetSwapChain)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISwapChainPanelNative2>();
            let _ = (interface.vtable().SetSwapChainHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITrackerOwner>();
            let _ = (interface.vtable().CreateTrackerHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteTrackerHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTrackerValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TryGetSafeTrackerValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVirtualSurfaceImageSourceNative>();
            let _ = (interface.vtable().Invalidate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUpdateRectCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUpdateRects)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVisibleBounds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterForUpdatesNeeded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVirtualSurfaceUpdatesCallbackNative>();
            let _ = (interface.vtable().UpdatesNeeded)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUIAutomationClientConnectionCallback>();
            let _ = (interface.vtable().OnConnected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDisconnected)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationClientInfo>();
            let _ = (interface.vtable().ProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProcessName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationClientInfoSource>();
            let _ = (interface.vtable().RegisterClientConnectionCallback)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterClientConnectionCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectedClients)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintDialogCallback>();
            let _ = (interface.vtable().InitDone)(interface.as_raw());
            let _ = (interface.vtable().SelectionChange)(interface.as_raw());
            let _ = (interface.vtable().HandleMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintDialogServices>();
            let _ = (interface.vtable().GetCurrentDevMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentPrinterName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentPortName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGameInput>();
            let _ = (interface.vtable().GetCurrentTimestamp)(interface.as_raw());
            let _ = (interface.vtable().GetCurrentReading)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextReading)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreviousReading)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTemporalReading)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterReadingCallback)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterDeviceCallback)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterSystemButtonCallback)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterKeyboardLayoutCallback)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StopCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterCallback)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateDispatcher)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateAggregateDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindDeviceFromId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindDeviceFromObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindDeviceFromPlatformHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindDeviceFromPlatformString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnableOemDeviceSupport)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFocusPolicy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGameInputDevice>();
            let _ = (interface.vtable().GetDeviceInfo)(interface.as_raw());
            let _ = (interface.vtable().GetDeviceStatus)(interface.as_raw());
            let _ = (interface.vtable().GetBatteryState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateForceFeedbackEffect)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsForceFeedbackMotorPoweredOn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetForceFeedbackMotorGain)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHapticMotorState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRumbleState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputSynchronizationState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendInputSynchronizationHint)(interface.as_raw());
            let _ = (interface.vtable().PowerOff)(interface.as_raw());
            let _ = (interface.vtable().CreateRawDeviceReport)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRawDeviceFeature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRawDeviceFeature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendRawDeviceOutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendRawDeviceOutputWithResponse)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteRawDeviceIoControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AcquireExclusiveRawDeviceAccess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseExclusiveRawDeviceAccess)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IGameInputDispatcher>();
            let _ = (interface.vtable().Dispatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenWaitHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGameInputForceFeedbackEffect>();
            let _ = (interface.vtable().GetDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMotorIndex)(interface.as_raw());
            let _ = (interface.vtable().GetGain)(interface.as_raw());
            let _ = (interface.vtable().SetGain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGameInputRawDeviceReport>();
            let _ = (interface.vtable().GetDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReportInfo)(interface.as_raw());
            let _ = (interface.vtable().GetRawDataSize)(interface.as_raw());
            let _ = (interface.vtable().GetRawData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRawData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetItemValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetItemValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResetAllItems)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IGameInputReading>();
            let _ = (interface.vtable().GetInputKind)(interface.as_raw());
            let _ = (interface.vtable().GetSequenceNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimestamp)(interface.as_raw());
            let _ = (interface.vtable().GetDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRawReport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetControllerAxisCount)(interface.as_raw());
            let _ = (interface.vtable().GetControllerAxisState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetControllerButtonCount)(interface.as_raw());
            let _ = (interface.vtable().GetControllerButtonState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetControllerSwitchCount)(interface.as_raw());
            let _ = (interface.vtable().GetControllerSwitchState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeyCount)(interface.as_raw());
            let _ = (interface.vtable().GetKeyState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMouseState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTouchCount)(interface.as_raw());
            let _ = (interface.vtable().GetTouchState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMotionState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetArcadeStickState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlightStickState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGamepadState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRacingWheelState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUiNavigationState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRadialControllerConfigurationInterop>();
            let _ = (interface.vtable().GetForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRadialControllerIndependentInputSourceInterop>();
            let _ = (interface.vtable().CreateForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRadialControllerInterop>();
            let _ = (interface.vtable().CreateForWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INotificationActivationCallback>();
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAttachmentExecute2>();
            let _ = (interface.vtable().SaveNoVirusCheck)(interface.as_raw());
            let _ = (interface.vtable().SaveWithUINoVirusCheck)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAttachmentExecute>();
            let _ = (interface.vtable().SetClientTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReferrer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CheckPolicy)(interface.as_raw());
            let _ = (interface.vtable().Prompt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveWithUI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearClientState)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IObjectWithPackageFullName>();
            let _ = (interface.vtable().GetPackageFullName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStaticVerbProvider>();
            let _ = (interface.vtable().IsVerbSupported)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectArray>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectCollection>();
            let _ = (interface.vtable().AddObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddFromArray)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveObjectAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBitmapData>();
            let _ = (interface.vtable().CopyBytesTo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStride)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBitmapDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourceBitmapDescription)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVisualTreeService>();
            let _ = (interface.vtable().AdviseVisualTreeChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnadviseVisualTreeChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnums)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyValuesChain)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCollectionCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCollectionElements)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddChild)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearChildren)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVisualTreeService2>();
            let _ = (interface.vtable().GetPropertyIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReplaceResource)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RenderTargetBitmap)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVisualTreeService3>();
            let _ = (interface.vtable().ResolveResource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDictionaryItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDictionaryItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveDictionaryItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVisualTreeServiceCallback>();
            let _ = (interface.vtable().OnVisualTreeChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVisualTreeServiceCallback2>();
            let _ = (interface.vtable().OnElementStateChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXamlDiagnostics>();
            let _ = (interface.vtable().GetDispatcher)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUiLayer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetApplication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIInspectableFromHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHandleFromIInspectable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HitTest)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterInstance)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInitializationData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDocObjectService>();
            let _ = (interface.vtable().FireBeforeNavigate2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FireNavigateComplete2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FireDownloadBegin)(interface.as_raw());
            let _ = (interface.vtable().FireDownloadComplete)(interface.as_raw());
            let _ = (interface.vtable().FireDocumentComplete)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateDesktopComponent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPendingUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActiveElementChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUrlSearchComponent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsErrorUrl)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IExtensionValidation>();
            let _ = (interface.vtable().Validate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITridentTouchInputSite>();
            let _ = (interface.vtable().SetManipulationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ZoomToPoint)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewObjectPresentFlipSite>();
            let _ = (interface.vtable().CreateSurfacePresenterFlip)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceLuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnterFullScreen)(interface.as_raw());
            let _ = (interface.vtable().ExitFullScreen)(interface.as_raw());
            let _ = (interface.vtable().IsFullScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBoundingRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMetrics)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFullScreenSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = ISpNotifyCallback::new(&scoped);
            let _ = (interface.vtable().NotifyCallback)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = ISpTask::new(&scoped);
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = ISpThreadTask::new(&scoped);
            let _ = (interface.vtable().InitThread)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ThreadProc)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WindowMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = IVssCreateWriterMetadata::new(&scoped);
            let _ = (interface.vtable().AddIncludeFiles)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddExcludeFiles)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddComponent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDatabaseFiles)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDatabaseLogFiles)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddFilesToFileGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRestoreMethod)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddAlternateLocationMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddComponentDependency)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBackupSchema)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveAsXML)(interface.as_raw(), Default::default());
        }
        {
            let interface = IVssWriterComponents::new(&scoped);
            let _ = (interface.vtable().GetComponentCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWriterInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetComponent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = IMemoryAllocator::new(&scoped);
            let _ = (interface.vtable().Allocate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Free)(interface.as_raw(), Default::default());
        }
        {
            let interface = IDebugFAEntryTags::new(&scoped);
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTagByName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsValidTagToSet)(interface.as_raw(), Default::default());
        }
        {
            let interface = IUMS::new(&scoped);
            let _ = (interface.vtable().SqlUmsSuspend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SqlUmsYield)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SqlUmsSwitchPremptive)(interface.as_raw());
            let _ = (interface.vtable().SqlUmsSwitchNonPremptive)(interface.as_raw());
            let _ = (interface.vtable().SqlUmsFIsPremptive)(interface.as_raw());
        }
        {
            let interface = IRoMetaDataLocator::new(&scoped);
            let _ = (interface.vtable().Locate)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = IRoSimpleMetaDataBuilder::new(&scoped);
            let _ = (interface.vtable().SetWinRtInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDelegate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterfaceGroupSimpleDefault)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetInterfaceGroupParameterizedDefault)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRuntimeClassSimpleDefault)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRuntimeClassParameterizedDefault)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStruct)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEnum)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParameterizedInterface)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParameterizedDelegate)(interface.as_raw(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed) + scoped.invocations.load(Ordering::Relaxed),
        1047,
        "every cataloged Windows.Win32.Devices.DeviceAccess,Windows.Win32.Devices.Display,Windows.Win32.Media.Audio.Apo,Windows.Win32.Media.DirectShow.Xml,Windows.Win32.Media.MediaFoundation,Windows.Win32.Media.Speech,Windows.Win32.Networking.DeliveryOptimization,Windows.Win32.Networking.WinInet,Windows.Win32.Networking.WindowsWebServices,Windows.Win32.Security.Authentication.Identity,Windows.Win32.Security.Authentication.WebAuthn,Windows.Win32.Security.Authorization.UI,Windows.Win32.Security.ConfigurationSnapin,Windows.Win32.Security.Isolation,Windows.Win32.Security.Tpm,Windows.Win32.Storage.IndexServer,Windows.Win32.Storage.Packaging.Appx,Windows.Win32.Storage.Vss,Windows.Win32.System.Com,Windows.Win32.System.Com.Marshal,Windows.Win32.System.Com.StructuredStorage,Windows.Win32.System.Com.UI,Windows.Win32.System.Diagnostics.Debug.Extensions,Windows.Win32.System.Diagnostics.Debug.WebApp,Windows.Win32.System.RemoteAssistance,Windows.Win32.System.RemoteDesktop,Windows.Win32.System.Search,Windows.Win32.System.ServerBackup,Windows.Win32.System.UpdateAgent,Windows.Win32.System.UpdateAssessment,Windows.Win32.System.WinRT.Graphics.Capture,Windows.Win32.System.WinRT.Metadata,Windows.Win32.System.WinRT.Xaml,Windows.Win32.UI.Accessibility,Windows.Win32.UI.Controls.Dialogs,Windows.Win32.UI.Input.GameInput,Windows.Win32.UI.Input.Radial,Windows.Win32.UI.Notifications,Windows.Win32.UI.Shell,Windows.Win32.UI.Shell.Common,Windows.Win32.UI.Xaml.Diagnostics,Windows.Win32.Web.InternetExplorer COM method and required base vtable slot was dispatched"
    );
}
