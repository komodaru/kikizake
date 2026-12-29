#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Devices::Enumeration::Pnp::*;
use windows::Win32::Devices::FunctionDiscovery::*;
use windows::Win32::Devices::Geolocation::*;
use windows::Win32::Devices::HumanInterfaceDevice::*;
use windows::Win32::Devices::PortableDevices::*;
use windows::Win32::Devices::Sensors::*;
use windows::Win32::Devices::WebServicesOnDevices::*;
use windows::Win32::Media::Audio::DirectMusic::*;
use windows::Win32::Media::KernelStreaming::*;
use windows::Win32::Media::PictureAcquisition::*;
use windows::Win32::Storage::DataDeduplication::*;
use windows::Win32::Storage::EnhancedStorage::*;
use windows::Win32::Storage::FileHistory::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::Storage::OfflineFiles::*;
use windows::Win32::Storage::Packaging::Appx::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IAppxAppInstallerReader,
    IAppxBlockMapBlock,
    IAppxBlockMapBlocksEnumerator,
    IAppxBlockMapFile,
    IAppxBlockMapFilesEnumerator,
    IAppxBlockMapReader,
    IAppxBundleFactory,
    IAppxBundleFactory2,
    IAppxBundleManifestOptionalBundleInfo,
    IAppxBundleManifestOptionalBundleInfoEnumerator,
    IAppxBundleManifestPackageInfo,
    IAppxBundleManifestPackageInfo2,
    IAppxBundleManifestPackageInfo3,
    IAppxBundleManifestPackageInfo4,
    IAppxBundleManifestPackageInfoEnumerator,
    IAppxBundleManifestReader,
    IAppxBundleManifestReader2,
    IAppxBundleReader,
    IAppxBundleWriter,
    IAppxBundleWriter2,
    IAppxBundleWriter3,
    IAppxBundleWriter4,
    IAppxContentGroup,
    IAppxContentGroupFilesEnumerator,
    IAppxContentGroupMapReader,
    IAppxContentGroupMapWriter,
    IAppxContentGroupsEnumerator,
    IAppxDigestProvider,
    IAppxEncryptedBundleWriter,
    IAppxEncryptedBundleWriter2,
    IAppxEncryptedBundleWriter3,
    IAppxEncryptedPackageWriter,
    IAppxEncryptedPackageWriter2,
    IAppxEncryptionFactory,
    IAppxEncryptionFactory2,
    IAppxEncryptionFactory3,
    IAppxEncryptionFactory4,
    IAppxEncryptionFactory5,
    IAppxFactory,
    IAppxFactory2,
    IAppxFactory3,
    IAppxFile,
    IAppxFilesEnumerator,
    IAppxManifestApplication,
    IAppxManifestApplicationsEnumerator,
    IAppxManifestCapabilitiesEnumerator,
    IAppxManifestDeviceCapabilitiesEnumerator,
    IAppxManifestDriverConstraint,
    IAppxManifestDriverConstraintsEnumerator,
    IAppxManifestDriverDependenciesEnumerator,
    IAppxManifestDriverDependency,
    IAppxManifestHostRuntimeDependenciesEnumerator,
    IAppxManifestHostRuntimeDependency,
    IAppxManifestHostRuntimeDependency2,
    IAppxManifestMainPackageDependenciesEnumerator,
    IAppxManifestMainPackageDependency,
    IAppxManifestOSPackageDependenciesEnumerator,
    IAppxManifestOSPackageDependency,
    IAppxManifestOptionalPackageInfo,
    IAppxManifestPackageDependenciesEnumerator,
    IAppxManifestPackageDependency,
    IAppxManifestPackageDependency2,
    IAppxManifestPackageDependency3,
    IAppxManifestPackageId,
    IAppxManifestPackageId2,
    IAppxManifestProperties,
    IAppxManifestQualifiedResource,
    IAppxManifestQualifiedResourcesEnumerator,
    IAppxManifestReader,
    IAppxManifestReader2,
    IAppxManifestReader3,
    IAppxManifestReader4,
    IAppxManifestReader5,
    IAppxManifestReader6,
    IAppxManifestReader7,
    IAppxManifestResourcesEnumerator,
    IAppxManifestTargetDeviceFamiliesEnumerator,
    IAppxManifestTargetDeviceFamily,
    IAppxPackageEditor,
    IAppxPackageReader,
    IAppxPackageWriter,
    IAppxPackageWriter2,
    IAppxPackageWriter3,
    IAppxPackagingDiagnosticEventSink,
    IAppxPackagingDiagnosticEventSinkManager,
    IAppxSourceContentGroupMapReader,
    IDirectInput2A,
    IDirectInputA,
    IDirectInput2W,
    IDirectInputW,
    IDirectInput7A,
    IDirectInput7W,
    IDirectInput8A,
    IDirectInput8W,
    IDirectInputDevice2A,
    IDirectInputDeviceA,
    IDirectInputDevice2W,
    IDirectInputDeviceW,
    IDirectInputDevice7A,
    IDirectInputDevice7W,
    IDirectInputDevice8A,
    IDirectInputDevice8W,
    IDirectInputEffect,
    IDirectInputEffectDriver,
    IDirectInputJoyConfig,
    IDirectInputJoyConfig8,
    IConnectionRequestCallback,
    IEnumPortableDeviceConnectors,
    IEnumPortableDeviceObjectIDs,
    IMediaRadioManager,
    IMediaRadioManagerNotifySink,
    IPortableDevice,
    IPortableDeviceCapabilities,
    IPortableDeviceConnector,
    IPortableDeviceContent,
    IPortableDeviceContent2,
    IPortableDeviceDataStream,
    IStream,
    ISequentialStream,
    IPortableDeviceDispatchFactory,
    IPortableDeviceEventCallback,
    IPortableDeviceKeyCollection,
    IPortableDeviceManager,
    IPortableDevicePropVariantCollection,
    IPortableDeviceProperties,
    IPortableDevicePropertiesBulk,
    IPortableDevicePropertiesBulkCallback,
    IPortableDeviceResources,
    IPortableDeviceService,
    IPortableDeviceServiceActivation,
    IPortableDeviceServiceCapabilities,
    IPortableDeviceServiceManager,
    IPortableDeviceServiceMethodCallback,
    IPortableDeviceServiceMethods,
    IPortableDeviceServiceOpenCallback,
    IPortableDeviceUnitsStream,
    IPortableDeviceValues,
    IPortableDeviceValuesCollection,
    IPortableDeviceWebControl,
    IDispatch,
    IRadioInstance,
    IRadioInstanceCollection,
    IWpdSerializer,
    IWSDAddress,
    IWSDAsyncCallback,
    IWSDAsyncResult,
    IWSDDeviceHost,
    IWSDDeviceHostNotify,
    IWSDDeviceProxy,
    IWSDEndpointProxy,
    IWSDEventingStatus,
    IWSDHttpAddress,
    IWSDTransportAddress,
    IWSDHttpAuthParameters,
    IWSDHttpMessageParameters,
    IWSDMessageParameters,
    IWSDInboundAttachment,
    IWSDAttachment,
    IWSDMetadataExchange,
    IWSDOutboundAttachment,
    IWSDSSLClientCertificate,
    IWSDScopeMatchingRule,
    IWSDServiceMessaging,
    IWSDServiceProxy,
    IWSDServiceProxyEventing,
    IWSDSignatureProperty,
    IWSDUdpAddress,
    IWSDUdpMessageParameters,
    IWSDXMLContext,
    IWSDiscoveredService,
    IWSDiscoveryProvider,
    IWSDiscoveryProviderNotify,
    IWSDiscoveryPublisher,
    IWSDiscoveryPublisherNotify,
    IEnumOfflineFilesItems,
    IEnumOfflineFilesSettings,
    IOfflineFilesCache,
    IOfflineFilesCache2,
    IOfflineFilesChangeInfo,
    IOfflineFilesConnectionInfo,
    IOfflineFilesDirtyInfo,
    IOfflineFilesErrorInfo,
    IOfflineFilesEvents,
    IOfflineFilesEvents2,
    IOfflineFilesEvents3,
    IOfflineFilesEvents4,
    IOfflineFilesEventsFilter,
    IOfflineFilesFileItem,
    IOfflineFilesItem,
    IOfflineFilesFileSysInfo,
    IOfflineFilesGhostInfo,
    IOfflineFilesItemContainer,
    IOfflineFilesItemFilter,
    IOfflineFilesPinInfo,
    IOfflineFilesPinInfo2,
    IOfflineFilesProgress,
    IOfflineFilesSetting,
    IOfflineFilesShareInfo,
    IOfflineFilesSimpleProgress,
    IOfflineFilesSuspend,
    IOfflineFilesSuspendInfo,
    IOfflineFilesSyncConflictHandler,
    IOfflineFilesSyncErrorInfo,
    IOfflineFilesSyncErrorItemInfo,
    IOfflineFilesSyncProgress,
    IOfflineFilesTransparentCacheInfo,
    IPhotoAcquire,
    IPhotoAcquireDeviceSelectionDialog,
    IPhotoAcquireItem,
    IPhotoAcquireOptionsDialog,
    IPhotoAcquirePlugin,
    IPhotoAcquireProgressCB,
    IPhotoAcquireSettings,
    IPhotoAcquireSource,
    IPhotoProgressActionCB,
    IPhotoProgressDialog,
    IUserInputString,
    IUPnPAddressFamilyControl,
    IUPnPAsyncResult,
    IUPnPDescriptionDocument,
    IUPnPDescriptionDocumentCallback,
    IUPnPDevice,
    IUPnPDeviceControl,
    IUPnPDeviceControlHttpHeaders,
    IUPnPDeviceDocumentAccess,
    IUPnPDeviceDocumentAccessEx,
    IUPnPDeviceFinder,
    IUPnPDeviceFinderAddCallbackWithInterface,
    IUPnPDeviceFinderCallback,
    IUPnPDeviceProvider,
    IUPnPDevices,
    IUPnPEventSink,
    IUPnPEventSource,
    IUPnPHttpHeaderControl,
    IUPnPRegistrar,
    IUPnPRemoteEndpointInfo,
    IUPnPReregistrar,
    IUPnPService,
    IUPnPServiceAsync,
    IUPnPServiceCallback,
    IUPnPServiceDocumentAccess,
    IUPnPServiceEnumProperty,
    IUPnPServices,
    IKsAggregateControl,
    IKsAllocator,
    IKsAllocatorEx,
    IKsClockPropertySet,
    IKsControl,
    IKsDataTypeCompletion,
    IKsDataTypeHandler,
    IKsFormatSupport,
    IKsInterfaceHandler,
    IKsJackContainerId,
    IKsJackDescription,
    IKsJackDescription2,
    IKsJackDescription3,
    IKsJackSinkInformation,
    IKsNodeControl,
    IKsNotifyEvent,
    IKsObject,
    IKsPin,
    IKsPinEx,
    IKsPinFactory,
    IKsPinPipe,
    IKsPropertySet,
    IKsQualityForwarder,
    IKsTopology,
    IKsTopologyInfo,
    IDirectMusic,
    IDirectMusic8,
    IDirectMusicBuffer,
    IDirectMusicCollection,
    IDirectMusicDownload,
    IDirectMusicInstrument,
    IDirectMusicPort,
    IDirectMusicPortDownload,
    IDirectMusicSynth,
    IDirectMusicSynth8,
    IDirectMusicSynthSink,
    IDirectMusicThru,
    IFunctionDiscovery,
    IFunctionDiscoveryNotification,
    IFunctionDiscoveryProvider,
    IFunctionDiscoveryProviderFactory,
    IFunctionDiscoveryProviderQuery,
    IFunctionDiscoveryServiceProvider,
    IFunctionInstance,
    IServiceProvider,
    IFunctionInstanceCollection,
    IFunctionInstanceCollectionQuery,
    IFunctionInstanceQuery,
    IPNPXAssociation,
    IPNPXDeviceAssociation,
    IPropertyStoreCollection,
    IProviderProperties,
    IProviderPropertyConstraintCollection,
    IProviderPublishing,
    IProviderQueryConstraintCollection,
    ILocationPermissions,
    ISensor,
    ISensorCollection,
    ISensorDataReport,
    ISensorEvents,
    ISensorManager,
    ISensorManagerEvents,
    ICivicAddressReport,
    ILocationReport,
    ICivicAddressReportFactory,
    ILocationReportFactory,
    IDefaultLocation,
    IDispCivicAddressReport,
    IDispLatLongReport,
    ILatLongReport,
    ILatLongReportFactory,
    ILocation,
    ILocationEvents,
    ILocationPower,
    IDiskQuotaControl,
    IConnectionPointContainer,
    IDiskQuotaEvents,
    IDiskQuotaUser,
    IDiskQuotaUserBatch,
    IEnumDiskQuotaUsers,
    IDedupBackupSupport,
    IDedupChunkLibrary,
    IDedupDataPort,
    IDedupDataPortManager,
    IDedupIterateChunksHash32,
    IDedupReadFileCallback,
    IFhConfigMgr,
    IFhReassociation,
    IFhScopeIterator,
    IFhTarget,
    IEnhancedStorageACT,
    IEnhancedStorageACT2,
    IEnhancedStorageACT3,
    IEnhancedStorageSilo,
    IEnhancedStorageSiloAction,
    IEnumEnhancedStorageACT
)]
#[derive(Default)]
struct DevicesStorageContractMock {
    invocations: AtomicUsize,
}

impl DevicesStorageContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_istream!(DevicesStorageContractMock_Impl);
impl_com_contract_isequentialstream!(DevicesStorageContractMock_Impl);
impl_com_contract_idispatch!(DevicesStorageContractMock_Impl);

impl IAppxAppInstallerReader_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetXmlDom(&self) -> windows_core::Result<windows::Win32::Data::Xml::MsXml::IXMLDOMDocument>;);
}

impl IAppxBlockMapBlock_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetHash(&self, buffersize: *mut u32) -> windows_core::Result<*mut u8>;);
    impl_com_contract_result_method!(fn GetCompressedSize(&self) -> windows_core::Result<u32>;);
}

impl IAppxBlockMapBlocksEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxBlockMapBlock>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxBlockMapFile_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetBlocks(&self) -> windows_core::Result<IAppxBlockMapBlocksEnumerator>;);
    impl_com_contract_result_method!(fn GetLocalFileHeaderSize(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetUncompressedSize(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn ValidateFileHash(&self, filestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxBlockMapFilesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxBlockMapFile>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxBlockMapReader_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetFile(&self, filename: &windows_core::PCWSTR) -> windows_core::Result<IAppxBlockMapFile>;);
    impl_com_contract_result_method!(fn GetFiles(&self) -> windows_core::Result<IAppxBlockMapFilesEnumerator>;);
    impl_com_contract_result_method!(fn GetHashMethod(&self) -> windows_core::Result<windows::Win32::System::Com::IUri>;);
    impl_com_contract_result_method!(fn GetStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream>;);
}

impl IAppxBundleFactory_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateBundleWriter(&self, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, bundleversion: u64) -> windows_core::Result<IAppxBundleWriter>;);
    impl_com_contract_result_method!(fn CreateBundleReader(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<IAppxBundleReader>;);
    impl_com_contract_result_method!(fn CreateBundleManifestReader(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<IAppxBundleManifestReader>;);
}

impl IAppxBundleFactory2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateBundleReader2(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, expecteddigest: &windows_core::PCWSTR) -> windows_core::Result<IAppxBundleReader>;);
}

impl IAppxBundleManifestOptionalBundleInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetPackageId(&self) -> windows_core::Result<IAppxManifestPackageId>;);
    impl_com_contract_result_method!(fn GetFileName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetPackageInfoItems(&self) -> windows_core::Result<IAppxBundleManifestPackageInfoEnumerator>;);
}

impl IAppxBundleManifestOptionalBundleInfoEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxBundleManifestOptionalBundleInfo>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxBundleManifestPackageInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetPackageType(&self) -> windows_core::Result<APPX_BUNDLE_PAYLOAD_PACKAGE_TYPE>;);
    impl_com_contract_result_method!(fn GetPackageId(&self) -> windows_core::Result<IAppxManifestPackageId>;);
    impl_com_contract_result_method!(fn GetFileName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetOffset(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetSize(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetResources(&self) -> windows_core::Result<IAppxManifestQualifiedResourcesEnumerator>;);
}

impl IAppxBundleManifestPackageInfo2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetIsPackageReference(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetIsNonQualifiedResourcePackage(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetIsDefaultApplicablePackage(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxBundleManifestPackageInfo3_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetTargetDeviceFamilies(&self) -> windows_core::Result<IAppxManifestTargetDeviceFamiliesEnumerator>;);
}

impl IAppxBundleManifestPackageInfo4_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetIsStub(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxBundleManifestPackageInfoEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxBundleManifestPackageInfo>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxBundleManifestReader_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetPackageId(&self) -> windows_core::Result<IAppxManifestPackageId>;);
    impl_com_contract_result_method!(fn GetPackageInfoItems(&self) -> windows_core::Result<IAppxBundleManifestPackageInfoEnumerator>;);
    impl_com_contract_result_method!(fn GetStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream>;);
}

impl IAppxBundleManifestReader2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetOptionalBundles(&self) -> windows_core::Result<IAppxBundleManifestOptionalBundleInfoEnumerator>;);
}

impl IAppxBundleReader_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetFootprintFile(&self, filetype: APPX_BUNDLE_FOOTPRINT_FILE_TYPE) -> windows_core::Result<IAppxFile>;);
    impl_com_contract_result_method!(fn GetBlockMap(&self) -> windows_core::Result<IAppxBlockMapReader>;);
    impl_com_contract_result_method!(fn GetManifest(&self) -> windows_core::Result<IAppxBundleManifestReader>;);
    impl_com_contract_result_method!(fn GetPayloadPackages(&self) -> windows_core::Result<IAppxFilesEnumerator>;);
    impl_com_contract_result_method!(fn GetPayloadPackage(&self, filename: &windows_core::PCWSTR) -> windows_core::Result<IAppxFile>;);
}

impl IAppxBundleWriter_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddPayloadPackage(&self, filename: &windows_core::PCWSTR, packagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
}

impl IAppxBundleWriter2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddExternalPackageReference(&self, filename: &windows_core::PCWSTR, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
}

impl IAppxBundleWriter3_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddPackageReference(&self, filename: &windows_core::PCWSTR, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self, hashmethodstring: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IAppxBundleWriter4_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddPayloadPackage(&self, filename: &windows_core::PCWSTR, packagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, isdefaultapplicablepackage: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddPackageReference(&self, filename: &windows_core::PCWSTR, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, isdefaultapplicablepackage: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddExternalPackageReference(&self, filename: &windows_core::PCWSTR, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, isdefaultapplicablepackage: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IAppxContentGroup_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetFiles(&self) -> windows_core::Result<IAppxContentGroupFilesEnumerator>;);
}

impl IAppxContentGroupFilesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxContentGroupMapReader_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetRequiredGroup(&self) -> windows_core::Result<IAppxContentGroup>;);
    impl_com_contract_result_method!(fn GetAutomaticGroups(&self) -> windows_core::Result<IAppxContentGroupsEnumerator>;);
}

impl IAppxContentGroupMapWriter_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddAutomaticGroup(&self, groupname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddAutomaticFile(&self, filename: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
}

impl IAppxContentGroupsEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxContentGroup>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxDigestProvider_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetDigest(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IAppxEncryptedBundleWriter_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddPayloadPackageEncrypted(&self, filename: &windows_core::PCWSTR, packagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
}

impl IAppxEncryptedBundleWriter2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddExternalPackageReference(&self, filename: &windows_core::PCWSTR, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
}

impl IAppxEncryptedBundleWriter3_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddPayloadPackageEncrypted(&self, filename: &windows_core::PCWSTR, packagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, isdefaultapplicablepackage: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddExternalPackageReference(&self, filename: &windows_core::PCWSTR, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, isdefaultapplicablepackage: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IAppxEncryptedPackageWriter_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddPayloadFileEncrypted(&self, filename: &windows_core::PCWSTR, compressionoption: APPX_COMPRESSION_OPTION, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
}

impl IAppxEncryptedPackageWriter2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddPayloadFilesEncrypted(&self, filecount: u32, payloadfiles: *const APPX_PACKAGE_WRITER_PAYLOAD_STREAM, memorylimit: u64) -> windows_core::Result<()>;);
}

impl IAppxEncryptionFactory_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn EncryptPackage(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, settings: *const APPX_ENCRYPTED_PACKAGE_SETTINGS, keyinfo: *const APPX_KEY_INFO, exemptedfiles: *const APPX_ENCRYPTED_EXEMPTIONS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DecryptPackage(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, keyinfo: *const APPX_KEY_INFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateEncryptedPackageWriter(&self, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, manifeststream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, settings: *const APPX_ENCRYPTED_PACKAGE_SETTINGS, keyinfo: *const APPX_KEY_INFO, exemptedfiles: *const APPX_ENCRYPTED_EXEMPTIONS) -> windows_core::Result<IAppxEncryptedPackageWriter>;);
    impl_com_contract_result_method!(fn CreateEncryptedPackageReader(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, keyinfo: *const APPX_KEY_INFO) -> windows_core::Result<IAppxPackageReader>;);
    impl_com_contract_result_method!(fn EncryptBundle(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, settings: *const APPX_ENCRYPTED_PACKAGE_SETTINGS, keyinfo: *const APPX_KEY_INFO, exemptedfiles: *const APPX_ENCRYPTED_EXEMPTIONS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DecryptBundle(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, keyinfo: *const APPX_KEY_INFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateEncryptedBundleWriter(&self, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, bundleversion: u64, settings: *const APPX_ENCRYPTED_PACKAGE_SETTINGS, keyinfo: *const APPX_KEY_INFO, exemptedfiles: *const APPX_ENCRYPTED_EXEMPTIONS) -> windows_core::Result<IAppxEncryptedBundleWriter>;);
    impl_com_contract_result_method!(fn CreateEncryptedBundleReader(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, keyinfo: *const APPX_KEY_INFO) -> windows_core::Result<IAppxBundleReader>;);
}

impl IAppxEncryptionFactory2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateEncryptedPackageWriter(&self, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, manifeststream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, contentgroupmapstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, settings: *const APPX_ENCRYPTED_PACKAGE_SETTINGS, keyinfo: *const APPX_KEY_INFO, exemptedfiles: *const APPX_ENCRYPTED_EXEMPTIONS) -> windows_core::Result<IAppxEncryptedPackageWriter>;);
}

impl IAppxEncryptionFactory3_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn EncryptPackage(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, settings: *const APPX_ENCRYPTED_PACKAGE_SETTINGS2, keyinfo: *const APPX_KEY_INFO, exemptedfiles: *const APPX_ENCRYPTED_EXEMPTIONS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateEncryptedPackageWriter(&self, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, manifeststream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, contentgroupmapstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, settings: *const APPX_ENCRYPTED_PACKAGE_SETTINGS2, keyinfo: *const APPX_KEY_INFO, exemptedfiles: *const APPX_ENCRYPTED_EXEMPTIONS) -> windows_core::Result<IAppxEncryptedPackageWriter>;);
    impl_com_contract_result_method!(fn EncryptBundle(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, settings: *const APPX_ENCRYPTED_PACKAGE_SETTINGS2, keyinfo: *const APPX_KEY_INFO, exemptedfiles: *const APPX_ENCRYPTED_EXEMPTIONS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateEncryptedBundleWriter(&self, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, bundleversion: u64, settings: *const APPX_ENCRYPTED_PACKAGE_SETTINGS2, keyinfo: *const APPX_KEY_INFO, exemptedfiles: *const APPX_ENCRYPTED_EXEMPTIONS) -> windows_core::Result<IAppxEncryptedBundleWriter>;);
}

impl IAppxEncryptionFactory4_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn EncryptPackage(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, settings: *const APPX_ENCRYPTED_PACKAGE_SETTINGS2, keyinfo: *const APPX_KEY_INFO, exemptedfiles: *const APPX_ENCRYPTED_EXEMPTIONS, memorylimit: u64) -> windows_core::Result<()>;);
}

impl IAppxEncryptionFactory5_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateEncryptedPackageReader2(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, keyinfo: *const APPX_KEY_INFO, expecteddigest: &windows_core::PCWSTR) -> windows_core::Result<IAppxPackageReader>;);
    impl_com_contract_result_method!(fn CreateEncryptedBundleReader2(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, keyinfo: *const APPX_KEY_INFO, expecteddigest: &windows_core::PCWSTR) -> windows_core::Result<IAppxBundleReader>;);
}

impl IAppxFactory_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreatePackageWriter(&self, outputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, settings: *const APPX_PACKAGE_SETTINGS) -> windows_core::Result<IAppxPackageWriter>;);
    impl_com_contract_result_method!(fn CreatePackageReader(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<IAppxPackageReader>;);
    impl_com_contract_result_method!(fn CreateManifestReader(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<IAppxManifestReader>;);
    impl_com_contract_result_method!(fn CreateBlockMapReader(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<IAppxBlockMapReader>;);
    impl_com_contract_result_method!(fn CreateValidatedBlockMapReader(&self, blockmapstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, signaturefilename: &windows_core::PCWSTR) -> windows_core::Result<IAppxBlockMapReader>;);
}

impl IAppxFactory2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateContentGroupMapReader(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<IAppxContentGroupMapReader>;);
    impl_com_contract_result_method!(fn CreateSourceContentGroupMapReader(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<IAppxSourceContentGroupMapReader>;);
    impl_com_contract_result_method!(fn CreateContentGroupMapWriter(&self, stream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<IAppxContentGroupMapWriter>;);
}

impl IAppxFactory3_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreatePackageReader2(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, expecteddigest: &windows_core::PCWSTR) -> windows_core::Result<IAppxPackageReader>;);
    impl_com_contract_result_method!(fn CreateManifestReader2(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, expecteddigest: &windows_core::PCWSTR) -> windows_core::Result<IAppxManifestReader>;);
    impl_com_contract_result_method!(fn CreateAppInstallerReader(&self, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, expecteddigest: &windows_core::PCWSTR) -> windows_core::Result<IAppxAppInstallerReader>;);
}

impl IAppxFile_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCompressionOption(&self) -> windows_core::Result<APPX_COMPRESSION_OPTION>;);
    impl_com_contract_result_method!(fn GetContentType(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetSize(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream>;);
}

impl IAppxFilesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxFile>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestApplication_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetStringValue(&self, name: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetAppUserModelId(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IAppxManifestApplicationsEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxManifestApplication>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestCapabilitiesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestDeviceCapabilitiesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestDriverConstraint_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetMinVersion(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetMinDate(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IAppxManifestDriverConstraintsEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxManifestDriverConstraint>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestDriverDependenciesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxManifestDriverDependency>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestDriverDependency_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetDriverConstraints(&self) -> windows_core::Result<IAppxManifestDriverConstraintsEnumerator>;);
}

impl IAppxManifestHostRuntimeDependenciesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxManifestHostRuntimeDependency>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestHostRuntimeDependency_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetPublisher(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetMinVersion(&self) -> windows_core::Result<u64>;);
}

impl IAppxManifestHostRuntimeDependency2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetPackageFamilyName(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IAppxManifestMainPackageDependenciesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxManifestMainPackageDependency>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestMainPackageDependency_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetPublisher(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetPackageFamilyName(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IAppxManifestOSPackageDependenciesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxManifestOSPackageDependency>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestOSPackageDependency_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetVersion(&self) -> windows_core::Result<u64>;);
}

impl IAppxManifestOptionalPackageInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetIsOptionalPackage(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetMainPackageName(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IAppxManifestPackageDependenciesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxManifestPackageDependency>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestPackageDependency_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetPublisher(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetMinVersion(&self) -> windows_core::Result<u64>;);
}

impl IAppxManifestPackageDependency2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetMaxMajorVersionTested(&self) -> windows_core::Result<u16>;);
}

impl IAppxManifestPackageDependency3_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetIsOptional(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestPackageId_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetArchitecture(&self) -> windows_core::Result<APPX_PACKAGE_ARCHITECTURE>;);
    impl_com_contract_result_method!(fn GetPublisher(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetVersion(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetResourceId(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn ComparePublisher(&self, other: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetPackageFullName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetPackageFamilyName(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IAppxManifestPackageId2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetArchitecture2(&self) -> windows_core::Result<APPX_PACKAGE_ARCHITECTURE2>;);
}

impl IAppxManifestProperties_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetBoolValue(&self, name: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetStringValue(&self, name: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IAppxManifestQualifiedResource_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetLanguage(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetScale(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetDXFeatureLevel(&self) -> windows_core::Result<DX_FEATURE_LEVEL>;);
}

impl IAppxManifestQualifiedResourcesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxManifestQualifiedResource>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestReader_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetPackageId(&self) -> windows_core::Result<IAppxManifestPackageId>;);
    impl_com_contract_result_method!(fn GetProperties(&self) -> windows_core::Result<IAppxManifestProperties>;);
    impl_com_contract_result_method!(fn GetPackageDependencies(&self) -> windows_core::Result<IAppxManifestPackageDependenciesEnumerator>;);
    impl_com_contract_result_method!(fn GetCapabilities(&self) -> windows_core::Result<APPX_CAPABILITIES>;);
    impl_com_contract_result_method!(fn GetResources(&self) -> windows_core::Result<IAppxManifestResourcesEnumerator>;);
    impl_com_contract_result_method!(fn GetDeviceCapabilities(&self) -> windows_core::Result<IAppxManifestDeviceCapabilitiesEnumerator>;);
    impl_com_contract_result_method!(fn GetPrerequisite(&self, name: &windows_core::PCWSTR) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetApplications(&self) -> windows_core::Result<IAppxManifestApplicationsEnumerator>;);
    impl_com_contract_result_method!(fn GetStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream>;);
}

impl IAppxManifestReader2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetQualifiedResources(&self) -> windows_core::Result<IAppxManifestQualifiedResourcesEnumerator>;);
}

impl IAppxManifestReader3_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCapabilitiesByCapabilityClass(&self, capabilityclass: APPX_CAPABILITY_CLASS_TYPE) -> windows_core::Result<IAppxManifestCapabilitiesEnumerator>;);
    impl_com_contract_result_method!(fn GetTargetDeviceFamilies(&self) -> windows_core::Result<IAppxManifestTargetDeviceFamiliesEnumerator>;);
}

impl IAppxManifestReader4_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetOptionalPackageInfo(&self) -> windows_core::Result<IAppxManifestOptionalPackageInfo>;);
}

