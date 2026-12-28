#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Media::WindowsMediaFormat::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    INSNetSourceCreator,
    INSSBuffer,
    INSSBuffer2,
    INSSBuffer3,
    INSSBuffer4,
    IWMAddressAccess,
    IWMAddressAccess2,
    IWMAuthorizer,
    IWMBackupRestoreProps,
    IWMBandwidthSharing,
    IWMStreamList,
    IWMClientConnections,
    IWMClientConnections2,
    IWMCodecInfo,
    IWMCodecInfo2,
    IWMCodecInfo3,
    IWMCredentialCallback,
    IWMDRMEditor,
    IWMDRMMessageParser,
    IWMDRMReader,
    IWMDRMReader2,
    IWMDRMReader3,
    IWMDRMTranscryptionManager,
    IWMDRMTranscryptor,
    IWMDRMTranscryptor2,
    IWMDRMWriter,
    IWMDRMWriter2,
    IWMDRMWriter3,
    IWMDeviceRegistration,
    IWMGetSecureChannel,
    IWMHeaderInfo,
    IWMHeaderInfo2,
    IWMHeaderInfo3,
    IWMIStreamProps,
    IWMImageInfo,
    IWMIndexer,
    IWMIndexer2,
    IWMInputMediaProps,
    IWMMediaProps,
    IWMLanguageList,
    IWMLicenseBackup,
    IWMLicenseRestore,
    IWMLicenseRevocationAgent,
    IWMMetadataEditor,
    IWMMetadataEditor2,
    IWMMutualExclusion,
    IWMMutualExclusion2,
    IWMOutputMediaProps,
    IWMPacketSize,
    IWMPacketSize2,
    IWMPlayerHook,
    IWMPlayerTimestampHook,
    IWMProfile,
    IWMProfile2,
    IWMProfile3,
    IWMProfileManager,
    IWMProfileManager2,
    IWMProfileManagerLanguage,
    IWMPropertyVault,
    IWMProximityDetection,
    IWMReader,
    IWMReaderAccelerator,
    IWMReaderAdvanced,
    IWMReaderAdvanced2,
    IWMReaderAdvanced3,
    IWMReaderAdvanced4,
    IWMReaderAdvanced5,
    IWMReaderAdvanced6,
    IWMReaderAllocatorEx,
    IWMReaderCallback,
    IWMStatusCallback,
    IWMReaderCallbackAdvanced,
    IWMReaderNetworkConfig,
    IWMReaderNetworkConfig2,
    IWMReaderPlaylistBurn,
    IWMReaderStreamClock,
    IWMReaderTimecode,
    IWMReaderTypeNegotiation,
    IWMRegisterCallback,
    IWMRegisteredDevice,
    IWMSBufferAllocator,
    IWMSInternalAdminNetSource,
    IWMSInternalAdminNetSource2,
    IWMSInternalAdminNetSource3,
    IWMSecureChannel,
    IWMStreamConfig,
    IWMStreamConfig2,
    IWMStreamConfig3,
    IWMStreamPrioritization,
    IWMSyncReader,
    IWMSyncReader2,
    IWMVideoMediaProps,
    IWMWatermarkInfo,
    IWMWriter,
    IWMWriterAdvanced,
    IWMWriterAdvanced2,
    IWMWriterAdvanced3,
    IWMWriterFileSink,
    IWMWriterSink,
    IWMWriterFileSink2,
    IWMWriterFileSink3,
    IWMWriterNetworkSink,
    IWMWriterPostView,
    IWMWriterPostViewCallback,
    IWMWriterPreprocess,
    IWMWriterPushSink
)]
#[derive(Default)]
struct WindowsMediaFormatContractMock {
    invocations: AtomicUsize,
}