impl IAppxManifestReader5_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetMainPackageDependencies(&self) -> windows_core::Result<IAppxManifestMainPackageDependenciesEnumerator>;);
}

impl IAppxManifestReader6_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetIsNonQualifiedResourcePackage(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestReader7_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetDriverDependencies(&self) -> windows_core::Result<IAppxManifestDriverDependenciesEnumerator>;);
    impl_com_contract_result_method!(fn GetOSPackageDependencies(&self) -> windows_core::Result<IAppxManifestOSPackageDependenciesEnumerator>;);
    impl_com_contract_result_method!(fn GetHostRuntimeDependencies(&self) -> windows_core::Result<IAppxManifestHostRuntimeDependenciesEnumerator>;);
}

impl IAppxManifestResourcesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestTargetDeviceFamiliesEnumerator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCurrent(&self) -> windows_core::Result<IAppxManifestTargetDeviceFamily>;);
    impl_com_contract_result_method!(fn GetHasCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAppxManifestTargetDeviceFamily_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetMinVersion(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetMaxVersionTested(&self) -> windows_core::Result<u64>;);
}

impl IAppxPackageEditor_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetWorkingDirectory(&self, workingdirectory: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateDeltaPackage(&self, updatedpackagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, baselinepackagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, deltapackagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateDeltaPackageUsingBaselineBlockMap(&self, updatedpackagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, baselineblockmapstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, baselinepackagefullname: &windows_core::PCWSTR, deltapackagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdatePackage(&self, baselinepackagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, deltapackagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, updateoption: APPX_PACKAGE_EDITOR_UPDATE_PACKAGE_OPTION) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdateEncryptedPackage(&self, baselineencryptedpackagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, deltapackagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, updateoption: APPX_PACKAGE_EDITOR_UPDATE_PACKAGE_OPTION, settings: *const APPX_ENCRYPTED_PACKAGE_SETTINGS2, keyinfo: *const APPX_KEY_INFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdatePackageManifest(&self, packagestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, updatedmanifeststream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, ispackageencrypted: windows_core::BOOL, options: APPX_PACKAGE_EDITOR_UPDATE_PACKAGE_MANIFEST_OPTIONS) -> windows_core::Result<()>;);
}

impl IAppxPackageReader_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetBlockMap(&self) -> windows_core::Result<IAppxBlockMapReader>;);
    impl_com_contract_result_method!(fn GetFootprintFile(&self, r#type: APPX_FOOTPRINT_FILE_TYPE) -> windows_core::Result<IAppxFile>;);
    impl_com_contract_result_method!(fn GetPayloadFile(&self, filename: &windows_core::PCWSTR) -> windows_core::Result<IAppxFile>;);
    impl_com_contract_result_method!(fn GetPayloadFiles(&self) -> windows_core::Result<IAppxFilesEnumerator>;);
    impl_com_contract_result_method!(fn GetManifest(&self) -> windows_core::Result<IAppxManifestReader>;);
}

impl IAppxPackageWriter_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddPayloadFile(&self, filename: &windows_core::PCWSTR, contenttype: &windows_core::PCWSTR, compressionoption: APPX_COMPRESSION_OPTION, inputstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self, manifest: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
}

impl IAppxPackageWriter2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Close(&self, manifest: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, contentgroupmap: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
}

impl IAppxPackageWriter3_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddPayloadFiles(&self, filecount: u32, payloadfiles: *const APPX_PACKAGE_WRITER_PAYLOAD_STREAM, memorylimit: u64) -> windows_core::Result<()>;);
}

impl IAppxPackagingDiagnosticEventSink_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn ReportContextChange(&self, changetype: APPX_PACKAGING_CONTEXT_CHANGE_TYPE, contextid: i32, contextname: &windows_core::PCSTR, contextmessage: &windows_core::PCWSTR, detailsmessage: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReportError(&self, errormessage: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IAppxPackagingDiagnosticEventSinkManager_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetSinkForProcess(&self, sink: windows_core::Ref<'_, IAppxPackagingDiagnosticEventSink>) -> windows_core::Result<()>;);
}

impl IAppxSourceContentGroupMapReader_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetRequiredGroup(&self) -> windows_core::Result<IAppxContentGroup>;);
    impl_com_contract_result_method!(fn GetAutomaticGroups(&self) -> windows_core::Result<IAppxContentGroupsEnumerator>;);
}

impl IDirectInput2A_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn FindDevice(&self, param0: *const windows_core::GUID, param1: &windows_core::PCSTR, param2: *mut windows_core::GUID) -> windows_core::Result<()>;);
}

impl IDirectInputA_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateDevice(&self, param0: *const windows_core::GUID, param1: windows_core::OutRef<'_, IDirectInputDeviceA>, param2: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumDevices(&self, param0: u32, param1: LPDIENUMDEVICESCALLBACKA, param2: *mut core::ffi::c_void, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceStatus(&self, param0: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RunControlPanel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Initialize(&self, param0: windows::Win32::Foundation::HINSTANCE, param1: u32) -> windows_core::Result<()>;);
}

impl IDirectInput2W_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn FindDevice(&self, param0: *const windows_core::GUID, param1: &windows_core::PCWSTR, param2: *mut windows_core::GUID) -> windows_core::Result<()>;);
}

impl IDirectInputW_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateDevice(&self, param0: *const windows_core::GUID, param1: windows_core::OutRef<'_, IDirectInputDeviceW>, param2: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumDevices(&self, param0: u32, param1: LPDIENUMDEVICESCALLBACKW, param2: *mut core::ffi::c_void, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceStatus(&self, param0: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RunControlPanel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Initialize(&self, param0: windows::Win32::Foundation::HINSTANCE, param1: u32) -> windows_core::Result<()>;);
}

impl IDirectInput7A_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateDeviceEx(&self, param0: *const windows_core::GUID, param1: *const windows_core::GUID, param2: *mut *mut core::ffi::c_void, param3: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl IDirectInput7W_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateDeviceEx(&self, param0: *const windows_core::GUID, param1: *const windows_core::GUID, param2: *mut *mut core::ffi::c_void, param3: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl IDirectInput8A_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateDevice(&self, param0: *const windows_core::GUID, param1: windows_core::OutRef<'_, IDirectInputDevice8A>, param2: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumDevices(&self, param0: u32, param1: LPDIENUMDEVICESCALLBACKA, param2: *mut core::ffi::c_void, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceStatus(&self, param0: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RunControlPanel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Initialize(&self, param0: windows::Win32::Foundation::HINSTANCE, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindDevice(&self, param0: *const windows_core::GUID, param1: &windows_core::PCSTR, param2: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumDevicesBySemantics(&self, param0: &windows_core::PCSTR, param1: *mut DIACTIONFORMATA, param2: LPDIENUMDEVICESBYSEMANTICSCBA, param3: *mut core::ffi::c_void, param4: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConfigureDevices(&self, param0: LPDICONFIGUREDEVICESCALLBACK, param1: *mut DICONFIGUREDEVICESPARAMSA, param2: u32, param3: *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IDirectInput8W_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateDevice(&self, param0: *const windows_core::GUID, param1: windows_core::OutRef<'_, IDirectInputDevice8W>, param2: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumDevices(&self, param0: u32, param1: LPDIENUMDEVICESCALLBACKW, param2: *mut core::ffi::c_void, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceStatus(&self, param0: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RunControlPanel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Initialize(&self, param0: windows::Win32::Foundation::HINSTANCE, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindDevice(&self, param0: *const windows_core::GUID, param1: &windows_core::PCWSTR, param2: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumDevicesBySemantics(&self, param0: &windows_core::PCWSTR, param1: *mut DIACTIONFORMATW, param2: LPDIENUMDEVICESBYSEMANTICSCBW, param3: *mut core::ffi::c_void, param4: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConfigureDevices(&self, param0: LPDICONFIGUREDEVICESCALLBACK, param1: *mut DICONFIGUREDEVICESPARAMSW, param2: u32, param3: *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IDirectInputDevice2A_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateEffect(&self, param0: *const windows_core::GUID, param1: *mut DIEFFECT, param2: windows_core::OutRef<'_, IDirectInputEffect>, param3: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumEffects(&self, param0: LPDIENUMEFFECTSCALLBACKA, param1: *mut core::ffi::c_void, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEffectInfo(&self, param0: *mut DIEFFECTINFOA, param1: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetForceFeedbackState(&self, param0: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendForceFeedbackCommand(&self, param0: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumCreatedEffectObjects(&self, param0: LPDIENUMCREATEDEFFECTOBJECTSCALLBACK, param1: *mut core::ffi::c_void, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Escape(&self, param0: *mut DIEFFESCAPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Poll(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendDeviceData(&self, param0: u32, param1: *mut DIDEVICEOBJECTDATA, param2: *mut u32, param3: u32) -> windows_core::Result<()>;);
}

impl IDirectInputDeviceA_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCapabilities(&self, param0: *mut DIDEVCAPS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumObjects(&self, param0: LPDIENUMDEVICEOBJECTSCALLBACKA, param1: *mut core::ffi::c_void, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, param0: *const windows_core::GUID, param1: *mut DIPROPHEADER) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProperty(&self, param0: *const windows_core::GUID, param1: *mut DIPROPHEADER) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Acquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unacquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceState(&self, param0: u32, param1: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceData(&self, param0: u32, param1: *mut DIDEVICEOBJECTDATA, param2: *mut u32, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDataFormat(&self, param0: *mut DIDATAFORMAT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEventNotification(&self, param0: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCooperativeLevel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetObjectInfo(&self, param0: *mut DIDEVICEOBJECTINSTANCEA, param1: u32, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceInfo(&self, param0: *mut DIDEVICEINSTANCEA) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RunControlPanel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Initialize(&self, param0: windows::Win32::Foundation::HINSTANCE, param1: u32, param2: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl IDirectInputDevice2W_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateEffect(&self, param0: *const windows_core::GUID, param1: *mut DIEFFECT, param2: windows_core::OutRef<'_, IDirectInputEffect>, param3: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumEffects(&self, param0: LPDIENUMEFFECTSCALLBACKW, param1: *mut core::ffi::c_void, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEffectInfo(&self, param0: *mut DIEFFECTINFOW, param1: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetForceFeedbackState(&self, param0: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendForceFeedbackCommand(&self, param0: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumCreatedEffectObjects(&self, param0: LPDIENUMCREATEDEFFECTOBJECTSCALLBACK, param1: *mut core::ffi::c_void, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Escape(&self, param0: *mut DIEFFESCAPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Poll(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendDeviceData(&self, param0: u32, param1: *mut DIDEVICEOBJECTDATA, param2: *mut u32, param3: u32) -> windows_core::Result<()>;);
}

impl IDirectInputDeviceW_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCapabilities(&self, param0: *mut DIDEVCAPS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumObjects(&self, param0: LPDIENUMDEVICEOBJECTSCALLBACKW, param1: *mut core::ffi::c_void, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, param0: *const windows_core::GUID, param1: *mut DIPROPHEADER) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProperty(&self, param0: *const windows_core::GUID, param1: *mut DIPROPHEADER) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Acquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unacquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceState(&self, param0: u32, param1: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceData(&self, param0: u32, param1: *mut DIDEVICEOBJECTDATA, param2: *mut u32, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDataFormat(&self, param0: *mut DIDATAFORMAT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEventNotification(&self, param0: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCooperativeLevel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetObjectInfo(&self, param0: *mut DIDEVICEOBJECTINSTANCEW, param1: u32, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceInfo(&self, param0: *mut DIDEVICEINSTANCEW) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RunControlPanel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Initialize(&self, param0: windows::Win32::Foundation::HINSTANCE, param1: u32, param2: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl IDirectInputDevice7A_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn EnumEffectsInFile(&self, param0: &windows_core::PCSTR, param1: LPDIENUMEFFECTSINFILECALLBACK, param2: *mut core::ffi::c_void, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteEffectToFile(&self, param0: &windows_core::PCSTR, param1: u32, param2: *mut DIFILEEFFECT, param3: u32) -> windows_core::Result<()>;);
}

impl IDirectInputDevice7W_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn EnumEffectsInFile(&self, param0: &windows_core::PCWSTR, param1: LPDIENUMEFFECTSINFILECALLBACK, param2: *mut core::ffi::c_void, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteEffectToFile(&self, param0: &windows_core::PCWSTR, param1: u32, param2: *mut DIFILEEFFECT, param3: u32) -> windows_core::Result<()>;);
}

impl IDirectInputDevice8A_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCapabilities(&self, param0: *mut DIDEVCAPS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumObjects(&self, param0: LPDIENUMDEVICEOBJECTSCALLBACKA, param1: *mut core::ffi::c_void, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, param0: *const windows_core::GUID, param1: *mut DIPROPHEADER) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProperty(&self, param0: *const windows_core::GUID, param1: *mut DIPROPHEADER) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Acquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unacquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceState(&self, param0: u32, param1: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceData(&self, param0: u32, param1: *mut DIDEVICEOBJECTDATA, param2: *mut u32, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDataFormat(&self, param0: *mut DIDATAFORMAT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEventNotification(&self, param0: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCooperativeLevel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetObjectInfo(&self, param0: *mut DIDEVICEOBJECTINSTANCEA, param1: u32, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceInfo(&self, param0: *mut DIDEVICEINSTANCEA) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RunControlPanel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Initialize(&self, param0: windows::Win32::Foundation::HINSTANCE, param1: u32, param2: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateEffect(&self, param0: *const windows_core::GUID, param1: *mut DIEFFECT, param2: windows_core::OutRef<'_, IDirectInputEffect>, param3: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumEffects(&self, param0: LPDIENUMEFFECTSCALLBACKA, param1: *mut core::ffi::c_void, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEffectInfo(&self, param0: *mut DIEFFECTINFOA, param1: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetForceFeedbackState(&self, param0: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendForceFeedbackCommand(&self, param0: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumCreatedEffectObjects(&self, param0: LPDIENUMCREATEDEFFECTOBJECTSCALLBACK, param1: *mut core::ffi::c_void, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Escape(&self, param0: *mut DIEFFESCAPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Poll(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendDeviceData(&self, param0: u32, param1: *mut DIDEVICEOBJECTDATA, param2: *mut u32, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumEffectsInFile(&self, param0: &windows_core::PCSTR, param1: LPDIENUMEFFECTSINFILECALLBACK, param2: *mut core::ffi::c_void, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteEffectToFile(&self, param0: &windows_core::PCSTR, param1: u32, param2: *mut DIFILEEFFECT, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BuildActionMap(&self, param0: *mut DIACTIONFORMATA, param1: &windows_core::PCSTR, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetActionMap(&self, param0: *mut DIACTIONFORMATA, param1: &windows_core::PCSTR, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetImageInfo(&self, param0: *mut DIDEVICEIMAGEINFOHEADERA) -> windows_core::Result<()>;);
}

impl IDirectInputDevice8W_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCapabilities(&self, param0: *mut DIDEVCAPS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumObjects(&self, param0: LPDIENUMDEVICEOBJECTSCALLBACKW, param1: *mut core::ffi::c_void, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, param0: *const windows_core::GUID, param1: *mut DIPROPHEADER) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProperty(&self, param0: *const windows_core::GUID, param1: *mut DIPROPHEADER) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Acquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unacquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceState(&self, param0: u32, param1: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceData(&self, param0: u32, param1: *mut DIDEVICEOBJECTDATA, param2: *mut u32, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDataFormat(&self, param0: *mut DIDATAFORMAT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEventNotification(&self, param0: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCooperativeLevel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetObjectInfo(&self, param0: *mut DIDEVICEOBJECTINSTANCEW, param1: u32, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceInfo(&self, param0: *mut DIDEVICEINSTANCEW) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RunControlPanel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Initialize(&self, param0: windows::Win32::Foundation::HINSTANCE, param1: u32, param2: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateEffect(&self, param0: *const windows_core::GUID, param1: *mut DIEFFECT, param2: windows_core::OutRef<'_, IDirectInputEffect>, param3: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumEffects(&self, param0: LPDIENUMEFFECTSCALLBACKW, param1: *mut core::ffi::c_void, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEffectInfo(&self, param0: *mut DIEFFECTINFOW, param1: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetForceFeedbackState(&self, param0: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendForceFeedbackCommand(&self, param0: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumCreatedEffectObjects(&self, param0: LPDIENUMCREATEDEFFECTOBJECTSCALLBACK, param1: *mut core::ffi::c_void, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Escape(&self, param0: *mut DIEFFESCAPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Poll(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendDeviceData(&self, param0: u32, param1: *mut DIDEVICEOBJECTDATA, param2: *mut u32, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumEffectsInFile(&self, param0: &windows_core::PCWSTR, param1: LPDIENUMEFFECTSINFILECALLBACK, param2: *mut core::ffi::c_void, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteEffectToFile(&self, param0: &windows_core::PCWSTR, param1: u32, param2: *mut DIFILEEFFECT, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BuildActionMap(&self, param0: *mut DIACTIONFORMATW, param1: &windows_core::PCWSTR, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetActionMap(&self, param0: *mut DIACTIONFORMATW, param1: &windows_core::PCWSTR, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetImageInfo(&self, param0: *mut DIDEVICEIMAGEINFOHEADERW) -> windows_core::Result<()>;);
}

impl IDirectInputEffect_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, param0: windows::Win32::Foundation::HINSTANCE, param1: u32, param2: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEffectGuid(&self, param0: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetParameters(&self, param0: *mut DIEFFECT, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetParameters(&self, param0: *mut DIEFFECT, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Start(&self, param0: u32, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Stop(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEffectStatus(&self, param0: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Download(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unload(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Escape(&self, param0: *mut DIEFFESCAPE) -> windows_core::Result<()>;);
}

impl IDirectInputEffectDriver_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn DeviceID(&self, param0: u32, param1: u32, param2: u32, param3: u32, param4: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetVersions(&self, param0: *mut DIDRIVERVERSIONS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Escape(&self, param0: u32, param1: u32, param2: *mut DIEFFESCAPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetGain(&self, param0: u32, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendForceFeedbackCommand(&self, param0: u32, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetForceFeedbackState(&self, param0: u32, param1: *mut DIDEVICESTATE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DownloadEffect(&self, param0: u32, param1: u32, param2: *mut u32, param3: *mut DIEFFECT, param4: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DestroyEffect(&self, param0: u32, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartEffect(&self, param0: u32, param1: u32, param2: u32, param3: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StopEffect(&self, param0: u32, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEffectStatus(&self, param0: u32, param1: u32, param2: *mut u32) -> windows_core::Result<()>;);
}

impl IDirectInputJoyConfig_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Acquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unacquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCooperativeLevel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendNotify(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumTypes(&self, param0: LPDIJOYTYPECALLBACK, param1: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetTypeInfo(&self, param0: &windows_core::PCWSTR, param1: *mut DIJOYTYPEINFO, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetTypeInfo(&self, param0: &windows_core::PCWSTR, param1: *mut DIJOYTYPEINFO, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteType(&self, param0: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConfig(&self, param0: u32, param1: *mut DIJOYCONFIG, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetConfig(&self, param0: u32, param1: *mut DIJOYCONFIG, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteConfig(&self, param0: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUserValues(&self, param0: *mut DIJOYUSERVALUES, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetUserValues(&self, param0: *mut DIJOYUSERVALUES, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddNewHardware(&self, param0: windows::Win32::Foundation::HWND, param1: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OpenTypeKey(&self, param0: &windows_core::PCWSTR, param1: u32, param2: *mut windows::Win32::System::Registry::HKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OpenConfigKey(&self, param0: u32, param1: u32, param2: *mut windows::Win32::System::Registry::HKEY) -> windows_core::Result<()>;);
}

impl IDirectInputJoyConfig8_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Acquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unacquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCooperativeLevel(&self, param0: windows::Win32::Foundation::HWND, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendNotify(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumTypes(&self, param0: LPDIJOYTYPECALLBACK, param1: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetTypeInfo(&self, param0: &windows_core::PCWSTR, param1: *mut DIJOYTYPEINFO, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetTypeInfo(&self, param0: &windows_core::PCWSTR, param1: *mut DIJOYTYPEINFO, param2: u32, param3: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteType(&self, param0: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConfig(&self, param0: u32, param1: *mut DIJOYCONFIG, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetConfig(&self, param0: u32, param1: *mut DIJOYCONFIG, param2: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteConfig(&self, param0: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUserValues(&self, param0: *mut DIJOYUSERVALUES, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetUserValues(&self, param0: *mut DIJOYUSERVALUES, param1: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddNewHardware(&self, param0: windows::Win32::Foundation::HWND, param1: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OpenTypeKey(&self, param0: &windows_core::PCWSTR, param1: u32, param2: *mut windows::Win32::System::Registry::HKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OpenAppStatusKey(&self, param0: *mut windows::Win32::System::Registry::HKEY) -> windows_core::Result<()>;);
}

impl IConnectionRequestCallback_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OnComplete(&self, hrstatus: windows_core::HRESULT) -> windows_core::Result<()>;);
}

impl IEnumPortableDeviceConnectors_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, crequested: u32, pconnectors: *mut Option<IPortableDeviceConnector>, pcfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, cconnectors: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<IEnumPortableDeviceConnectors>;);
}

impl IEnumPortableDeviceObjectIDs_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_default_method!(fn Next(&self, cobjects: u32, pobjids: *mut windows_core::PWSTR, pcfetched: *mut u32) -> windows_core::HRESULT;);
    impl_com_contract_default_method!(fn Skip(&self, cobjects: u32) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<IEnumPortableDeviceObjectIDs>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
}

impl IMediaRadioManager_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetRadioInstances(&self) -> windows_core::Result<IRadioInstanceCollection>;);
    impl_com_contract_result_method!(fn OnSystemRadioStateChange(&self, sysradiostate: SYSTEM_RADIO_STATE, utimeoutsec: u32) -> windows_core::Result<()>;);
}

impl IMediaRadioManagerNotifySink_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OnInstanceAdd(&self, pradioinstance: windows_core::Ref<'_, IRadioInstance>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnInstanceRemove(&self, bstrradioinstanceid: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnInstanceRadioChange(&self, bstrradioinstanceid: &windows_core::BSTR, radiostate: DEVICE_RADIO_STATE) -> windows_core::Result<()>;);
}

impl IPortableDevice_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Open(&self, pszpnpdeviceid: &windows_core::PCWSTR, pclientinfo: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendCommand(&self, dwflags: u32, pparameters: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn Content(&self) -> windows_core::Result<IPortableDeviceContent>;);
    impl_com_contract_result_method!(fn Capabilities(&self) -> windows_core::Result<IPortableDeviceCapabilities>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Advise(&self, dwflags: u32, pcallback: windows_core::Ref<'_, IPortableDeviceEventCallback>, pparameters: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn Unadvise(&self, pszcookie: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPnPDeviceID(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IPortableDeviceCapabilities_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetSupportedCommands(&self) -> windows_core::Result<IPortableDeviceKeyCollection>;);
    impl_com_contract_result_method!(fn GetCommandOptions(&self, command: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn GetFunctionalCategories(&self) -> windows_core::Result<IPortableDevicePropVariantCollection>;);
    impl_com_contract_result_method!(fn GetFunctionalObjects(&self, category: *const windows_core::GUID) -> windows_core::Result<IPortableDevicePropVariantCollection>;);
    impl_com_contract_result_method!(fn GetSupportedContentTypes(&self, category: *const windows_core::GUID) -> windows_core::Result<IPortableDevicePropVariantCollection>;);
    impl_com_contract_result_method!(fn GetSupportedFormats(&self, contenttype: *const windows_core::GUID) -> windows_core::Result<IPortableDevicePropVariantCollection>;);
    impl_com_contract_result_method!(fn GetSupportedFormatProperties(&self, format: *const windows_core::GUID) -> windows_core::Result<IPortableDeviceKeyCollection>;);
    impl_com_contract_result_method!(fn GetFixedPropertyAttributes(&self, format: *const windows_core::GUID, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSupportedEvents(&self) -> windows_core::Result<IPortableDevicePropVariantCollection>;);
    impl_com_contract_result_method!(fn GetEventOptions(&self, event: *const windows_core::GUID) -> windows_core::Result<IPortableDeviceValues>;);
}

impl IPortableDeviceConnector_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Connect(&self, pcallback: windows_core::Ref<'_, IConnectionRequestCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Disconnect(&self, pcallback: windows_core::Ref<'_, IConnectionRequestCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Cancel(&self, pcallback: windows_core::Ref<'_, IConnectionRequestCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, ppropertykey: *const windows::Win32::Foundation::DEVPROPKEY, ppropertytype: *mut windows::Win32::Devices::Properties::DEVPROPTYPE, ppdata: *mut *mut u8, pcbdata: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProperty(&self, ppropertykey: *const windows::Win32::Foundation::DEVPROPKEY, propertytype: windows::Win32::Devices::Properties::DEVPROPTYPE, pdata: *const u8, cbdata: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPnPID(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IPortableDeviceContent_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn EnumObjects(&self, dwflags: u32, pszparentobjectid: &windows_core::PCWSTR, pfilter: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<IEnumPortableDeviceObjectIDs>;);
    impl_com_contract_result_method!(fn Properties(&self) -> windows_core::Result<IPortableDeviceProperties>;);
    impl_com_contract_result_method!(fn Transfer(&self) -> windows_core::Result<IPortableDeviceResources>;);
    impl_com_contract_result_method!(fn CreateObjectWithPropertiesOnly(&self, pvalues: windows_core::Ref<'_, IPortableDeviceValues>, ppszobjectid: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateObjectWithPropertiesAndData(&self, pvalues: windows_core::Ref<'_, IPortableDeviceValues>, ppdata: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>, pdwoptimalwritebuffersize: *mut u32, ppszcookie: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Delete(&self, dwoptions: u32, pobjectids: windows_core::Ref<'_, IPortableDevicePropVariantCollection>, ppresults: windows_core::OutRef<'_, IPortableDevicePropVariantCollection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetObjectIDsFromPersistentUniqueIDs(&self, ppersistentuniqueids: windows_core::Ref<'_, IPortableDevicePropVariantCollection>) -> windows_core::Result<IPortableDevicePropVariantCollection>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Move(&self, pobjectids: windows_core::Ref<'_, IPortableDevicePropVariantCollection>, pszdestinationfolderobjectid: &windows_core::PCWSTR, ppresults: windows_core::OutRef<'_, IPortableDevicePropVariantCollection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Copy(&self, pobjectids: windows_core::Ref<'_, IPortableDevicePropVariantCollection>, pszdestinationfolderobjectid: &windows_core::PCWSTR, ppresults: windows_core::OutRef<'_, IPortableDevicePropVariantCollection>) -> windows_core::Result<()>;);
}

impl IPortableDeviceContent2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn UpdateObjectWithPropertiesAndData(&self, pszobjectid: &windows_core::PCWSTR, pproperties: windows_core::Ref<'_, IPortableDeviceValues>, ppdata: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>, pdwoptimalwritebuffersize: *mut u32) -> windows_core::Result<()>;);
}

impl IPortableDeviceDataStream_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetObjectID(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
}

impl IPortableDeviceDispatchFactory_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetDeviceDispatch(&self, pszpnpdeviceid: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Com::IDispatch>;);
}

impl IPortableDeviceEventCallback_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OnEvent(&self, peventparameters: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<()>;);
}

impl IPortableDeviceKeyCollection_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self, pcelems: *const u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAt(&self, dwindex: u32, pkey: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Add(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveAt(&self, dwindex: u32) -> windows_core::Result<()>;);
}

impl IPortableDeviceManager_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetDevices(&self, ppnpdeviceids: *mut windows_core::PWSTR, pcpnpdeviceids: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RefreshDeviceList(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceFriendlyName(&self, pszpnpdeviceid: &windows_core::PCWSTR, pdevicefriendlyname: windows_core::PWSTR, pcchdevicefriendlyname: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceDescription(&self, pszpnpdeviceid: &windows_core::PCWSTR, pdevicedescription: windows_core::PWSTR, pcchdevicedescription: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceManufacturer(&self, pszpnpdeviceid: &windows_core::PCWSTR, pdevicemanufacturer: windows_core::PWSTR, pcchdevicemanufacturer: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceProperty(&self, pszpnpdeviceid: &windows_core::PCWSTR, pszdevicepropertyname: &windows_core::PCWSTR, pdata: *mut u8, pcbdata: *mut u32, pdwtype: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPrivateDevices(&self, ppnpdeviceids: *mut windows_core::PWSTR, pcpnpdeviceids: *mut u32) -> windows_core::Result<()>;);
}

impl IPortableDevicePropVariantCollection_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self, pcelems: *const u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAt(&self, dwindex: u32, pvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Add(&self, pvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetType(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn ChangeType(&self, vt: u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveAt(&self, dwindex: u32) -> windows_core::Result<()>;);
}

impl IPortableDeviceProperties_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetSupportedProperties(&self, pszobjectid: &windows_core::PCWSTR) -> windows_core::Result<IPortableDeviceKeyCollection>;);
    impl_com_contract_result_method!(fn GetPropertyAttributes(&self, pszobjectid: &windows_core::PCWSTR, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn GetValues(&self, pszobjectid: &windows_core::PCWSTR, pkeys: windows_core::Ref<'_, IPortableDeviceKeyCollection>) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn SetValues(&self, pszobjectid: &windows_core::PCWSTR, pvalues: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn Delete(&self, pszobjectid: &windows_core::PCWSTR, pkeys: windows_core::Ref<'_, IPortableDeviceKeyCollection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
}

impl IPortableDevicePropertiesBulk_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn QueueGetValuesByObjectList(&self, pobjectids: windows_core::Ref<'_, IPortableDevicePropVariantCollection>, pkeys: windows_core::Ref<'_, IPortableDeviceKeyCollection>, pcallback: windows_core::Ref<'_, IPortableDevicePropertiesBulkCallback>) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn QueueGetValuesByObjectFormat(&self, pguidobjectformat: *const windows_core::GUID, pszparentobjectid: &windows_core::PCWSTR, dwdepth: u32, pkeys: windows_core::Ref<'_, IPortableDeviceKeyCollection>, pcallback: windows_core::Ref<'_, IPortableDevicePropertiesBulkCallback>) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn QueueSetValuesByObjectList(&self, pobjectvalues: windows_core::Ref<'_, IPortableDeviceValuesCollection>, pcallback: windows_core::Ref<'_, IPortableDevicePropertiesBulkCallback>) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn Start(&self, pcontext: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Cancel(&self, pcontext: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl IPortableDevicePropertiesBulkCallback_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OnStart(&self, pcontext: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnProgress(&self, pcontext: *const windows_core::GUID, presults: windows_core::Ref<'_, IPortableDeviceValuesCollection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnEnd(&self, pcontext: *const windows_core::GUID, hrstatus: windows_core::HRESULT) -> windows_core::Result<()>;);
}

impl IPortableDeviceResources_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetSupportedResources(&self, pszobjectid: &windows_core::PCWSTR) -> windows_core::Result<IPortableDeviceKeyCollection>;);
    impl_com_contract_result_method!(fn GetResourceAttributes(&self, pszobjectid: &windows_core::PCWSTR, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn GetStream(&self, pszobjectid: &windows_core::PCWSTR, key: *const windows::Win32::Foundation::PROPERTYKEY, dwmode: u32, pdwoptimalbuffersize: *mut u32, ppstream: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Delete(&self, pszobjectid: &windows_core::PCWSTR, pkeys: windows_core::Ref<'_, IPortableDeviceKeyCollection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateResource(&self, presourceattributes: windows_core::Ref<'_, IPortableDeviceValues>, ppdata: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>, pdwoptimalwritebuffersize: *mut u32, ppszcookie: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
}

impl IPortableDeviceService_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Open(&self, pszpnpserviceid: &windows_core::PCWSTR, pclientinfo: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Capabilities(&self) -> windows_core::Result<IPortableDeviceServiceCapabilities>;);
    impl_com_contract_result_method!(fn Content(&self) -> windows_core::Result<IPortableDeviceContent2>;);
    impl_com_contract_result_method!(fn Methods(&self) -> windows_core::Result<IPortableDeviceServiceMethods>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetServiceObjectID(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetPnPServiceID(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn Advise(&self, dwflags: u32, pcallback: windows_core::Ref<'_, IPortableDeviceEventCallback>, pparameters: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn Unadvise(&self, pszcookie: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendCommand(&self, dwflags: u32, pparameters: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<IPortableDeviceValues>;);
}

impl IPortableDeviceServiceActivation_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OpenAsync(&self, pszpnpserviceid: &windows_core::PCWSTR, pclientinfo: windows_core::Ref<'_, IPortableDeviceValues>, pcallback: windows_core::Ref<'_, IPortableDeviceServiceOpenCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CancelOpenAsync(&self) -> windows_core::Result<()>;);
}

impl IPortableDeviceServiceCapabilities_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetSupportedMethods(&self) -> windows_core::Result<IPortableDevicePropVariantCollection>;);
    impl_com_contract_result_method!(fn GetSupportedMethodsByFormat(&self, format: *const windows_core::GUID) -> windows_core::Result<IPortableDevicePropVariantCollection>;);
    impl_com_contract_result_method!(fn GetMethodAttributes(&self, method: *const windows_core::GUID) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn GetMethodParameterAttributes(&self, method: *const windows_core::GUID, parameter: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn GetSupportedFormats(&self) -> windows_core::Result<IPortableDevicePropVariantCollection>;);
    impl_com_contract_result_method!(fn GetFormatAttributes(&self, format: *const windows_core::GUID) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn GetSupportedFormatProperties(&self, format: *const windows_core::GUID) -> windows_core::Result<IPortableDeviceKeyCollection>;);
    impl_com_contract_result_method!(fn GetFormatPropertyAttributes(&self, format: *const windows_core::GUID, property: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn GetSupportedEvents(&self) -> windows_core::Result<IPortableDevicePropVariantCollection>;);
    impl_com_contract_result_method!(fn GetEventAttributes(&self, event: *const windows_core::GUID) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn GetEventParameterAttributes(&self, event: *const windows_core::GUID, parameter: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn GetInheritedServices(&self, dwinheritancetype: u32) -> windows_core::Result<IPortableDevicePropVariantCollection>;);
    impl_com_contract_result_method!(fn GetFormatRenderingProfiles(&self, format: *const windows_core::GUID) -> windows_core::Result<IPortableDeviceValuesCollection>;);
    impl_com_contract_result_method!(fn GetSupportedCommands(&self) -> windows_core::Result<IPortableDeviceKeyCollection>;);
    impl_com_contract_result_method!(fn GetCommandOptions(&self, command: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
}

impl IPortableDeviceServiceManager_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetDeviceServices(&self, pszpnpdeviceid: &windows_core::PCWSTR, guidservicecategory: *const windows_core::GUID, pservices: *mut windows_core::PWSTR, pcservices: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceForService(&self, pszpnpserviceid: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IPortableDeviceServiceMethodCallback_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OnComplete(&self, hrstatus: windows_core::HRESULT, presults: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<()>;);
}

impl IPortableDeviceServiceMethods_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Invoke(&self, method: *const windows_core::GUID, pparameters: windows_core::Ref<'_, IPortableDeviceValues>, ppresults: windows_core::OutRef<'_, IPortableDeviceValues>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InvokeAsync(&self, method: *const windows_core::GUID, pparameters: windows_core::Ref<'_, IPortableDeviceValues>, pcallback: windows_core::Ref<'_, IPortableDeviceServiceMethodCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Cancel(&self, pcallback: windows_core::Ref<'_, IPortableDeviceServiceMethodCallback>) -> windows_core::Result<()>;);
}

impl IPortableDeviceServiceOpenCallback_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OnComplete(&self, hrstatus: windows_core::HRESULT) -> windows_core::Result<()>;);
}

impl IPortableDeviceUnitsStream_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SeekInUnits(&self, dlibmove: i64, units: WPD_STREAM_UNITS, dworigin: u32, plibnewposition: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Cancel(&self) -> windows_core::Result<()>;);
}

impl IPortableDeviceValues_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self, pcelt: *const u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAt(&self, index: u32, pkey: *mut windows::Win32::Foundation::PROPERTYKEY, pvalue: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, pvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
    impl_com_contract_result_method!(fn SetStringValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, value: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStringValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn SetUnsignedIntegerValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, value: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUnsignedIntegerValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetSignedIntegerValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, value: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSignedIntegerValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetUnsignedLargeIntegerValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, value: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUnsignedLargeIntegerValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn SetSignedLargeIntegerValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, value: i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSignedLargeIntegerValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<i64>;);
    impl_com_contract_result_method!(fn SetFloatValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, value: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFloatValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetErrorValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, value: windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetErrorValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows_core::HRESULT>;);
    impl_com_contract_result_method!(fn SetKeyValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, value: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetKeyValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, pvalue: *mut windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetBoolValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, value: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetBoolValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn SetIUnknownValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, pvalue: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIUnknownValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn SetGuidValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, value: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetGuidValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn SetBufferValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, pvalue: *const u8, cbvalue: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetBufferValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, ppvalue: *mut *mut u8, pcbvalue: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetIPortableDeviceValuesValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, pvalue: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIPortableDeviceValuesValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn SetIPortableDevicePropVariantCollectionValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, pvalue: windows_core::Ref<'_, IPortableDevicePropVariantCollection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIPortableDevicePropVariantCollectionValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<IPortableDevicePropVariantCollection>;);
    impl_com_contract_result_method!(fn SetIPortableDeviceKeyCollectionValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, pvalue: windows_core::Ref<'_, IPortableDeviceKeyCollection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIPortableDeviceKeyCollectionValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<IPortableDeviceKeyCollection>;);
    impl_com_contract_result_method!(fn SetIPortableDeviceValuesCollectionValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, pvalue: windows_core::Ref<'_, IPortableDeviceValuesCollection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIPortableDeviceValuesCollectionValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<IPortableDeviceValuesCollection>;);
    impl_com_contract_result_method!(fn RemoveValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CopyValuesFromPropertyStore(&self, pstore: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CopyValuesToPropertyStore(&self, pstore: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
}

impl IPortableDeviceValuesCollection_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self, pcelems: *const u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAt(&self, dwindex: u32) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn Add(&self, pvalues: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveAt(&self, dwindex: u32) -> windows_core::Result<()>;);
}

impl IPortableDeviceWebControl_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetDeviceFromId(&self, deviceid: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn GetDeviceFromIdAsync(&self, deviceid: &windows_core::BSTR, pcompletionhandler: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>, perrorhandler: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
}

impl IRadioInstance_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetRadioManagerSignature(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetInstanceSignature(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetFriendlyName(&self, lcid: u32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetRadioState(&self) -> windows_core::Result<DEVICE_RADIO_STATE>;);
    impl_com_contract_result_method!(fn SetRadioState(&self, radiostate: DEVICE_RADIO_STATE, utimeoutsec: u32) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn IsMultiComm(&self) -> windows_core::BOOL;);
    impl_com_contract_default_method!(fn IsAssociatingDevice(&self) -> windows_core::BOOL;);
}

impl IRadioInstanceCollection_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetAt(&self, uindex: u32) -> windows_core::Result<IRadioInstance>;);
}

impl IWpdSerializer_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetIPortableDeviceValuesFromBuffer(&self, pbuffer: *const u8, dwinputbufferlength: u32) -> windows_core::Result<IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn WriteIPortableDeviceValuesToBuffer(&self, dwoutputbufferlength: u32, presults: windows_core::Ref<'_, IPortableDeviceValues>, pbuffer: *mut u8, pdwbyteswritten: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetBufferFromIPortableDeviceValues(&self, psource: windows_core::Ref<'_, IPortableDeviceValues>, ppbuffer: *mut *mut u8, pdwbuffersize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSerializedSize(&self, psource: windows_core::Ref<'_, IPortableDeviceValues>) -> windows_core::Result<u32>;);
}

impl IWSDAddress_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Serialize(&self, pszbuffer: windows_core::PWSTR, cchlength: u32, fsafe: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Deserialize(&self, pszbuffer: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IWSDAsyncCallback_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AsyncOperationComplete(&self, pasyncresult: windows_core::Ref<'_, IWSDAsyncResult>, pasyncstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl IWSDAsyncResult_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetCallback(&self, pcallback: windows_core::Ref<'_, IWSDAsyncCallback>, pasyncstate: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetWaitHandle(&self, hwaithandle: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HasCompleted(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAsyncState(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn Abort(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEvent(&self, pevent: *mut WSD_EVENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEndpointProxy(&self) -> windows_core::Result<IWSDEndpointProxy>;);
}

impl IWSDDeviceHost_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Init(&self, pszlocalid: &windows_core::PCWSTR, pcontext: windows_core::Ref<'_, IWSDXMLContext>, pphostaddresses: *const Option<IWSDAddress>, dwhostaddresscount: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Start(&self, ullinstanceid: u64, pscopelist: *const WSD_URI_LIST, pnotificationsink: windows_core::Ref<'_, IWSDDeviceHostNotify>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Stop(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Terminate(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterPortType(&self, pporttype: *const WSD_PORT_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetMetadata(&self, pthismodelmetadata: *const WSD_THIS_MODEL_METADATA, pthisdevicemetadata: *const WSD_THIS_DEVICE_METADATA, phostmetadata: *const WSD_HOST_METADATA, pcustommetadata: *const WSD_METADATA_SECTION_LIST) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterService(&self, pszserviceid: &windows_core::PCWSTR, pservice: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RetireService(&self, pszserviceid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddDynamicService(&self, pszserviceid: &windows_core::PCWSTR, pszendpointaddress: &windows_core::PCWSTR, pporttype: *const WSD_PORT_TYPE, pportname: *const WSDXML_NAME, pany: *const WSDXML_ELEMENT, pservice: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveDynamicService(&self, pszserviceid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetServiceDiscoverable(&self, pszserviceid: &windows_core::PCWSTR, fdiscoverable: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SignalEvent(&self, pszserviceid: &windows_core::PCWSTR, pbody: *const core::ffi::c_void, poperation: *const WSD_OPERATION) -> windows_core::Result<()>;);
}

impl IWSDDeviceHostNotify_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetService(&self, pszserviceid: &windows_core::PCWSTR) -> windows_core::Result<windows_core::IUnknown>;);
}

impl IWSDDeviceProxy_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Init(&self, pszdeviceid: &windows_core::PCWSTR, pdeviceaddress: windows_core::Ref<'_, IWSDAddress>, pszlocalid: &windows_core::PCWSTR, pcontext: windows_core::Ref<'_, IWSDXMLContext>, psponsor: windows_core::Ref<'_, IWSDDeviceProxy>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginGetMetadata(&self) -> windows_core::Result<IWSDAsyncResult>;);
    impl_com_contract_result_method!(fn EndGetMetadata(&self, presult: windows_core::Ref<'_, IWSDAsyncResult>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetHostMetadata(&self) -> windows_core::Result<*mut WSD_HOST_METADATA>;);
    impl_com_contract_result_method!(fn GetThisModelMetadata(&self) -> windows_core::Result<*mut WSD_THIS_MODEL_METADATA>;);
    impl_com_contract_result_method!(fn GetThisDeviceMetadata(&self) -> windows_core::Result<*mut WSD_THIS_DEVICE_METADATA>;);
    impl_com_contract_result_method!(fn GetAllMetadata(&self) -> windows_core::Result<*mut WSD_METADATA_SECTION_LIST>;);
    impl_com_contract_result_method!(fn GetServiceProxyById(&self, pszserviceid: &windows_core::PCWSTR) -> windows_core::Result<IWSDServiceProxy>;);
    impl_com_contract_result_method!(fn GetServiceProxyByType(&self, ptype: *const WSDXML_NAME) -> windows_core::Result<IWSDServiceProxy>;);
    impl_com_contract_result_method!(fn GetEndpointProxy(&self) -> windows_core::Result<IWSDEndpointProxy>;);
}

impl IWSDEndpointProxy_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SendOneWayRequest(&self, pbody: *const core::ffi::c_void, poperation: *const WSD_OPERATION) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendTwoWayRequest(&self, pbody: *const core::ffi::c_void, poperation: *const WSD_OPERATION, presponsecontext: *const WSD_SYNCHRONOUS_RESPONSE_CONTEXT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendTwoWayRequestAsync(&self, pbody: *const core::ffi::c_void, poperation: *const WSD_OPERATION, pasyncstate: windows_core::Ref<'_, windows_core::IUnknown>, pcallback: windows_core::Ref<'_, IWSDAsyncCallback>) -> windows_core::Result<IWSDAsyncResult>;);
    impl_com_contract_result_method!(fn AbortAsyncOperation(&self, pasyncresult: windows_core::Ref<'_, IWSDAsyncResult>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessFault(&self, pfault: *const WSD_SOAP_FAULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetErrorInfo(&self) -> windows_core::Result<windows_core::PCWSTR>;);
    impl_com_contract_result_method!(fn GetFaultInfo(&self) -> windows_core::Result<*mut WSD_SOAP_FAULT>;);
}

impl IWSDEventingStatus_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_default_method!(fn SubscriptionRenewed(&self, pszsubscriptionaction: &windows_core::PCWSTR););
    impl_com_contract_default_method!(fn SubscriptionRenewalFailed(&self, pszsubscriptionaction: &windows_core::PCWSTR, hr: windows_core::HRESULT););
    impl_com_contract_default_method!(fn SubscriptionEnded(&self, pszsubscriptionaction: &windows_core::PCWSTR););
}

impl IWSDHttpAddress_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetSecure(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSecure(&self, fsecure: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPath(&self) -> windows_core::Result<windows_core::PCWSTR>;);
    impl_com_contract_result_method!(fn SetPath(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IWSDTransportAddress_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetPort(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn SetPort(&self, wport: u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetTransportAddress(&self) -> windows_core::Result<windows_core::PCWSTR>;);
    impl_com_contract_result_method!(fn GetTransportAddressEx(&self, fsafe: windows_core::BOOL) -> windows_core::Result<windows_core::PCWSTR>;);
    impl_com_contract_result_method!(fn SetTransportAddress(&self, pszaddress: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IWSDHttpAuthParameters_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetClientAccessToken(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE>;);
    impl_com_contract_result_method!(fn GetAuthType(&self) -> windows_core::Result<u32>;);
}

impl IWSDHttpMessageParameters_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetInboundHttpHeaders(&self, pszheaders: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInboundHttpHeaders(&self) -> windows_core::Result<windows_core::PCWSTR>;);
    impl_com_contract_result_method!(fn SetOutboundHttpHeaders(&self, pszheaders: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutboundHttpHeaders(&self) -> windows_core::Result<windows_core::PCWSTR>;);
    impl_com_contract_result_method!(fn SetID(&self, pszid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetID(&self) -> windows_core::Result<windows_core::PCWSTR>;);
    impl_com_contract_result_method!(fn SetContext(&self, pcontext: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetContext(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
}

impl IWSDMessageParameters_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetLocalAddress(&self) -> windows_core::Result<IWSDAddress>;);
    impl_com_contract_result_method!(fn SetLocalAddress(&self, paddress: windows_core::Ref<'_, IWSDAddress>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRemoteAddress(&self) -> windows_core::Result<IWSDAddress>;);
    impl_com_contract_result_method!(fn SetRemoteAddress(&self, paddress: windows_core::Ref<'_, IWSDAddress>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLowerParameters(&self) -> windows_core::Result<IWSDMessageParameters>;);
}

impl IWSDInboundAttachment_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Read(&self, pbuffer: *mut u8, dwbytestoread: u32, pdwnumberofbytesread: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
}

impl IWSDAttachment_Impl for DevicesStorageContractMock_Impl {
}

impl IWSDMetadataExchange_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetMetadata(&self) -> windows_core::Result<*mut WSD_METADATA_SECTION_LIST>;);
}

impl IWSDOutboundAttachment_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Write(&self, pbuffer: *const u8, dwbytestowrite: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Abort(&self) -> windows_core::Result<()>;);
}

impl IWSDSSLClientCertificate_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetClientCertificate(&self) -> windows_core::Result<*mut windows::Win32::Security::Cryptography::CERT_CONTEXT>;);
    impl_com_contract_result_method!(fn GetMappedAccessToken(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE>;);
}

impl IWSDScopeMatchingRule_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetScopeRule(&self) -> windows_core::Result<windows_core::PCWSTR>;);
    impl_com_contract_result_method!(fn MatchScopes(&self, pszscope1: &windows_core::PCWSTR, pszscope2: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL>;);
}

impl IWSDServiceMessaging_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SendResponse(&self, pbody: *const core::ffi::c_void, poperation: *const WSD_OPERATION, pmessageparameters: windows_core::Ref<'_, IWSDMessageParameters>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FaultRequest(&self, prequestheader: *const WSD_SOAP_HEADER, pmessageparameters: windows_core::Ref<'_, IWSDMessageParameters>, pfault: *const WSD_SOAP_FAULT) -> windows_core::Result<()>;);
}

impl IWSDServiceProxy_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn BeginGetMetadata(&self) -> windows_core::Result<IWSDAsyncResult>;);
    impl_com_contract_result_method!(fn EndGetMetadata(&self, presult: windows_core::Ref<'_, IWSDAsyncResult>) -> windows_core::Result<*mut WSD_METADATA_SECTION_LIST>;);
    impl_com_contract_result_method!(fn GetServiceMetadata(&self) -> windows_core::Result<*mut WSD_SERVICE_METADATA>;);
    impl_com_contract_result_method!(fn SubscribeToOperation(&self, poperation: *const WSD_OPERATION, punknown: windows_core::Ref<'_, windows_core::IUnknown>, pany: *const WSDXML_ELEMENT, ppany: *mut *mut WSDXML_ELEMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnsubscribeToOperation(&self, poperation: *const WSD_OPERATION) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEventingStatusCallback(&self, pstatus: windows_core::Ref<'_, IWSDEventingStatus>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEndpointProxy(&self) -> windows_core::Result<IWSDEndpointProxy>;);
}

impl IWSDServiceProxyEventing_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SubscribeToMultipleOperations(&self, poperations: *const WSD_OPERATION, dwoperationcount: u32, punknown: windows_core::Ref<'_, windows_core::IUnknown>, pexpires: *const WSD_EVENTING_EXPIRES, pany: *const WSDXML_ELEMENT, ppexpires: *mut *mut WSD_EVENTING_EXPIRES, ppany: *mut *mut WSDXML_ELEMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginSubscribeToMultipleOperations(&self, poperations: *const WSD_OPERATION, dwoperationcount: u32, punknown: windows_core::Ref<'_, windows_core::IUnknown>, pexpires: *const WSD_EVENTING_EXPIRES, pany: *const WSDXML_ELEMENT, pasyncstate: windows_core::Ref<'_, windows_core::IUnknown>, pasynccallback: windows_core::Ref<'_, IWSDAsyncCallback>) -> windows_core::Result<IWSDAsyncResult>;);
    impl_com_contract_result_method!(fn EndSubscribeToMultipleOperations(&self, poperations: *const WSD_OPERATION, dwoperationcount: u32, presult: windows_core::Ref<'_, IWSDAsyncResult>, ppexpires: *mut *mut WSD_EVENTING_EXPIRES, ppany: *mut *mut WSDXML_ELEMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnsubscribeToMultipleOperations(&self, poperations: *const WSD_OPERATION, dwoperationcount: u32, pany: *const WSDXML_ELEMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginUnsubscribeToMultipleOperations(&self, poperations: *const WSD_OPERATION, dwoperationcount: u32, pany: *const WSDXML_ELEMENT, pasyncstate: windows_core::Ref<'_, windows_core::IUnknown>, pasynccallback: windows_core::Ref<'_, IWSDAsyncCallback>) -> windows_core::Result<IWSDAsyncResult>;);
    impl_com_contract_result_method!(fn EndUnsubscribeToMultipleOperations(&self, poperations: *const WSD_OPERATION, dwoperationcount: u32, presult: windows_core::Ref<'_, IWSDAsyncResult>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RenewMultipleOperations(&self, poperations: *const WSD_OPERATION, dwoperationcount: u32, pexpires: *const WSD_EVENTING_EXPIRES, pany: *const WSDXML_ELEMENT, ppexpires: *mut *mut WSD_EVENTING_EXPIRES, ppany: *mut *mut WSDXML_ELEMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginRenewMultipleOperations(&self, poperations: *const WSD_OPERATION, dwoperationcount: u32, pexpires: *const WSD_EVENTING_EXPIRES, pany: *const WSDXML_ELEMENT, pasyncstate: windows_core::Ref<'_, windows_core::IUnknown>, pasynccallback: windows_core::Ref<'_, IWSDAsyncCallback>) -> windows_core::Result<IWSDAsyncResult>;);
    impl_com_contract_result_method!(fn EndRenewMultipleOperations(&self, poperations: *const WSD_OPERATION, dwoperationcount: u32, presult: windows_core::Ref<'_, IWSDAsyncResult>, ppexpires: *mut *mut WSD_EVENTING_EXPIRES, ppany: *mut *mut WSDXML_ELEMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStatusForMultipleOperations(&self, poperations: *const WSD_OPERATION, dwoperationcount: u32, pany: *const WSDXML_ELEMENT, ppexpires: *mut *mut WSD_EVENTING_EXPIRES, ppany: *mut *mut WSDXML_ELEMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginGetStatusForMultipleOperations(&self, poperations: *const WSD_OPERATION, dwoperationcount: u32, pany: *const WSDXML_ELEMENT, pasyncstate: windows_core::Ref<'_, windows_core::IUnknown>, pasynccallback: windows_core::Ref<'_, IWSDAsyncCallback>) -> windows_core::Result<IWSDAsyncResult>;);
    impl_com_contract_result_method!(fn EndGetStatusForMultipleOperations(&self, poperations: *const WSD_OPERATION, dwoperationcount: u32, presult: windows_core::Ref<'_, IWSDAsyncResult>, ppexpires: *mut *mut WSD_EVENTING_EXPIRES, ppany: *mut *mut WSDXML_ELEMENT) -> windows_core::Result<()>;);
}

impl IWSDSignatureProperty_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn IsMessageSigned(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsMessageSignatureTrusted(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetKeyInfo(&self, pbkeyinfo: *mut u8, pdwkeyinfosize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSignature(&self, pbsignature: *mut u8, pdwsignaturesize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSignedInfoHash(&self, pbsignedinfohash: *mut u8, pdwhashsize: *mut u32) -> windows_core::Result<()>;);
}

impl IWSDUdpAddress_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetSockaddr(&self, psockaddr: *const windows::Win32::Networking::WinSock::SOCKADDR_STORAGE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSockaddr(&self, psockaddr: *mut windows::Win32::Networking::WinSock::SOCKADDR_STORAGE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetExclusive(&self, fexclusive: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetExclusive(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetMessageType(&self, messagetype: WSDUdpMessageType) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMessageType(&self) -> windows_core::Result<WSDUdpMessageType>;);
    impl_com_contract_result_method!(fn SetTTL(&self, dwttl: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetTTL(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetAlias(&self, palias: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAlias(&self) -> windows_core::Result<windows_core::GUID>;);
}

impl IWSDUdpMessageParameters_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetRetransmitParams(&self, pparams: *const WSDUdpRetransmitParams) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRetransmitParams(&self, pparams: *mut WSDUdpRetransmitParams) -> windows_core::Result<()>;);
}

impl IWSDXMLContext_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddNamespace(&self, pszuri: &windows_core::PCWSTR, pszsuggestedprefix: &windows_core::PCWSTR, ppnamespace: *mut *mut WSDXML_NAMESPACE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddNameToNamespace(&self, pszuri: &windows_core::PCWSTR, pszname: &windows_core::PCWSTR, ppname: *mut *mut WSDXML_NAME) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetNamespaces(&self, pnamespaces: *const *const WSDXML_NAMESPACE, wnamespacescount: u16, blayernumber: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetTypes(&self, ptypes: *const *const WSDXML_TYPE, dwtypescount: u32, blayernumber: u8) -> windows_core::Result<()>;);
}

impl IWSDiscoveredService_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetEndpointReference(&self) -> windows_core::Result<*mut WSD_ENDPOINT_REFERENCE>;);
    impl_com_contract_result_method!(fn GetTypes(&self) -> windows_core::Result<*mut WSD_NAME_LIST>;);
    impl_com_contract_result_method!(fn GetScopes(&self) -> windows_core::Result<*mut WSD_URI_LIST>;);
    impl_com_contract_result_method!(fn GetXAddrs(&self) -> windows_core::Result<*mut WSD_URI_LIST>;);
    impl_com_contract_result_method!(fn GetMetadataVersion(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn GetExtendedDiscoXML(&self, ppheaderany: *mut *mut WSDXML_ELEMENT, ppbodyany: *mut *mut WSDXML_ELEMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProbeResolveTag(&self) -> windows_core::Result<windows_core::PCWSTR>;);
    impl_com_contract_result_method!(fn GetRemoteTransportAddress(&self) -> windows_core::Result<windows_core::PCWSTR>;);
    impl_com_contract_result_method!(fn GetLocalTransportAddress(&self) -> windows_core::Result<windows_core::PCWSTR>;);
    impl_com_contract_result_method!(fn GetLocalInterfaceGUID(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetInstanceId(&self) -> windows_core::Result<u64>;);
}

impl IWSDiscoveryProvider_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetAddressFamily(&self, dwaddressfamily: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Attach(&self, psink: windows_core::Ref<'_, IWSDiscoveryProviderNotify>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Detach(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SearchById(&self, pszid: &windows_core::PCWSTR, psztag: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SearchByAddress(&self, pszaddress: &windows_core::PCWSTR, psztag: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SearchByType(&self, ptypeslist: *const WSD_NAME_LIST, pscopeslist: *const WSD_URI_LIST, pszmatchby: &windows_core::PCWSTR, psztag: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetXMLContext(&self) -> windows_core::Result<IWSDXMLContext>;);
}

impl IWSDiscoveryProviderNotify_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Add(&self, pservice: windows_core::Ref<'_, IWSDiscoveredService>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Remove(&self, pservice: windows_core::Ref<'_, IWSDiscoveredService>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SearchFailed(&self, hr: windows_core::HRESULT, psztag: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SearchComplete(&self, psztag: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IWSDiscoveryPublisher_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetAddressFamily(&self, dwaddressfamily: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterNotificationSink(&self, psink: windows_core::Ref<'_, IWSDiscoveryPublisherNotify>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnRegisterNotificationSink(&self, psink: windows_core::Ref<'_, IWSDiscoveryPublisherNotify>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Publish(&self, pszid: &windows_core::PCWSTR, ullmetadataversion: u64, ullinstanceid: u64, ullmessagenumber: u64, pszsessionid: &windows_core::PCWSTR, ptypeslist: *const WSD_NAME_LIST, pscopeslist: *const WSD_URI_LIST, pxaddrslist: *const WSD_URI_LIST) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnPublish(&self, pszid: &windows_core::PCWSTR, ullinstanceid: u64, ullmessagenumber: u64, pszsessionid: &windows_core::PCWSTR, pany: *const WSDXML_ELEMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MatchProbe(&self, pprobemessage: *const WSD_SOAP_MESSAGE, pmessageparameters: windows_core::Ref<'_, IWSDMessageParameters>, pszid: &windows_core::PCWSTR, ullmetadataversion: u64, ullinstanceid: u64, ullmessagenumber: u64, pszsessionid: &windows_core::PCWSTR, ptypeslist: *const WSD_NAME_LIST, pscopeslist: *const WSD_URI_LIST, pxaddrslist: *const WSD_URI_LIST) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MatchResolve(&self, presolvemessage: *const WSD_SOAP_MESSAGE, pmessageparameters: windows_core::Ref<'_, IWSDMessageParameters>, pszid: &windows_core::PCWSTR, ullmetadataversion: u64, ullinstanceid: u64, ullmessagenumber: u64, pszsessionid: &windows_core::PCWSTR, ptypeslist: *const WSD_NAME_LIST, pscopeslist: *const WSD_URI_LIST, pxaddrslist: *const WSD_URI_LIST) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PublishEx(&self, pszid: &windows_core::PCWSTR, ullmetadataversion: u64, ullinstanceid: u64, ullmessagenumber: u64, pszsessionid: &windows_core::PCWSTR, ptypeslist: *const WSD_NAME_LIST, pscopeslist: *const WSD_URI_LIST, pxaddrslist: *const WSD_URI_LIST, pheaderany: *const WSDXML_ELEMENT, preferenceparameterany: *const WSDXML_ELEMENT, ppolicyany: *const WSDXML_ELEMENT, pendpointreferenceany: *const WSDXML_ELEMENT, pany: *const WSDXML_ELEMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MatchProbeEx(&self, pprobemessage: *const WSD_SOAP_MESSAGE, pmessageparameters: windows_core::Ref<'_, IWSDMessageParameters>, pszid: &windows_core::PCWSTR, ullmetadataversion: u64, ullinstanceid: u64, ullmessagenumber: u64, pszsessionid: &windows_core::PCWSTR, ptypeslist: *const WSD_NAME_LIST, pscopeslist: *const WSD_URI_LIST, pxaddrslist: *const WSD_URI_LIST, pheaderany: *const WSDXML_ELEMENT, preferenceparameterany: *const WSDXML_ELEMENT, ppolicyany: *const WSDXML_ELEMENT, pendpointreferenceany: *const WSDXML_ELEMENT, pany: *const WSDXML_ELEMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MatchResolveEx(&self, presolvemessage: *const WSD_SOAP_MESSAGE, pmessageparameters: windows_core::Ref<'_, IWSDMessageParameters>, pszid: &windows_core::PCWSTR, ullmetadataversion: u64, ullinstanceid: u64, ullmessagenumber: u64, pszsessionid: &windows_core::PCWSTR, ptypeslist: *const WSD_NAME_LIST, pscopeslist: *const WSD_URI_LIST, pxaddrslist: *const WSD_URI_LIST, pheaderany: *const WSDXML_ELEMENT, preferenceparameterany: *const WSDXML_ELEMENT, ppolicyany: *const WSDXML_ELEMENT, pendpointreferenceany: *const WSDXML_ELEMENT, pany: *const WSDXML_ELEMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterScopeMatchingRule(&self, pscopematchingrule: windows_core::Ref<'_, IWSDScopeMatchingRule>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnRegisterScopeMatchingRule(&self, pscopematchingrule: windows_core::Ref<'_, IWSDScopeMatchingRule>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetXMLContext(&self) -> windows_core::Result<IWSDXMLContext>;);
}

impl IWSDiscoveryPublisherNotify_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn ProbeHandler(&self, psoap: *const WSD_SOAP_MESSAGE, pmessageparameters: windows_core::Ref<'_, IWSDMessageParameters>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ResolveHandler(&self, psoap: *const WSD_SOAP_MESSAGE, pmessageparameters: windows_core::Ref<'_, IWSDMessageParameters>) -> windows_core::Result<()>;);
}

impl IEnumOfflineFilesItems_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut Option<IOfflineFilesItem>, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<IEnumOfflineFilesItems>;);
}

impl IEnumOfflineFilesSettings_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, celt: u32, rgelt: *mut Option<IOfflineFilesSetting>, pceltfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, celt: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<IEnumOfflineFilesSettings>;);
}

impl IOfflineFilesCache_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Synchronize(&self, hwndparent: windows::Win32::Foundation::HWND, rgpszpaths: *const windows_core::PCWSTR, cpaths: u32, basync: windows_core::BOOL, dwsynccontrol: u32, pisyncconflicthandler: windows_core::Ref<'_, IOfflineFilesSyncConflictHandler>, piprogress: windows_core::Ref<'_, IOfflineFilesSyncProgress>, psyncid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteItems(&self, rgpszpaths: *const windows_core::PCWSTR, cpaths: u32, dwflags: u32, basync: windows_core::BOOL, piprogress: windows_core::Ref<'_, IOfflineFilesSimpleProgress>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteItemsForUser(&self, pszuser: &windows_core::PCWSTR, rgpszpaths: *const windows_core::PCWSTR, cpaths: u32, dwflags: u32, basync: windows_core::BOOL, piprogress: windows_core::Ref<'_, IOfflineFilesSimpleProgress>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Pin(&self, hwndparent: windows::Win32::Foundation::HWND, rgpszpaths: *const windows_core::PCWSTR, cpaths: u32, bdeep: windows_core::BOOL, basync: windows_core::BOOL, dwpincontrolflags: u32, piprogress: windows_core::Ref<'_, IOfflineFilesSyncProgress>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unpin(&self, hwndparent: windows::Win32::Foundation::HWND, rgpszpaths: *const windows_core::PCWSTR, cpaths: u32, bdeep: windows_core::BOOL, basync: windows_core::BOOL, dwpincontrolflags: u32, piprogress: windows_core::Ref<'_, IOfflineFilesSyncProgress>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEncryptionStatus(&self, pbencrypted: *mut windows_core::BOOL, pbpartial: *mut windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Encrypt(&self, hwndparent: windows::Win32::Foundation::HWND, bencrypt: windows_core::BOOL, dwencryptioncontrolflags: u32, basync: windows_core::BOOL, piprogress: windows_core::Ref<'_, IOfflineFilesSyncProgress>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindItem(&self, pszpath: &windows_core::PCWSTR, dwqueryflags: u32) -> windows_core::Result<IOfflineFilesItem>;);
    impl_com_contract_result_method!(fn FindItemEx(&self, pszpath: &windows_core::PCWSTR, pincludefilefilter: windows_core::Ref<'_, IOfflineFilesItemFilter>, pincludedirfilter: windows_core::Ref<'_, IOfflineFilesItemFilter>, pexcludefilefilter: windows_core::Ref<'_, IOfflineFilesItemFilter>, pexcludedirfilter: windows_core::Ref<'_, IOfflineFilesItemFilter>, dwqueryflags: u32) -> windows_core::Result<IOfflineFilesItem>;);
    impl_com_contract_result_method!(fn RenameItem(&self, pszpathoriginal: &windows_core::PCWSTR, pszpathnew: &windows_core::PCWSTR, breplaceifexists: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLocation(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetDiskSpaceInformation(&self, pcbvolumetotal: *mut u64, pcblimit: *mut u64, pcbused: *mut u64, pcbunpinnedlimit: *mut u64, pcbunpinnedused: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDiskSpaceLimits(&self, cblimit: u64, cbunpinnedlimit: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessAdminPinPolicy(&self, ppinprogress: windows_core::Ref<'_, IOfflineFilesSyncProgress>, punpinprogress: windows_core::Ref<'_, IOfflineFilesSyncProgress>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSettingObject(&self, pszsettingname: &windows_core::PCWSTR) -> windows_core::Result<IOfflineFilesSetting>;);
    impl_com_contract_result_method!(fn EnumSettingObjects(&self) -> windows_core::Result<IEnumOfflineFilesSettings>;);
    impl_com_contract_result_method!(fn IsPathCacheable(&self, pszpath: &windows_core::PCWSTR, pbcacheable: *mut windows_core::BOOL, psharecachingmode: *mut OFFLINEFILES_CACHING_MODE) -> windows_core::Result<()>;);
}

impl IOfflineFilesCache2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn RenameItemEx(&self, pszpathoriginal: &windows_core::PCWSTR, pszpathnew: &windows_core::PCWSTR, breplaceifexists: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IOfflineFilesChangeInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_default_method!(fn IsDirty(&self, pbdirty: *mut windows_core::BOOL) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn IsDeletedOffline(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsCreatedOffline(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsLocallyModifiedData(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsLocallyModifiedAttributes(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsLocallyModifiedTime(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IOfflineFilesConnectionInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetConnectState(&self, pconnectstate: *mut OFFLINEFILES_CONNECT_STATE, pofflinereason: *mut OFFLINEFILES_OFFLINE_REASON) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetConnectState(&self, hwndparent: windows::Win32::Foundation::HWND, dwflags: u32, connectstate: OFFLINEFILES_CONNECT_STATE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TransitionOnline(&self, hwndparent: windows::Win32::Foundation::HWND, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TransitionOffline(&self, hwndparent: windows::Win32::Foundation::HWND, dwflags: u32, bforceopenfilesclosed: windows_core::BOOL) -> windows_core::Result<windows_core::BOOL>;);
}

impl IOfflineFilesDirtyInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn LocalDirtyByteCount(&self) -> windows_core::Result<i64>;);
    impl_com_contract_result_method!(fn RemoteDirtyByteCount(&self) -> windows_core::Result<i64>;);
}

impl IOfflineFilesErrorInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetRawData(&self) -> windows_core::Result<*mut windows::Win32::System::Com::BYTE_BLOB>;);
    impl_com_contract_result_method!(fn GetDescription(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IOfflineFilesEvents_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CacheMoved(&self, pszoldpath: &windows_core::PCWSTR, psznewpath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CacheIsFull(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CacheIsCorrupted(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Enabled(&self, benabled: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EncryptionChanged(&self, bwasencrypted: windows_core::BOOL, bwaspartial: windows_core::BOOL, bisencrypted: windows_core::BOOL, bispartial: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SyncBegin(&self, rsyncid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SyncFileResult(&self, rsyncid: *const windows_core::GUID, pszfile: &windows_core::PCWSTR, hrresult: windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SyncConflictRecAdded(&self, pszconflictpath: &windows_core::PCWSTR, pftconflictdatetime: *const windows::Win32::Foundation::FILETIME, conflictsyncstate: OFFLINEFILES_SYNC_STATE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SyncConflictRecUpdated(&self, pszconflictpath: &windows_core::PCWSTR, pftconflictdatetime: *const windows::Win32::Foundation::FILETIME, conflictsyncstate: OFFLINEFILES_SYNC_STATE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SyncConflictRecRemoved(&self, pszconflictpath: &windows_core::PCWSTR, pftconflictdatetime: *const windows::Win32::Foundation::FILETIME, conflictsyncstate: OFFLINEFILES_SYNC_STATE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SyncEnd(&self, rsyncid: *const windows_core::GUID, hrresult: windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NetTransportArrived(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NoNetTransports(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ItemDisconnected(&self, pszpath: &windows_core::PCWSTR, itemtype: OFFLINEFILES_ITEM_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ItemReconnected(&self, pszpath: &windows_core::PCWSTR, itemtype: OFFLINEFILES_ITEM_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ItemAvailableOffline(&self, pszpath: &windows_core::PCWSTR, itemtype: OFFLINEFILES_ITEM_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ItemNotAvailableOffline(&self, pszpath: &windows_core::PCWSTR, itemtype: OFFLINEFILES_ITEM_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ItemPinned(&self, pszpath: &windows_core::PCWSTR, itemtype: OFFLINEFILES_ITEM_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ItemNotPinned(&self, pszpath: &windows_core::PCWSTR, itemtype: OFFLINEFILES_ITEM_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ItemModified(&self, pszpath: &windows_core::PCWSTR, itemtype: OFFLINEFILES_ITEM_TYPE, bmodifieddata: windows_core::BOOL, bmodifiedattributes: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ItemAddedToCache(&self, pszpath: &windows_core::PCWSTR, itemtype: OFFLINEFILES_ITEM_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ItemDeletedFromCache(&self, pszpath: &windows_core::PCWSTR, itemtype: OFFLINEFILES_ITEM_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ItemRenamed(&self, pszoldpath: &windows_core::PCWSTR, psznewpath: &windows_core::PCWSTR, itemtype: OFFLINEFILES_ITEM_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DataLost(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Ping(&self) -> windows_core::Result<()>;);
}

impl IOfflineFilesEvents2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn ItemReconnectBegin(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ItemReconnectEnd(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CacheEvictBegin(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CacheEvictEnd(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BackgroundSyncBegin(&self, dwsynccontrolflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BackgroundSyncEnd(&self, dwsynccontrolflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PolicyChangeDetected(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PreferenceChangeDetected(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SettingsChangesApplied(&self) -> windows_core::Result<()>;);
}

impl IOfflineFilesEvents3_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn TransparentCacheItemNotify(&self, pszpath: &windows_core::PCWSTR, eventtype: OFFLINEFILES_EVENTS, itemtype: OFFLINEFILES_ITEM_TYPE, bmodifieddata: windows_core::BOOL, bmodifiedattributes: windows_core::BOOL, pzsoldpath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PrefetchFileBegin(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PrefetchFileEnd(&self, pszpath: &windows_core::PCWSTR, hrresult: windows_core::HRESULT) -> windows_core::Result<()>;);
}

impl IOfflineFilesEvents4_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn PrefetchCloseHandleBegin(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PrefetchCloseHandleEnd(&self, dwclosedhandlecount: u32, dwopenhandlecount: u32, hrresult: windows_core::HRESULT) -> windows_core::Result<()>;);
}

impl IOfflineFilesEventsFilter_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetPathFilter(&self, ppszfilter: *mut windows_core::PWSTR, pmatch: *mut OFFLINEFILES_PATHFILTER_MATCH) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIncludedEvents(&self, celements: u32, prgevents: *mut OFFLINEFILES_EVENTS, pcevents: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetExcludedEvents(&self, celements: u32, prgevents: *mut OFFLINEFILES_EVENTS, pcevents: *mut u32) -> windows_core::Result<()>;);
}

impl IOfflineFilesFileItem_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn IsSparse(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsEncrypted(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IOfflineFilesItem_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetItemType(&self) -> windows_core::Result<OFFLINEFILES_ITEM_TYPE>;);
    impl_com_contract_result_method!(fn GetPath(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetParentItem(&self) -> windows_core::Result<IOfflineFilesItem>;);
    impl_com_contract_result_method!(fn Refresh(&self, dwqueryflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsMarkedForDeletion(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IOfflineFilesFileSysInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetAttributes(&self, copy: OFFLINEFILES_ITEM_COPY) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetTimes(&self, copy: OFFLINEFILES_ITEM_COPY, pftcreationtime: *mut windows::Win32::Foundation::FILETIME, pftlastwritetime: *mut windows::Win32::Foundation::FILETIME, pftchangetime: *mut windows::Win32::Foundation::FILETIME, pftlastaccesstime: *mut windows::Win32::Foundation::FILETIME) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFileSize(&self, copy: OFFLINEFILES_ITEM_COPY) -> windows_core::Result<i64>;);
}

impl IOfflineFilesGhostInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn IsGhosted(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IOfflineFilesItemContainer_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn EnumItems(&self, dwqueryflags: u32) -> windows_core::Result<IEnumOfflineFilesItems>;);
    impl_com_contract_result_method!(fn EnumItemsEx(&self, pincludefilefilter: windows_core::Ref<'_, IOfflineFilesItemFilter>, pincludedirfilter: windows_core::Ref<'_, IOfflineFilesItemFilter>, pexcludefilefilter: windows_core::Ref<'_, IOfflineFilesItemFilter>, pexcludedirfilter: windows_core::Ref<'_, IOfflineFilesItemFilter>, dwenumflags: u32, dwqueryflags: u32) -> windows_core::Result<IEnumOfflineFilesItems>;);
}

impl IOfflineFilesItemFilter_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetFilterFlags(&self, pullflags: *mut u64, pullmask: *mut u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetTimeFilter(&self, pfttime: *mut windows::Win32::Foundation::FILETIME, pbevaltimeofday: *mut windows_core::BOOL, ptimetype: *mut OFFLINEFILES_ITEM_TIME, pcompare: *mut OFFLINEFILES_COMPARE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPatternFilter(&self, pszpattern: windows_core::PWSTR, cchpattern: u32) -> windows_core::Result<()>;);
}

impl IOfflineFilesPinInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn IsPinned(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsPinnedForUser(&self, pbpinnedforuser: *mut windows_core::BOOL, pbinherit: *mut windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsPinnedForUserByPolicy(&self, pbpinnedforuser: *mut windows_core::BOOL, pbinherit: *mut windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsPinnedForComputer(&self, pbpinnedforcomputer: *mut windows_core::BOOL, pbinherit: *mut windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsPinnedForFolderRedirection(&self, pbpinnedforfolderredirection: *mut windows_core::BOOL, pbinherit: *mut windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IOfflineFilesPinInfo2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn IsPartlyPinned(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IOfflineFilesProgress_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Begin(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn QueryAbort(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn End(&self, hrresult: windows_core::HRESULT) -> windows_core::Result<()>;);
}

impl IOfflineFilesSetting_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetValueType(&self) -> windows_core::Result<OFFLINEFILES_SETTING_VALUE_TYPE>;);
    impl_com_contract_result_method!(fn GetPreference(&self, pvarvalue: *mut windows::Win32::System::Variant::VARIANT, dwscope: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPreferenceScope(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetPreference(&self, pvarvalue: *const windows::Win32::System::Variant::VARIANT, dwscope: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeletePreference(&self, dwscope: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPolicy(&self, pvarvalue: *mut windows::Win32::System::Variant::VARIANT, dwscope: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPolicyScope(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetValue(&self, pvarvalue: *mut windows::Win32::System::Variant::VARIANT, pbsetbypolicy: *mut windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IOfflineFilesShareInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetShareItem(&self) -> windows_core::Result<IOfflineFilesShareItem>;);
    impl_com_contract_result_method!(fn GetShareCachingMode(&self) -> windows_core::Result<OFFLINEFILES_CACHING_MODE>;);
    impl_com_contract_result_method!(fn IsShareDfsJunction(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IOfflineFilesSimpleProgress_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn ItemBegin(&self, pszfile: &windows_core::PCWSTR) -> windows_core::Result<OFFLINEFILES_OP_RESPONSE>;);
    impl_com_contract_result_method!(fn ItemResult(&self, pszfile: &windows_core::PCWSTR, hrresult: windows_core::HRESULT) -> windows_core::Result<OFFLINEFILES_OP_RESPONSE>;);
}

impl IOfflineFilesSuspend_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SuspendRoot(&self, bsuspend: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IOfflineFilesSuspendInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn IsSuspended(&self, pbsuspended: *mut windows_core::BOOL, pbsuspendedroot: *mut windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IOfflineFilesSyncConflictHandler_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn ResolveConflict(&self, pszpath: &windows_core::PCWSTR, fstateknown: u32, state: OFFLINEFILES_SYNC_STATE, fchangedetails: u32, pconflictresolution: *mut OFFLINEFILES_SYNC_CONFLICT_RESOLVE, ppsznewname: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
}

impl IOfflineFilesSyncErrorInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetSyncOperation(&self) -> windows_core::Result<OFFLINEFILES_SYNC_OPERATION>;);
    impl_com_contract_result_method!(fn GetItemChangeFlags(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn InfoEnumerated(&self, pblocalenumerated: *mut windows_core::BOOL, pbremoteenumerated: *mut windows_core::BOOL, pboriginalenumerated: *mut windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InfoAvailable(&self, pblocalinfo: *mut windows_core::BOOL, pbremoteinfo: *mut windows_core::BOOL, pboriginalinfo: *mut windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLocalInfo(&self) -> windows_core::Result<IOfflineFilesSyncErrorItemInfo>;);
    impl_com_contract_result_method!(fn GetRemoteInfo(&self) -> windows_core::Result<IOfflineFilesSyncErrorItemInfo>;);
    impl_com_contract_result_method!(fn GetOriginalInfo(&self) -> windows_core::Result<IOfflineFilesSyncErrorItemInfo>;);
}

impl IOfflineFilesSyncErrorItemInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetFileAttributes(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetFileTimes(&self, pftlastwrite: *mut windows::Win32::Foundation::FILETIME, pftchange: *mut windows::Win32::Foundation::FILETIME) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFileSize(&self) -> windows_core::Result<i64>;);
}

impl IOfflineFilesSyncProgress_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SyncItemBegin(&self, pszfile: &windows_core::PCWSTR) -> windows_core::Result<OFFLINEFILES_OP_RESPONSE>;);
    impl_com_contract_result_method!(fn SyncItemResult(&self, pszfile: &windows_core::PCWSTR, hrresult: windows_core::HRESULT, perrorinfo: windows_core::Ref<'_, IOfflineFilesSyncErrorInfo>) -> windows_core::Result<OFFLINEFILES_OP_RESPONSE>;);
}

impl IOfflineFilesTransparentCacheInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn IsTransparentlyCached(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IPhotoAcquire_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreatePhotoSource(&self, pszdevice: &windows_core::PCWSTR) -> windows_core::Result<IPhotoAcquireSource>;);
    impl_com_contract_result_method!(fn Acquire(&self, pphotoacquiresource: windows_core::Ref<'_, IPhotoAcquireSource>, fshowprogress: windows_core::BOOL, hwndparent: windows::Win32::Foundation::HWND, pszapplicationname: &windows_core::PCWSTR, pphotoacquireprogresscb: windows_core::Ref<'_, IPhotoAcquireProgressCB>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumResults(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumString>;);
}

impl IPhotoAcquireDeviceSelectionDialog_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetTitle(&self, psztitle: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSubmitButtonText(&self, pszsubmitbuttontext: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DoModal(&self, hwndparent: windows::Win32::Foundation::HWND, dwdeviceflags: u32, pbstrdeviceid: *mut windows_core::BSTR, pndevicetype: *mut DEVICE_SELECTION_DEVICE_TYPE) -> windows_core::Result<()>;);
}

impl IPhotoAcquireItem_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetItemName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetThumbnail(&self, sizethumbnail: &windows::Win32::Foundation::SIZE) -> windows_core::Result<windows::Win32::Graphics::Gdi::HBITMAP>;);
    impl_com_contract_result_method!(fn GetProperty(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
    impl_com_contract_result_method!(fn SetProperty(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, pv: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream>;);
    impl_com_contract_result_method!(fn CanDelete(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn Delete(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSubItemCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetSubItemAt(&self, nitemindex: u32) -> windows_core::Result<IPhotoAcquireItem>;);
}

impl IPhotoAcquireOptionsDialog_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pszregistryroot: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Create(&self, hwndparent: windows::Win32::Foundation::HWND) -> windows_core::Result<windows::Win32::Foundation::HWND>;);
    impl_com_contract_result_method!(fn Destroy(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DoModal(&self, hwndparent: windows::Win32::Foundation::HWND, ppnreturncode: *mut isize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveData(&self) -> windows_core::Result<()>;);
}

impl IPhotoAcquirePlugin_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pphotoacquiresource: windows_core::Ref<'_, IPhotoAcquireSource>, pphotoacquireprogresscb: windows_core::Ref<'_, IPhotoAcquireProgressCB>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessItem(&self, dwacquirestage: u32, pphotoacquireitem: windows_core::Ref<'_, IPhotoAcquireItem>, poriginalitemstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, pszfinalfilename: &windows_core::PCWSTR, ppropertystore: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TransferComplete(&self, hr: windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisplayConfigureDialog(&self, hwndparent: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
}

impl IPhotoAcquireProgressCB_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Cancelled(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn StartEnumeration(&self, pphotoacquiresource: windows_core::Ref<'_, IPhotoAcquireSource>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FoundItem(&self, pphotoacquireitem: windows_core::Ref<'_, IPhotoAcquireItem>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndEnumeration(&self, hr: windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartTransfer(&self, pphotoacquiresource: windows_core::Ref<'_, IPhotoAcquireSource>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartItemTransfer(&self, nitemindex: u32, pphotoacquireitem: windows_core::Ref<'_, IPhotoAcquireItem>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DirectoryCreated(&self, pszdirectory: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdateTransferPercent(&self, foverall: windows_core::BOOL, npercent: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndItemTransfer(&self, nitemindex: u32, pphotoacquireitem: windows_core::Ref<'_, IPhotoAcquireItem>, hr: windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndTransfer(&self, hr: windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartDelete(&self, pphotoacquiresource: windows_core::Ref<'_, IPhotoAcquireSource>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartItemDelete(&self, nitemindex: u32, pphotoacquireitem: windows_core::Ref<'_, IPhotoAcquireItem>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdateDeletePercent(&self, npercent: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndItemDelete(&self, nitemindex: u32, pphotoacquireitem: windows_core::Ref<'_, IPhotoAcquireItem>, hr: windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndDelete(&self, hr: windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndSession(&self, hr: windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeleteAfterAcquire(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn ErrorAdvise(&self, hr: windows_core::HRESULT, pszerrormessage: &windows_core::PCWSTR, nmessagetype: ERROR_ADVISE_MESSAGE_TYPE) -> windows_core::Result<ERROR_ADVISE_RESULT>;);
    impl_com_contract_result_method!(fn GetUserInput(&self, riidtype: *const windows_core::GUID, punknown: windows_core::Ref<'_, windows_core::IUnknown>, ppropvarresult: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT, ppropvardefault: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
}

impl IPhotoAcquireSettings_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn InitializeFromRegistry(&self, pszregistrykey: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetFlags(&self, dwphotoacquireflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetOutputFilenameTemplate(&self, psztemplate: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSequencePaddingWidth(&self, dwwidth: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSequenceZeroPadding(&self, fzeropad: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetGroupTag(&self, pszgrouptag: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetAcquisitionTime(&self, pftacquisitiontime: *const windows::Win32::Foundation::FILETIME) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFlags(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetOutputFilenameTemplate(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetSequencePaddingWidth(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetSequenceZeroPadding(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetGroupTag(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetAcquisitionTime(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME>;);
}

impl IPhotoAcquireSource_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetFriendlyName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetDeviceIcons(&self, nsize: u32, phlargeicon: *mut windows::Win32::UI::WindowsAndMessaging::HICON, phsmallicon: *mut windows::Win32::UI::WindowsAndMessaging::HICON) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InitializeItemList(&self, fforceenumeration: windows_core::BOOL, pphotoacquireprogresscb: windows_core::Ref<'_, IPhotoAcquireProgressCB>, pnitemcount: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetItemCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetItemAt(&self, nindex: u32) -> windows_core::Result<IPhotoAcquireItem>;);
    impl_com_contract_result_method!(fn GetPhotoAcquireSettings(&self) -> windows_core::Result<IPhotoAcquireSettings>;);
    impl_com_contract_result_method!(fn GetDeviceId(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn BindToObject(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IPhotoProgressActionCB_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn DoAction(&self, hwndparent: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
}

impl IPhotoProgressDialog_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Create(&self, hwndparent: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND>;);
    impl_com_contract_result_method!(fn Destroy(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetTitle(&self, psztitle: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShowCheckbox(&self, ncheckboxid: PROGRESS_DIALOG_CHECKBOX_ID, fshow: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCheckboxText(&self, ncheckboxid: PROGRESS_DIALOG_CHECKBOX_ID, pszcheckboxtext: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCheckboxCheck(&self, ncheckboxid: PROGRESS_DIALOG_CHECKBOX_ID, fchecked: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCheckboxTooltip(&self, ncheckboxid: PROGRESS_DIALOG_CHECKBOX_ID, pszcheckboxtooltiptext: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsCheckboxChecked(&self, ncheckboxid: PROGRESS_DIALOG_CHECKBOX_ID) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn SetCaption(&self, psztitle: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetImage(&self, nimagetype: PROGRESS_DIALOG_IMAGE_TYPE, hicon: windows::Win32::UI::WindowsAndMessaging::HICON, hbitmap: windows::Win32::Graphics::Gdi::HBITMAP) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPercentComplete(&self, npercent: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProgressText(&self, pszprogresstext: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetActionLinkCallback(&self, pphotoprogressactioncb: windows_core::Ref<'_, IPhotoProgressActionCB>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetActionLinkText(&self, pszcaption: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShowActionLink(&self, fshow: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsCancelled(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetUserInput(&self, riidtype: *const windows_core::GUID, punknown: windows_core::Ref<'_, windows_core::IUnknown>, ppropvarresult: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT, ppropvardefault: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
}

impl IUserInputString_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetSubmitButtonText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetPrompt(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetStringId(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetStringType(&self) -> windows_core::Result<USER_INPUT_STRING_TYPE>;);
    impl_com_contract_result_method!(fn GetTooltipText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetMaxLength(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetDefault(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetMruCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetMruEntryAt(&self, nindex: u32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetImage(&self, nsize: u32, phbitmap: *mut windows::Win32::Graphics::Gdi::HBITMAP, phicon: *mut windows::Win32::UI::WindowsAndMessaging::HICON) -> windows_core::Result<()>;);
}

impl IUPnPAddressFamilyControl_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetAddressFamily(&self, dwflags: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAddressFamily(&self) -> windows_core::Result<i32>;);
}

impl IUPnPAsyncResult_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AsyncOperationComplete(&self, ullrequestid: u64) -> windows_core::Result<()>;);
}

impl IUPnPDescriptionDocument_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn ReadyState(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Load(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LoadAsync(&self, bstrurl: &windows_core::BSTR, punkcallback: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LoadResult(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Abort(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RootDevice(&self) -> windows_core::Result<IUPnPDevice>;);
    impl_com_contract_result_method!(fn DeviceByUDN(&self, bstrudn: &windows_core::BSTR) -> windows_core::Result<IUPnPDevice>;);
}

impl IUPnPDescriptionDocumentCallback_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn LoadComplete(&self, hrloadresult: windows_core::HRESULT) -> windows_core::Result<()>;);
}

impl IUPnPDevice_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn IsRootDevice(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn RootDevice(&self) -> windows_core::Result<IUPnPDevice>;);
    impl_com_contract_result_method!(fn ParentDevice(&self) -> windows_core::Result<IUPnPDevice>;);
    impl_com_contract_result_method!(fn HasChildren(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Children(&self) -> windows_core::Result<IUPnPDevices>;);
    impl_com_contract_result_method!(fn UniqueDeviceName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn FriendlyName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn PresentationURL(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ManufacturerName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ManufacturerURL(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ModelName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ModelNumber(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Description(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ModelURL(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn UPC(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SerialNumber(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn IconURL(&self, bstrencodingformat: &windows_core::BSTR, lsizex: i32, lsizey: i32, lbitdepth: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Services(&self) -> windows_core::Result<IUPnPServices>;);
}

impl IUPnPDeviceControl_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, bstrxmldesc: &windows_core::BSTR, bstrdeviceidentifier: &windows_core::BSTR, bstrinitstring: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetServiceObject(&self, bstrudn: &windows_core::BSTR, bstrserviceid: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Com::IDispatch>;);
}

impl IUPnPDeviceControlHttpHeaders_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetAdditionalResponseHeaders(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IUPnPDeviceDocumentAccess_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetDocumentURL(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IUPnPDeviceDocumentAccessEx_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetDocument(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IUPnPDeviceFinder_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn FindByType(&self, bstrtypeuri: &windows_core::BSTR, dwflags: u32) -> windows_core::Result<IUPnPDevices>;);
    impl_com_contract_result_method!(fn CreateAsyncFind(&self, bstrtypeuri: &windows_core::BSTR, dwflags: u32, punkdevicefindercallback: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn StartAsyncFind(&self, lfinddata: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CancelAsyncFind(&self, lfinddata: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindByUDN(&self, bstrudn: &windows_core::BSTR) -> windows_core::Result<IUPnPDevice>;);
}

impl IUPnPDeviceFinderAddCallbackWithInterface_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn DeviceAddedWithInterface(&self, lfinddata: i32, pdevice: windows_core::Ref<'_, IUPnPDevice>, pguidinterface: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl IUPnPDeviceFinderCallback_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn DeviceAdded(&self, lfinddata: i32, pdevice: windows_core::Ref<'_, IUPnPDevice>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeviceRemoved(&self, lfinddata: i32, bstrudn: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SearchComplete(&self, lfinddata: i32) -> windows_core::Result<()>;);
}

impl IUPnPDeviceProvider_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Start(&self, bstrinitstring: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Stop(&self) -> windows_core::Result<()>;);
}

impl IUPnPDevices_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Count(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn get_Item(&self, bstrudn: &windows_core::BSTR) -> windows_core::Result<IUPnPDevice>;);
}

impl IUPnPEventSink_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OnStateChanged(&self, cchanges: u32, rgdispidchanges: *const i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnStateChangedSafe(&self, varsadispidchanges: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl IUPnPEventSource_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Advise(&self, pessubscriber: windows_core::Ref<'_, IUPnPEventSink>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unadvise(&self, pessubscriber: windows_core::Ref<'_, IUPnPEventSink>) -> windows_core::Result<()>;);
}

impl IUPnPHttpHeaderControl_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddRequestHeaders(&self, bstrhttpheaders: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IUPnPRegistrar_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn RegisterDevice(&self, bstrxmldesc: &windows_core::BSTR, bstrprogiddevicecontrolclass: &windows_core::BSTR, bstrinitstring: &windows_core::BSTR, bstrcontainerid: &windows_core::BSTR, bstrresourcepath: &windows_core::BSTR, nlifetime: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn RegisterRunningDevice(&self, bstrxmldesc: &windows_core::BSTR, punkdevicecontrol: windows_core::Ref<'_, windows_core::IUnknown>, bstrinitstring: &windows_core::BSTR, bstrresourcepath: &windows_core::BSTR, nlifetime: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn RegisterDeviceProvider(&self, bstrprovidername: &windows_core::BSTR, bstrprogidproviderclass: &windows_core::BSTR, bstrinitstring: &windows_core::BSTR, bstrcontainerid: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUniqueDeviceName(&self, bstrdeviceidentifier: &windows_core::BSTR, bstrtemplateudn: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn UnregisterDevice(&self, bstrdeviceidentifier: &windows_core::BSTR, fpermanent: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterDeviceProvider(&self, bstrprovidername: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IUPnPRemoteEndpointInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetDwordValue(&self, bstrvaluename: &windows_core::BSTR) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetStringValue(&self, bstrvaluename: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetGuidValue(&self, bstrvaluename: &windows_core::BSTR) -> windows_core::Result<windows_core::GUID>;);
}

impl IUPnPReregistrar_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn ReregisterDevice(&self, bstrdeviceidentifier: &windows_core::BSTR, bstrxmldesc: &windows_core::BSTR, bstrprogiddevicecontrolclass: &windows_core::BSTR, bstrinitstring: &windows_core::BSTR, bstrcontainerid: &windows_core::BSTR, bstrresourcepath: &windows_core::BSTR, nlifetime: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReregisterRunningDevice(&self, bstrdeviceidentifier: &windows_core::BSTR, bstrxmldesc: &windows_core::BSTR, punkdevicecontrol: windows_core::Ref<'_, windows_core::IUnknown>, bstrinitstring: &windows_core::BSTR, bstrresourcepath: &windows_core::BSTR, nlifetime: i32) -> windows_core::Result<()>;);
}

impl IUPnPService_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn QueryStateVariable(&self, bstrvariablename: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn InvokeAction(&self, bstractionname: &windows_core::BSTR, vinactionargs: &windows::Win32::System::Variant::VARIANT, pvoutactionargs: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn ServiceTypeIdentifier(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn AddCallback(&self, punkcallback: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Id(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn LastTransportStatus(&self) -> windows_core::Result<i32>;);
}

impl IUPnPServiceAsync_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn BeginInvokeAction(&self, bstractionname: &windows_core::BSTR, vinactionargs: &windows::Win32::System::Variant::VARIANT, pasyncresult: windows_core::Ref<'_, IUPnPAsyncResult>) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn EndInvokeAction(&self, ullrequestid: u64, pvoutactionargs: *mut windows::Win32::System::Variant::VARIANT, pvretval: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginQueryStateVariable(&self, bstrvariablename: &windows_core::BSTR, pasyncresult: windows_core::Ref<'_, IUPnPAsyncResult>) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn EndQueryStateVariable(&self, ullrequestid: u64, pvalue: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginSubscribeToEvents(&self, punkcallback: windows_core::Ref<'_, windows_core::IUnknown>, pasyncresult: windows_core::Ref<'_, IUPnPAsyncResult>) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn EndSubscribeToEvents(&self, ullrequestid: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginSCPDDownload(&self, pasyncresult: windows_core::Ref<'_, IUPnPAsyncResult>) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn EndSCPDDownload(&self, ullrequestid: u64) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn CancelAsyncOperation(&self, ullrequestid: u64) -> windows_core::Result<()>;);
}

impl IUPnPServiceCallback_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn StateVariableChanged(&self, pus: windows_core::Ref<'_, IUPnPService>, pcwszstatevarname: &windows_core::PCWSTR, vavalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ServiceInstanceDied(&self, pus: windows_core::Ref<'_, IUPnPService>) -> windows_core::Result<()>;);
}

impl IUPnPServiceDocumentAccess_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetDocumentURL(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetDocument(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IUPnPServiceEnumProperty_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetServiceEnumProperty(&self, dwmask: u32) -> windows_core::Result<()>;);
}

impl IUPnPServices_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Count(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn get_Item(&self, bstrserviceid: &windows_core::BSTR) -> windows_core::Result<IUPnPService>;);
}

impl IKsAggregateControl_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn KsAddAggregate(&self, aggregateclass: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsRemoveAggregate(&self, aggregateclass: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl IKsAllocator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_default_method!(fn KsGetAllocatorHandle(&self) -> windows::Win32::Foundation::HANDLE;);
    impl_com_contract_default_method!(fn KsGetAllocatorMode(&self) -> KSALLOCATORMODE;);
    impl_com_contract_result_method!(fn KsGetAllocatorStatus(&self, allocatorstatus: *mut KSSTREAMALLOCATOR_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn KsSetAllocatorMode(&self, mode: KSALLOCATORMODE););
}

impl IKsAllocatorEx_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_default_method!(fn KsGetProperties(&self) -> *mut ALLOCATOR_PROPERTIES_EX;);
    impl_com_contract_default_method!(fn KsSetProperties(&self, param0: *const ALLOCATOR_PROPERTIES_EX););
    impl_com_contract_default_method!(fn KsSetAllocatorHandle(&self, allocatorhandle: windows::Win32::Foundation::HANDLE););
    impl_com_contract_default_method!(fn KsCreateAllocatorAndGetHandle(&self, kspin: windows_core::Ref<'_, IKsPin>) -> windows::Win32::Foundation::HANDLE;);
}

impl IKsClockPropertySet_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn KsGetTime(&self) -> windows_core::Result<i64>;);
    impl_com_contract_result_method!(fn KsSetTime(&self, time: i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsGetPhysicalTime(&self) -> windows_core::Result<i64>;);
    impl_com_contract_result_method!(fn KsSetPhysicalTime(&self, time: i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsGetCorrelatedTime(&self) -> windows_core::Result<KSCORRELATED_TIME>;);
    impl_com_contract_result_method!(fn KsSetCorrelatedTime(&self, correlatedtime: *const KSCORRELATED_TIME) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsGetCorrelatedPhysicalTime(&self) -> windows_core::Result<KSCORRELATED_TIME>;);
    impl_com_contract_result_method!(fn KsSetCorrelatedPhysicalTime(&self, correlatedtime: *const KSCORRELATED_TIME) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsGetResolution(&self) -> windows_core::Result<KSRESOLUTION>;);
    impl_com_contract_result_method!(fn KsGetState(&self) -> windows_core::Result<KSSTATE>;);
}

impl IKsControl_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn KsProperty(&self, property: *const KSIDENTIFIER, propertylength: u32, propertydata: *mut core::ffi::c_void, datalength: u32, bytesreturned: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsMethod(&self, method: *const KSIDENTIFIER, methodlength: u32, methoddata: *mut core::ffi::c_void, datalength: u32, bytesreturned: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsEvent(&self, event: *const KSIDENTIFIER, eventlength: u32, eventdata: *mut core::ffi::c_void, datalength: u32, bytesreturned: *mut u32) -> windows_core::Result<()>;);
}

impl IKsDataTypeCompletion_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn KsCompleteMediaType(&self, filterhandle: windows::Win32::Foundation::HANDLE, pinfactoryid: u32, ammediatype: *mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()>;);
}

impl IKsDataTypeHandler_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn KsCompleteIoOperation(&self, sample: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IMediaSample>, streamheader: *mut core::ffi::c_void, iooperation: KSIOOPERATION, cancelled: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsIsMediaTypeInRanges(&self, dataranges: *const core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsPrepareIoOperation(&self, sample: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IMediaSample>, streamheader: *mut core::ffi::c_void, iooperation: KSIOOPERATION) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsQueryExtendedSize(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn KsSetMediaType(&self, ammediatype: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()>;);
}

impl IKsFormatSupport_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn IsFormatSupported(&self, pksformat: *mut KSDATAFORMAT, cbformat: u32, pbsupported: *mut windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDevicePreferredFormat(&self) -> windows_core::Result<*mut KSDATAFORMAT>;);
}

impl IKsInterfaceHandler_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn KsSetPin(&self, kspin: windows_core::Ref<'_, IKsPin>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsProcessMediaSamples(&self, ksdatatypehandler: windows_core::Ref<'_, IKsDataTypeHandler>, samplelist: *const Option<windows::Win32::Media::DirectShow::IMediaSample>, samplecount: *mut i32, iooperation: KSIOOPERATION, streamsegment: *mut *mut KSSTREAM_SEGMENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsCompleteIo(&self, streamsegment: *mut KSSTREAM_SEGMENT) -> windows_core::Result<()>;);
}

impl IKsJackContainerId_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetJackContainerId(&self) -> windows_core::Result<windows_core::GUID>;);
}

impl IKsJackDescription_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetJackCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetJackDescription(&self, njack: u32, pdescription: *mut KSJACK_DESCRIPTION) -> windows_core::Result<()>;);
}

impl IKsJackDescription2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetJackCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetJackDescription2(&self, njack: u32) -> windows_core::Result<KSJACK_DESCRIPTION2>;);
}

impl IKsJackDescription3_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetJackCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetJackDescription3(&self, njack: u32) -> windows_core::Result<KSJACK_DESCRIPTION3>;);
}

impl IKsJackSinkInformation_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetJackSinkInformation(&self, pjacksinkinformation: *mut KSJACK_SINK_INFORMATION) -> windows_core::Result<()>;);
}

impl IKsNodeControl_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetNodeId(&self, dwnodeid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetKsControl(&self, pkscontrol: *const core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IKsNotifyEvent_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn KsNotifyEvent(&self, event: u32, lparam1: usize, lparam2: usize) -> windows_core::Result<()>;);
}

impl IKsObject_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_default_method!(fn KsGetObjectHandle(&self) -> windows::Win32::Foundation::HANDLE;);
}

impl IKsPin_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn KsQueryMediums(&self) -> windows_core::Result<*mut KSMULTIPLE_ITEM>;);
    impl_com_contract_result_method!(fn KsQueryInterfaces(&self) -> windows_core::Result<*mut KSMULTIPLE_ITEM>;);
    impl_com_contract_result_method!(fn KsCreateSinkPinHandle(&self, interface: *const KSIDENTIFIER, medium: *const KSIDENTIFIER) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsGetCurrentCommunication(&self, communication: *mut KSPIN_COMMUNICATION, interface: *mut KSIDENTIFIER, medium: *mut KSIDENTIFIER) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsPropagateAcquire(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsDeliver(&self, sample: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IMediaSample>, flags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsMediaSamplesCompleted(&self, streamsegment: *const KSSTREAM_SEGMENT) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn KsPeekAllocator(&self, operation: KSPEEKOPERATION) -> Option<windows::Win32::Media::DirectShow::IMemAllocator>;);
    impl_com_contract_result_method!(fn KsReceiveAllocator(&self, memallocator: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IMemAllocator>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsRenegotiateAllocator(&self) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn KsIncrementPendingIoCount(&self) -> i32;);
    impl_com_contract_default_method!(fn KsDecrementPendingIoCount(&self) -> i32;);
    impl_com_contract_result_method!(fn KsQualityNotify(&self, proportion: u32, timedelta: i64) -> windows_core::Result<()>;);
}

impl IKsPinEx_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_default_method!(fn KsNotifyError(&self, sample: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IMediaSample>, hr: windows_core::HRESULT););
}

impl IKsPinFactory_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn KsPinFactory(&self) -> windows_core::Result<u32>;);
}

impl IKsPinPipe_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn KsGetPinFramingCache(&self, framingex: *mut *mut KSALLOCATOR_FRAMING_EX, framingprop: *mut FRAMING_PROP, option: FRAMING_CACHE_OPS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn KsSetPinFramingCache(&self, framingex: *const KSALLOCATOR_FRAMING_EX, framingprop: *const FRAMING_PROP, option: FRAMING_CACHE_OPS) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn KsGetConnectedPin(&self) -> Option<windows::Win32::Media::DirectShow::IPin>;);
    impl_com_contract_default_method!(fn KsGetPipe(&self, operation: KSPEEKOPERATION) -> Option<IKsAllocatorEx>;);
    impl_com_contract_result_method!(fn KsSetPipe(&self, ksallocator: windows_core::Ref<'_, IKsAllocatorEx>) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn KsGetPipeAllocatorFlag(&self) -> u32;);
    impl_com_contract_result_method!(fn KsSetPipeAllocatorFlag(&self, flag: u32) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn KsGetPinBusCache(&self) -> windows_core::GUID;);
    impl_com_contract_result_method!(fn KsSetPinBusCache(&self, bus: &windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn KsGetPinName(&self) -> windows_core::PWSTR;);
    impl_com_contract_default_method!(fn KsGetFilterName(&self) -> windows_core::PWSTR;);
}

impl IKsPropertySet_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Set(&self, guidpropset: *const windows_core::GUID, dwpropid: u32, pinstancedata: *const core::ffi::c_void, cbinstancedata: u32, ppropdata: *const core::ffi::c_void, cbpropdata: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Get(&self, guidpropset: *const windows_core::GUID, dwpropid: u32, pinstancedata: *const core::ffi::c_void, cbinstancedata: u32, ppropdata: *mut core::ffi::c_void, cbpropdata: u32, pcbreturned: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QuerySupported(&self, guidpropset: *const windows_core::GUID, dwpropid: u32) -> windows_core::Result<u32>;);
}

impl IKsQualityForwarder_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_default_method!(fn KsFlushClient(&self, pin: windows_core::Ref<'_, IKsPin>););
}

impl IKsTopology_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateNodeInstance(&self, nodeid: u32, flags: u32, desiredaccess: u32, unkouter: windows_core::Ref<'_, windows_core::IUnknown>, interfaceid: *const windows_core::GUID, interface: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IKsTopologyInfo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn NumCategories(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn get_Category(&self, dwindex: u32) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn NumConnections(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn get_ConnectionInfo(&self, dwindex: u32) -> windows_core::Result<KSTOPOLOGY_CONNECTION>;);
    impl_com_contract_result_method!(fn get_NodeName(&self, dwnodeid: u32, pwchnodename: windows_core::PWSTR, dwbufsize: u32, pdwnamelen: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NumNodes(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn get_NodeType(&self, dwnodeid: u32) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn CreateNodeInstance(&self, dwnodeid: u32, iid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IDirectMusic_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn EnumPort(&self, dwindex: u32, pportcaps: *mut DMUS_PORTCAPS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateMusicBuffer(&self, pbufferdesc: *mut DMUS_BUFFERDESC, ppbuffer: windows_core::OutRef<'_, IDirectMusicBuffer>, punkouter: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreatePort(&self, rclsidport: *const windows_core::GUID, pportparams: *mut DMUS_PORTPARAMS8, ppport: windows_core::OutRef<'_, IDirectMusicPort>, punkouter: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumMasterClock(&self, dwindex: u32, lpclockinfo: *mut DMUS_CLOCKINFO8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMasterClock(&self, pguidclock: *mut windows_core::GUID, ppreferenceclock: windows_core::OutRef<'_, windows::Win32::Media::IReferenceClock>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetMasterClock(&self, rguidclock: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Activate(&self, fenable: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDefaultPort(&self, pguidport: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDirectSound(&self, pdirectsound: windows_core::Ref<'_, windows::Win32::Media::Audio::DirectSound::IDirectSound>, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
}

impl IDirectMusic8_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetExternalMasterClock(&self, pclock: windows_core::Ref<'_, windows::Win32::Media::IReferenceClock>) -> windows_core::Result<()>;);
}

impl IDirectMusicBuffer_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Flush(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TotalTime(&self, prttime: *mut i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PackStructured(&self, rt: i64, dwchannelgroup: u32, dwchannelmessage: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PackUnstructured(&self, rt: i64, dwchannelgroup: u32, cb: u32, lpb: *mut u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ResetReadPtr(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNextEvent(&self, prt: *mut i64, pdwchannelgroup: *mut u32, pdwlength: *mut u32, ppdata: *mut *mut u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRawBufferPtr(&self, ppdata: *mut *mut u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStartTime(&self, prt: *mut i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUsedBytes(&self, pcb: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMaxBytes(&self, pcb: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetBufferFormat(&self, pguidformat: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetStartTime(&self, rt: i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetUsedBytes(&self, cb: u32) -> windows_core::Result<()>;);
}

impl IDirectMusicCollection_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetInstrument(&self, dwpatch: u32) -> windows_core::Result<IDirectMusicInstrument>;);
    impl_com_contract_result_method!(fn EnumInstrument(&self, dwindex: u32, pdwpatch: *mut u32, pwszname: &windows_core::PCWSTR, dwnamelen: u32) -> windows_core::Result<()>;);
}

impl IDirectMusicDownload_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetBuffer(&self, ppvbuffer: *mut *mut core::ffi::c_void, pdwsize: *mut u32) -> windows_core::Result<()>;);
}

impl IDirectMusicInstrument_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetPatch(&self, pdwpatch: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPatch(&self, dwpatch: u32) -> windows_core::Result<()>;);
}

impl IDirectMusicPort_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn PlayBuffer(&self, pbuffer: windows_core::Ref<'_, IDirectMusicBuffer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetReadNotificationHandle(&self, hevent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Read(&self, pbuffer: windows_core::Ref<'_, IDirectMusicBuffer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DownloadInstrument(&self, pinstrument: windows_core::Ref<'_, IDirectMusicInstrument>, ppdownloadedinstrument: windows_core::OutRef<'_, IDirectMusicDownloadedInstrument>, pnoteranges: *mut DMUS_NOTERANGE, dwnumnoteranges: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnloadInstrument(&self, pdownloadedinstrument: windows_core::Ref<'_, IDirectMusicDownloadedInstrument>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLatencyClock(&self) -> windows_core::Result<windows::Win32::Media::IReferenceClock>;);
    impl_com_contract_result_method!(fn GetRunningStats(&self, pstats: *mut DMUS_SYNTHSTATS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Compact(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCaps(&self, pportcaps: *mut DMUS_PORTCAPS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeviceIoControl(&self, dwiocontrolcode: u32, lpinbuffer: *mut core::ffi::c_void, ninbuffersize: u32, lpoutbuffer: *mut core::ffi::c_void, noutbuffersize: u32, lpbytesreturned: *mut u32, lpoverlapped: *mut windows::Win32::System::IO::OVERLAPPED) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetNumChannelGroups(&self, dwchannelgroups: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNumChannelGroups(&self, pdwchannelgroups: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Activate(&self, factive: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetChannelPriority(&self, dwchannelgroup: u32, dwchannel: u32, dwpriority: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetChannelPriority(&self, dwchannelgroup: u32, dwchannel: u32, pdwpriority: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDirectSound(&self, pdirectsound: windows_core::Ref<'_, windows::Win32::Media::Audio::DirectSound::IDirectSound>, pdirectsoundbuffer: windows_core::Ref<'_, windows::Win32::Media::Audio::DirectSound::IDirectSoundBuffer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFormat(&self, pwaveformatex: *mut windows::Win32::Media::Audio::WAVEFORMATEX, pdwwaveformatexsize: *mut u32, pdwbuffersize: *mut u32) -> windows_core::Result<()>;);
}

impl IDirectMusicPortDownload_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetBuffer(&self, dwdlid: u32) -> windows_core::Result<IDirectMusicDownload>;);
    impl_com_contract_result_method!(fn AllocateBuffer(&self, dwsize: u32) -> windows_core::Result<IDirectMusicDownload>;);
    impl_com_contract_result_method!(fn GetDLId(&self, pdwstartdlid: *mut u32, dwcount: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAppend(&self, pdwappend: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Download(&self, pidmdownload: windows_core::Ref<'_, IDirectMusicDownload>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unload(&self, pidmdownload: windows_core::Ref<'_, IDirectMusicDownload>) -> windows_core::Result<()>;);
}

impl IDirectMusicSynth_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Open(&self, pportparams: *mut DMUS_PORTPARAMS8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetNumChannelGroups(&self, dwgroups: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Download(&self, phdownload: *mut windows::Win32::Foundation::HANDLE, pvdata: *mut core::ffi::c_void, pbfree: *mut windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unload(&self, hdownload: windows::Win32::Foundation::HANDLE, lpfreehandle: isize, huserdata: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PlayBuffer(&self, rt: i64, pbbuffer: *mut u8, cbbuffer: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRunningStats(&self, pstats: *mut DMUS_SYNTHSTATS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPortCaps(&self, pcaps: *mut DMUS_PORTCAPS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetMasterClock(&self, pclock: windows_core::Ref<'_, windows::Win32::Media::IReferenceClock>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLatencyClock(&self) -> windows_core::Result<windows::Win32::Media::IReferenceClock>;);
    impl_com_contract_result_method!(fn Activate(&self, fenable: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSynthSink(&self, psynthsink: windows_core::Ref<'_, IDirectMusicSynthSink>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Render(&self, pbuffer: *mut i16, dwlength: u32, llposition: i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetChannelPriority(&self, dwchannelgroup: u32, dwchannel: u32, dwpriority: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetChannelPriority(&self, dwchannelgroup: u32, dwchannel: u32, pdwpriority: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFormat(&self, pwaveformatex: *mut windows::Win32::Media::Audio::WAVEFORMATEX, pdwwaveformatexsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAppend(&self, pdwappend: *mut u32) -> windows_core::Result<()>;);
}

impl IDirectMusicSynth8_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn PlayVoice(&self, rt: i64, dwvoiceid: u32, dwchannelgroup: u32, dwchannel: u32, dwdlid: u32, prpitch: i32, vrvolume: i32, stvoicestart: u64, stloopstart: u64, stloopend: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StopVoice(&self, rt: i64, dwvoiceid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetVoiceState(&self, dwvoice: *mut u32, cbvoice: u32, dwvoicestate: *mut DMUS_VOICE_STATE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Refresh(&self, dwdownloadid: u32, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AssignChannelToBuses(&self, dwchannelgroup: u32, dwchannel: u32, pdwbuses: *mut u32, cbuses: u32) -> windows_core::Result<()>;);
}

impl IDirectMusicSynthSink_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Init(&self, psynth: windows_core::Ref<'_, IDirectMusicSynth>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetMasterClock(&self, pclock: windows_core::Ref<'_, windows::Win32::Media::IReferenceClock>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLatencyClock(&self) -> windows_core::Result<windows::Win32::Media::IReferenceClock>;);
    impl_com_contract_result_method!(fn Activate(&self, fenable: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SampleToRefTime(&self, llsampletime: i64, prftime: *mut i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RefTimeToSample(&self, rftime: i64, pllsampletime: *mut i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDirectSound(&self, pdirectsound: windows_core::Ref<'_, windows::Win32::Media::Audio::DirectSound::IDirectSound>, pdirectsoundbuffer: windows_core::Ref<'_, windows::Win32::Media::Audio::DirectSound::IDirectSoundBuffer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDesiredBufferSize(&self, pdwbuffersizeinsamples: *mut u32) -> windows_core::Result<()>;);
}

impl IDirectMusicThru_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn ThruChannel(&self, dwsourcechannelgroup: u32, dwsourcechannel: u32, dwdestinationchannelgroup: u32, dwdestinationchannel: u32, pdestinationport: windows_core::Ref<'_, IDirectMusicPort>) -> windows_core::Result<()>;);
}

impl IFunctionDiscovery_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetInstanceCollection(&self, pszcategory: &windows_core::PCWSTR, pszsubcategory: &windows_core::PCWSTR, fincludeallsubcategories: windows_core::BOOL) -> windows_core::Result<IFunctionInstanceCollection>;);
    impl_com_contract_result_method!(fn GetInstance(&self, pszfunctioninstanceidentity: &windows_core::PCWSTR) -> windows_core::Result<IFunctionInstance>;);
    impl_com_contract_result_method!(fn CreateInstanceCollectionQuery(&self, pszcategory: &windows_core::PCWSTR, pszsubcategory: &windows_core::PCWSTR, fincludeallsubcategories: windows_core::BOOL, pifunctiondiscoverynotification: windows_core::Ref<'_, IFunctionDiscoveryNotification>, pfdqcquerycontext: *mut u64) -> windows_core::Result<IFunctionInstanceCollectionQuery>;);
    impl_com_contract_result_method!(fn CreateInstanceQuery(&self, pszfunctioninstanceidentity: &windows_core::PCWSTR, pifunctiondiscoverynotification: windows_core::Ref<'_, IFunctionDiscoveryNotification>, pfdqcquerycontext: *mut u64) -> windows_core::Result<IFunctionInstanceQuery>;);
    impl_com_contract_result_method!(fn AddInstance(&self, enumsystemvisibility: SystemVisibilityFlags, pszcategory: &windows_core::PCWSTR, pszsubcategory: &windows_core::PCWSTR, pszcategoryidentity: &windows_core::PCWSTR) -> windows_core::Result<IFunctionInstance>;);
    impl_com_contract_result_method!(fn RemoveInstance(&self, enumsystemvisibility: SystemVisibilityFlags, pszcategory: &windows_core::PCWSTR, pszsubcategory: &windows_core::PCWSTR, pszcategoryidentity: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IFunctionDiscoveryNotification_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OnUpdate(&self, enumqueryupdateaction: QueryUpdateAction, fdqcquerycontext: u64, pifunctioninstance: windows_core::Ref<'_, IFunctionInstance>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnError(&self, hr: windows_core::HRESULT, fdqcquerycontext: u64, pszprovider: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnEvent(&self, dweventid: u32, fdqcquerycontext: u64, pszprovider: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IFunctionDiscoveryProvider_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pifunctiondiscoveryproviderfactory: windows_core::Ref<'_, IFunctionDiscoveryProviderFactory>, pifunctiondiscoverynotification: windows_core::Ref<'_, IFunctionDiscoveryNotification>, lciduserdefault: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Query(&self, pifunctiondiscoveryproviderquery: windows_core::Ref<'_, IFunctionDiscoveryProviderQuery>) -> windows_core::Result<IFunctionInstanceCollection>;);
    impl_com_contract_result_method!(fn EndQuery(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InstancePropertyStoreValidateAccess(&self, pifunctioninstance: windows_core::Ref<'_, IFunctionInstance>, iproviderinstancecontext: isize, dwstgaccess: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InstancePropertyStoreOpen(&self, pifunctioninstance: windows_core::Ref<'_, IFunctionInstance>, iproviderinstancecontext: isize, dwstgaccess: u32) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn InstancePropertyStoreFlush(&self, pifunctioninstance: windows_core::Ref<'_, IFunctionInstance>, iproviderinstancecontext: isize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InstanceQueryService(&self, pifunctioninstance: windows_core::Ref<'_, IFunctionInstance>, iproviderinstancecontext: isize, guidservice: *const windows_core::GUID, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn InstanceReleased(&self, pifunctioninstance: windows_core::Ref<'_, IFunctionInstance>, iproviderinstancecontext: isize) -> windows_core::Result<()>;);
}

impl IFunctionDiscoveryProviderFactory_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreatePropertyStore(&self) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn CreateInstance(&self, pszsubcategory: &windows_core::PCWSTR, pszproviderinstanceidentity: &windows_core::PCWSTR, iproviderinstancecontext: isize, pipropertystore: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>, pifunctiondiscoveryprovider: windows_core::Ref<'_, IFunctionDiscoveryProvider>) -> windows_core::Result<IFunctionInstance>;);
    impl_com_contract_result_method!(fn CreateFunctionInstanceCollection(&self) -> windows_core::Result<IFunctionInstanceCollection>;);
}

impl IFunctionDiscoveryProviderQuery_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn IsInstanceQuery(&self, pisinstancequery: *mut windows_core::BOOL, ppszconstraintvalue: *mut *mut u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsSubcategoryQuery(&self, pissubcategoryquery: *mut windows_core::BOOL, ppszconstraintvalue: *mut *mut u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetQueryConstraints(&self) -> windows_core::Result<IProviderQueryConstraintCollection>;);
    impl_com_contract_result_method!(fn GetPropertyConstraints(&self) -> windows_core::Result<IProviderPropertyConstraintCollection>;);
}

impl IFunctionDiscoveryServiceProvider_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pifunctioninstance: windows_core::Ref<'_, IFunctionInstance>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IFunctionInstance_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetID(&self) -> windows_core::Result<*mut u16>;);
    impl_com_contract_result_method!(fn GetProviderInstanceID(&self) -> windows_core::Result<*mut u16>;);
    impl_com_contract_result_method!(fn OpenPropertyStore(&self, dwstgaccess: windows::Win32::System::Com::STGM) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn GetCategory(&self, ppszcomemcategory: *mut *mut u16, ppszcomemsubcategory: *mut *mut u16) -> windows_core::Result<()>;);
}

impl IServiceProvider_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn QueryService(&self, guidservice: *const windows_core::GUID, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IFunctionInstanceCollection_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Get(&self, pszinstanceidentity: &windows_core::PCWSTR, pdwindex: *mut u32) -> windows_core::Result<IFunctionInstance>;);
    impl_com_contract_result_method!(fn Item(&self, dwindex: u32) -> windows_core::Result<IFunctionInstance>;);
    impl_com_contract_result_method!(fn Add(&self, pifunctioninstance: windows_core::Ref<'_, IFunctionInstance>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Remove(&self, dwindex: u32) -> windows_core::Result<IFunctionInstance>;);
    impl_com_contract_result_method!(fn Delete(&self, dwindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteAll(&self) -> windows_core::Result<()>;);
}

impl IFunctionInstanceCollectionQuery_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddQueryConstraint(&self, pszconstraintname: &windows_core::PCWSTR, pszconstraintvalue: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddPropertyConstraint(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, pv: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, enumpropertyconstraint: PropertyConstraint) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Execute(&self) -> windows_core::Result<IFunctionInstanceCollection>;);
}

impl IFunctionInstanceQuery_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Execute(&self) -> windows_core::Result<IFunctionInstance>;);
}

impl IPNPXAssociation_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Associate(&self, pszsubcategory: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unassociate(&self, pszsubcategory: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Delete(&self, pszsubcategory: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IPNPXDeviceAssociation_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Associate(&self, pszsubcategory: &windows_core::PCWSTR, pifunctiondiscoverynotification: windows_core::Ref<'_, IFunctionDiscoveryNotification>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unassociate(&self, pszsubcategory: &windows_core::PCWSTR, pifunctiondiscoverynotification: windows_core::Ref<'_, IFunctionDiscoveryNotification>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Delete(&self, pszsubcategory: &windows_core::PCWSTR, pifunctiondiscoverynotification: windows_core::Ref<'_, IFunctionDiscoveryNotification>) -> windows_core::Result<()>;);
}

impl IPropertyStoreCollection_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Get(&self, pszinstanceidentity: &windows_core::PCWSTR, pdwindex: *mut u32) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn Item(&self, dwindex: u32) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn Add(&self, pipropertystore: windows_core::Ref<'_, windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Remove(&self, dwindex: u32) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore>;);
    impl_com_contract_result_method!(fn Delete(&self, dwindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteAll(&self) -> windows_core::Result<()>;);
}

impl IProviderProperties_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self, pifunctioninstance: windows_core::Ref<'_, IFunctionInstance>, iproviderinstancecontext: isize) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetAt(&self, pifunctioninstance: windows_core::Ref<'_, IFunctionInstance>, iproviderinstancecontext: isize, dwindex: u32, pkey: *mut windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetValue(&self, pifunctioninstance: windows_core::Ref<'_, IFunctionInstance>, iproviderinstancecontext: isize, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
    impl_com_contract_result_method!(fn SetValue(&self, pifunctioninstance: windows_core::Ref<'_, IFunctionInstance>, iproviderinstancecontext: isize, key: *const windows::Win32::Foundation::PROPERTYKEY, ppropvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
}

impl IProviderPropertyConstraintCollection_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Get(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, ppropvar: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pdwpropertyconstraint: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Item(&self, dwindex: u32, pkey: *mut windows::Win32::Foundation::PROPERTYKEY, ppropvar: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pdwpropertyconstraint: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Next(&self, pkey: *mut windows::Win32::Foundation::PROPERTYKEY, ppropvar: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pdwpropertyconstraint: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
}

impl IProviderPublishing_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CreateInstance(&self, enumvisibilityflags: SystemVisibilityFlags, pszsubcategory: &windows_core::PCWSTR, pszproviderinstanceidentity: &windows_core::PCWSTR) -> windows_core::Result<IFunctionInstance>;);
    impl_com_contract_result_method!(fn RemoveInstance(&self, enumvisibilityflags: SystemVisibilityFlags, pszsubcategory: &windows_core::PCWSTR, pszproviderinstanceidentity: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IProviderQueryConstraintCollection_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Get(&self, pszconstraintname: &windows_core::PCWSTR) -> windows_core::Result<*mut u16>;);
    impl_com_contract_result_method!(fn Item(&self, dwindex: u32, ppszconstraintname: *mut *mut u16, ppszconstraintvalue: *mut *mut u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Next(&self, ppszconstraintname: *mut *mut u16, ppszconstraintvalue: *mut *mut u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
}

impl ILocationPermissions_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetGlobalLocationPermission(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn CheckLocationCapability(&self, dwclientthreadid: u32) -> windows_core::Result<()>;);
}

impl ISensor_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetID(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetCategory(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetType(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetFriendlyName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetProperty(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
    impl_com_contract_result_method!(fn GetProperties(&self, pkeys: windows_core::Ref<'_, windows::Win32::Devices::PortableDevices::IPortableDeviceKeyCollection>) -> windows_core::Result<windows::Win32::Devices::PortableDevices::IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn GetSupportedDataFields(&self) -> windows_core::Result<windows::Win32::Devices::PortableDevices::IPortableDeviceKeyCollection>;);
    impl_com_contract_result_method!(fn SetProperties(&self, pproperties: windows_core::Ref<'_, windows::Win32::Devices::PortableDevices::IPortableDeviceValues>) -> windows_core::Result<windows::Win32::Devices::PortableDevices::IPortableDeviceValues>;);
    impl_com_contract_result_method!(fn SupportsDataField(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn GetState(&self) -> windows_core::Result<SensorState>;);
    impl_com_contract_result_method!(fn GetData(&self) -> windows_core::Result<ISensorDataReport>;);
    impl_com_contract_result_method!(fn SupportsEvent(&self, eventguid: *const windows_core::GUID) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn GetEventInterest(&self, ppvalues: *mut *mut windows_core::GUID, pcount: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEventInterest(&self, pvalues: *const windows_core::GUID, count: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEventSink(&self, pevents: windows_core::Ref<'_, ISensorEvents>) -> windows_core::Result<()>;);
}

impl ISensorCollection_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetAt(&self, ulindex: u32) -> windows_core::Result<ISensor>;);
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Add(&self, psensor: windows_core::Ref<'_, ISensor>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Remove(&self, psensor: windows_core::Ref<'_, ISensor>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveByID(&self, sensorid: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
}

impl ISensorDataReport_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetTimestamp(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME>;);
    impl_com_contract_result_method!(fn GetSensorValue(&self, pkey: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
    impl_com_contract_result_method!(fn GetSensorValues(&self, pkeys: windows_core::Ref<'_, windows::Win32::Devices::PortableDevices::IPortableDeviceKeyCollection>) -> windows_core::Result<windows::Win32::Devices::PortableDevices::IPortableDeviceValues>;);
}

impl ISensorEvents_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OnStateChanged(&self, psensor: windows_core::Ref<'_, ISensor>, state: SensorState) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnDataUpdated(&self, psensor: windows_core::Ref<'_, ISensor>, pnewdata: windows_core::Ref<'_, ISensorDataReport>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnEvent(&self, psensor: windows_core::Ref<'_, ISensor>, eventid: *const windows_core::GUID, peventdata: windows_core::Ref<'_, windows::Win32::Devices::PortableDevices::IPortableDeviceValues>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnLeave(&self, id: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl ISensorManager_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetSensorsByCategory(&self, sensorcategory: *const windows_core::GUID) -> windows_core::Result<ISensorCollection>;);
    impl_com_contract_result_method!(fn GetSensorsByType(&self, sensortype: *const windows_core::GUID) -> windows_core::Result<ISensorCollection>;);
    impl_com_contract_result_method!(fn GetSensorByID(&self, sensorid: *const windows_core::GUID) -> windows_core::Result<ISensor>;);
    impl_com_contract_result_method!(fn SetEventSink(&self, pevents: windows_core::Ref<'_, ISensorManagerEvents>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestPermissions(&self, hparent: windows::Win32::Foundation::HWND, psensors: windows_core::Ref<'_, ISensorCollection>, fmodal: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl ISensorManagerEvents_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OnSensorEnter(&self, psensor: windows_core::Ref<'_, ISensor>, state: SensorState) -> windows_core::Result<()>;);
}

impl ICivicAddressReport_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetAddressLine1(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetAddressLine2(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetCity(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetStateProvince(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetPostalCode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetCountryRegion(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetDetailLevel(&self) -> windows_core::Result<u32>;);
}

impl ILocationReport_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetSensorID(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetTimestamp(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME>;);
    impl_com_contract_result_method!(fn GetValue(&self, pkey: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
}

impl ICivicAddressReportFactory_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn CivicAddressReport(&self) -> windows_core::Result<IDispCivicAddressReport>;);
}

impl ILocationReportFactory_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn ListenForReports(&self, requestedreportinterval: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StopListeningForReports(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Status(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn ReportInterval(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetReportInterval(&self, millisecondsrequested: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DesiredAccuracy(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetDesiredAccuracy(&self, desiredaccuracy: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestPermissions(&self, hwnd: *const u32) -> windows_core::Result<()>;);
}

impl IDefaultLocation_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn SetReport(&self, reporttype: *const windows_core::GUID, plocationreport: windows_core::Ref<'_, ILocationReport>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetReport(&self, reporttype: *const windows_core::GUID) -> windows_core::Result<ILocationReport>;);
}

impl IDispCivicAddressReport_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn AddressLine1(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn AddressLine2(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn City(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn StateProvince(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn PostalCode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn CountryRegion(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn DetailLevel(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Timestamp(&self) -> windows_core::Result<f64>;);
}

impl IDispLatLongReport_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Latitude(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn Longitude(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn ErrorRadius(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn Altitude(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn AltitudeError(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn Timestamp(&self) -> windows_core::Result<f64>;);
}

impl ILatLongReport_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetLatitude(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn GetLongitude(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn GetErrorRadius(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn GetAltitude(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn GetAltitudeError(&self) -> windows_core::Result<f64>;);
}

impl ILatLongReportFactory_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn LatLongReport(&self) -> windows_core::Result<IDispLatLongReport>;);
}

impl ILocation_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn RegisterForReport(&self, pevents: windows_core::Ref<'_, ILocationEvents>, reporttype: *const windows_core::GUID, dwrequestedreportinterval: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterForReport(&self, reporttype: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetReport(&self, reporttype: *const windows_core::GUID) -> windows_core::Result<ILocationReport>;);
    impl_com_contract_result_method!(fn GetReportStatus(&self, reporttype: *const windows_core::GUID) -> windows_core::Result<LOCATION_REPORT_STATUS>;);
    impl_com_contract_result_method!(fn GetReportInterval(&self, reporttype: *const windows_core::GUID) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetReportInterval(&self, reporttype: *const windows_core::GUID, millisecondsrequested: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDesiredAccuracy(&self, reporttype: *const windows_core::GUID) -> windows_core::Result<windows::Win32::Devices::Sensors::LOCATION_DESIRED_ACCURACY>;);
    impl_com_contract_result_method!(fn SetDesiredAccuracy(&self, reporttype: *const windows_core::GUID, desiredaccuracy: windows::Win32::Devices::Sensors::LOCATION_DESIRED_ACCURACY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RequestPermissions(&self, hparent: windows::Win32::Foundation::HWND, preporttypes: *const windows_core::GUID, count: u32, fmodal: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl ILocationEvents_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OnLocationChanged(&self, reporttype: *const windows_core::GUID, plocationreport: windows_core::Ref<'_, ILocationReport>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnStatusChanged(&self, reporttype: *const windows_core::GUID, newstatus: LOCATION_REPORT_STATUS) -> windows_core::Result<()>;);
}

impl ILocationPower_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Connect(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Disconnect(&self) -> windows_core::Result<()>;);
}

impl IDiskQuotaControl_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pszpath: &windows_core::PCWSTR, breadwrite: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetQuotaState(&self, dwstate: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetQuotaState(&self, pdwstate: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetQuotaLogFlags(&self, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetQuotaLogFlags(&self, pdwflags: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDefaultQuotaThreshold(&self, llthreshold: i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDefaultQuotaThreshold(&self, pllthreshold: *mut i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDefaultQuotaThresholdText(&self, psztext: &windows_core::PCWSTR, cchtext: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDefaultQuotaLimit(&self, lllimit: i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDefaultQuotaLimit(&self, plllimit: *mut i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDefaultQuotaLimitText(&self, psztext: &windows_core::PCWSTR, cchtext: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddUserSid(&self, pusersid: windows::Win32::Security::PSID, fnameresolution: DISKQUOTA_USERNAME_RESOLVE) -> windows_core::Result<IDiskQuotaUser>;);
    impl_com_contract_result_method!(fn AddUserName(&self, pszlogonname: &windows_core::PCWSTR, fnameresolution: DISKQUOTA_USERNAME_RESOLVE) -> windows_core::Result<IDiskQuotaUser>;);
    impl_com_contract_result_method!(fn DeleteUser(&self, puser: windows_core::Ref<'_, IDiskQuotaUser>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindUserSid(&self, pusersid: windows::Win32::Security::PSID, fnameresolution: DISKQUOTA_USERNAME_RESOLVE) -> windows_core::Result<IDiskQuotaUser>;);
    impl_com_contract_result_method!(fn FindUserName(&self, pszlogonname: &windows_core::PCWSTR) -> windows_core::Result<IDiskQuotaUser>;);
    impl_com_contract_result_method!(fn CreateEnumUsers(&self, rgpusersids: *mut windows::Win32::Security::PSID, cpsids: u32, fnameresolution: DISKQUOTA_USERNAME_RESOLVE, ppenum: windows_core::OutRef<'_, IEnumDiskQuotaUsers>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateUserBatch(&self) -> windows_core::Result<IDiskQuotaUserBatch>;);
    impl_com_contract_result_method!(fn InvalidateSidNameCache(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GiveUserNameResolutionPriority(&self, puser: windows_core::Ref<'_, IDiskQuotaUser>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShutdownNameResolution(&self) -> windows_core::Result<()>;);
}

impl IConnectionPointContainer_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn EnumConnectionPoints(&self) -> windows_core::Result<IEnumConnectionPoints>;);
    impl_com_contract_result_method!(fn FindConnectionPoint(&self, riid: *const windows_core::GUID) -> windows_core::Result<IConnectionPoint>;);
}

impl IDiskQuotaEvents_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn OnUserNameChanged(&self, puser: windows_core::Ref<'_, IDiskQuotaUser>) -> windows_core::Result<()>;);
}

impl IDiskQuotaUser_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetID(&self, pulid: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetName(&self, pszaccountcontainer: &windows_core::PCWSTR, cchaccountcontainer: u32, pszlogonname: &windows_core::PCWSTR, cchlogonname: u32, pszdisplayname: &windows_core::PCWSTR, cchdisplayname: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSidLength(&self, pdwlength: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSid(&self, pbsidbuffer: *mut u8, cbsidbuffer: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetQuotaThreshold(&self, pllthreshold: *mut i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetQuotaThresholdText(&self, psztext: &windows_core::PCWSTR, cchtext: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetQuotaLimit(&self, plllimit: *mut i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetQuotaLimitText(&self, psztext: &windows_core::PCWSTR, cchtext: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetQuotaUsed(&self, pllused: *mut i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetQuotaUsedText(&self, psztext: &windows_core::PCWSTR, cchtext: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetQuotaInformation(&self, pbquotainfo: *mut core::ffi::c_void, cbquotainfo: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetQuotaThreshold(&self, llthreshold: i64, fwritethrough: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetQuotaLimit(&self, lllimit: i64, fwritethrough: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Invalidate(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAccountStatus(&self, pdwstatus: *mut u32) -> windows_core::Result<()>;);
}

impl IDiskQuotaUserBatch_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Add(&self, puser: windows_core::Ref<'_, IDiskQuotaUser>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Remove(&self, puser: windows_core::Ref<'_, IDiskQuotaUser>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveAll(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FlushToDisk(&self) -> windows_core::Result<()>;);
}

impl IEnumDiskQuotaUsers_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, cusers: u32, rgusers: windows_core::OutRef<'_, IDiskQuotaUser>, pcusersfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, cusers: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<IEnumDiskQuotaUsers>;);
}

impl IDedupBackupSupport_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn RestoreFiles(&self, numberoffiles: u32, filefullpaths: *const windows_core::BSTR, store: windows_core::Ref<'_, IDedupReadFileCallback>, flags: u32, fileresults: *mut windows_core::HRESULT) -> windows_core::Result<()>;);
}

impl IDedupChunkLibrary_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn InitializeForPushBuffers(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Uninitialize(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetParameter(&self, dwparamtype: u32, vparamvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StartChunking(&self, iiditeratorinterfaceid: &windows_core::GUID) -> windows_core::Result<windows_core::IUnknown>;);
}

impl IDedupDataPort_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetStatus(&self, pstatus: *mut DedupDataPortVolumeStatus, pdataheadroommb: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LookupChunks(&self, count: u32, phashes: *const DedupHash) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn InsertChunks(&self, chunkcount: u32, pchunkmetadata: *const DedupChunk, databytecount: u32, pchunkdata: *const u8) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn InsertChunksWithStream(&self, chunkcount: u32, pchunkmetadata: *const DedupChunk, databytecount: u32, pchunkdatastream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn CommitStreams(&self, streamcount: u32, pstreams: *const DedupStream, entrycount: u32, pentries: *const DedupStreamEntry) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn CommitStreamsWithStream(&self, streamcount: u32, pstreams: *const DedupStream, entrycount: u32, pentriesstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetStreams(&self, streamcount: u32, pstreampaths: *const windows_core::BSTR) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetStreamsResults(&self, requestid: &windows_core::GUID, maxwaitms: u32, streamentryindex: u32, pstreamcount: *mut u32, ppstreams: *mut *mut DedupStream, pentrycount: *mut u32, ppentries: *mut *mut DedupStreamEntry, pstatus: *mut DedupDataPortRequestStatus, ppitemresults: *mut *mut windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetChunks(&self, count: u32, phashes: *const DedupHash) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetChunksResults(&self, requestid: &windows_core::GUID, maxwaitms: u32, chunkindex: u32, pchunkcount: *mut u32, ppchunkmetadata: *mut *mut DedupChunk, pdatabytecount: *mut u32, ppchunkdata: *mut *mut u8, pstatus: *mut DedupDataPortRequestStatus, ppitemresults: *mut *mut windows_core::HRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRequestStatus(&self, requestid: &windows_core::GUID) -> windows_core::Result<DedupDataPortRequestStatus>;);
    impl_com_contract_result_method!(fn GetRequestResults(&self, requestid: &windows_core::GUID, maxwaitms: u32, pbatchresult: *mut windows_core::HRESULT, pbatchcount: *mut u32, pstatus: *mut DedupDataPortRequestStatus, ppitemresults: *mut *mut windows_core::HRESULT) -> windows_core::Result<()>;);
}

impl IDedupDataPortManager_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetConfiguration(&self, pminchunksize: *mut u32, pmaxchunksize: *mut u32, pchunkingalgorithm: *mut DedupChunkingAlgorithm, phashingalgorithm: *mut DedupHashingAlgorithm, pcompressionalgorithm: *mut DedupCompressionAlgorithm) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetVolumeStatus(&self, options: u32, path: &windows_core::BSTR) -> windows_core::Result<DedupDataPortVolumeStatus>;);
    impl_com_contract_result_method!(fn GetVolumeDataPort(&self, options: u32, path: &windows_core::BSTR) -> windows_core::Result<IDedupDataPort>;);
}

impl IDedupIterateChunksHash32_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn PushBuffer(&self, pbuffer: *const u8, ulbufferlength: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Next(&self, ulmaxchunks: u32, parrchunks: *mut DEDUP_CHUNK_INFO_HASH32, pulfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Drain(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
}

impl IDedupReadFileCallback_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn ReadBackupFile(&self, filefullpath: &windows_core::BSTR, fileoffset: i64, sizetoread: u32, filebuffer: *mut u8, returnedsize: *mut u32, flags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OrderContainersRestore(&self, numberofcontainers: u32, containerpaths: *const windows_core::BSTR, readplanentries: *mut u32, readplan: *mut *mut DEDUP_CONTAINER_EXTENT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PreviewContainerRead(&self, filefullpath: &windows_core::BSTR, numberofreads: u32, readoffsets: *const DDP_FILE_EXTENT) -> windows_core::Result<()>;);
}

impl IFhConfigMgr_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn LoadConfiguration(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateDefaultConfiguration(&self, overwriteifexists: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveConfiguration(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddRemoveExcludeRule(&self, add: windows_core::BOOL, category: FH_PROTECTED_ITEM_CATEGORY, item: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIncludeExcludeRules(&self, include: windows_core::BOOL, category: FH_PROTECTED_ITEM_CATEGORY) -> windows_core::Result<IFhScopeIterator>;);
    impl_com_contract_result_method!(fn GetLocalPolicy(&self, localpolicytype: FH_LOCAL_POLICY_TYPE) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn SetLocalPolicy(&self, localpolicytype: FH_LOCAL_POLICY_TYPE, policyvalue: u64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetBackupStatus(&self) -> windows_core::Result<FH_BACKUP_STATUS>;);
    impl_com_contract_result_method!(fn SetBackupStatus(&self, backupstatus: FH_BACKUP_STATUS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDefaultTarget(&self) -> windows_core::Result<IFhTarget>;);
    impl_com_contract_result_method!(fn ValidateTarget(&self, targeturl: &windows_core::BSTR) -> windows_core::Result<FH_DEVICE_VALIDATION_RESULT>;);
    impl_com_contract_result_method!(fn ProvisionAndSetNewTarget(&self, targeturl: &windows_core::BSTR, targetname: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ChangeDefaultTargetRecommendation(&self, recommend: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryProtectionStatus(&self, protectionstate: *mut u32, protecteduntiltime: *mut windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IFhReassociation_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn ValidateTarget(&self, targeturl: &windows_core::BSTR) -> windows_core::Result<FH_DEVICE_VALIDATION_RESULT>;);
    impl_com_contract_result_method!(fn ScanTargetForConfigurations(&self, targeturl: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConfigurationDetails(&self, index: u32, username: *mut windows_core::BSTR, pcname: *mut windows_core::BSTR, backuptime: *mut windows::Win32::Foundation::FILETIME) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SelectConfiguration(&self, index: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PerformReassociation(&self, overwriteifexists: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IFhScopeIterator_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn MoveToNextItem(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetItem(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IFhTarget_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetStringProperty(&self, propertytype: FH_TARGET_PROPERTY_TYPE) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn GetNumericalProperty(&self, propertytype: FH_TARGET_PROPERTY_TYPE) -> windows_core::Result<u64>;);
}

impl IEnhancedStorageACT_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn Authorize(&self, hwndparent: u32, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unauthorize(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAuthorizationState(&self) -> windows_core::Result<ACT_AUTHORIZATION_STATE>;);
    impl_com_contract_result_method!(fn GetMatchingVolume(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetUniqueIdentity(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetSilos(&self, pppienhancedstoragesilos: *mut *mut Option<IEnhancedStorageSilo>, pcenhancedstoragesilos: *mut u32) -> windows_core::Result<()>;);
}

impl IEnhancedStorageACT2_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetDeviceName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn IsDeviceRemovable(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IEnhancedStorageACT3_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn UnauthorizeEx(&self, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsQueueFrozen(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetShellExtSupport(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IEnhancedStorageSilo_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetInfo(&self) -> windows_core::Result<SILO_INFO>;);
    impl_com_contract_result_method!(fn GetActions(&self, pppienhancedstoragesiloactions: *mut *mut Option<IEnhancedStorageSiloAction>, pcenhancedstoragesiloactions: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SendCommand(&self, command: u8, pbcommandbuffer: *const u8, cbcommandbuffer: u32, pbresponsebuffer: *mut u8, pcbresponsebuffer: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPortableDevice(&self) -> windows_core::Result<windows::Win32::Devices::PortableDevices::IPortableDevice>;);
    impl_com_contract_result_method!(fn GetDevicePath(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IEnhancedStorageSiloAction_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetDescription(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn Invoke(&self) -> windows_core::Result<()>;);
}

impl IEnumEnhancedStorageACT_Impl for DevicesStorageContractMock_Impl {
    impl_com_contract_result_method!(fn GetACTs(&self, pppienhancedstorageacts: *mut *mut Option<IEnhancedStorageACT>, pcenhancedstorageacts: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMatchingACT(&self, szvolume: &windows_core::PCWSTR) -> windows_core::Result<IEnhancedStorageACT>;);
}

#[test]
fn devices_storage_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(DevicesStorageContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAppxAppInstallerReader>();
            let _ = (interface.vtable().GetXmlDom)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBlockMapBlock>();
            let _ = (interface.vtable().GetHash)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCompressedSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBlockMapBlocksEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IAppxBlockMapFilesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBlockMapReader>();
            let _ = (interface.vtable().GetFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHashMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleFactory>();
            let _ = (interface.vtable().CreateBundleWriter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateBundleReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateBundleManifestReader)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleFactory2>();
            let _ = (interface.vtable().CreateBundleReader2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleManifestOptionalBundleInfo>();
            let _ = (interface.vtable().GetPackageId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPackageInfoItems)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleManifestOptionalBundleInfoEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleManifestPackageInfo>();
            let _ = (interface.vtable().GetPackageType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPackageId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetResources)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleManifestPackageInfo2>();
            let _ = (interface.vtable().GetIsPackageReference)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIsNonQualifiedResourcePackage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIsDefaultApplicablePackage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleManifestPackageInfo3>();
            let _ = (interface.vtable().GetTargetDeviceFamilies)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleManifestPackageInfo4>();
            let _ = (interface.vtable().GetIsStub)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleManifestPackageInfoEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleManifestReader>();
            let _ = (interface.vtable().GetPackageId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPackageInfoItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleManifestReader2>();
            let _ = (interface.vtable().GetOptionalBundles)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleReader>();
            let _ = (interface.vtable().GetFootprintFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBlockMap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetManifest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPayloadPackages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPayloadPackage)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleWriter>();
            let _ = (interface.vtable().AddPayloadPackage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAppxBundleWriter2>();
            let _ = (interface.vtable().AddExternalPackageReference)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleWriter3>();
            let _ = (interface.vtable().AddPackageReference)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxBundleWriter4>();
            let _ = (interface.vtable().AddPayloadPackage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPackageReference)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddExternalPackageReference)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxContentGroup>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFiles)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxContentGroupFilesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxContentGroupMapReader>();
            let _ = (interface.vtable().GetRequiredGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAutomaticGroups)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxContentGroupMapWriter>();
            let _ = (interface.vtable().AddAutomaticGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAutomaticFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAppxContentGroupsEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxDigestProvider>();
            let _ = (interface.vtable().GetDigest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxEncryptedBundleWriter>();
            let _ = (interface.vtable().AddPayloadPackageEncrypted)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAppxEncryptedBundleWriter2>();
            let _ = (interface.vtable().AddExternalPackageReference)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxEncryptedBundleWriter3>();
            let _ = (interface.vtable().AddPayloadPackageEncrypted)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddExternalPackageReference)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxEncryptedPackageWriter>();
            let _ = (interface.vtable().AddPayloadFileEncrypted)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAppxEncryptedPackageWriter2>();
            let _ = (interface.vtable().AddPayloadFilesEncrypted)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxEncryptionFactory>();
            let _ = (interface.vtable().EncryptPackage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DecryptPackage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateEncryptedPackageWriter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateEncryptedPackageReader)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EncryptBundle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DecryptBundle)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateEncryptedBundleWriter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateEncryptedBundleReader)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxEncryptionFactory2>();
            let _ = (interface.vtable().CreateEncryptedPackageWriter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxEncryptionFactory3>();
            let _ = (interface.vtable().EncryptPackage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateEncryptedPackageWriter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EncryptBundle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateEncryptedBundleWriter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxEncryptionFactory4>();
            let _ = (interface.vtable().EncryptPackage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxEncryptionFactory5>();
            let _ = (interface.vtable().CreateEncryptedPackageReader2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateEncryptedBundleReader2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxFactory>();
            let _ = (interface.vtable().CreatePackageWriter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreatePackageReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateManifestReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateBlockMapReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateValidatedBlockMapReader)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxFactory2>();
            let _ = (interface.vtable().CreateContentGroupMapReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSourceContentGroupMapReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateContentGroupMapWriter)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxFactory3>();
            let _ = (interface.vtable().CreatePackageReader2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateManifestReader2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateAppInstallerReader)(interface.as_raw(), Default::default(), Default::default(), Default::default());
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
            let interface = object.as_interface::<IAppxFilesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestApplication>();
            let _ = (interface.vtable().GetStringValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAppUserModelId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestApplicationsEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestCapabilitiesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestDeviceCapabilitiesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestDriverConstraint>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMinVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMinDate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestDriverConstraintsEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestDriverDependenciesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestDriverDependency>();
            let _ = (interface.vtable().GetDriverConstraints)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestHostRuntimeDependenciesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestHostRuntimeDependency>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPublisher)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMinVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestHostRuntimeDependency2>();
            let _ = (interface.vtable().GetPackageFamilyName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestMainPackageDependenciesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestMainPackageDependency>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPublisher)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPackageFamilyName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestOSPackageDependenciesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestOSPackageDependency>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestOptionalPackageInfo>();
            let _ = (interface.vtable().GetIsOptionalPackage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMainPackageName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestPackageDependenciesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestPackageDependency>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPublisher)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMinVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestPackageDependency2>();
            let _ = (interface.vtable().GetMaxMajorVersionTested)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestPackageDependency3>();
            let _ = (interface.vtable().GetIsOptional)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestPackageId>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetArchitecture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPublisher)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetResourceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ComparePublisher)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPackageFullName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPackageFamilyName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestPackageId2>();
            let _ = (interface.vtable().GetArchitecture2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestProperties>();
            let _ = (interface.vtable().GetBoolValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStringValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestQualifiedResource>();
            let _ = (interface.vtable().GetLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDXFeatureLevel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestQualifiedResourcesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestReader>();
            let _ = (interface.vtable().GetPackageId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPackageDependencies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetResources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrerequisite)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetApplications)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestReader2>();
            let _ = (interface.vtable().GetQualifiedResources)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestReader3>();
            let _ = (interface.vtable().GetCapabilitiesByCapabilityClass)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTargetDeviceFamilies)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestReader4>();
            let _ = (interface.vtable().GetOptionalPackageInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestReader5>();
            let _ = (interface.vtable().GetMainPackageDependencies)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestReader6>();
            let _ = (interface.vtable().GetIsNonQualifiedResourcePackage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestReader7>();
            let _ = (interface.vtable().GetDriverDependencies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOSPackageDependencies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHostRuntimeDependencies)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestResourcesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestTargetDeviceFamiliesEnumerator>();
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHasCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxManifestTargetDeviceFamily>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMinVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxVersionTested)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxPackageEditor>();
            let _ = (interface.vtable().SetWorkingDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateDeltaPackage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateDeltaPackageUsingBaselineBlockMap)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdatePackage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateEncryptedPackage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdatePackageManifest)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxPackageReader>();
            let _ = (interface.vtable().GetBlockMap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFootprintFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPayloadFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPayloadFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetManifest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxPackageWriter>();
            let _ = (interface.vtable().AddPayloadFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxPackageWriter2>();
            let _ = (interface.vtable().Close)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxPackageWriter3>();
            let _ = (interface.vtable().AddPayloadFiles)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxPackagingDiagnosticEventSink>();
            let _ = (interface.vtable().ReportContextChange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReportError)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxPackagingDiagnosticEventSinkManager>();
            let _ = (interface.vtable().SetSinkForProcess)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppxSourceContentGroupMapReader>();
            let _ = (interface.vtable().GetRequiredGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAutomaticGroups)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInput2A>();
            let _ = (interface.vtable().FindDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputA>();
            let _ = (interface.vtable().CreateDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumDevices)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunControlPanel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInput2W>();
            let _ = (interface.vtable().FindDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputW>();
            let _ = (interface.vtable().CreateDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumDevices)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunControlPanel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInput7A>();
            let _ = (interface.vtable().CreateDeviceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInput7W>();
            let _ = (interface.vtable().CreateDeviceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInput8A>();
            let _ = (interface.vtable().CreateDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumDevices)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunControlPanel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumDevicesBySemantics)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConfigureDevices)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInput8W>();
            let _ = (interface.vtable().CreateDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumDevices)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunControlPanel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumDevicesBySemantics)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConfigureDevices)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputDevice2A>();
            let _ = (interface.vtable().CreateEffect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumEffects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetForceFeedbackState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendForceFeedbackCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumCreatedEffectObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Escape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Poll)(interface.as_raw());
            let _ = (interface.vtable().SendDeviceData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputDeviceA>();
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Acquire)(interface.as_raw());
            let _ = (interface.vtable().Unacquire)(interface.as_raw());
            let _ = (interface.vtable().GetDeviceState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDataFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCooperativeLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunControlPanel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputDevice2W>();
            let _ = (interface.vtable().CreateEffect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumEffects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetForceFeedbackState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendForceFeedbackCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumCreatedEffectObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Escape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Poll)(interface.as_raw());
            let _ = (interface.vtable().SendDeviceData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputDeviceW>();
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Acquire)(interface.as_raw());
            let _ = (interface.vtable().Unacquire)(interface.as_raw());
            let _ = (interface.vtable().GetDeviceState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDataFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCooperativeLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunControlPanel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputDevice7A>();
            let _ = (interface.vtable().EnumEffectsInFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteEffectToFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputDevice7W>();
            let _ = (interface.vtable().EnumEffectsInFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteEffectToFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputDevice8A>();
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Acquire)(interface.as_raw());
            let _ = (interface.vtable().Unacquire)(interface.as_raw());
            let _ = (interface.vtable().GetDeviceState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDataFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCooperativeLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunControlPanel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateEffect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumEffects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetForceFeedbackState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendForceFeedbackCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumCreatedEffectObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Escape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Poll)(interface.as_raw());
            let _ = (interface.vtable().SendDeviceData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumEffectsInFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteEffectToFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BuildActionMap)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetActionMap)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetImageInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputDevice8W>();
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Acquire)(interface.as_raw());
            let _ = (interface.vtable().Unacquire)(interface.as_raw());
            let _ = (interface.vtable().GetDeviceState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDataFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCooperativeLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunControlPanel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateEffect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumEffects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetForceFeedbackState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendForceFeedbackCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumCreatedEffectObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Escape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Poll)(interface.as_raw());
            let _ = (interface.vtable().SendDeviceData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumEffectsInFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteEffectToFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BuildActionMap)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetActionMap)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetImageInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputEffect>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().GetEffectStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Download)(interface.as_raw());
            let _ = (interface.vtable().Unload)(interface.as_raw());
            let _ = (interface.vtable().Escape)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputEffectDriver>();
            let _ = (interface.vtable().DeviceID)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Escape)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGain)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendForceFeedbackCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetForceFeedbackState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DownloadEffect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DestroyEffect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartEffect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StopEffect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputJoyConfig>();
            let _ = (interface.vtable().Acquire)(interface.as_raw());
            let _ = (interface.vtable().Unacquire)(interface.as_raw());
            let _ = (interface.vtable().SetCooperativeLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendNotify)(interface.as_raw());
            let _ = (interface.vtable().EnumTypes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConfig)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetConfig)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteConfig)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserValues)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUserValues)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddNewHardware)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenTypeKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenConfigKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectInputJoyConfig8>();
            let _ = (interface.vtable().Acquire)(interface.as_raw());
            let _ = (interface.vtable().Unacquire)(interface.as_raw());
            let _ = (interface.vtable().SetCooperativeLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendNotify)(interface.as_raw());
            let _ = (interface.vtable().EnumTypes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConfig)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetConfig)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteConfig)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserValues)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUserValues)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddNewHardware)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenTypeKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenAppStatusKey)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IConnectionRequestCallback>();
            let _ = (interface.vtable().OnComplete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumPortableDeviceConnectors>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumPortableDeviceObjectIDs>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMediaRadioManager>();
            let _ = (interface.vtable().GetRadioInstances)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnSystemRadioStateChange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaRadioManagerNotifySink>();
            let _ = (interface.vtable().OnInstanceAdd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnInstanceRemove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnInstanceRadioChange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDevice>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Content)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Capabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPnPDeviceID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceCapabilities>();
            let _ = (interface.vtable().GetSupportedCommands)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCommandOptions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionalCategories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionalObjects)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSupportedContentTypes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSupportedFormats)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSupportedFormatProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFixedPropertyAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().GetSupportedEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventOptions)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceConnector>();
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPnPID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceContent>();
            let _ = (interface.vtable().EnumObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Transfer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateObjectWithPropertiesOnly)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateObjectWithPropertiesAndData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectIDsFromPersistentUniqueIDs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Copy)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceContent2>();
            let _ = (interface.vtable().UpdateObjectWithPropertiesAndData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceDataStream>();
            let _ = (interface.vtable().GetObjectID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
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
            let interface = object.as_interface::<IPortableDeviceDispatchFactory>();
            let _ = (interface.vtable().GetDeviceDispatch)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceEventCallback>();
            let _ = (interface.vtable().OnEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceKeyCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceManager>();
            let _ = (interface.vtable().GetDevices)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RefreshDeviceList)(interface.as_raw());
            let _ = (interface.vtable().GetDeviceFriendlyName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceManufacturer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPrivateDevices)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDevicePropVariantCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceProperties>();
            let _ = (interface.vtable().GetSupportedProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValues)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValues)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPortableDevicePropertiesBulk>();
            let _ = (interface.vtable().QueueGetValuesByObjectList)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueueGetValuesByObjectFormat)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueueSetValuesByObjectList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDevicePropertiesBulkCallback>();
            let _ = (interface.vtable().OnStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnProgress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnEnd)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceResources>();
            let _ = (interface.vtable().GetSupportedResources)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetResourceAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().CreateResource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceService>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Capabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Content)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Methods)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().GetServiceObjectID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPnPServiceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceServiceActivation>();
            let _ = (interface.vtable().OpenAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelOpenAsync)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPortableDeviceServiceCapabilities>();
            let _ = (interface.vtable().GetSupportedMethods)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedMethodsByFormat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMethodAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMethodParameterAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSupportedFormats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormatAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSupportedFormatProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFormatPropertyAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSupportedEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventParameterAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInheritedServices)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFormatRenderingProfiles)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSupportedCommands)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCommandOptions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPortableDeviceServiceManager>();
            let _ = (interface.vtable().GetDeviceServices)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceForService)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceServiceMethodCallback>();
            let _ = (interface.vtable().OnComplete)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceServiceMethods>();
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InvokeAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceServiceOpenCallback>();
            let _ = (interface.vtable().OnComplete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceUnitsStream>();
            let _ = (interface.vtable().SeekInUnits)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPortableDeviceValues>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStringValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStringValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUnsignedIntegerValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUnsignedIntegerValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSignedIntegerValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSignedIntegerValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUnsignedLargeIntegerValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUnsignedLargeIntegerValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSignedLargeIntegerValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSignedLargeIntegerValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFloatValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFloatValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetErrorValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetErrorValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKeyValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeyValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBoolValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBoolValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIUnknownValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIUnknownValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGuidValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGuidValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBufferValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBufferValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIPortableDeviceValuesValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIPortableDeviceValuesValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIPortableDevicePropVariantCollectionValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIPortableDevicePropVariantCollectionValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIPortableDeviceKeyCollectionValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIPortableDeviceKeyCollectionValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIPortableDeviceValuesCollectionValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIPortableDeviceValuesCollectionValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyValuesFromPropertyStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyValuesToPropertyStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPortableDeviceValuesCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPortableDeviceWebControl>();
            let _ = (interface.vtable().GetDeviceFromId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDeviceFromIdAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRadioInstance>();
            let _ = (interface.vtable().GetRadioManagerSignature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInstanceSignature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFriendlyName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRadioState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRadioState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsMultiComm)(interface.as_raw());
            let _ = (interface.vtable().IsAssociatingDevice)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRadioInstanceCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWpdSerializer>();
            let _ = (interface.vtable().GetIPortableDeviceValuesFromBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteIPortableDeviceValuesToBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBufferFromIPortableDeviceValues)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSerializedSize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDAddress>();
            let _ = (interface.vtable().Serialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Deserialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDAsyncCallback>();
            let _ = (interface.vtable().AsyncOperationComplete)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDAsyncResult>();
            let _ = (interface.vtable().SetCallback)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetWaitHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HasCompleted)(interface.as_raw());
            let _ = (interface.vtable().GetAsyncState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().GetEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEndpointProxy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDDeviceHost>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Terminate)(interface.as_raw());
            let _ = (interface.vtable().RegisterPortType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMetadata)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterService)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RetireService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDynamicService)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveDynamicService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServiceDiscoverable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SignalEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDDeviceHostNotify>();
            let _ = (interface.vtable().GetService)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDDeviceProxy>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginGetMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndGetMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHostMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThisModelMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThisDeviceMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAllMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceProxyById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetServiceProxyByType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEndpointProxy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDEndpointProxy>();
            let _ = (interface.vtable().SendOneWayRequest)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendTwoWayRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SendTwoWayRequestAsync)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AbortAsyncOperation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProcessFault)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetErrorInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFaultInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDEventingStatus>();
            let _ = (interface.vtable().SubscriptionRenewed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubscriptionRenewalFailed)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SubscriptionEnded)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDHttpAddress>();
            let _ = (interface.vtable().GetSecure)(interface.as_raw());
            let _ = (interface.vtable().SetSecure)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPath)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDTransportAddress>();
            let _ = (interface.vtable().GetPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransportAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransportAddressEx)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTransportAddress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDHttpAuthParameters>();
            let _ = (interface.vtable().GetClientAccessToken)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAuthType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDHttpMessageParameters>();
            let _ = (interface.vtable().SetInboundHttpHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInboundHttpHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutboundHttpHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutboundHttpHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWSDMessageParameters>();
            let _ = (interface.vtable().GetLocalAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRemoteAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRemoteAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLowerParameters)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDInboundAttachment>();
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWSDAttachment>();
        }
        {
            let interface = object.as_interface::<IWSDMetadataExchange>();
            let _ = (interface.vtable().GetMetadata)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDOutboundAttachment>();
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Abort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWSDSSLClientCertificate>();
            let _ = (interface.vtable().GetClientCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMappedAccessToken)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDScopeMatchingRule>();
            let _ = (interface.vtable().GetScopeRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MatchScopes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDServiceMessaging>();
            let _ = (interface.vtable().SendResponse)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FaultRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDServiceProxy>();
            let _ = (interface.vtable().BeginGetMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndGetMetadata)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetServiceMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubscribeToOperation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnsubscribeToOperation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventingStatusCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEndpointProxy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDServiceProxyEventing>();
            let _ = (interface.vtable().SubscribeToMultipleOperations)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginSubscribeToMultipleOperations)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndSubscribeToMultipleOperations)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnsubscribeToMultipleOperations)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginUnsubscribeToMultipleOperations)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndUnsubscribeToMultipleOperations)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RenewMultipleOperations)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginRenewMultipleOperations)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndRenewMultipleOperations)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatusForMultipleOperations)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginGetStatusForMultipleOperations)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndGetStatusForMultipleOperations)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDSignatureProperty>();
            let _ = (interface.vtable().IsMessageSigned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsMessageSignatureTrusted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeyInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSignature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSignedInfoHash)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDUdpAddress>();
            let _ = (interface.vtable().SetSockaddr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSockaddr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExclusive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExclusive)(interface.as_raw());
            let _ = (interface.vtable().SetMessageType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMessageType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTTL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTTL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAlias)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlias)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDUdpMessageParameters>();
            let _ = (interface.vtable().SetRetransmitParams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRetransmitParams)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDXMLContext>();
            let _ = (interface.vtable().AddNamespace)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddNameToNamespace)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetNamespaces)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDiscoveredService>();
            let _ = (interface.vtable().GetEndpointReference)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScopes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetXAddrs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMetadataVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtendedDiscoXML)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProbeResolveTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRemoteTransportAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocalTransportAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocalInterfaceGUID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInstanceId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDiscoveryProvider>();
            let _ = (interface.vtable().SetAddressFamily)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Attach)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Detach)(interface.as_raw());
            let _ = (interface.vtable().SearchById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SearchByAddress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SearchByType)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetXMLContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDiscoveryProviderNotify>();
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SearchFailed)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SearchComplete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDiscoveryPublisher>();
            let _ = (interface.vtable().SetAddressFamily)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterNotificationSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnRegisterNotificationSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Publish)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnPublish)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MatchProbe)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MatchResolve)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PublishEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MatchProbeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MatchResolveEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterScopeMatchingRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnRegisterScopeMatchingRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetXMLContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWSDiscoveryPublisherNotify>();
            let _ = (interface.vtable().ProbeHandler)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveHandler)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumOfflineFilesItems>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumOfflineFilesSettings>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesCache>();
            let _ = (interface.vtable().Synchronize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteItems)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteItemsForUser)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Pin)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unpin)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEncryptionStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Encrypt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindItemEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RenameItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDiskSpaceInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDiskSpaceLimits)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessAdminPinPolicy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSettingObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumSettingObjects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPathCacheable)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesCache2>();
            let _ = (interface.vtable().RenameItemEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesChangeInfo>();
            let _ = (interface.vtable().IsDirty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDeletedOffline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsCreatedOffline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsLocallyModifiedData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsLocallyModifiedAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsLocallyModifiedTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesConnectionInfo>();
            let _ = (interface.vtable().GetConnectState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetConnectState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TransitionOnline)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TransitionOffline)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesDirtyInfo>();
            let _ = (interface.vtable().LocalDirtyByteCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoteDirtyByteCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesErrorInfo>();
            let _ = (interface.vtable().GetRawData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesEvents>();
            let _ = (interface.vtable().CacheMoved)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CacheIsFull)(interface.as_raw());
            let _ = (interface.vtable().CacheIsCorrupted)(interface.as_raw());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EncryptionChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SyncBegin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SyncFileResult)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SyncConflictRecAdded)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SyncConflictRecUpdated)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SyncConflictRecRemoved)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SyncEnd)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NetTransportArrived)(interface.as_raw());
            let _ = (interface.vtable().NoNetTransports)(interface.as_raw());
            let _ = (interface.vtable().ItemDisconnected)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemReconnected)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemAvailableOffline)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemNotAvailableOffline)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemPinned)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemNotPinned)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemModified)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemAddedToCache)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemDeletedFromCache)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemRenamed)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DataLost)(interface.as_raw());
            let _ = (interface.vtable().Ping)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IOfflineFilesEvents2>();
            let _ = (interface.vtable().ItemReconnectBegin)(interface.as_raw());
            let _ = (interface.vtable().ItemReconnectEnd)(interface.as_raw());
            let _ = (interface.vtable().CacheEvictBegin)(interface.as_raw());
            let _ = (interface.vtable().CacheEvictEnd)(interface.as_raw());
            let _ = (interface.vtable().BackgroundSyncBegin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackgroundSyncEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PolicyChangeDetected)(interface.as_raw());
            let _ = (interface.vtable().PreferenceChangeDetected)(interface.as_raw());
            let _ = (interface.vtable().SettingsChangesApplied)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IOfflineFilesEvents3>();
            let _ = (interface.vtable().TransparentCacheItemNotify)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PrefetchFileBegin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrefetchFileEnd)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesEvents4>();
            let _ = (interface.vtable().PrefetchCloseHandleBegin)(interface.as_raw());
            let _ = (interface.vtable().PrefetchCloseHandleEnd)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesEventsFilter>();
            let _ = (interface.vtable().GetPathFilter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIncludedEvents)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExcludedEvents)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesFileItem>();
            let _ = (interface.vtable().IsSparse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEncrypted)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesItem>();
            let _ = (interface.vtable().GetItemType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParentItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsMarkedForDeletion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesFileSysInfo>();
            let _ = (interface.vtable().GetAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTimes)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFileSize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesGhostInfo>();
            let _ = (interface.vtable().IsGhosted)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesItemContainer>();
            let _ = (interface.vtable().EnumItems)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumItemsEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesItemFilter>();
            let _ = (interface.vtable().GetFilterFlags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTimeFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPatternFilter)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesPinInfo>();
            let _ = (interface.vtable().IsPinned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPinnedForUser)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsPinnedForUserByPolicy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsPinnedForComputer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsPinnedForFolderRedirection)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesPinInfo2>();
            let _ = (interface.vtable().IsPartlyPinned)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesProgress>();
            let _ = (interface.vtable().Begin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryAbort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().End)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesSetting>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValueType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreference)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreferenceScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPreference)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePreference)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPolicy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPolicyScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesShareInfo>();
            let _ = (interface.vtable().GetShareItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetShareCachingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsShareDfsJunction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesSimpleProgress>();
            let _ = (interface.vtable().ItemBegin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ItemResult)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesSuspend>();
            let _ = (interface.vtable().SuspendRoot)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesSuspendInfo>();
            let _ = (interface.vtable().IsSuspended)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesSyncConflictHandler>();
            let _ = (interface.vtable().ResolveConflict)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesSyncErrorInfo>();
            let _ = (interface.vtable().GetSyncOperation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemChangeFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InfoEnumerated)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InfoAvailable)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLocalInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRemoteInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginalInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesSyncErrorItemInfo>();
            let _ = (interface.vtable().GetFileAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileTimes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFileSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesSyncProgress>();
            let _ = (interface.vtable().SyncItemBegin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SyncItemResult)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOfflineFilesTransparentCacheInfo>();
            let _ = (interface.vtable().IsTransparentlyCached)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPhotoAcquire>();
            let _ = (interface.vtable().CreatePhotoSource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Acquire)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumResults)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPhotoAcquireDeviceSelectionDialog>();
            let _ = (interface.vtable().SetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubmitButtonText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DoModal)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPhotoAcquireItem>();
            let _ = (interface.vtable().GetItemName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThumbnail)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanDelete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().GetSubItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubItemAt)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPhotoAcquireOptionsDialog>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Destroy)(interface.as_raw());
            let _ = (interface.vtable().DoModal)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveData)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPhotoAcquirePlugin>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TransferComplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayConfigureDialog)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPhotoAcquireProgressCB>();
            let _ = (interface.vtable().Cancelled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartEnumeration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FoundItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndEnumeration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartTransfer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartItemTransfer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DirectoryCreated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateTransferPercent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndItemTransfer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndTransfer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartDelete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartItemDelete)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateDeletePercent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndItemDelete)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndDelete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeleteAfterAcquire)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ErrorAdvise)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUserInput)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPhotoAcquireSettings>();
            let _ = (interface.vtable().InitializeFromRegistry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputFilenameTemplate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSequencePaddingWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSequenceZeroPadding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGroupTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAcquisitionTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputFilenameTemplate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSequencePaddingWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSequenceZeroPadding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGroupTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAcquisitionTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPhotoAcquireSource>();
            let _ = (interface.vtable().GetFriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceIcons)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeItemList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPhotoAcquireSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BindToObject)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPhotoProgressActionCB>();
            let _ = (interface.vtable().DoAction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPhotoProgressDialog>();
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Destroy)(interface.as_raw());
            let _ = (interface.vtable().SetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowCheckbox)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCheckboxText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCheckboxCheck)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCheckboxTooltip)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsCheckboxChecked)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCaption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPercentComplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProgressText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActionLinkCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActionLinkText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowActionLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsCancelled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserInput)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUserInputString>();
            let _ = (interface.vtable().GetSubmitButtonText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrompt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStringId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStringType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTooltipText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefault)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMruCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMruEntryAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetImage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPAddressFamilyControl>();
            let _ = (interface.vtable().SetAddressFamily)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAddressFamily)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPAsyncResult>();
            let _ = (interface.vtable().AsyncOperationComplete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPDescriptionDocument>();
            let _ = (interface.vtable().ReadyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadAsync)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().RootDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceByUDN)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPDescriptionDocumentCallback>();
            let _ = (interface.vtable().LoadComplete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPDevice>();
            let _ = (interface.vtable().IsRootDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RootDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HasChildren)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Children)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UniqueDeviceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PresentationURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ManufacturerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ManufacturerURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModelName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModelNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModelURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UPC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SerialNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IconURL)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Services)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPDeviceControl>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetServiceObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPDeviceControlHttpHeaders>();
            let _ = (interface.vtable().GetAdditionalResponseHeaders)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPDeviceDocumentAccess>();
            let _ = (interface.vtable().GetDocumentURL)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPDeviceDocumentAccessEx>();
            let _ = (interface.vtable().GetDocument)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPDeviceFinder>();
            let _ = (interface.vtable().FindByType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateAsyncFind)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StartAsyncFind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelAsyncFind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindByUDN)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPDeviceFinderAddCallbackWithInterface>();
            let _ = (interface.vtable().DeviceAddedWithInterface)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPDeviceFinderCallback>();
            let _ = (interface.vtable().DeviceAdded)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeviceRemoved)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SearchComplete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPDeviceProvider>();
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUPnPDevices>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPEventSink>();
            let _ = (interface.vtable().OnStateChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnStateChangedSafe)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPEventSource>();
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPHttpHeaderControl>();
            let _ = (interface.vtable().AddRequestHeaders)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPRegistrar>();
            let _ = (interface.vtable().RegisterDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterRunningDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterDeviceProvider)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUniqueDeviceName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterDevice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterDeviceProvider)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPRemoteEndpointInfo>();
            let _ = (interface.vtable().GetDwordValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStringValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGuidValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPReregistrar>();
            let _ = (interface.vtable().ReregisterDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReregisterRunningDevice)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPService>();
            let _ = (interface.vtable().QueryStateVariable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InvokeAction)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ServiceTypeIdentifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastTransportStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPServiceAsync>();
            let _ = (interface.vtable().BeginInvokeAction)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndInvokeAction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginQueryStateVariable)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndQueryStateVariable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginSubscribeToEvents)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndSubscribeToEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginSCPDDownload)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndSCPDDownload)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelAsyncOperation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPServiceCallback>();
            let _ = (interface.vtable().StateVariableChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ServiceInstanceDied)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPServiceDocumentAccess>();
            let _ = (interface.vtable().GetDocumentURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocument)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPServiceEnumProperty>();
            let _ = (interface.vtable().SetServiceEnumProperty)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUPnPServices>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsAggregateControl>();
            let _ = (interface.vtable().KsAddAggregate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsRemoveAggregate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsAllocator>();
            let _ = (interface.vtable().KsGetAllocatorHandle)(interface.as_raw());
            let _ = (interface.vtable().KsGetAllocatorMode)(interface.as_raw());
            let _ = (interface.vtable().KsGetAllocatorStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsSetAllocatorMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsAllocatorEx>();
            let _ = (interface.vtable().KsGetProperties)(interface.as_raw());
            let _ = (interface.vtable().KsSetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsSetAllocatorHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsCreateAllocatorAndGetHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsClockPropertySet>();
            let _ = (interface.vtable().KsGetTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsSetTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsGetPhysicalTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsSetPhysicalTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsGetCorrelatedTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsSetCorrelatedTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsGetCorrelatedPhysicalTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsSetCorrelatedPhysicalTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsGetResolution)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsGetState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsControl>();
            let _ = (interface.vtable().KsProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KsMethod)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KsEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsDataTypeCompletion>();
            let _ = (interface.vtable().KsCompleteMediaType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsDataTypeHandler>();
            let _ = (interface.vtable().KsCompleteIoOperation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KsIsMediaTypeInRanges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsPrepareIoOperation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KsQueryExtendedSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsSetMediaType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsFormatSupport>();
            let _ = (interface.vtable().IsFormatSupported)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDevicePreferredFormat)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsInterfaceHandler>();
            let _ = (interface.vtable().KsSetPin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsProcessMediaSamples)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KsCompleteIo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsJackContainerId>();
            let _ = (interface.vtable().GetJackContainerId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsJackDescription>();
            let _ = (interface.vtable().GetJackCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetJackDescription)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsJackDescription2>();
            let _ = (interface.vtable().GetJackCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetJackDescription2)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsJackDescription3>();
            let _ = (interface.vtable().GetJackCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetJackDescription3)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsJackSinkInformation>();
            let _ = (interface.vtable().GetJackSinkInformation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsNodeControl>();
            let _ = (interface.vtable().SetNodeId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKsControl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsNotifyEvent>();
            let _ = (interface.vtable().KsNotifyEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsObject>();
            let _ = (interface.vtable().KsGetObjectHandle)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IKsPin>();
            let _ = (interface.vtable().KsQueryMediums)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsQueryInterfaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsCreateSinkPinHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().KsGetCurrentCommunication)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KsPropagateAcquire)(interface.as_raw());
            let _ = (interface.vtable().KsDeliver)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().KsMediaSamplesCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsPeekAllocator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsReceiveAllocator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsRenegotiateAllocator)(interface.as_raw());
            let _ = (interface.vtable().KsIncrementPendingIoCount)(interface.as_raw());
            let _ = (interface.vtable().KsDecrementPendingIoCount)(interface.as_raw());
            let _ = (interface.vtable().KsQualityNotify)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsPinEx>();
            let _ = (interface.vtable().KsNotifyError)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsPinFactory>();
            let _ = (interface.vtable().KsPinFactory)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsPinPipe>();
            let _ = (interface.vtable().KsGetPinFramingCache)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KsSetPinFramingCache)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KsGetConnectedPin)(interface.as_raw());
            let _ = (interface.vtable().KsGetPipe)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsSetPipe)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsGetPipeAllocatorFlag)(interface.as_raw());
            let _ = (interface.vtable().KsSetPipeAllocatorFlag)(interface.as_raw(), Default::default());
            let mut out_1 = core::mem::MaybeUninit::<windows_core::GUID>::uninit();
            let _ = (interface.vtable().KsGetPinBusCache)(interface.as_raw(), out_1.as_mut_ptr());
            let _ = (interface.vtable().KsSetPinBusCache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KsGetPinName)(interface.as_raw());
            let _ = (interface.vtable().KsGetFilterName)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IKsPropertySet>();
            let _ = (interface.vtable().Set)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QuerySupported)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsQualityForwarder>();
            let _ = (interface.vtable().KsFlushClient)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsTopology>();
            let _ = (interface.vtable().CreateNodeInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKsTopologyInfo>();
            let _ = (interface.vtable().NumCategories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Category)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NumConnections)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_ConnectionInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_NodeName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NumNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_NodeType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateNodeInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectMusic>();
            let _ = (interface.vtable().EnumPort)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateMusicBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreatePort)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumMasterClock)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMasterClock)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMasterClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDirectSound)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectMusic8>();
            let _ = (interface.vtable().SetExternalMasterClock)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectMusicBuffer>();
            let _ = (interface.vtable().Flush)(interface.as_raw());
            let _ = (interface.vtable().TotalTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PackStructured)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PackUnstructured)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetReadPtr)(interface.as_raw());
            let _ = (interface.vtable().GetNextEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRawBufferPtr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUsedBytes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxBytes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBufferFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUsedBytes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectMusicCollection>();
            let _ = (interface.vtable().GetInstrument)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumInstrument)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectMusicDownload>();
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectMusicInstrument>();
            let _ = (interface.vtable().GetPatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPatch)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectMusicPort>();
            let _ = (interface.vtable().PlayBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReadNotificationHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DownloadInstrument)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnloadInstrument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLatencyClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRunningStats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Compact)(interface.as_raw());
            let _ = (interface.vtable().GetCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceIoControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetNumChannelGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumChannelGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChannelPriority)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChannelPriority)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDirectSound)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFormat)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectMusicPortDownload>();
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AllocateBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDLId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAppend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Download)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unload)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectMusicSynth>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().SetNumChannelGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Download)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unload)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningStats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPortCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMasterClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLatencyClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSynthSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Render)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetChannelPriority)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChannelPriority)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFormat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAppend)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectMusicSynth8>();
            let _ = (interface.vtable().PlayVoice)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StopVoice)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVoiceState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AssignChannelToBuses)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectMusicSynthSink>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMasterClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLatencyClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SampleToRefTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RefTimeToSample)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDirectSound)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDesiredBufferSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectMusicThru>();
            let _ = (interface.vtable().ThruChannel)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFunctionDiscovery>();
            let _ = (interface.vtable().GetInstanceCollection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInstance)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateInstanceCollectionQuery)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateInstanceQuery)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFunctionDiscoveryNotification>();
            let _ = (interface.vtable().OnUpdate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnError)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFunctionDiscoveryProvider>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Query)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndQuery)(interface.as_raw());
            let _ = (interface.vtable().InstancePropertyStoreValidateAccess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InstancePropertyStoreOpen)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InstancePropertyStoreFlush)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InstanceQueryService)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InstanceReleased)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFunctionDiscoveryProviderFactory>();
            let _ = (interface.vtable().CreatePropertyStore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateFunctionInstanceCollection)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFunctionDiscoveryProviderQuery>();
            let _ = (interface.vtable().IsInstanceQuery)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsSubcategoryQuery)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetQueryConstraints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyConstraints)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFunctionDiscoveryServiceProvider>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFunctionInstance>();
            let _ = (interface.vtable().GetID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProviderInstanceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenPropertyStore)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCategory)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IServiceProvider>();
            let _ = (interface.vtable().QueryService)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFunctionInstanceCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteAll)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFunctionInstanceCollectionQuery>();
            let _ = (interface.vtable().AddQueryConstraint)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPropertyConstraint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFunctionInstanceQuery>();
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPNPXAssociation>();
            let _ = (interface.vtable().Associate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unassociate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPNPXDeviceAssociation>();
            let _ = (interface.vtable().Associate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unassociate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyStoreCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteAll)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IProviderProperties>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProviderPropertyConstraintCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IProviderPublishing>();
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProviderQueryConstraintCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ILocationPermissions>();
            let _ = (interface.vtable().GetGlobalLocationPermission)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CheckLocationCapability)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISensor>();
            let _ = (interface.vtable().GetID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSupportedDataFields)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SupportsDataField)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportsEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventInterest)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventInterest)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventSink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISensorCollection>();
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveByID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISensorDataReport>();
            let _ = (interface.vtable().GetTimestamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSensorValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSensorValues)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISensorEvents>();
            let _ = (interface.vtable().OnStateChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDataUpdated)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnLeave)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISensorManager>();
            let _ = (interface.vtable().GetSensorsByCategory)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSensorsByType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSensorByID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestPermissions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISensorManagerEvents>();
            let _ = (interface.vtable().OnSensorEnter)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICivicAddressReport>();
            let _ = (interface.vtable().GetAddressLine1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAddressLine2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStateProvince)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPostalCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountryRegion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDetailLevel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILocationReport>();
            let _ = (interface.vtable().GetSensorID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimestamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICivicAddressReportFactory>();
            let _ = (interface.vtable().CivicAddressReport)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILocationReportFactory>();
            let _ = (interface.vtable().ListenForReports)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopListeningForReports)(interface.as_raw());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReportInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DesiredAccuracy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDesiredAccuracy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestPermissions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDefaultLocation>();
            let _ = (interface.vtable().SetReport)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReport)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispCivicAddressReport>();
            let _ = (interface.vtable().AddressLine1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddressLine2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().City)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StateProvince)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostalCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CountryRegion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DetailLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Timestamp)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispLatLongReport>();
            let _ = (interface.vtable().Latitude)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Longitude)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ErrorRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Altitude)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AltitudeError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Timestamp)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILatLongReport>();
            let _ = (interface.vtable().GetLatitude)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLongitude)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetErrorRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAltitude)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAltitudeError)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILatLongReportFactory>();
            let _ = (interface.vtable().LatLongReport)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILocation>();
            let _ = (interface.vtable().RegisterForReport)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterForReport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReport)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReportStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReportInterval)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetReportInterval)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDesiredAccuracy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDesiredAccuracy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestPermissions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ILocationEvents>();
            let _ = (interface.vtable().OnLocationChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnStatusChanged)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ILocationPower>();
            let _ = (interface.vtable().Connect)(interface.as_raw());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDiskQuotaControl>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuotaState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuotaState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuotaLogFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuotaLogFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultQuotaThreshold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultQuotaThreshold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultQuotaThresholdText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultQuotaLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultQuotaLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultQuotaLimitText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddUserSid)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddUserName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindUserSid)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindUserName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateEnumUsers)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateUserBatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InvalidateSidNameCache)(interface.as_raw());
            let _ = (interface.vtable().GiveUserNameResolutionPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShutdownNameResolution)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IConnectionPointContainer>();
            let _ = (interface.vtable().EnumConnectionPoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindConnectionPoint)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiskQuotaEvents>();
            let _ = (interface.vtable().OnUserNameChanged)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiskQuotaUser>();
            let _ = (interface.vtable().GetID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSidLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetQuotaThreshold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuotaThresholdText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetQuotaLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuotaLimitText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetQuotaUsed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuotaUsedText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetQuotaInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuotaThreshold)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuotaLimit)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Invalidate)(interface.as_raw());
            let _ = (interface.vtable().GetAccountStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiskQuotaUserBatch>();
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAll)(interface.as_raw());
            let _ = (interface.vtable().FlushToDisk)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IEnumDiskQuotaUsers>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDedupBackupSupport>();
            let _ = (interface.vtable().RestoreFiles)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDedupChunkLibrary>();
            let _ = (interface.vtable().InitializeForPushBuffers)(interface.as_raw());
            let _ = (interface.vtable().Uninitialize)(interface.as_raw());
            let _ = (interface.vtable().SetParameter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartChunking)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDedupDataPort>();
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LookupChunks)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertChunks)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertChunksWithStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CommitStreams)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CommitStreamsWithStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreams)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamsResults)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChunks)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChunksResults)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRequestStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRequestResults)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDedupDataPortManager>();
            let _ = (interface.vtable().GetConfiguration)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVolumeStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVolumeDataPort)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDedupIterateChunksHash32>();
            let _ = (interface.vtable().PushBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Drain)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDedupReadFileCallback>();
            let _ = (interface.vtable().ReadBackupFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OrderContainersRestore)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreviewContainerRead)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFhConfigMgr>();
            let _ = (interface.vtable().LoadConfiguration)(interface.as_raw());
            let _ = (interface.vtable().CreateDefaultConfiguration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveConfiguration)(interface.as_raw());
            let _ = (interface.vtable().AddRemoveExcludeRule)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIncludeExcludeRules)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLocalPolicy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetLocalPolicy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBackupStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackupStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ValidateTarget)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProvisionAndSetNewTarget)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeDefaultTargetRecommendation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryProtectionStatus)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFhReassociation>();
            let _ = (interface.vtable().ValidateTarget)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ScanTargetForConfigurations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConfigurationDetails)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectConfiguration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PerformReassociation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFhScopeIterator>();
            let _ = (interface.vtable().MoveToNextItem)(interface.as_raw());
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFhTarget>();
            let _ = (interface.vtable().GetStringProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumericalProperty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnhancedStorageACT>();
            let _ = (interface.vtable().Authorize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unauthorize)(interface.as_raw());
            let _ = (interface.vtable().GetAuthorizationState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMatchingVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUniqueIdentity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSilos)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnhancedStorageACT2>();
            let _ = (interface.vtable().GetDeviceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDeviceRemovable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnhancedStorageACT3>();
            let _ = (interface.vtable().UnauthorizeEx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsQueueFrozen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetShellExtSupport)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnhancedStorageSilo>();
            let _ = (interface.vtable().GetInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPortableDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDevicePath)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnhancedStorageSiloAction>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IEnumEnhancedStorageACT>();
            let _ = (interface.vtable().GetACTs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMatchingACT)(interface.as_raw(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1552,
        "every cataloged Windows.Win32.Storage.Packaging.Appx,Windows.Win32.Devices.HumanInterfaceDevice,Windows.Win32.Devices.PortableDevices,Windows.Win32.Devices.WebServicesOnDevices,Windows.Win32.Storage.OfflineFiles,Windows.Win32.Media.PictureAcquisition,Windows.Win32.Devices.Enumeration.Pnp,Windows.Win32.Media.KernelStreaming,Windows.Win32.Media.Audio.DirectMusic,Windows.Win32.Devices.FunctionDiscovery,Windows.Win32.Devices.Sensors,Windows.Win32.Devices.Geolocation,Windows.Win32.Storage.FileSystem,Windows.Win32.Storage.DataDeduplication,Windows.Win32.Storage.FileHistory,Windows.Win32.Storage.EnhancedStorage COM method and required base vtable slot was dispatched"
    );
}