impl WindowsMediaFormatContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl INSNetSourceCreator_Impl for WindowsMediaFormatContractMock_Impl {
    fn Initialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateNetSource(
        &self,
        pszstreamname: &windows_core::PCWSTR,
        pmonitor: windows_core::Ref<'_, windows_core::IUnknown>,
        pdata: *const u8,
        pusercontext: windows_core::Ref<'_, windows_core::IUnknown>,
        pcallback: windows_core::Ref<'_, windows_core::IUnknown>,
        qwcontext: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNetSourceProperties(
        &self,
        pszstreamname: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetNetSourceSharedNamespace(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetNetSourceAdminInterface(
        &self,
        pszstreamname: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetNumProtocolsSupported(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProtocolName(
        &self,
        dwprotocolnum: u32,
        pwszprotocolname: windows_core::PWSTR,
        pcchprotocolname: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INSSBuffer_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetLength(&self, dwlength: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBuffer(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetBufferAndLength(
        &self,
        ppdwbuffer: *mut *mut u8,
        pdwlength: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INSSBuffer2_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetSampleProperties(&self, cbproperties: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn SetSampleProperties(
        &self,
        cbproperties: u32,
        pbproperties: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INSSBuffer3_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetProperty(
        &self,
        guidbufferproperty: &windows_core::GUID,
        pvbufferproperty: *const core::ffi::c_void,
        dwbufferpropertysize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(
        &self,
        guidbufferproperty: &windows_core::GUID,
        pvbufferproperty: *mut core::ffi::c_void,
        pdwbufferpropertysize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INSSBuffer4_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetPropertyCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPropertyByIndex(
        &self,
        dwbufferpropertyindex: u32,
        pguidbufferproperty: *mut windows_core::GUID,
        pvbufferproperty: *mut core::ffi::c_void,
        pdwbufferpropertysize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMAddressAccess_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetAccessEntryCount(&self, aetype: WM_AETYPE) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAccessEntry(
        &self,
        aetype: WM_AETYPE,
        dwentrynum: u32,
    ) -> windows_core::Result<WM_ADDRESS_ACCESSENTRY> {
        self.not_implemented()
    }
    fn AddAccessEntry(
        &self,
        aetype: WM_AETYPE,
        paddraccessentry: *const WM_ADDRESS_ACCESSENTRY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAccessEntry(&self, aetype: WM_AETYPE, dwentrynum: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMAddressAccess2_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetAccessEntryEx(
        &self,
        aetype: WM_AETYPE,
        dwentrynum: u32,
        pbstraddress: *mut windows_core::BSTR,
        pbstrmask: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAccessEntryEx(
        &self,
        aetype: WM_AETYPE,
        bstraddress: &windows_core::BSTR,
        bstrmask: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMAuthorizer_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetCertCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCert(&self, dwindex: u32) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetSharedData(
        &self,
        dwcertindex: u32,
        pbshareddata: *const u8,
        pbcert: *const u8,
    ) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
}

impl IWMBackupRestoreProps_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetPropCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetPropByIndex(
        &self,
        windex: u16,
        pwszname: windows_core::PWSTR,
        pcchnamelen: *mut u16,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pcblength: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropByName(
        &self,
        pszname: &windows_core::PCWSTR,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pcblength: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProp(
        &self,
        pszname: &windows_core::PCWSTR,
        r#type: WMT_ATTR_DATATYPE,
        pvalue: *const u8,
        cblength: u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProp(&self, pcwszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllProps(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMBandwidthSharing_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetType(&self, guidtype: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBandwidth(
        &self,
        pdwbitrate: *mut u32,
        pmsbufferwindow: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBandwidth(&self, dwbitrate: u32, msbufferwindow: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMStreamList_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetStreams(
        &self,
        pwstreamnumarray: *mut u16,
        pcstreams: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStream(&self, wstreamnum: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStream(&self, wstreamnum: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMClientConnections_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetClientCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetClientProperties(&self, dwclientnum: u32) -> windows_core::Result<WM_CLIENT_PROPERTIES> {
        self.not_implemented()
    }
}

impl IWMClientConnections2_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetClientInfo(
        &self,
        dwclientnum: u32,
        pwsznetworkaddress: windows_core::PWSTR,
        pcchnetworkaddress: *mut u32,
        pwszport: windows_core::PWSTR,
        pcchport: *mut u32,
        pwszdnsname: windows_core::PWSTR,
        pcchdnsname: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMCodecInfo_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetCodecInfoCount(&self, guidtype: *const windows_core::GUID) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCodecFormatCount(
        &self,
        guidtype: *const windows_core::GUID,
        dwcodecindex: u32,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCodecFormat(
        &self,
        guidtype: *const windows_core::GUID,
        dwcodecindex: u32,
        dwformatindex: u32,
    ) -> windows_core::Result<IWMStreamConfig> {
        self.not_implemented()
    }
}

impl IWMCodecInfo2_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetCodecName(
        &self,
        guidtype: *const windows_core::GUID,
        dwcodecindex: u32,
        wszname: windows_core::PWSTR,
        pcchname: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodecFormatDesc(
        &self,
        guidtype: *const windows_core::GUID,
        dwcodecindex: u32,
        dwformatindex: u32,
        ppistreamconfig: windows_core::OutRef<'_, IWMStreamConfig>,
        wszdesc: windows_core::PWSTR,
        pcchdesc: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMCodecInfo3_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetCodecFormatProp(
        &self,
        guidtype: *const windows_core::GUID,
        dwcodecindex: u32,
        dwformatindex: u32,
        pszname: &windows_core::PCWSTR,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pdwsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodecProp(
        &self,
        guidtype: *const windows_core::GUID,
        dwcodecindex: u32,
        pszname: &windows_core::PCWSTR,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pdwsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCodecEnumerationSetting(
        &self,
        guidtype: *const windows_core::GUID,
        dwcodecindex: u32,
        pszname: &windows_core::PCWSTR,
        r#type: WMT_ATTR_DATATYPE,
        pvalue: *const u8,
        dwsize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodecEnumerationSetting(
        &self,
        guidtype: *const windows_core::GUID,
        dwcodecindex: u32,
        pszname: &windows_core::PCWSTR,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pdwsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMCredentialCallback_Impl for WindowsMediaFormatContractMock_Impl {
    fn AcquireCredentials(
        &self,
        pwszrealm: &windows_core::PCWSTR,
        pwszsite: &windows_core::PCWSTR,
        pwszuser: windows_core::PWSTR,
        cchuser: u32,
        pwszpassword: windows_core::PWSTR,
        cchpassword: u32,
        hrstatus: windows_core::HRESULT,
        pdwflags: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDRMEditor_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetDRMProperty(
        &self,
        pwstrname: &windows_core::PCWSTR,
        pdwtype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pcblength: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDRMMessageParser_Impl for WindowsMediaFormatContractMock_Impl {
    fn ParseRegistrationReqMsg(
        &self,
        pbregistrationreqmsg: *const u8,
        cbregistrationreqmsg: u32,
        ppdevicecert: windows_core::OutRef<'_, INSSBuffer>,
        pdeviceserialnumber: *mut DRM_VAL16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParseLicenseRequestMsg(
        &self,
        pblicenserequestmsg: *const u8,
        cblicenserequestmsg: u32,
        ppdevicecert: windows_core::OutRef<'_, INSSBuffer>,
        pdeviceserialnumber: *mut DRM_VAL16,
        pbstraction: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDRMReader_Impl for WindowsMediaFormatContractMock_Impl {
    fn AcquireLicense(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelLicenseAcquisition(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Individualize(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelIndividualization(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MonitorLicenseAcquisition(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelMonitorLicenseAcquisition(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDRMProperty(
        &self,
        pwstrname: &windows_core::PCWSTR,
        dwtype: WMT_ATTR_DATATYPE,
        pvalue: *const u8,
        cblength: u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDRMProperty(
        &self,
        pwstrname: &windows_core::PCWSTR,
        pdwtype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pcblength: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDRMReader2_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetEvaluateOutputLevelLicenses(
        &self,
        fevaluate: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPlayOutputLevels(
        &self,
        pplayopl: *mut DRM_PLAY_OPL,
        pcblength: *mut u32,
        pdwminappcompliancelevel: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCopyOutputLevels(
        &self,
        pcopyopl: *mut DRM_COPY_OPL,
        pcblength: *mut u32,
        pdwminappcompliancelevel: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TryNextLicense(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDRMReader3_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetInclusionList(
        &self,
        ppguids: *mut *mut windows_core::GUID,
        pcguids: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDRMTranscryptionManager_Impl for WindowsMediaFormatContractMock_Impl {
    fn CreateTranscryptor(&self) -> windows_core::Result<IWMDRMTranscryptor> {
        self.not_implemented()
    }
}

impl IWMDRMTranscryptor_Impl for WindowsMediaFormatContractMock_Impl {
    fn Initialize(
        &self,
        bstrfilename: &windows_core::BSTR,
        pblicenserequestmsg: *mut u8,
        cblicenserequestmsg: u32,
        pplicenseresponsemsg: windows_core::OutRef<'_, INSSBuffer>,
        pcallback: windows_core::Ref<'_, IWMStatusCallback>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Seek(&self, hnstime: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Read(&self, pbdata: *const u8, pcbdata: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDRMTranscryptor2_Impl for WindowsMediaFormatContractMock_Impl {
    fn SeekEx(
        &self,
        cnsstarttime: u64,
        cnsduration: u64,
        flrate: f32,
        fincludefileheader: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ZeroAdjustTimestamps(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSeekStartTime(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetDuration(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IWMDRMWriter_Impl for WindowsMediaFormatContractMock_Impl {
    fn GenerateKeySeed(
        &self,
        pwszkeyseed: windows_core::PWSTR,
        pcwchlength: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateKeyID(
        &self,
        pwszkeyid: windows_core::PWSTR,
        pcwchlength: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateSigningKeyPair(
        &self,
        pwszprivkey: windows_core::PWSTR,
        pcwchprivkeylength: *mut u32,
        pwszpubkey: windows_core::PWSTR,
        pcwchpubkeylength: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDRMAttribute(
        &self,
        wstreamnum: u16,
        pszname: &windows_core::PCWSTR,
        r#type: WMT_ATTR_DATATYPE,
        pvalue: *const u8,
        cblength: u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDRMWriter2_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetWMDRMNetEncryption(
        &self,
        fsamplesencrypted: windows_core::BOOL,
        pbkeyid: *const u8,
        cbkeyid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDRMWriter3_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetProtectStreamSamples(
        &self,
        pimportinitstruct: *const WMDRM_IMPORT_INIT_STRUCT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDeviceRegistration_Impl for WindowsMediaFormatContractMock_Impl {
    fn RegisterDevice(
        &self,
        dwregistertype: u32,
        pbcertificate: *const u8,
        cbcertificate: u32,
        serialnumber: &DRM_VAL16,
    ) -> windows_core::Result<IWMRegisteredDevice> {
        self.not_implemented()
    }
    fn UnregisterDevice(
        &self,
        dwregistertype: u32,
        pbcertificate: *const u8,
        cbcertificate: u32,
        serialnumber: &DRM_VAL16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRegistrationStats(&self, dwregistertype: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFirstRegisteredDevice(
        &self,
        dwregistertype: u32,
    ) -> windows_core::Result<IWMRegisteredDevice> {
        self.not_implemented()
    }
    fn GetNextRegisteredDevice(&self) -> windows_core::Result<IWMRegisteredDevice> {
        self.not_implemented()
    }
    fn GetRegisteredDeviceByID(
        &self,
        dwregistertype: u32,
        pbcertificate: *const u8,
        cbcertificate: u32,
        serialnumber: &DRM_VAL16,
    ) -> windows_core::Result<IWMRegisteredDevice> {
        self.not_implemented()
    }
}

impl IWMGetSecureChannel_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetPeerSecureChannelInterface(&self) -> windows_core::Result<IWMSecureChannel> {
        self.not_implemented()
    }
}

impl IWMHeaderInfo_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetAttributeCount(&self, wstreamnum: u16) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetAttributeByIndex(
        &self,
        windex: u16,
        pwstreamnum: *mut u16,
        pwszname: windows_core::PWSTR,
        pcchnamelen: *mut u16,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pcblength: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttributeByName(
        &self,
        pwstreamnum: *mut u16,
        pszname: &windows_core::PCWSTR,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pcblength: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAttribute(
        &self,
        wstreamnum: u16,
        pszname: &windows_core::PCWSTR,
        r#type: WMT_ATTR_DATATYPE,
        pvalue: *const u8,
        cblength: u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMarkerCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetMarker(
        &self,
        windex: u16,
        pwszmarkername: windows_core::PWSTR,
        pcchmarkernamelen: *mut u16,
        pcnsmarkertime: *mut u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddMarker(
        &self,
        pwszmarkername: &windows_core::PCWSTR,
        cnsmarkertime: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveMarker(&self, windex: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScriptCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetScript(
        &self,
        windex: u16,
        pwsztype: windows_core::PWSTR,
        pcchtypelen: *mut u16,
        pwszcommand: windows_core::PWSTR,
        pcchcommandlen: *mut u16,
        pcnsscripttime: *mut u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddScript(
        &self,
        pwsztype: &windows_core::PCWSTR,
        pwszcommand: &windows_core::PCWSTR,
        cnsscripttime: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveScript(&self, windex: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMHeaderInfo2_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetCodecInfoCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCodecInfo(
        &self,
        windex: u32,
        pcchname: *mut u16,
        pwszname: windows_core::PWSTR,
        pcchdescription: *mut u16,
        pwszdescription: windows_core::PWSTR,
        pcodectype: *mut WMT_CODEC_INFO_TYPE,
        pcbcodecinfo: *mut u16,
        pbcodecinfo: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMHeaderInfo3_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetAttributeCountEx(&self, wstreamnum: u16) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetAttributeIndices(
        &self,
        wstreamnum: u16,
        pwszname: &windows_core::PCWSTR,
        pwlangindex: *const u16,
        pwindices: *mut u16,
        pwcount: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttributeByIndexEx(
        &self,
        wstreamnum: u16,
        windex: u16,
        pwszname: windows_core::PWSTR,
        pwnamelen: *mut u16,
        ptype: *mut WMT_ATTR_DATATYPE,
        pwlangindex: *mut u16,
        pvalue: *mut u8,
        pdwdatalength: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModifyAttribute(
        &self,
        wstreamnum: u16,
        windex: u16,
        r#type: WMT_ATTR_DATATYPE,
        wlangindex: u16,
        pvalue: *const u8,
        dwlength: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAttribute(
        &self,
        wstreamnum: u16,
        pszname: &windows_core::PCWSTR,
        pwindex: *mut u16,
        r#type: WMT_ATTR_DATATYPE,
        wlangindex: u16,
        pvalue: *const u8,
        dwlength: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAttribute(&self, wstreamnum: u16, windex: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddCodecInfo(
        &self,
        pwszname: &windows_core::PCWSTR,
        pwszdescription: &windows_core::PCWSTR,
        codectype: WMT_CODEC_INFO_TYPE,
        cbcodecinfo: u16,
        pbcodecinfo: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMIStreamProps_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetProperty(
        &self,
        pszname: &windows_core::PCWSTR,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pdwsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMImageInfo_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetImageCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetImage(
        &self,
        windex: u32,
        pcchmimetype: *mut u16,
        pwszmimetype: windows_core::PWSTR,
        pcchdescription: *mut u16,
        pwszdescription: windows_core::PWSTR,
        pimagetype: *mut u16,
        pcbimagedata: *mut u32,
        pbimagedata: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMIndexer_Impl for WindowsMediaFormatContractMock_Impl {
    fn StartIndexing(
        &self,
        pwszurl: &windows_core::PCWSTR,
        pcallback: windows_core::Ref<'_, IWMStatusCallback>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMIndexer2_Impl for WindowsMediaFormatContractMock_Impl {
    fn Configure(
        &self,
        wstreamnum: u16,
        nindexertype: WMT_INDEXER_TYPE,
        pvinterval: *const core::ffi::c_void,
        pvindextype: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMInputMediaProps_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetConnectionName(
        &self,
        pwszname: windows_core::PWSTR,
        pcchname: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGroupName(
        &self,
        pwszname: windows_core::PWSTR,
        pcchname: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMMediaProps_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetMediaType(
        &self,
        ptype: *mut WM_MEDIA_TYPE,
        pcbtype: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMediaType(&self, ptype: *const WM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMLanguageList_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetLanguageCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetLanguageDetails(
        &self,
        windex: u16,
        pwszlanguagestring: windows_core::PWSTR,
        pcchlanguagestringlength: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddLanguageByRFC1766String(
        &self,
        pwszlanguagestring: &windows_core::PCWSTR,
    ) -> windows_core::Result<u16> {
        self.not_implemented()
    }
}

impl IWMLicenseBackup_Impl for WindowsMediaFormatContractMock_Impl {
    fn BackupLicenses(
        &self,
        dwflags: u32,
        pcallback: windows_core::Ref<'_, IWMStatusCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelLicenseBackup(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMLicenseRestore_Impl for WindowsMediaFormatContractMock_Impl {
    fn RestoreLicenses(
        &self,
        dwflags: u32,
        pcallback: windows_core::Ref<'_, IWMStatusCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelLicenseRestore(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMLicenseRevocationAgent_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetLRBChallenge(
        &self,
        pmachineid: *const u8,
        dwmachineidlength: u32,
        pchallenge: *const u8,
        dwchallengelength: u32,
        pchallengeoutput: *mut u8,
        pdwchallengeoutputlength: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessLRB(
        &self,
        psignedlrb: *const u8,
        dwsignedlrblength: u32,
        psignedack: *mut u8,
        pdwsignedacklength: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMMetadataEditor_Impl for WindowsMediaFormatContractMock_Impl {
    fn Open(&self, pwszfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMMetadataEditor2_Impl for WindowsMediaFormatContractMock_Impl {
    fn OpenEx(
        &self,
        pwszfilename: &windows_core::PCWSTR,
        dwdesiredaccess: u32,
        dwsharemode: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMMutualExclusion_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetType(&self, guidtype: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMMutualExclusion2_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetName(
        &self,
        pwszname: windows_core::PWSTR,
        pcchname: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetName(&self, pwszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecordCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn AddRecord(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveRecord(&self, wrecordnumber: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecordName(
        &self,
        wrecordnumber: u16,
        pwszrecordname: windows_core::PWSTR,
        pcchrecordname: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRecordName(
        &self,
        wrecordnumber: u16,
        pwszrecordname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamsForRecord(
        &self,
        wrecordnumber: u16,
        pwstreamnumarray: *mut u16,
        pcstreams: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStreamForRecord(
        &self,
        wrecordnumber: u16,
        wstreamnumber: u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStreamForRecord(
        &self,
        wrecordnumber: u16,
        wstreamnumber: u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMOutputMediaProps_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetStreamGroupName(
        &self,
        pwszname: windows_core::PWSTR,
        pcchname: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConnectionName(
        &self,
        pwszname: windows_core::PWSTR,
        pcchname: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPacketSize_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetMaxPacketSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMaxPacketSize(&self, dwmaxpacketsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPacketSize2_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetMinPacketSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMinPacketSize(&self, dwminpacketsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPlayerHook_Impl for WindowsMediaFormatContractMock_Impl {
    fn PreDecode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPlayerTimestampHook_Impl for WindowsMediaFormatContractMock_Impl {
    fn MapTimestamp(&self, rtin: i64) -> windows_core::Result<i64> {
        self.not_implemented()
    }
}

impl IWMProfile_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetVersion(&self) -> windows_core::Result<WMT_VERSION> {
        self.not_implemented()
    }
    fn GetName(
        &self,
        pwszname: windows_core::PWSTR,
        pcchname: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetName(&self, pwszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescription(
        &self,
        pwszdescription: windows_core::PWSTR,
        pcchdescription: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDescription(&self, pwszdescription: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStream(&self, dwstreamindex: u32) -> windows_core::Result<IWMStreamConfig> {
        self.not_implemented()
    }
    fn GetStreamByNumber(&self, wstreamnum: u16) -> windows_core::Result<IWMStreamConfig> {
        self.not_implemented()
    }
    fn RemoveStream(
        &self,
        pconfig: windows_core::Ref<'_, IWMStreamConfig>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStreamByNumber(&self, wstreamnum: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStream(
        &self,
        pconfig: windows_core::Ref<'_, IWMStreamConfig>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReconfigStream(
        &self,
        pconfig: windows_core::Ref<'_, IWMStreamConfig>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateNewStream(
        &self,
        guidstreamtype: *const windows_core::GUID,
    ) -> windows_core::Result<IWMStreamConfig> {
        self.not_implemented()
    }
    fn GetMutualExclusionCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMutualExclusion(&self, dwmeindex: u32) -> windows_core::Result<IWMMutualExclusion> {
        self.not_implemented()
    }
    fn RemoveMutualExclusion(
        &self,
        pme: windows_core::Ref<'_, IWMMutualExclusion>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddMutualExclusion(
        &self,
        pme: windows_core::Ref<'_, IWMMutualExclusion>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateNewMutualExclusion(&self) -> windows_core::Result<IWMMutualExclusion> {
        self.not_implemented()
    }
}

impl IWMProfile2_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetProfileID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IWMProfile3_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetStorageFormat(&self) -> windows_core::Result<WMT_STORAGE_FORMAT> {
        self.not_implemented()
    }
    fn SetStorageFormat(&self, nstorageformat: WMT_STORAGE_FORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBandwidthSharingCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBandwidthSharing(&self, dwbsindex: u32) -> windows_core::Result<IWMBandwidthSharing> {
        self.not_implemented()
    }
    fn RemoveBandwidthSharing(
        &self,
        pbs: windows_core::Ref<'_, IWMBandwidthSharing>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddBandwidthSharing(
        &self,
        pbs: windows_core::Ref<'_, IWMBandwidthSharing>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateNewBandwidthSharing(&self) -> windows_core::Result<IWMBandwidthSharing> {
        self.not_implemented()
    }
    fn GetStreamPrioritization(&self) -> windows_core::Result<IWMStreamPrioritization> {
        self.not_implemented()
    }
    fn SetStreamPrioritization(
        &self,
        psp: windows_core::Ref<'_, IWMStreamPrioritization>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStreamPrioritization(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateNewStreamPrioritization(&self) -> windows_core::Result<IWMStreamPrioritization> {
        self.not_implemented()
    }
    fn GetExpectedPacketCount(&self, msduration: u64) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IWMProfileManager_Impl for WindowsMediaFormatContractMock_Impl {
    fn CreateEmptyProfile(&self, dwversion: WMT_VERSION) -> windows_core::Result<IWMProfile> {
        self.not_implemented()
    }
    fn LoadProfileByID(
        &self,
        guidprofile: *const windows_core::GUID,
    ) -> windows_core::Result<IWMProfile> {
        self.not_implemented()
    }
    fn LoadProfileByData(
        &self,
        pwszprofile: &windows_core::PCWSTR,
    ) -> windows_core::Result<IWMProfile> {
        self.not_implemented()
    }
    fn SaveProfile(
        &self,
        piwmprofile: windows_core::Ref<'_, IWMProfile>,
        pwszprofile: &windows_core::PCWSTR,
        pdwlength: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemProfileCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn LoadSystemProfile(&self, dwprofileindex: u32) -> windows_core::Result<IWMProfile> {
        self.not_implemented()
    }
}

impl IWMProfileManager2_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetSystemProfileVersion(&self, pdwversion: *mut WMT_VERSION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSystemProfileVersion(&self, dwversion: WMT_VERSION) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMProfileManagerLanguage_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetUserLanguageID(&self, wlangid: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUserLanguageID(&self, wlangid: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMPropertyVault_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetPropertyCount(&self, pdwcount: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyByName(
        &self,
        pszname: &windows_core::PCWSTR,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pdwsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperty(
        &self,
        pszname: &windows_core::PCWSTR,
        ptype: WMT_ATTR_DATATYPE,
        pvalue: *const u8,
        dwsize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyByIndex(
        &self,
        dwindex: u32,
        pszname: windows_core::PWSTR,
        pdwnamelen: *mut u32,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pdwsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyPropertiesFrom(
        &self,
        piwmpropertyvault: windows_core::Ref<'_, IWMPropertyVault>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMProximityDetection_Impl for WindowsMediaFormatContractMock_Impl {
    fn StartDetection(
        &self,
        pbregistrationmsg: *const u8,
        cbregistrationmsg: u32,
        pblocaladdress: *const u8,
        cblocaladdress: u32,
        dwextraportsallowed: u32,
        ppregistrationresponsemsg: windows_core::OutRef<'_, INSSBuffer>,
        pcallback: windows_core::Ref<'_, IWMStatusCallback>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReader_Impl for WindowsMediaFormatContractMock_Impl {
    fn Open(
        &self,
        pwszurl: &windows_core::PCWSTR,
        pcallback: windows_core::Ref<'_, IWMReaderCallback>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputProps(&self, dwoutputnum: u32) -> windows_core::Result<IWMOutputMediaProps> {
        self.not_implemented()
    }
    fn SetOutputProps(
        &self,
        dwoutputnum: u32,
        poutput: windows_core::Ref<'_, IWMOutputMediaProps>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputFormatCount(&self, dwoutputnumber: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputFormat(
        &self,
        dwoutputnumber: u32,
        dwformatnumber: u32,
    ) -> windows_core::Result<IWMOutputMediaProps> {
        self.not_implemented()
    }
    fn Start(
        &self,
        cnsstart: u64,
        cnsduration: u64,
        frate: f32,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderAccelerator_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetCodecInterface(
        &self,
        dwoutputnum: u32,
        riid: *const windows_core::GUID,
        ppvcodecinterface: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Notify(&self, dwoutputnum: u32, psubtype: *const WM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderAdvanced_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetUserProvidedClock(&self, fuserclock: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUserProvidedClock(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn DeliverTime(&self, cnstime: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetManualStreamSelection(&self, fselection: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetManualStreamSelection(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetStreamsSelected(
        &self,
        cstreamcount: u16,
        pwstreamnumbers: *const u16,
        pselections: *const WMT_STREAM_SELECTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamSelected(&self, wstreamnum: u16) -> windows_core::Result<WMT_STREAM_SELECTION> {
        self.not_implemented()
    }
    fn SetReceiveSelectionCallbacks(
        &self,
        fgetcallbacks: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReceiveSelectionCallbacks(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetReceiveStreamSamples(
        &self,
        wstreamnum: u16,
        freceivestreamsamples: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReceiveStreamSamples(&self, wstreamnum: u16) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetAllocateForOutput(
        &self,
        dwoutputnum: u32,
        fallocate: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllocateForOutput(&self, dwoutputnum: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetAllocateForStream(
        &self,
        wstreamnum: u16,
        fallocate: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllocateForStream(&self, dwsreamnum: u16) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetStatistics(&self, pstatistics: *mut WM_READER_STATISTICS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClientInfo(&self, pclientinfo: *const WM_READER_CLIENTINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxOutputSampleSize(&self, dwoutput: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMaxStreamSampleSize(&self, wstream: u16) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn NotifyLateDelivery(&self, cnslateness: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderAdvanced2_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetPlayMode(&self, mode: WMT_PLAY_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPlayMode(&self) -> windows_core::Result<WMT_PLAY_MODE> {
        self.not_implemented()
    }
    fn GetBufferProgress(
        &self,
        pdwpercent: *mut u32,
        pcnsbuffering: *mut u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDownloadProgress(
        &self,
        pdwpercent: *mut u32,
        pqwbytesdownloaded: *mut u64,
        pcnsdownload: *mut u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSaveAsProgress(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SaveFileAs(&self, pwszfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProtocolName(
        &self,
        pwszprotocol: windows_core::PWSTR,
        pcchprotocol: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartAtMarker(
        &self,
        wmarkerindex: u16,
        cnsduration: u64,
        frate: f32,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputSetting(
        &self,
        dwoutputnum: u32,
        pszname: &windows_core::PCWSTR,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pcblength: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputSetting(
        &self,
        dwoutputnum: u32,
        pszname: &windows_core::PCWSTR,
        r#type: WMT_ATTR_DATATYPE,
        pvalue: *const u8,
        cblength: u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Preroll(&self, cnsstart: u64, cnsduration: u64, frate: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLogClientID(&self, flogclientid: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogClientID(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn StopBuffering(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenStream(
        &self,
        pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        pcallback: windows_core::Ref<'_, IWMReaderCallback>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderAdvanced3_Impl for WindowsMediaFormatContractMock_Impl {
    fn StopNetStreaming(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartAtPosition(
        &self,
        wstreamnum: u16,
        pvoffsetstart: *const core::ffi::c_void,
        pvduration: *const core::ffi::c_void,
        dwoffsetformat: WMT_OFFSET_FORMAT,
        frate: f32,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderAdvanced4_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetLanguageCount(&self, dwoutputnum: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetLanguage(
        &self,
        dwoutputnum: u32,
        wlanguage: u16,
        pwszlanguagestring: windows_core::PWSTR,
        pcchlanguagestringlength: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxSpeedFactor(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn IsUsingFastCache(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn AddLogParam(
        &self,
        wsznamespace: &windows_core::PCWSTR,
        wszname: &windows_core::PCWSTR,
        wszvalue: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendLogParams(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanSaveFileAs(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CancelSaveFileAs(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetURL(&self, pwszurl: windows_core::PWSTR, pcchurl: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderAdvanced5_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetPlayerHook(
        &self,
        dwoutputnum: u32,
        phook: windows_core::Ref<'_, IWMPlayerHook>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderAdvanced6_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetProtectStreamSamples(
        &self,
        pbcertificate: *const u8,
        cbcertificate: u32,
        dwcertificatetype: u32,
        dwflags: u32,
        pbinitializationvector: *mut u8,
        pcbinitializationvector: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderAllocatorEx_Impl for WindowsMediaFormatContractMock_Impl {
    fn AllocateForStreamEx(
        &self,
        wstreamnum: u16,
        cbbuffer: u32,
        ppbuffer: windows_core::OutRef<'_, INSSBuffer>,
        dwflags: u32,
        cnssampletime: u64,
        cnssampleduration: u64,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllocateForOutputEx(
        &self,
        dwoutputnum: u32,
        cbbuffer: u32,
        ppbuffer: windows_core::OutRef<'_, INSSBuffer>,
        dwflags: u32,
        cnssampletime: u64,
        cnssampleduration: u64,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderCallback_Impl for WindowsMediaFormatContractMock_Impl {
    fn OnSample(
        &self,
        dwoutputnum: u32,
        cnssampletime: u64,
        cnssampleduration: u64,
        dwflags: u32,
        psample: windows_core::Ref<'_, INSSBuffer>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMStatusCallback_Impl for WindowsMediaFormatContractMock_Impl {
    fn OnStatus(
        &self,
        status: WMT_STATUS,
        hr: windows_core::HRESULT,
        dwtype: WMT_ATTR_DATATYPE,
        pvalue: *const u8,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderCallbackAdvanced_Impl for WindowsMediaFormatContractMock_Impl {
    fn OnStreamSample(
        &self,
        wstreamnum: u16,
        cnssampletime: u64,
        cnssampleduration: u64,
        dwflags: u32,
        psample: windows_core::Ref<'_, INSSBuffer>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTime(
        &self,
        cnscurrenttime: u64,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStreamSelection(
        &self,
        wstreamcount: u16,
        pstreamnumbers: *const u16,
        pselections: *const WMT_STREAM_SELECTION,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnOutputPropsChanged(
        &self,
        dwoutputnum: u32,
        pmediatype: *const WM_MEDIA_TYPE,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllocateForStream(
        &self,
        wstreamnum: u16,
        cbbuffer: u32,
        ppbuffer: windows_core::OutRef<'_, INSSBuffer>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllocateForOutput(
        &self,
        dwoutputnum: u32,
        cbbuffer: u32,
        ppbuffer: windows_core::OutRef<'_, INSSBuffer>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderNetworkConfig_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetBufferingTime(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetBufferingTime(&self, cnsbufferingtime: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUDPPortRanges(
        &self,
        prangearray: *mut WM_PORT_NUMBER_RANGE,
        pcranges: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUDPPortRanges(
        &self,
        prangearray: *const WM_PORT_NUMBER_RANGE,
        cranges: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProxySettings(
        &self,
        pwszprotocol: &windows_core::PCWSTR,
    ) -> windows_core::Result<WMT_PROXY_SETTINGS> {
        self.not_implemented()
    }
    fn SetProxySettings(
        &self,
        pwszprotocol: &windows_core::PCWSTR,
        proxysetting: WMT_PROXY_SETTINGS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProxyHostName(
        &self,
        pwszprotocol: &windows_core::PCWSTR,
        pwszhostname: windows_core::PWSTR,
        pcchhostname: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProxyHostName(
        &self,
        pwszprotocol: &windows_core::PCWSTR,
        pwszhostname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProxyPort(&self, pwszprotocol: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetProxyPort(
        &self,
        pwszprotocol: &windows_core::PCWSTR,
        dwport: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProxyExceptionList(
        &self,
        pwszprotocol: &windows_core::PCWSTR,
        pwszexceptionlist: windows_core::PWSTR,
        pcchexceptionlist: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProxyExceptionList(
        &self,
        pwszprotocol: &windows_core::PCWSTR,
        pwszexceptionlist: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProxyBypassForLocal(
        &self,
        pwszprotocol: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetProxyBypassForLocal(
        &self,
        pwszprotocol: &windows_core::PCWSTR,
        fbypassforlocal: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetForceRerunAutoProxyDetection(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetForceRerunAutoProxyDetection(
        &self,
        fforcererundetection: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnableMulticast(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnableMulticast(&self, fenablemulticast: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnableHTTP(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnableHTTP(&self, fenablehttp: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnableUDP(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnableUDP(&self, fenableudp: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnableTCP(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnableTCP(&self, fenabletcp: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetProtocolRollover(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConnectionBandwidth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetConnectionBandwidth(&self, dwconnectionbandwidth: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumProtocolsSupported(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSupportedProtocolName(
        &self,
        dwprotocolnum: u32,
        pwszprotocolname: windows_core::PWSTR,
        pcchprotocolname: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddLoggingUrl(&self, pwszurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLoggingUrl(
        &self,
        dwindex: u32,
        pwszurl: windows_core::PWSTR,
        pcchurl: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLoggingUrlCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ResetLoggingUrlList(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderNetworkConfig2_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetEnableContentCaching(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnableContentCaching(
        &self,
        fenablecontentcaching: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnableFastCache(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnableFastCache(&self, fenablefastcache: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAcceleratedStreamingDuration(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetAcceleratedStreamingDuration(&self, cnsaccelduration: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAutoReconnectLimit(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetAutoReconnectLimit(&self, dwautoreconnectlimit: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnableResends(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnableResends(&self, fenableresends: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnableThinning(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnableThinning(&self, fenablethinning: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxNetPacketSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IWMReaderPlaylistBurn_Impl for WindowsMediaFormatContractMock_Impl {
    fn InitPlaylistBurn(
        &self,
        cfiles: u32,
        ppwszfilenames: *const windows_core::PCWSTR,
        pcallback: windows_core::Ref<'_, IWMStatusCallback>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInitResults(&self, cfiles: u32) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndPlaylistBurn(&self, hrburnresult: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderStreamClock_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetTime(&self, pcnsnow: *const u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTimer(
        &self,
        cnswhen: u64,
        pvparam: *const core::ffi::c_void,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn KillTimer(&self, dwtimerid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderTimecode_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetTimecodeRangeCount(&self, wstreamnum: u16) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetTimecodeRangeBounds(
        &self,
        wstreamnum: u16,
        wrangenum: u16,
        pstarttimecode: *mut u32,
        pendtimecode: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMReaderTypeNegotiation_Impl for WindowsMediaFormatContractMock_Impl {
    fn TryOutputProps(
        &self,
        dwoutputnum: u32,
        poutput: windows_core::Ref<'_, IWMOutputMediaProps>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMRegisterCallback_Impl for WindowsMediaFormatContractMock_Impl {
    fn Advise(
        &self,
        pcallback: windows_core::Ref<'_, IWMStatusCallback>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unadvise(
        &self,
        pcallback: windows_core::Ref<'_, IWMStatusCallback>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMRegisteredDevice_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetDeviceSerialNumber(&self) -> windows_core::Result<DRM_VAL16> {
        self.not_implemented()
    }
    fn GetDeviceCertificate(&self) -> windows_core::Result<INSSBuffer> {
        self.not_implemented()
    }
    fn GetDeviceType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAttributeCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAttributeByIndex(
        &self,
        dwindex: u32,
        pbstrname: *mut windows_core::BSTR,
        pbstrvalue: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttributeByName(
        &self,
        bstrname: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetAttributeByName(
        &self,
        bstrname: &windows_core::BSTR,
        bstrvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Approve(&self, fapprove: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsValid(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsApproved(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsWmdrmCompliant(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsOpened(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Open(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMSBufferAllocator_Impl for WindowsMediaFormatContractMock_Impl {
    fn AllocateBuffer(&self, dwmaxbuffersize: u32) -> windows_core::Result<INSSBuffer> {
        self.not_implemented()
    }
    fn AllocatePageSizeBuffer(&self, dwmaxbuffersize: u32) -> windows_core::Result<INSSBuffer> {
        self.not_implemented()
    }
}

impl IWMSInternalAdminNetSource_Impl for WindowsMediaFormatContractMock_Impl {
    fn Initialize(
        &self,
        psharednamespace: windows_core::Ref<'_, windows_core::IUnknown>,
        pnamespacenode: windows_core::Ref<'_, windows_core::IUnknown>,
        pnetsourcecreator: windows_core::Ref<'_, INSNetSourceCreator>,
        fembeddedinserver: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNetSourceCreator(&self) -> windows_core::Result<INSNetSourceCreator> {
        self.not_implemented()
    }
    fn SetCredentials(
        &self,
        bstrrealm: &windows_core::BSTR,
        bstrname: &windows_core::BSTR,
        bstrpassword: &windows_core::BSTR,
        fpersist: windows_core::BOOL,
        fconfirmedgood: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCredentials(
        &self,
        bstrrealm: &windows_core::BSTR,
        pbstrname: *mut windows_core::BSTR,
        pbstrpassword: *mut windows_core::BSTR,
        pfconfirmedgood: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteCredentials(&self, bstrrealm: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCredentialFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCredentialFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindProxyForURL(
        &self,
        bstrprotocol: &windows_core::BSTR,
        bstrhost: &windows_core::BSTR,
        pfproxyenabled: *mut windows_core::BOOL,
        pbstrproxyserver: *mut windows_core::BSTR,
        pdwproxyport: *mut u32,
        pdwproxycontext: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterProxyFailure(
        &self,
        hrparam: windows_core::HRESULT,
        dwproxycontext: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShutdownProxyContext(&self, dwproxycontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsUsingIE(&self, dwproxycontext: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IWMSInternalAdminNetSource2_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetCredentialsEx(
        &self,
        bstrrealm: &windows_core::BSTR,
        bstrurl: &windows_core::BSTR,
        fproxy: windows_core::BOOL,
        bstrname: &windows_core::BSTR,
        bstrpassword: &windows_core::BSTR,
        fpersist: windows_core::BOOL,
        fconfirmedgood: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCredentialsEx(
        &self,
        bstrrealm: &windows_core::BSTR,
        bstrurl: &windows_core::BSTR,
        fproxy: windows_core::BOOL,
        pdwurlpolicy: *mut NETSOURCE_URLCREDPOLICY_SETTINGS,
        pbstrname: *mut windows_core::BSTR,
        pbstrpassword: *mut windows_core::BSTR,
        pfconfirmedgood: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteCredentialsEx(
        &self,
        bstrrealm: &windows_core::BSTR,
        bstrurl: &windows_core::BSTR,
        fproxy: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindProxyForURLEx(
        &self,
        bstrprotocol: &windows_core::BSTR,
        bstrhost: &windows_core::BSTR,
        bstrurl: &windows_core::BSTR,
        pfproxyenabled: *mut windows_core::BOOL,
        pbstrproxyserver: *mut windows_core::BSTR,
        pdwproxyport: *mut u32,
        pdwproxycontext: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMSInternalAdminNetSource3_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetNetSourceCreator2(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn FindProxyForURLEx2(
        &self,
        bstrprotocol: &windows_core::BSTR,
        bstrhost: &windows_core::BSTR,
        bstrurl: &windows_core::BSTR,
        pfproxyenabled: *mut windows_core::BOOL,
        pbstrproxyserver: *mut windows_core::BSTR,
        pdwproxyport: *mut u32,
        pqwproxycontext: *mut u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterProxyFailure2(
        &self,
        hrparam: windows_core::HRESULT,
        qwproxycontext: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShutdownProxyContext2(&self, qwproxycontext: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsUsingIE2(&self, qwproxycontext: u64) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetCredentialsEx2(
        &self,
        bstrrealm: &windows_core::BSTR,
        bstrurl: &windows_core::BSTR,
        fproxy: windows_core::BOOL,
        bstrname: &windows_core::BSTR,
        bstrpassword: &windows_core::BSTR,
        fpersist: windows_core::BOOL,
        fconfirmedgood: windows_core::BOOL,
        fcleartextauthentication: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCredentialsEx2(
        &self,
        bstrrealm: &windows_core::BSTR,
        bstrurl: &windows_core::BSTR,
        fproxy: windows_core::BOOL,
        fcleartextauthentication: windows_core::BOOL,
        pdwurlpolicy: *mut NETSOURCE_URLCREDPOLICY_SETTINGS,
        pbstrname: *mut windows_core::BSTR,
        pbstrpassword: *mut windows_core::BSTR,
        pfconfirmedgood: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMSecureChannel_Impl for WindowsMediaFormatContractMock_Impl {
    fn WMSC_AddCertificate(
        &self,
        pcert: windows_core::Ref<'_, IWMAuthorizer>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WMSC_AddSignature(&self, pbcertsig: *const u8, cbcertsig: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WMSC_Connect(
        &self,
        potherside: windows_core::Ref<'_, IWMSecureChannel>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WMSC_IsConnected(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn WMSC_Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WMSC_GetValidCertificate(
        &self,
        ppbcertificate: *mut *mut u8,
        pdwsignature: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WMSC_Encrypt(&self, pbdata: *const u8, cbdata: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WMSC_Decrypt(&self, pbdata: *const u8, cbdata: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WMSC_Lock(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WMSC_Unlock(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WMSC_SetSharedData(
        &self,
        dwcertindex: u32,
        pbshareddata: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMStreamConfig_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetStreamType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetStreamNumber(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn SetStreamNumber(&self, wstreamnum: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamName(
        &self,
        pwszstreamname: windows_core::PWSTR,
        pcchstreamname: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStreamName(&self, pwszstreamname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConnectionName(
        &self,
        pwszinputname: windows_core::PWSTR,
        pcchinputname: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetConnectionName(&self, pwszinputname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBitrate(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBitrate(&self, pdwbitrate: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBufferWindow(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBufferWindow(&self, msbufferwindow: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMStreamConfig2_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetTransportType(&self) -> windows_core::Result<WMT_TRANSPORT_TYPE> {
        self.not_implemented()
    }
    fn SetTransportType(&self, ntransporttype: WMT_TRANSPORT_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDataUnitExtension(
        &self,
        guidextensionsystemid: &windows_core::GUID,
        cbextensiondatasize: u16,
        pbextensionsysteminfo: *const u8,
        cbextensionsysteminfo: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDataUnitExtensionCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetDataUnitExtension(
        &self,
        wdataunitextensionnumber: u16,
        pguidextensionsystemid: *mut windows_core::GUID,
        pcbextensiondatasize: *mut u16,
        pbextensionsysteminfo: *mut u8,
        pcbextensionsysteminfo: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllDataUnitExtensions(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMStreamConfig3_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetLanguage(
        &self,
        pwszlanguagestring: windows_core::PWSTR,
        pcchlanguagestringlength: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLanguage(&self, pwszlanguagestring: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMStreamPrioritization_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetPriorityRecords(
        &self,
        precordarray: *mut WM_STREAM_PRIORITY_RECORD,
        pcrecords: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPriorityRecords(
        &self,
        precordarray: *const WM_STREAM_PRIORITY_RECORD,
        crecords: u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMSyncReader_Impl for WindowsMediaFormatContractMock_Impl {
    fn Open(&self, pwszfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRange(&self, cnsstarttime: u64, cnsduration: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRangeByFrame(
        &self,
        wstreamnum: u16,
        qwframenumber: u64,
        cframestoread: i64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextSample(
        &self,
        wstreamnum: u16,
        ppsample: windows_core::OutRef<'_, INSSBuffer>,
        pcnssampletime: *mut u64,
        pcnsduration: *mut u64,
        pdwflags: *mut u32,
        pdwoutputnum: *mut u32,
        pwstreamnum: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStreamsSelected(
        &self,
        cstreamcount: u16,
        pwstreamnumbers: *const u16,
        pselections: *const WMT_STREAM_SELECTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStreamSelected(&self, wstreamnum: u16) -> windows_core::Result<WMT_STREAM_SELECTION> {
        self.not_implemented()
    }
    fn SetReadStreamSamples(
        &self,
        wstreamnum: u16,
        fcompressed: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReadStreamSamples(&self, wstreamnum: u16) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetOutputSetting(
        &self,
        dwoutputnum: u32,
        pszname: &windows_core::PCWSTR,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pcblength: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputSetting(
        &self,
        dwoutputnum: u32,
        pszname: &windows_core::PCWSTR,
        r#type: WMT_ATTR_DATATYPE,
        pvalue: *const u8,
        cblength: u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputProps(&self, dwoutputnum: u32) -> windows_core::Result<IWMOutputMediaProps> {
        self.not_implemented()
    }
    fn SetOutputProps(
        &self,
        dwoutputnum: u32,
        poutput: windows_core::Ref<'_, IWMOutputMediaProps>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputFormatCount(&self, dwoutputnum: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOutputFormat(
        &self,
        dwoutputnum: u32,
        dwformatnum: u32,
    ) -> windows_core::Result<IWMOutputMediaProps> {
        self.not_implemented()
    }
    fn GetOutputNumberForStream(&self, wstreamnum: u16) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStreamNumberForOutput(&self, dwoutputnum: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetMaxOutputSampleSize(&self, dwoutput: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMaxStreamSampleSize(&self, wstream: u16) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn OpenStream(
        &self,
        pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMSyncReader2_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetRangeByTimecode(
        &self,
        wstreamnum: u16,
        pstart: *const WMT_TIMECODE_EXTENSION_DATA,
        pend: *const WMT_TIMECODE_EXTENSION_DATA,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRangeByFrameEx(
        &self,
        wstreamnum: u16,
        qwframenumber: u64,
        cframestoread: i64,
    ) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetAllocateForOutput(
        &self,
        dwoutputnum: u32,
        pallocator: windows_core::Ref<'_, IWMReaderAllocatorEx>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllocateForOutput(&self, dwoutputnum: u32) -> windows_core::Result<IWMReaderAllocatorEx> {
        self.not_implemented()
    }
    fn SetAllocateForStream(
        &self,
        wstreamnum: u16,
        pallocator: windows_core::Ref<'_, IWMReaderAllocatorEx>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllocateForStream(&self, dwsreamnum: u16) -> windows_core::Result<IWMReaderAllocatorEx> {
        self.not_implemented()
    }
}

impl IWMVideoMediaProps_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetMaxKeyFrameSpacing(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn SetMaxKeyFrameSpacing(&self, lltime: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetQuality(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetQuality(&self, dwquality: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMWatermarkInfo_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetWatermarkEntryCount(
        &self,
        wmettype: WMT_WATERMARK_ENTRY_TYPE,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetWatermarkEntry(
        &self,
        wmettype: WMT_WATERMARK_ENTRY_TYPE,
        dwentrynum: u32,
        pentry: *mut WMT_WATERMARK_ENTRY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMWriter_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetProfileByID(&self, guidprofile: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProfile(&self, pprofile: windows_core::Ref<'_, IWMProfile>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputFilename(&self, pwszfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetInputProps(&self, dwinputnum: u32) -> windows_core::Result<IWMInputMediaProps> {
        self.not_implemented()
    }
    fn SetInputProps(
        &self,
        dwinputnum: u32,
        pinput: windows_core::Ref<'_, IWMInputMediaProps>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputFormatCount(&self, dwinputnumber: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetInputFormat(
        &self,
        dwinputnumber: u32,
        dwformatnumber: u32,
    ) -> windows_core::Result<IWMInputMediaProps> {
        self.not_implemented()
    }
    fn BeginWriting(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndWriting(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllocateSample(&self, dwsamplesize: u32) -> windows_core::Result<INSSBuffer> {
        self.not_implemented()
    }
    fn WriteSample(
        &self,
        dwinputnum: u32,
        cnssampletime: u64,
        dwflags: u32,
        psample: windows_core::Ref<'_, INSSBuffer>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMWriterAdvanced_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetSinkCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSink(&self, dwsinknum: u32) -> windows_core::Result<IWMWriterSink> {
        self.not_implemented()
    }
    fn AddSink(&self, psink: windows_core::Ref<'_, IWMWriterSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSink(&self, psink: windows_core::Ref<'_, IWMWriterSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteStreamSample(
        &self,
        wstreamnum: u16,
        cnssampletime: u64,
        mssamplesendtime: u32,
        cnssampleduration: u64,
        dwflags: u32,
        psample: windows_core::Ref<'_, INSSBuffer>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLiveSource(&self, fislivesource: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRealTime(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetWriterTime(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetStatistics(
        &self,
        wstreamnum: u16,
        pstats: *mut WM_WRITER_STATISTICS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSyncTolerance(&self, mswindow: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSyncTolerance(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IWMWriterAdvanced2_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetInputSetting(
        &self,
        dwinputnum: u32,
        pszname: &windows_core::PCWSTR,
        ptype: *mut WMT_ATTR_DATATYPE,
        pvalue: *mut u8,
        pcblength: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInputSetting(
        &self,
        dwinputnum: u32,
        pszname: &windows_core::PCWSTR,
        r#type: WMT_ATTR_DATATYPE,
        pvalue: *const u8,
        cblength: u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMWriterAdvanced3_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetStatisticsEx(
        &self,
        wstreamnum: u16,
        pstats: *mut WM_WRITER_STATISTICS_EX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNonBlocking(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMWriterFileSink_Impl for WindowsMediaFormatContractMock_Impl {
    fn Open(&self, pwszfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMWriterSink_Impl for WindowsMediaFormatContractMock_Impl {
    fn OnHeader(&self, pheader: windows_core::Ref<'_, INSSBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRealTime(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn AllocateDataUnit(&self, cbdataunit: u32) -> windows_core::Result<INSSBuffer> {
        self.not_implemented()
    }
    fn OnDataUnit(&self, pdataunit: windows_core::Ref<'_, INSSBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEndWriting(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMWriterFileSink2_Impl for WindowsMediaFormatContractMock_Impl {
    fn Start(&self, cnsstarttime: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self, cnsstoptime: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsStopped(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetFileDuration(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetFileSize(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsClosed(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IWMWriterFileSink3_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetAutoIndexing(&self, fdoautoindexing: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAutoIndexing(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetControlStream(
        &self,
        wstreamnumber: u16,
        fshouldcontrolstartandstop: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn OnDataUnitEx(
        &self,
        pfilesinkdataunit: *const WMT_FILESINK_DATA_UNIT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUnbufferedIO(
        &self,
        funbufferedio: windows_core::BOOL,
        frestrictmemusage: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUnbufferedIO(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CompleteOperations(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMWriterNetworkSink_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetMaximumClients(&self, dwmaxclients: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaximumClients(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetNetworkProtocol(&self, protocol: WMT_NET_PROTOCOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNetworkProtocol(&self) -> windows_core::Result<WMT_NET_PROTOCOL> {
        self.not_implemented()
    }
    fn GetHostURL(
        &self,
        pwszurl: windows_core::PWSTR,
        pcchurl: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Open(&self, pdwportnum: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMWriterPostView_Impl for WindowsMediaFormatContractMock_Impl {
    fn SetPostViewCallback(
        &self,
        pcallback: windows_core::Ref<'_, IWMWriterPostViewCallback>,
        pvcontext: *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetReceivePostViewSamples(
        &self,
        wstreamnum: u16,
        freceivepostviewsamples: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReceivePostViewSamples(
        &self,
        wstreamnum: u16,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetPostViewProps(&self, wstreamnumber: u16) -> windows_core::Result<IWMMediaProps> {
        self.not_implemented()
    }
    fn SetPostViewProps(
        &self,
        wstreamnumber: u16,
        poutput: windows_core::Ref<'_, IWMMediaProps>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPostViewFormatCount(&self, wstreamnumber: u16) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPostViewFormat(
        &self,
        wstreamnumber: u16,
        dwformatnumber: u32,
    ) -> windows_core::Result<IWMMediaProps> {
        self.not_implemented()
    }
    fn SetAllocateForPostView(
        &self,
        wstreamnumber: u16,
        fallocate: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllocateForPostView(
        &self,
        wstreamnumber: u16,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IWMWriterPostViewCallback_Impl for WindowsMediaFormatContractMock_Impl {
    fn OnPostViewSample(
        &self,
        wstreamnumber: u16,
        cnssampletime: u64,
        cnssampleduration: u64,
        dwflags: u32,
        psample: windows_core::Ref<'_, INSSBuffer>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllocateForPostView(
        &self,
        wstreamnum: u16,
        cbbuffer: u32,
        ppbuffer: windows_core::OutRef<'_, INSSBuffer>,
        pvcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMWriterPreprocess_Impl for WindowsMediaFormatContractMock_Impl {
    fn GetMaxPreprocessingPasses(
        &self,
        dwinputnum: u32,
        dwflags: u32,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetNumPreprocessingPasses(
        &self,
        dwinputnum: u32,
        dwflags: u32,
        dwnumpasses: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginPreprocessingPass(&self, dwinputnum: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreprocessSample(
        &self,
        dwinputnum: u32,
        cnssampletime: u64,
        dwflags: u32,
        psample: windows_core::Ref<'_, INSSBuffer>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndPreprocessingPass(&self, dwinputnum: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMWriterPushSink_Impl for WindowsMediaFormatContractMock_Impl {
    fn Connect(
        &self,
        pwszurl: &windows_core::PCWSTR,
        pwsztemplateurl: &windows_core::PCWSTR,
        fautodestroy: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSession(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn windows_media_format_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(WindowsMediaFormatContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<INSNetSourceCreator>();
            let _ = (interface.vtable().Initialize)(interface.as_raw());
            let _ = (interface.vtable().CreateNetSource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNetSourceProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNetSourceSharedNamespace)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNetSourceAdminInterface)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNumProtocolsSupported)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProtocolName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<INSSBuffer>();
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBufferAndLength)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<INSSBuffer2>();
            let _ = (interface.vtable().GetSampleProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSampleProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<INSSBuffer3>();
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<INSSBuffer4>();
            let _ = (interface.vtable().GetPropertyCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMAddressAccess>();
            let _ = (interface.vtable().GetAccessEntryCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAccessEntry)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddAccessEntry)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAccessEntry)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMAddressAccess2>();
            let _ = (interface.vtable().GetAccessEntryEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddAccessEntryEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMAuthorizer>();
            let _ = (interface.vtable().GetCertCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCert)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSharedData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMBackupRestoreProps>();
            let _ = (interface.vtable().GetPropCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveProp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAllProps)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMBandwidthSharing>();
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBandwidth)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetBandwidth)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMStreamList>();
            let _ = (interface.vtable().GetStreams)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMClientConnections>();
            let _ = (interface.vtable().GetClientCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClientProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMClientConnections2>();
            let _ = (interface.vtable().GetClientInfo)(
                interface.as_raw(),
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
            let interface = object.as_interface::<IWMCodecInfo>();
            let _ = (interface.vtable().GetCodecInfoCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCodecFormatCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCodecFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMCodecInfo2>();
            let _ = (interface.vtable().GetCodecName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCodecFormatDesc)(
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
            let interface = object.as_interface::<IWMCodecInfo3>();
            let _ = (interface.vtable().GetCodecFormatProp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCodecProp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCodecEnumerationSetting)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCodecEnumerationSetting)(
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
            let interface = object.as_interface::<IWMCredentialCallback>();
            let _ = (interface.vtable().AcquireCredentials)(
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
            let interface = object.as_interface::<IWMDRMEditor>();
            let _ = (interface.vtable().GetDRMProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDRMMessageParser>();
            let _ = (interface.vtable().ParseRegistrationReqMsg)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ParseLicenseRequestMsg)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDRMReader>();
            let _ = (interface.vtable().AcquireLicense)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelLicenseAcquisition)(interface.as_raw());
            let _ = (interface.vtable().Individualize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelIndividualization)(interface.as_raw());
            let _ = (interface.vtable().MonitorLicenseAcquisition)(interface.as_raw());
            let _ = (interface.vtable().CancelMonitorLicenseAcquisition)(interface.as_raw());
            let _ = (interface.vtable().SetDRMProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDRMProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDRMReader2>();
            let _ = (interface.vtable().SetEvaluateOutputLevelLicenses)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPlayOutputLevels)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCopyOutputLevels)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TryNextLicense)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMDRMReader3>();
            let _ = (interface.vtable().GetInclusionList)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDRMTranscryptionManager>();
            let _ = (interface.vtable().CreateTranscryptor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMDRMTranscryptor>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Seek)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Read)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMDRMTranscryptor2>();
            let _ = (interface.vtable().SeekEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ZeroAdjustTimestamps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSeekStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDuration)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMDRMWriter>();
            let _ = (interface.vtable().GenerateKeySeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GenerateKeyID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GenerateSigningKeyPair)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDRMAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDRMWriter2>();
            let _ = (interface.vtable().SetWMDRMNetEncryption)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDRMWriter3>();
            let _ = (interface.vtable().SetProtectStreamSamples)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDeviceRegistration>();
            let _ = (interface.vtable().RegisterDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnregisterDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRegistrationStats)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFirstRegisteredDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNextRegisteredDevice)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRegisteredDeviceByID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMGetSecureChannel>();
            let _ = (interface.vtable().GetPeerSecureChannelInterface)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMHeaderInfo>();
            let _ = (interface.vtable().GetAttributeCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAttributeByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAttributeByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMarkerCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMarker)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddMarker)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveMarker)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScriptCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScript)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddScript)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveScript)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMHeaderInfo2>();
            let _ = (interface.vtable().GetCodecInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodecInfo)(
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
            let interface = object.as_interface::<IWMHeaderInfo3>();
            let _ = (interface.vtable().GetAttributeCountEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAttributeIndices)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAttributeByIndexEx)(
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
            let _ = (interface.vtable().ModifyAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddCodecInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMIStreamProps>();
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMImageInfo>();
            let _ = (interface.vtable().GetImageCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImage)(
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
            let interface = object.as_interface::<IWMIndexer>();
            let _ = (interface.vtable().StartIndexing)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMIndexer2>();
            let _ = (interface.vtable().Configure)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMInputMediaProps>();
            let _ = (interface.vtable().GetConnectionName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetGroupName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMMediaProps>();
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMediaType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetMediaType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMLanguageList>();
            let _ = (interface.vtable().GetLanguageCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguageDetails)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddLanguageByRFC1766String)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMLicenseBackup>();
            let _ = (interface.vtable().BackupLicenses)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CancelLicenseBackup)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMLicenseRestore>();
            let _ = (interface.vtable().RestoreLicenses)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CancelLicenseRestore)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMLicenseRevocationAgent>();
            let _ = (interface.vtable().GetLRBChallenge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ProcessLRB)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMMetadataEditor>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Flush)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMMetadataEditor2>();
            let _ = (interface.vtable().OpenEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMMutualExclusion>();
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMMutualExclusion2>();
            let _ = (interface.vtable().GetName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddRecord)(interface.as_raw());
            let _ = (interface.vtable().RemoveRecord)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRecordName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStreamsForRecord)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddStreamForRecord)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveStreamForRecord)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMOutputMediaProps>();
            let _ = (interface.vtable().GetStreamGroupName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetConnectionName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMPacketSize>();
            let _ = (interface.vtable().GetMaxPacketSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxPacketSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPacketSize2>();
            let _ = (interface.vtable().GetMinPacketSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinPacketSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPlayerHook>();
            let _ = (interface.vtable().PreDecode)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMPlayerTimestampHook>();
            let _ = (interface.vtable().MapTimestamp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMProfile>();
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStreamByNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveStream)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RemoveStreamByNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReconfigStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateNewStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMutualExclusionCount)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMutualExclusion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().RemoveMutualExclusion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddMutualExclusion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateNewMutualExclusion)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMProfile2>();
            let _ = (interface.vtable().GetProfileID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMProfile3>();
            let _ = (interface.vtable().GetStorageFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStorageFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBandwidthSharingCount)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBandwidthSharing)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().RemoveBandwidthSharing)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AddBandwidthSharing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateNewBandwidthSharing)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStreamPrioritization)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStreamPrioritization)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveStreamPrioritization)(interface.as_raw());
            let _ = (interface.vtable().CreateNewStreamPrioritization)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetExpectedPacketCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMProfileManager>();
            let _ = (interface.vtable().CreateEmptyProfile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadProfileByID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadProfileByData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SaveProfile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetSystemProfileCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadSystemProfile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMProfileManager2>();
            let _ = (interface.vtable().GetSystemProfileVersion)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSystemProfileVersion)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMProfileManagerLanguage>();
            let _ = (interface.vtable().GetUserLanguageID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserLanguageID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMPropertyVault>();
            let _ = (interface.vtable().GetPropertyCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CopyPropertiesFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMProximityDetection>();
            let _ = (interface.vtable().StartDetection)(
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
            let interface = object.as_interface::<IWMReader>();
            let _ = (interface.vtable().Open)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().GetOutputCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputProps)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetOutputProps)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOutputFormatCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOutputFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Start)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMReaderAccelerator>();
            let _ = (interface.vtable().GetCodecInterface)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Notify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMReaderAdvanced>();
            let _ =
                (interface.vtable().SetUserProvidedClock)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetUserProvidedClock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeliverTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetManualStreamSelection)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetManualStreamSelection)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStreamsSelected)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStreamSelected)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetReceiveSelectionCallbacks)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReceiveSelectionCallbacks)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetReceiveStreamSamples)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReceiveStreamSamples)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllocateForOutput)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAllocateForOutput)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllocateForStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAllocateForStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatistics)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxOutputSampleSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMaxStreamSampleSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().NotifyLateDelivery)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMReaderAdvanced2>();
            let _ = (interface.vtable().SetPlayMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPlayMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBufferProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDownloadProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSaveAsProgress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveFileAs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProtocolName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().StartAtMarker)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOutputSetting)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetOutputSetting)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Preroll)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLogClientID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogClientID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopBuffering)(interface.as_raw());
            let _ = (interface.vtable().OpenStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMReaderAdvanced3>();
            let _ = (interface.vtable().StopNetStreaming)(interface.as_raw());
            let _ = (interface.vtable().StartAtPosition)(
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
            let interface = object.as_interface::<IWMReaderAdvanced4>();
            let _ = (interface.vtable().GetLanguageCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLanguage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMaxSpeedFactor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUsingFastCache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddLogParam)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SendLogParams)(interface.as_raw());
            let _ = (interface.vtable().CanSaveFileAs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelSaveFileAs)(interface.as_raw());
            let _ = (interface.vtable().GetURL)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMReaderAdvanced5>();
            let _ = (interface.vtable().SetPlayerHook)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMReaderAdvanced6>();
            let _ = (interface.vtable().SetProtectStreamSamples)(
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
            let interface = object.as_interface::<IWMReaderAllocatorEx>();
            let _ = (interface.vtable().AllocateForStreamEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AllocateForOutputEx)(
                interface.as_raw(),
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
            let interface = object.as_interface::<IWMReaderCallback>();
            let _ = (interface.vtable().OnSample)(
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
            let interface = object.as_interface::<IWMStatusCallback>();
            let _ = (interface.vtable().OnStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMReaderCallbackAdvanced>();
            let _ = (interface.vtable().OnStreamSample)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnTime)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnStreamSelection)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnOutputPropsChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AllocateForStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AllocateForOutput)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMReaderNetworkConfig>();
            let _ = (interface.vtable().GetBufferingTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBufferingTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUDPPortRanges)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetUDPPortRanges)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProxySettings)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProxySettings)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProxyHostName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProxyHostName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProxyPort)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProxyPort)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProxyExceptionList)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProxyExceptionList)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProxyBypassForLocal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProxyBypassForLocal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetForceRerunAutoProxyDetection)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetForceRerunAutoProxyDetection)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEnableMulticast)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableMulticast)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnableHTTP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableHTTP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnableUDP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableUDP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnableTCP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableTCP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResetProtocolRollover)(interface.as_raw());
            let _ =
                (interface.vtable().GetConnectionBandwidth)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetConnectionBandwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumProtocolsSupported)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSupportedProtocolName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddLoggingUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLoggingUrl)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLoggingUrlCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResetLoggingUrlList)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMReaderNetworkConfig2>();
            let _ = (interface.vtable().GetEnableContentCaching)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetEnableContentCaching)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEnableFastCache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableFastCache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAcceleratedStreamingDuration)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAcceleratedStreamingDuration)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetAutoReconnectLimit)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAutoReconnectLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnableResends)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableResends)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnableThinning)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableThinning)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetMaxNetPacketSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMReaderPlaylistBurn>();
            let _ = (interface.vtable().InitPlaylistBurn)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInitResults)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().EndPlaylistBurn)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMReaderStreamClock>();
            let _ = (interface.vtable().GetTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTimer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().KillTimer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMReaderTimecode>();
            let _ = (interface.vtable().GetTimecodeRangeCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTimecodeRangeBounds)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMReaderTypeNegotiation>();
            let _ = (interface.vtable().TryOutputProps)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMRegisterCallback>();
            let _ = (interface.vtable().Advise)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Unadvise)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMRegisteredDevice>();
            let _ =
                (interface.vtable().GetDeviceSerialNumber)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetDeviceCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttributeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttributeByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAttributeByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAttributeByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Approve)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsValid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsApproved)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsWmdrmCompliant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsOpened)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Open)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMSBufferAllocator>();
            let _ = (interface.vtable().AllocateBuffer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AllocatePageSizeBuffer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMSInternalAdminNetSource>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetNetSourceCreator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCredentials)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCredentials)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteCredentials)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCredentialFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCredentialFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindProxyForURL)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RegisterProxyFailure)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ShutdownProxyContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUsingIE)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMSInternalAdminNetSource2>();
            let _ = (interface.vtable().SetCredentialsEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCredentialsEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteCredentialsEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindProxyForURLEx)(
                interface.as_raw(),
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
            let interface = object.as_interface::<IWMSInternalAdminNetSource3>();
            let _ =
                (interface.vtable().GetNetSourceCreator2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindProxyForURLEx2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RegisterProxyFailure2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ShutdownProxyContext2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUsingIE2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCredentialsEx2)(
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
            let _ = (interface.vtable().GetCredentialsEx2)(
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
            let interface = object.as_interface::<IWMSecureChannel>();
            let _ =
                (interface.vtable().WMSC_AddCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WMSC_AddSignature)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WMSC_Connect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WMSC_IsConnected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WMSC_Disconnect)(interface.as_raw());
            let _ = (interface.vtable().WMSC_GetValidCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WMSC_Encrypt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WMSC_Decrypt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WMSC_Lock)(interface.as_raw());
            let _ = (interface.vtable().WMSC_Unlock)(interface.as_raw());
            let _ = (interface.vtable().WMSC_SetSharedData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMStreamConfig>();
            let _ = (interface.vtable().GetStreamType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStreamNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStreamName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectionName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetConnectionName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBitrate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBitrate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBufferWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBufferWindow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMStreamConfig2>();
            let _ = (interface.vtable().GetTransportType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransportType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDataUnitExtension)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDataUnitExtensionCount)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDataUnitExtension)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAllDataUnitExtensions)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMStreamConfig3>();
            let _ = (interface.vtable().GetLanguage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLanguage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMStreamPrioritization>();
            let _ = (interface.vtable().GetPriorityRecords)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPriorityRecords)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMSyncReader>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().SetRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRangeByFrame)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNextSample)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStreamsSelected)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStreamSelected)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetReadStreamSamples)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReadStreamSamples)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOutputSetting)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetOutputSetting)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOutputCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputProps)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetOutputProps)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOutputFormatCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOutputFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOutputNumberForStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStreamNumberForOutput)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMaxOutputSampleSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMaxStreamSampleSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OpenStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMSyncReader2>();
            let _ = (interface.vtable().SetRangeByTimecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRangeByFrameEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllocateForOutput)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAllocateForOutput)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllocateForStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAllocateForStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMVideoMediaProps>();
            let _ =
                (interface.vtable().GetMaxKeyFrameSpacing)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaxKeyFrameSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuality)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuality)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMWatermarkInfo>();
            let _ = (interface.vtable().GetWatermarkEntryCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetWatermarkEntry)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMWriter>();
            let _ = (interface.vtable().SetProfileByID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputFilename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputProps)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetInputProps)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInputFormatCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInputFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginWriting)(interface.as_raw());
            let _ = (interface.vtable().EndWriting)(interface.as_raw());
            let _ = (interface.vtable().AllocateSample)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteSample)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Flush)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMWriterAdvanced>();
            let _ = (interface.vtable().GetSinkCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSink)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteStreamSample)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLiveSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRealTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWriterTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatistics)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSyncTolerance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSyncTolerance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMWriterAdvanced2>();
            let _ = (interface.vtable().GetInputSetting)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetInputSetting)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMWriterAdvanced3>();
            let _ = (interface.vtable().GetStatisticsEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNonBlocking)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMWriterFileSink>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMWriterSink>();
            let _ = (interface.vtable().OnHeader)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRealTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllocateDataUnit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnDataUnit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnEndWriting)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMWriterFileSink2>();
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsStopped)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().IsClosed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMWriterFileSink3>();
            let _ = (interface.vtable().SetAutoIndexing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAutoIndexing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetControlStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDataUnitEx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUnbufferedIO)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetUnbufferedIO)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompleteOperations)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMWriterNetworkSink>();
            let _ = (interface.vtable().SetMaximumClients)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaximumClients)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNetworkProtocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNetworkProtocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHostURL)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMWriterPostView>();
            let _ = (interface.vtable().SetPostViewCallback)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetReceivePostViewSamples)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReceivePostViewSamples)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPostViewProps)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPostViewProps)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPostViewFormatCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPostViewFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllocateForPostView)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAllocateForPostView)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMWriterPostViewCallback>();
            let _ = (interface.vtable().OnPostViewSample)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AllocateForPostView)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMWriterPreprocess>();
            let _ = (interface.vtable().GetMaxPreprocessingPasses)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNumPreprocessingPasses)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginPreprocessingPass)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PreprocessSample)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndPreprocessingPass)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMWriterPushSink>();
            let _ = (interface.vtable().Connect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
            let _ = (interface.vtable().EndSession)(interface.as_raw());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        513,
        "every cataloged Windows.Win32.Media.WindowsMediaFormat COM method and required base vtable slot was dispatched"
    );
}
