#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Media::DirectShow::*;
use windows::Win32::Media::DirectShow::Tv::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IATSCChannelTuneRequest,
    IChannelTuneRequest,
    ITuneRequest,
    IDispatch,
    IATSCComponentType,
    IMPEG2ComponentType,
    ILanguageComponentType,
    IComponentType,
    IATSCLocator,
    IDigitalLocator,
    ILocator,
    IATSCLocator2,
    IATSCTuningSpace,
    IAnalogTVTuningSpace,
    ITuningSpace,
    IATSC_EIT,
    IATSC_ETT,
    IATSC_MGT,
    IATSC_STT,
    IATSC_VCT,
    IAnalogAudioComponentType,
    IAnalogLocator,
    IAnalogRadioTuningSpace,
    IAnalogRadioTuningSpace2,
    IAtscContentAdvisoryDescriptor,
    IAtscPsipParser,
    IAttributeGet,
    IAttributeSet,
    IAuxInTuningSpace2,
    IAuxInTuningSpace,
    IBDAComparable,
    IBDACreateTuneRequestEx,
    IBDA_TIF_REGISTRATION,
    ICAT,
    ICaptionServiceDescriptor,
    IChannelIDTuneRequest,
    IComponent,
    IComponentTypes,
    IComponents,
    IComponentsOld,
    ICreatePropBagOnRegKey,
    IDTFilter,
    IDTFilter2,
    IDTFilter3,
    IDTFilterConfig,
    IDTFilterLicenseRenewal,
    IDVBSLocator,
    IDVBSLocator2,
    IDVBSTuningSpace,
    IDVBTuningSpace2,
    IDVBTuningSpace,
    IDVBTLocator,
    IDVBTLocator2,
    IDVBTuneRequest,
    IDVB_BAT,
    IDVB_DIT,
    IDVB_EIT,
    IDVB_EIT2,
    IDVB_NIT,
    IDVB_RST,
    IDVB_SDT,
    IDVB_SIT,
    IDVB_ST,
    IDVB_TDT,
    IDVB_TOT,
    IDigitalCableTuneRequest,
    IDigitalCableTuningSpace,
    IDvbCableDeliverySystemDescriptor,
    IDvbComponentDescriptor,
    IDvbContentDescriptor,
    IDvbContentIdentifierDescriptor,
    IDvbDataBroadcastDescriptor,
    IDvbDataBroadcastIDDescriptor,
    IDvbDefaultAuthorityDescriptor,
    IDvbExtendedEventDescriptor,
    IDvbFrequencyListDescriptor,
    IDvbLinkageDescriptor,
    IDvbLogicalChannel2Descriptor,
    IDvbLogicalChannelDescriptor2,
    IDvbLogicalChannelDescriptor,
    IDvbMultilingualServiceNameDescriptor,
    IDvbNetworkNameDescriptor,
    IDvbParentalRatingDescriptor,
    IDvbPrivateDataSpecifierDescriptor,
    IDvbSatelliteDeliverySystemDescriptor,
    IDvbServiceAttributeDescriptor,
    IDvbServiceDescriptor,
    IDvbServiceDescriptor2,
    IDvbServiceListDescriptor,
    IDvbShortEventDescriptor,
    IDvbSiParser,
    IDvbSiParser2,
    IDvbSubtitlingDescriptor,
    IDvbTeletextDescriptor,
    IDvbTerrestrial2DeliverySystemDescriptor,
    IDvbTerrestrialDeliverySystemDescriptor,
    IESCloseMmiEvent,
    IESEvent,
    IESEventFactory,
    IESEventService,
    IESEventServiceConfiguration,
    IESFileExpiryDateEvent,
    IESIsdbCasResponseEvent,
    IESLicenseRenewalResultEvent,
    IESOpenMmiEvent,
    IESRequestTunerEvent,
    IESValueUpdatedEvent,
    IETFilter,
    IETFilterConfig,
    IEnumComponentTypes,
    IEnumComponents,
    IEnumGuideDataProperties,
    IEnumMSVidGraphSegment,
    IEnumStreamBufferRecordingAttrib,
    IEnumTuneRequests,
    IEnumTuningSpaces,
    IEvalRat,
    IGenericDescriptor,
    IGenericDescriptor2,
    IGpnvsCommonBase,
    IGuideData,
    IGuideDataEvent,
    IGuideDataLoader,
    IGuideDataProperty,
    IISDB_BIT,
    IISDB_CDT,
    IISDB_EMM,
    IISDB_LDT,
    IISDB_NBIT,
    IISDB_SDT,
    IISDB_SDTT,
    IIsdbAudioComponentDescriptor,
    IIsdbCAContractInformationDescriptor,
    IIsdbCADescriptor,
    IIsdbCAServiceDescriptor,
    IIsdbComponentGroupDescriptor,
    IIsdbDataContentDescriptor,
    IIsdbDigitalCopyControlDescriptor,
    IIsdbDownloadContentDescriptor,
    IIsdbEmergencyInformationDescriptor,
    IIsdbEventGroupDescriptor,
    IIsdbHierarchicalTransmissionDescriptor,
    IIsdbLogoTransmissionDescriptor,
    IIsdbSIParameterDescriptor,
    IIsdbSeriesDescriptor,
    IIsdbSiParser2,
    IIsdbTSInformationDescriptor,
    IIsdbTerrestrialDeliverySystemDescriptor,
    IMPEG2Component,
    IMPEG2TuneRequest,
    IMPEG2TuneRequestFactory,
    IMPEG2_TIF_CONTROL,
    IMSEventBinder,
    IMSVidAnalogTuner,
    IMSVidTuner,
    IMSVidVideoInputDevice,
    IMSVidInputDevice,
    IMSVidDevice,
    IMSVidAnalogTuner2,
    IMSVidAudioRenderer,
    IMSVidOutputDevice,
    IMSVidAudioRendererDevices,
    IMSVidAudioRendererEvent2,
    IMSVidAudioRendererEvent,
    IMSVidOutputDeviceEvent,
    IMSVidDeviceEvent,
    IMSVidClosedCaptioning,
    IMSVidFeature,
    IMSVidClosedCaptioning2,
    IMSVidClosedCaptioning3,
    IMSVidCompositionSegment,
    IMSVidGraphSegment,
    IPersist,
    IMSVidCtl,
    IMSVidDevice2,
    IMSVidEVR,
    IMSVidVideoRenderer,
    IMSVidEVREvent,
    IMSVidEncoder,
    IMSVidFeatures,
    IMSVidFilePlayback,
    IMSVidPlayback,
    IMSVidFilePlayback2,
    IMSVidGenericSink,
    IMSVidGenericSink2,
    IMSVidGraphSegmentContainer,
    IMSVidGraphSegmentUserInput,
    IMSVidInputDevices,
    IMSVidOutputDevices,
    IMSVidPlaybackEvent,
    IMSVidInputDeviceEvent,
    IMSVidRect,
    IMSVidStreamBufferRecordingControl,
    IMSVidStreamBufferSink,
    IMSVidStreamBufferSink2,
    IMSVidStreamBufferSink3,
    IMSVidStreamBufferSinkEvent,
    IMSVidStreamBufferSinkEvent2,
    IMSVidStreamBufferSinkEvent3,
    IMSVidStreamBufferSinkEvent4,
    IMSVidStreamBufferSource,
    IMSVidStreamBufferSource2,
    IMSVidStreamBufferSourceEvent,
    IMSVidFilePlaybackEvent,
    IMSVidStreamBufferSourceEvent2,
    IMSVidStreamBufferSourceEvent3,
    IMSVidStreamBufferV2SourceEvent,
    IMSVidTunerEvent,
    IMSVidVMR9,
    IMSVidVRGraphSegment,
    IMSVidVideoRenderer2,
    IMSVidVideoRendererDevices,
    IMSVidVideoRendererEvent,
    IMSVidVideoRendererEvent2,
    IMSVidWebDVD,
    IMSVidWebDVD2,
    IMSVidWebDVDAdm,
    IMSVidWebDVDEvent,
    IMSVidXDS,
    IMSVidXDSEvent,
    IMSVidFeatureEvent,
    IMceBurnerControl,
    IMpeg2Data,
    IMpeg2Stream,
    IMpeg2TableFilter,
    IPAT,
    IPBDAAttributesDescriptor,
    IPBDAEntitlementDescriptor,
    IPBDASiParser,
    IPBDA_EIT,
    IPBDA_Services,
    IPMT,
    IPSITables,
    IPTFilterLicenseRenewal,
    IPersistTuneXml,
    IPersistTuneXmlUtility,
    IPersistTuneXmlUtility2,
    IRegisterTuner,
    ISBE2Crossbar,
    ISBE2EnumStream,
    ISBE2FileScan,
    ISBE2GlobalEvent,
    ISBE2GlobalEvent2,
    ISBE2MediaTypeProfile,
    ISBE2SpanningEvent,
    ISBE2StreamMap,
    ISCTE_EAS,
    ISIInbandEPG,
    ISIInbandEPGEvent,
    IScanningTuner,
    ITuner,
    IScanningTunerEx,
    ISectionList,
    IServiceLocationDescriptor,
    IStreamBufferConfigure,
    IStreamBufferConfigure2,
    IStreamBufferConfigure3,
    IStreamBufferDataCounters,
    IStreamBufferInitialize,
    IStreamBufferMediaSeeking2,
    IStreamBufferMediaSeeking,
    IMediaSeeking,
    IStreamBufferRecComp,
    IStreamBufferRecordControl,
    IStreamBufferRecordingAttribute,
    IStreamBufferSink,
    IStreamBufferSink2,
    IStreamBufferSink3,
    IStreamBufferSource,
    ITSDT,
    ITuneRequestInfo,
    ITuneRequestInfoEx,
    ITunerCap,
    ITunerCapEx,
    ITuningSpaceContainer,
    ITuningSpaces,
    IXDSCodec,
    IXDSCodecConfig,
    IXDSToRat
)]
#[derive(Default)]
struct DirectShowTvContractMock {
    invocations: AtomicUsize,
}

impl DirectShowTvContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(DirectShowTvContractMock_Impl);

impl IATSCChannelTuneRequest_Impl for DirectShowTvContractMock_Impl {
    fn MinorChannel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinorChannel(&self, minorchannel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IChannelTuneRequest_Impl for DirectShowTvContractMock_Impl {
    fn Channel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetChannel(&self, channel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITuneRequest_Impl for DirectShowTvContractMock_Impl {
    fn TuningSpace(&self) -> windows_core::Result<ITuningSpace> {
        self.not_implemented()
    }
    fn Components(&self) -> windows_core::Result<IComponents> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ITuneRequest> {
        self.not_implemented()
    }
    fn Locator(&self) -> windows_core::Result<ILocator> {
        self.not_implemented()
    }
    fn SetLocator(&self, locator: windows_core::Ref<'_, ILocator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IATSCComponentType_Impl for DirectShowTvContractMock_Impl {
    fn Flags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetFlags(&self, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMPEG2ComponentType_Impl for DirectShowTvContractMock_Impl {
    fn StreamType(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::MPEG2StreamType> {
        self.not_implemented()
    }
    fn SetStreamType(&self, mp2streamtype: windows::Win32::Media::DirectShow::MPEG2StreamType) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ILanguageComponentType_Impl for DirectShowTvContractMock_Impl {
    fn LangID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLangID(&self, langid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComponentType_Impl for DirectShowTvContractMock_Impl {
    fn Category(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::ComponentCategory> {
        self.not_implemented()
    }
    fn SetCategory(&self, category: windows::Win32::Media::DirectShow::ComponentCategory) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MediaMajorType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMediaMajorType(&self, mediamajortype: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _MediaMajorType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Set_MediaMajorType(&self, mediamajortypeguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MediaSubType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMediaSubType(&self, mediasubtype: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _MediaSubType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Set_MediaSubType(&self, mediasubtypeguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MediaFormatType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMediaFormatType(&self, mediaformattype: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _MediaFormatType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Set_MediaFormatType(&self, mediaformattypeguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MediaType(&self) -> windows_core::Result<windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE> {
        self.not_implemented()
    }
    fn SetMediaType(&self, mediatype: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IComponentType> {
        self.not_implemented()
    }
}

impl IATSCLocator_Impl for DirectShowTvContractMock_Impl {
    fn PhysicalChannel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPhysicalChannel(&self, physicalchannel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TSID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTSID(&self, tsid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDigitalLocator_Impl for DirectShowTvContractMock_Impl {
}

impl ILocator_Impl for DirectShowTvContractMock_Impl {
    fn CarrierFrequency(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCarrierFrequency(&self, frequency: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InnerFEC(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::FECMethod> {
        self.not_implemented()
    }
    fn SetInnerFEC(&self, fec: windows::Win32::Media::DirectShow::FECMethod) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InnerFECRate(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::BinaryConvolutionCodeRate> {
        self.not_implemented()
    }
    fn SetInnerFECRate(&self, fec: windows::Win32::Media::DirectShow::BinaryConvolutionCodeRate) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OuterFEC(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::FECMethod> {
        self.not_implemented()
    }
    fn SetOuterFEC(&self, fec: windows::Win32::Media::DirectShow::FECMethod) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OuterFECRate(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::BinaryConvolutionCodeRate> {
        self.not_implemented()
    }
    fn SetOuterFECRate(&self, fec: windows::Win32::Media::DirectShow::BinaryConvolutionCodeRate) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Modulation(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::ModulationType> {
        self.not_implemented()
    }
    fn SetModulation(&self, modulation: windows::Win32::Media::DirectShow::ModulationType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SymbolRate(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSymbolRate(&self, rate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ILocator> {
        self.not_implemented()
    }
}

impl IATSCLocator2_Impl for DirectShowTvContractMock_Impl {
    fn ProgramNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetProgramNumber(&self, programnumber: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IATSCTuningSpace_Impl for DirectShowTvContractMock_Impl {
    fn MinMinorChannel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinMinorChannel(&self, newminminorchannelval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxMinorChannel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxMinorChannel(&self, newmaxminorchannelval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MinPhysicalChannel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinPhysicalChannel(&self, newminphysicalchannelval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxPhysicalChannel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxPhysicalChannel(&self, newmaxphysicalchannelval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAnalogTVTuningSpace_Impl for DirectShowTvContractMock_Impl {
    fn MinChannel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinChannel(&self, newminchannelval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxChannel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxChannel(&self, newmaxchannelval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InputType(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::TunerInputType> {
        self.not_implemented()
    }
    fn SetInputType(&self, newinputtypeval: windows::Win32::Media::DirectShow::TunerInputType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CountryCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCountryCode(&self, newcountrycodeval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITuningSpace_Impl for DirectShowTvContractMock_Impl {
    fn UniqueName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetUniqueName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FriendlyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFriendlyName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CLSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn NetworkType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetNetworkType(&self, networktypeguid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _NetworkType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Set_NetworkType(&self, networktypeguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateTuneRequest(&self) -> windows_core::Result<ITuneRequest> {
        self.not_implemented()
    }
    fn EnumCategoryGUIDs(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumGUID> {
        self.not_implemented()
    }
    fn EnumDeviceMonikers(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumMoniker> {
        self.not_implemented()
    }
    fn DefaultPreferredComponentTypes(&self) -> windows_core::Result<IComponentTypes> {
        self.not_implemented()
    }
    fn SetDefaultPreferredComponentTypes(&self, newcomponenttypes: windows_core::Ref<'_, IComponentTypes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FrequencyMapping(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFrequencyMapping(&self, mapping: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefaultLocator(&self) -> windows_core::Result<ILocator> {
        self.not_implemented()
    }
    fn SetDefaultLocator(&self, locatorval: windows_core::Ref<'_, ILocator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ITuningSpace> {
        self.not_implemented()
    }
}

impl IATSC_EIT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSourceId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetProtocolVersion(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordEventId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordStartTime(&self, dwrecordindex: u32) -> windows_core::Result<MPEG_DATE_AND_TIME> {
        self.not_implemented()
    }
    fn GetRecordEtmLocation(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordDuration(&self, dwrecordindex: u32) -> windows_core::Result<MPEG_TIME> {
        self.not_implemented()
    }
    fn GetRecordTitleText(&self, dwrecordindex: u32, pdwlength: *mut u32, pptext: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IATSC_ETT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetProtocolVersion(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetEtmId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExtendedMessageText(&self, pdwlength: *mut u32, pptext: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IATSC_MGT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetProtocolVersion(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordType(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordTypePid(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordVersionNumber(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self, pdwval: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IATSC_STT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProtocolVersion(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSystemTime(&self) -> windows_core::Result<MPEG_DATE_AND_TIME> {
        self.not_implemented()
    }
    fn GetGpsUtcOffset(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetDaylightSavings(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IATSC_VCT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTransportStreamId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetProtocolVersion(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordName(&self, dwrecordindex: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetRecordMajorChannelNumber(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordMinorChannelNumber(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordModulationMode(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordCarrierFrequency(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordTransportStreamId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordProgramNumber(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordEtmLocation(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordIsAccessControlledBitSet(&self, dwrecordindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetRecordIsHiddenBitSet(&self, dwrecordindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetRecordIsPathSelectBitSet(&self, dwrecordindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetRecordIsOutOfBandBitSet(&self, dwrecordindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetRecordIsHideGuideBitSet(&self, dwrecordindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetRecordServiceType(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordSourceId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self, pdwval: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAnalogAudioComponentType_Impl for DirectShowTvContractMock_Impl {
    fn AnalogAudioMode(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::TVAudioMode> {
        self.not_implemented()
    }
    fn SetAnalogAudioMode(&self, mode: windows::Win32::Media::DirectShow::TVAudioMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAnalogLocator_Impl for DirectShowTvContractMock_Impl {
    fn VideoStandard(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::AnalogVideoStandard> {
        self.not_implemented()
    }
    fn SetVideoStandard(&self, avs: windows::Win32::Media::DirectShow::AnalogVideoStandard) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAnalogRadioTuningSpace_Impl for DirectShowTvContractMock_Impl {
    fn MinFrequency(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinFrequency(&self, newminfrequencyval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxFrequency(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxFrequency(&self, newmaxfrequencyval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Step(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetStep(&self, newstepval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAnalogRadioTuningSpace2_Impl for DirectShowTvContractMock_Impl {
    fn CountryCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCountryCode(&self, newcountrycodeval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAtscContentAdvisoryDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRatingRegionCount(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordRatingRegion(&self, bindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordRatedDimensions(&self, bindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordRatingDimension(&self, bindexouter: u8, bindexinner: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordRatingValue(&self, bindexouter: u8, bindexinner: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordRatingDescriptionText(&self, bindex: u8, pblength: *mut u8, pptext: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAtscPsipParser_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, punkmpeg2data: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPAT(&self) -> windows_core::Result<IPAT> {
        self.not_implemented()
    }
    fn GetCAT(&self, dwtimeout: u32) -> windows_core::Result<ICAT> {
        self.not_implemented()
    }
    fn GetPMT(&self, pid: u16, pwprogramnumber: *const u16) -> windows_core::Result<IPMT> {
        self.not_implemented()
    }
    fn GetTSDT(&self) -> windows_core::Result<ITSDT> {
        self.not_implemented()
    }
    fn GetMGT(&self) -> windows_core::Result<IATSC_MGT> {
        self.not_implemented()
    }
    fn GetVCT(&self, tableid: u8, fgetnexttable: windows_core::BOOL) -> windows_core::Result<IATSC_VCT> {
        self.not_implemented()
    }
    fn GetEIT(&self, pid: u16, pwsourceid: *const u16, dwtimeout: u32) -> windows_core::Result<IATSC_EIT> {
        self.not_implemented()
    }
    fn GetETT(&self, pid: u16, wsourceid: *const u16, pweventid: *const u16) -> windows_core::Result<IATSC_ETT> {
        self.not_implemented()
    }
    fn GetSTT(&self) -> windows_core::Result<IATSC_STT> {
        self.not_implemented()
    }
    fn GetEAS(&self, pid: u16) -> windows_core::Result<ISCTE_EAS> {
        self.not_implemented()
    }
}

impl IAttributeGet_Impl for DirectShowTvContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetAttribIndexed(&self, lindex: i32, pguidattribute: *mut windows_core::GUID, pbattribute: *mut u8, pdwattributelength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttrib(&self, guidattribute: &windows_core::GUID, pbattribute: *mut u8, pdwattributelength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAttributeSet_Impl for DirectShowTvContractMock_Impl {
    fn SetAttrib(&self, guidattribute: &windows_core::GUID, pbattribute: *const u8, dwattributelength: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAuxInTuningSpace2_Impl for DirectShowTvContractMock_Impl {
    fn CountryCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCountryCode(&self, newcountrycodeval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAuxInTuningSpace_Impl for DirectShowTvContractMock_Impl {
}

impl IBDAComparable_Impl for DirectShowTvContractMock_Impl {
    fn CompareExact(&self, compareto: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CompareEquivalent(&self, compareto: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>, dwflags: u32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn HashExact(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn HashExactIncremental(&self, partialresult: i64) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn HashEquivalent(&self, dwflags: u32) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn HashEquivalentIncremental(&self, partialresult: i64, dwflags: u32) -> windows_core::Result<i64> {
        self.not_implemented()
    }
}

impl IBDACreateTuneRequestEx_Impl for DirectShowTvContractMock_Impl {
    fn CreateTuneRequestEx(&self, tunerequestiid: *const windows_core::GUID) -> windows_core::Result<ITuneRequest> {
        self.not_implemented()
    }
}

impl IBDA_TIF_REGISTRATION_Impl for DirectShowTvContractMock_Impl {
    fn RegisterTIFEx(&self, ptifinputpin: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IPin>, ppvregistrationcontext: *mut u32, ppmpeg2datacontrol: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterTIF(&self, pvregistrationcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICAT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterForNextTable(&self, hnexttableavailable: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextTable(&self, dwtimeout: u32) -> windows_core::Result<ICAT> {
        self.not_implemented()
    }
    fn RegisterForWhenCurrent(&self, hnexttableiscurrent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertNextToCurrent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICaptionServiceDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetNumberOfServices(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLanguageCode(&self, bindex: u8, langcode: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCaptionServiceNumber(&self, bindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCCType(&self, bindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetEasyReader(&self, bindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetWideAspectRatio(&self, bindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
}

impl IChannelIDTuneRequest_Impl for DirectShowTvContractMock_Impl {
    fn ChannelID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetChannelID(&self, channelid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComponent_Impl for DirectShowTvContractMock_Impl {
    fn Type(&self) -> windows_core::Result<IComponentType> {
        self.not_implemented()
    }
    fn SetType(&self, ct: windows_core::Ref<'_, IComponentType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DescLangID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDescLangID(&self, langid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::ComponentStatus> {
        self.not_implemented()
    }
    fn SetStatus(&self, status: windows::Win32::Media::DirectShow::ComponentStatus) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, description: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IComponent> {
        self.not_implemented()
    }
}

impl IComponentTypes_Impl for DirectShowTvContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn EnumComponentTypes(&self) -> windows_core::Result<IEnumComponentTypes> {
        self.not_implemented()
    }
    fn get_Item(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IComponentType> {
        self.not_implemented()
    }
    fn put_Item(&self, index: &windows::Win32::System::Variant::VARIANT, componenttype: windows_core::Ref<'_, IComponentType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Add(&self, componenttype: windows_core::Ref<'_, IComponentType>) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Remove(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IComponentTypes> {
        self.not_implemented()
    }
}

impl IComponents_Impl for DirectShowTvContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn EnumComponents(&self) -> windows_core::Result<IEnumComponents> {
        self.not_implemented()
    }
    fn get_Item(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IComponent> {
        self.not_implemented()
    }
    fn Add(&self, component: windows_core::Ref<'_, IComponent>) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Remove(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IComponents> {
        self.not_implemented()
    }
    fn put_Item(&self, index: &windows::Win32::System::Variant::VARIANT, ppcomponent: windows_core::Ref<'_, IComponent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComponentsOld_Impl for DirectShowTvContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn EnumComponents(&self) -> windows_core::Result<IEnumComponents> {
        self.not_implemented()
    }
    fn get_Item(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IComponent> {
        self.not_implemented()
    }
    fn Add(&self, component: windows_core::Ref<'_, IComponent>) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Remove(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IComponents> {
        self.not_implemented()
    }
}

impl ICreatePropBagOnRegKey_Impl for DirectShowTvContractMock_Impl {
    fn Create(&self, hkey: windows::Win32::System::Registry::HKEY, subkey: &windows_core::PCWSTR, uloptions: u32, samdesired: u32, iid: *const windows_core::GUID, ppbag: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDTFilter_Impl for DirectShowTvContractMock_Impl {
    fn EvalRatObjOK(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn GetCurrRating(&self, pensystem: *mut EnTvRat_System, penrating: *mut EnTvRat_GenericLevel, plbfenattr: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_BlockedRatingAttributes(&self, ensystem: EnTvRat_System, enlevel: EnTvRat_GenericLevel) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn put_BlockedRatingAttributes(&self, ensystem: EnTvRat_System, enlevel: EnTvRat_GenericLevel, lbfattrs: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BlockUnRated(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetBlockUnRated(&self, fblockunratedshows: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BlockUnRatedDelay(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBlockUnRatedDelay(&self, msecsdelaybeforeblock: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDTFilter2_Impl for DirectShowTvContractMock_Impl {
    fn ChallengeUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCurrLicenseExpDate(&self, prottype: *const ProtType) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetLastErrorCode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDTFilter3_Impl for DirectShowTvContractMock_Impl {
    fn GetProtectionType(&self) -> windows_core::Result<ProtType> {
        self.not_implemented()
    }
    fn LicenseHasExpirationDate(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetRights(&self, bstrrights: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDTFilterConfig_Impl for DirectShowTvContractMock_Impl {
    fn GetSecureChannelObject(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IDTFilterLicenseRenewal_Impl for DirectShowTvContractMock_Impl {
    fn GetLicenseRenewalData(&self, ppwszfilename: *mut windows_core::PWSTR, ppwszexpiredkid: *mut windows_core::PWSTR, ppwsztunerid: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVBSLocator_Impl for DirectShowTvContractMock_Impl {
    fn SignalPolarisation(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::Polarisation> {
        self.not_implemented()
    }
    fn SetSignalPolarisation(&self, polarisationval: windows::Win32::Media::DirectShow::Polarisation) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WestPosition(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetWestPosition(&self, westlongitude: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OrbitalPosition(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetOrbitalPosition(&self, longitude: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Azimuth(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAzimuth(&self, azimuth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Elevation(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetElevation(&self, elevation: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVBSLocator2_Impl for DirectShowTvContractMock_Impl {
    fn DiseqLNBSource(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::LNB_Source> {
        self.not_implemented()
    }
    fn SetDiseqLNBSource(&self, diseqlnbsourceval: windows::Win32::Media::DirectShow::LNB_Source) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalOscillatorOverrideLow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLocalOscillatorOverrideLow(&self, localoscillatoroverridelowval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalOscillatorOverrideHigh(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLocalOscillatorOverrideHigh(&self, localoscillatoroverridehighval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalLNBSwitchOverride(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLocalLNBSwitchOverride(&self, locallnbswitchoverrideval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalSpectralInversionOverride(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::SpectralInversion> {
        self.not_implemented()
    }
    fn SetLocalSpectralInversionOverride(&self, localspectralinversionoverrideval: windows::Win32::Media::DirectShow::SpectralInversion) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignalRollOff(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::RollOff> {
        self.not_implemented()
    }
    fn SetSignalRollOff(&self, rolloffval: windows::Win32::Media::DirectShow::RollOff) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignalPilot(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::Pilot> {
        self.not_implemented()
    }
    fn SetSignalPilot(&self, pilotval: windows::Win32::Media::DirectShow::Pilot) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVBSTuningSpace_Impl for DirectShowTvContractMock_Impl {
    fn LowOscillator(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLowOscillator(&self, lowoscillator: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HighOscillator(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHighOscillator(&self, highoscillator: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LNBSwitch(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLNBSwitch(&self, lnbswitch: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InputRange(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetInputRange(&self, inputrange: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SpectralInversion(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::SpectralInversion> {
        self.not_implemented()
    }
    fn SetSpectralInversion(&self, spectralinversionval: windows::Win32::Media::DirectShow::SpectralInversion) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVBTuningSpace2_Impl for DirectShowTvContractMock_Impl {
    fn NetworkID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetNetworkID(&self, networkid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVBTuningSpace_Impl for DirectShowTvContractMock_Impl {
    fn SystemType(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::DVBSystemType> {
        self.not_implemented()
    }
    fn SetSystemType(&self, systype: windows::Win32::Media::DirectShow::DVBSystemType) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVBTLocator_Impl for DirectShowTvContractMock_Impl {
    fn Bandwidth(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBandwidth(&self, bandwidthval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LPInnerFEC(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::FECMethod> {
        self.not_implemented()
    }
    fn SetLPInnerFEC(&self, fec: windows::Win32::Media::DirectShow::FECMethod) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LPInnerFECRate(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::BinaryConvolutionCodeRate> {
        self.not_implemented()
    }
    fn SetLPInnerFECRate(&self, fec: windows::Win32::Media::DirectShow::BinaryConvolutionCodeRate) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HAlpha(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::HierarchyAlpha> {
        self.not_implemented()
    }
    fn SetHAlpha(&self, alpha: windows::Win32::Media::DirectShow::HierarchyAlpha) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Guard(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::GuardInterval> {
        self.not_implemented()
    }
    fn SetGuard(&self, gi: windows::Win32::Media::DirectShow::GuardInterval) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Mode(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::TransmissionMode> {
        self.not_implemented()
    }
    fn SetMode(&self, mode: windows::Win32::Media::DirectShow::TransmissionMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OtherFrequencyInUse(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetOtherFrequencyInUse(&self, otherfrequencyinuseval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVBTLocator2_Impl for DirectShowTvContractMock_Impl {
    fn PhysicalLayerPipeId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPhysicalLayerPipeId(&self, physicallayerpipeidval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVBTuneRequest_Impl for DirectShowTvContractMock_Impl {
    fn ONID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetONID(&self, onid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TSID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTSID(&self, tsid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSID(&self, sid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVB_BAT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetBouquetId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32, ppdescriptor: *const Option<IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordTransportStreamId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordOriginalNetworkId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterForNextTable(&self, hnexttableavailable: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextTable(&self) -> windows_core::Result<IDVB_BAT> {
        self.not_implemented()
    }
    fn RegisterForWhenCurrent(&self, hnexttableiscurrent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertNextToCurrent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVB_DIT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransitionFlag(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IDVB_EIT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetServiceId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetTransportStreamId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetOriginalNetworkId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetSegmentLastSectionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLastTableId(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordEventId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordStartTime(&self, dwrecordindex: u32) -> windows_core::Result<MPEG_DATE_AND_TIME> {
        self.not_implemented()
    }
    fn GetRecordDuration(&self, dwrecordindex: u32) -> windows_core::Result<MPEG_TIME> {
        self.not_implemented()
    }
    fn GetRecordRunningStatus(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordFreeCAMode(&self, dwrecordindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterForNextTable(&self, hnexttableavailable: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextTable(&self) -> windows_core::Result<IDVB_EIT> {
        self.not_implemented()
    }
    fn RegisterForWhenCurrent(&self, hnexttableiscurrent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertNextToCurrent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionHash(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IDVB_EIT2_Impl for DirectShowTvContractMock_Impl {
    fn GetSegmentInfo(&self, pbtid: *mut u8, pbsegment: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecordSection(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
}

impl IDVB_NIT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetNetworkId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordTransportStreamId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordOriginalNetworkId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterForNextTable(&self, hnexttableavailable: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextTable(&self) -> windows_core::Result<IDVB_NIT> {
        self.not_implemented()
    }
    fn RegisterForWhenCurrent(&self, hnexttableiscurrent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertNextToCurrent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionHash(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IDVB_RST_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordTransportStreamId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordOriginalNetworkId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordServiceId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordEventId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordRunningStatus(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
}

impl IDVB_SDT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTransportStreamId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetOriginalNetworkId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordServiceId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordEITScheduleFlag(&self, dwrecordindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetRecordEITPresentFollowingFlag(&self, dwrecordindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetRecordRunningStatus(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordFreeCAMode(&self, dwrecordindex: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterForNextTable(&self, hnexttableavailable: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextTable(&self) -> windows_core::Result<IDVB_SDT> {
        self.not_implemented()
    }
    fn RegisterForWhenCurrent(&self, hnexttableiscurrent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertNextToCurrent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionHash(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IDVB_SIT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordServiceId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordRunningStatus(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterForNextTable(&self, hnexttableavailable: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextTable(&self, dwtimeout: u32) -> windows_core::Result<IDVB_SIT> {
        self.not_implemented()
    }
    fn RegisterForWhenCurrent(&self, hnexttableiscurrent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertNextToCurrent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDVB_ST_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDataLength(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetData(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
}

impl IDVB_TDT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUTCTime(&self) -> windows_core::Result<MPEG_DATE_AND_TIME> {
        self.not_implemented()
    }
}

impl IDVB_TOT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUTCTime(&self) -> windows_core::Result<MPEG_DATE_AND_TIME> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDigitalCableTuneRequest_Impl for DirectShowTvContractMock_Impl {
    fn MajorChannel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMajorChannel(&self, majorchannel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SourceID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSourceID(&self, sourceid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDigitalCableTuningSpace_Impl for DirectShowTvContractMock_Impl {
    fn MinMajorChannel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinMajorChannel(&self, newminmajorchannelval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxMajorChannel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxMajorChannel(&self, newmaxmajorchannelval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MinSourceID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinSourceID(&self, newminsourceidval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxSourceID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxSourceID(&self, newmaxsourceidval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvbCableDeliverySystemDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetFrequency(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFECOuter(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetModulation(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSymbolRate(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFECInner(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
}

impl IDvbComponentDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetStreamContent(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetComponentType(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetComponentTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLanguageCode(&self, pszcode: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IDvbContentDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordContentNibbles(&self, brecordindex: u8, pbvallevel1: *mut u8, pbvallevel2: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecordUserNibbles(&self, brecordindex: u8, pbval1: *mut u8, pbval2: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvbContentIdentifierDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordCrid(&self, brecordindex: u8, pbtype: *mut u8, pblocation: *mut u8, pblength: *mut u8, ppbbytes: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvbDataBroadcastDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetDataBroadcastID(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetComponentTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSelectorLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSelectorBytes(&self, pblen: *mut u8, pbval: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLangID(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTextLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetText(&self, pblen: *mut u8, pbval: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvbDataBroadcastIDDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetDataBroadcastID(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetIDSelectorBytes(&self, pblen: *mut u8, pbval: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvbDefaultAuthorityDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetDefaultAuthority(&self, pblength: *mut u8, ppbbytes: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvbExtendedEventDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetDescriptorNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLastDescriptorNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLanguageCode(&self, pszcode: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordItemW(&self, brecordindex: u8, convmode: DVB_STRCONV_MODE, pbstrdesc: *mut windows_core::BSTR, pbstritem: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConcatenatedItemW(&self, pfollowingdescriptor: windows_core::Ref<'_, IDvbExtendedEventDescriptor>, convmode: DVB_STRCONV_MODE, pbstrdesc: *mut windows_core::BSTR, pbstritem: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetConcatenatedTextW(&self, followingdescriptor: windows_core::Ref<'_, IDvbExtendedEventDescriptor>, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRecordItemRawBytes(&self, brecordindex: u8, ppbrawitem: *mut *mut u8, pbitemlength: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvbFrequencyListDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCodingType(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordCentreFrequency(&self, brecordindex: u8) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IDvbLinkageDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTSId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetONId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetServiceId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetLinkageType(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetPrivateDataLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetPrivateData(&self, pblen: *mut u8, pbdata: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvbLogicalChannel2Descriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetCountOfLists(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetListId(&self, blistindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetListNameW(&self, blistindex: u8, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetListCountryCode(&self, blistindex: u8, pszcode: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetListCountOfRecords(&self, bchannellistindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetListRecordServiceId(&self, blistindex: u8, brecordindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetListRecordLogicalChannelNumber(&self, blistindex: u8, brecordindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetListRecordLogicalChannelAndVisibility(&self, blistindex: u8, brecordindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
}

impl IDvbLogicalChannelDescriptor2_Impl for DirectShowTvContractMock_Impl {
    fn GetRecordLogicalChannelAndVisibility(&self, brecordindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
}

impl IDvbLogicalChannelDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordServiceId(&self, brecordindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordLogicalChannelNumber(&self, brecordindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
}

impl IDvbMultilingualServiceNameDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordLangId(&self, brecordindex: u8) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordServiceProviderNameW(&self, brecordindex: u8, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRecordServiceNameW(&self, brecordindex: u8, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IDvbNetworkNameDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetNetworkName(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetNetworkNameW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IDvbParentalRatingDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordRating(&self, brecordindex: u8, pszcountrycode: *mut u8, pbval: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDvbPrivateDataSpecifierDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetPrivateDataSpecifier(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IDvbSatelliteDeliverySystemDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetFrequency(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOrbitalPosition(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetWestEastFlag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetPolarization(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetModulation(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSymbolRate(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFECInner(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
}

impl IDvbServiceAttributeDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordServiceId(&self, brecordindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordNumericSelectionFlag(&self, brecordindex: u8) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetRecordVisibleServiceFlag(&self, brecordindex: u8) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IDvbServiceDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetServiceType(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetServiceProviderName(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetServiceProviderNameW(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetServiceName(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetProcessedServiceName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetServiceNameEmphasized(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IDvbServiceDescriptor2_Impl for DirectShowTvContractMock_Impl {
    fn GetServiceProviderNameW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetServiceNameW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IDvbServiceListDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordServiceId(&self, brecordindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordServiceType(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
}

impl IDvbShortEventDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLanguageCode(&self, pszcode: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventNameW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetTextW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IDvbSiParser_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, punkmpeg2data: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPAT(&self) -> windows_core::Result<IPAT> {
        self.not_implemented()
    }
    fn GetCAT(&self, dwtimeout: u32) -> windows_core::Result<ICAT> {
        self.not_implemented()
    }
    fn GetPMT(&self, pid: u16, pwprogramnumber: *const u16) -> windows_core::Result<IPMT> {
        self.not_implemented()
    }
    fn GetTSDT(&self) -> windows_core::Result<ITSDT> {
        self.not_implemented()
    }
    fn GetNIT(&self, tableid: u8, pwnetworkid: *const u16) -> windows_core::Result<IDVB_NIT> {
        self.not_implemented()
    }
    fn GetSDT(&self, tableid: u8, pwtransportstreamid: *const u16) -> windows_core::Result<IDVB_SDT> {
        self.not_implemented()
    }
    fn GetEIT(&self, tableid: u8, pwserviceid: *const u16) -> windows_core::Result<IDVB_EIT> {
        self.not_implemented()
    }
    fn GetBAT(&self, pwbouquetid: *const u16) -> windows_core::Result<IDVB_BAT> {
        self.not_implemented()
    }
    fn GetRST(&self, dwtimeout: u32) -> windows_core::Result<IDVB_RST> {
        self.not_implemented()
    }
    fn GetST(&self, pid: u16, dwtimeout: u32) -> windows_core::Result<IDVB_ST> {
        self.not_implemented()
    }
    fn GetTDT(&self) -> windows_core::Result<IDVB_TDT> {
        self.not_implemented()
    }
    fn GetTOT(&self) -> windows_core::Result<IDVB_TOT> {
        self.not_implemented()
    }
    fn GetDIT(&self, dwtimeout: u32) -> windows_core::Result<IDVB_DIT> {
        self.not_implemented()
    }
    fn GetSIT(&self, dwtimeout: u32) -> windows_core::Result<IDVB_SIT> {
        self.not_implemented()
    }
}

impl IDvbSiParser2_Impl for DirectShowTvContractMock_Impl {
    fn GetEIT2(&self, tableid: u8, pwserviceid: *const u16, pbsegment: *const u8) -> windows_core::Result<IDVB_EIT2> {
        self.not_implemented()
    }
}

impl IDvbSubtitlingDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordLangId(&self, brecordindex: u8) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordSubtitlingType(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordCompositionPageID(&self, brecordindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordAncillaryPageID(&self, brecordindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
}

impl IDvbTeletextDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordLangId(&self, brecordindex: u8) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordTeletextType(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordMagazineNumber(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordPageNumber(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
}

impl IDvbTerrestrial2DeliverySystemDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTagExtension(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCentreFrequency(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPLPId(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetT2SystemId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetMultipleInputMode(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetBandwidth(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetGuardInterval(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTransmissionMode(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCellId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetOtherFrequencyFlag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTFSFlag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
}

impl IDvbTerrestrialDeliverySystemDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCentreFrequency(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBandwidth(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetConstellation(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetHierarchyInformation(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCodeRateHPStream(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCodeRateLPStream(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetGuardInterval(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTransmissionMode(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetOtherFrequencyFlag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
}

impl IESCloseMmiEvent_Impl for DirectShowTvContractMock_Impl {
    fn GetDialogNumber(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IESEvent_Impl for DirectShowTvContractMock_Impl {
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

impl IESEventFactory_Impl for DirectShowTvContractMock_Impl {
    fn CreateESEvent(&self, pserviceprovider: windows_core::Ref<'_, windows_core::IUnknown>, dweventid: u32, guideventtype: &windows_core::GUID, dweventdatalength: u32, peventdata: *const u8, bstrbaseurl: &windows_core::BSTR, pinitcontext: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows::Win32::Media::DirectShow::IESEvent> {
        self.not_implemented()
    }
}

impl IESEventService_Impl for DirectShowTvContractMock_Impl {
    fn FireESEvent(&self, pesevent: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IESEvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IESEventServiceConfiguration_Impl for DirectShowTvContractMock_Impl {
    fn SetParent(&self, peventservice: windows_core::Ref<'_, IESEventService>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveParent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOwner(&self, pesevents: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IESEvents>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveOwner(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGraph(&self, pgraph: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IFilterGraph>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveGraph(&self, pgraph: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IFilterGraph>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IESFileExpiryDateEvent_Impl for DirectShowTvContractMock_Impl {
    fn GetTunerId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetExpiryDate(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetFinalExpiryDate(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetMaxRenewalCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsEntitlementTokenPresent(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn DoesExpireAfterFirstUse(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IESIsdbCasResponseEvent_Impl for DirectShowTvContractMock_Impl {
    fn GetRequestId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDataLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetResponseData(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IESLicenseRenewalResultEvent_Impl for DirectShowTvContractMock_Impl {
    fn GetCallersId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsRenewalSuccessful(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsCheckEntitlementCallRequired(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetDescrambledStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRenewalResultCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCASFailureCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRenewalHResult(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn GetEntitlementTokenLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEntitlementToken(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetExpiryDate(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IESOpenMmiEvent_Impl for DirectShowTvContractMock_Impl {
    fn GetDialogNumber(&self, pdialogrequest: *mut u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDialogType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetDialogData(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetDialogStringData(&self, pbstrbaseurl: *mut windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IESRequestTunerEvent_Impl for DirectShowTvContractMock_Impl {
    fn GetPriority(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetReason(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetConsequences(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetEstimatedTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IESValueUpdatedEvent_Impl for DirectShowTvContractMock_Impl {
    fn GetValueNames(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IETFilter_Impl for DirectShowTvContractMock_Impl {
    fn EvalRatObjOK(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn GetCurrRating(&self, pensystem: *mut EnTvRat_System, penrating: *mut EnTvRat_GenericLevel, plbfenattr: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrLicenseExpDate(&self, prottype: *const ProtType) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetLastErrorCode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRecordingOn(&self, frecstate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IETFilterConfig_Impl for DirectShowTvContractMock_Impl {
    fn InitLicense(&self, licenseid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSecureChannelObject(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IEnumComponentTypes_Impl for DirectShowTvContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<IComponentType>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumComponentTypes> {
        self.not_implemented()
    }
}

impl IEnumComponents_Impl for DirectShowTvContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<IComponent>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumComponents> {
        self.not_implemented()
    }
}

impl IEnumGuideDataProperties_Impl for DirectShowTvContractMock_Impl {
    fn Next(&self, celt: u32, ppprop: windows_core::OutRef<'_, IGuideDataProperty>, pcelt: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumGuideDataProperties> {
        self.not_implemented()
    }
}

impl IEnumMSVidGraphSegment_Impl for DirectShowTvContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: windows_core::OutRef<'_, IMSVidGraphSegment>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumMSVidGraphSegment> {
        self.not_implemented()
    }
}

impl IEnumStreamBufferRecordingAttrib_Impl for DirectShowTvContractMock_Impl {
    fn Next(&self, crequest: u32, pstreambufferattribute: *mut STREAMBUFFER_ATTRIBUTE, pcreceived: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, crecords: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumStreamBufferRecordingAttrib> {
        self.not_implemented()
    }
}

impl IEnumTuneRequests_Impl for DirectShowTvContractMock_Impl {
    fn Next(&self, celt: u32, ppprop: windows_core::OutRef<'_, ITuneRequest>, pcelt: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumTuneRequests> {
        self.not_implemented()
    }
}

impl IEnumTuningSpaces_Impl for DirectShowTvContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<ITuningSpace>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumTuningSpaces> {
        self.not_implemented()
    }
}

impl IEvalRat_Impl for DirectShowTvContractMock_Impl {
    fn get_BlockedRatingAttributes(&self, ensystem: EnTvRat_System, enlevel: EnTvRat_GenericLevel) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn put_BlockedRatingAttributes(&self, ensystem: EnTvRat_System, enlevel: EnTvRat_GenericLevel, lbfattrs: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BlockUnRated(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetBlockUnRated(&self, fblockunratedshows: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MostRestrictiveRating(&self, ensystem1: EnTvRat_System, enenlevel1: EnTvRat_GenericLevel, lbfenattr1: i32, ensystem2: EnTvRat_System, enenlevel2: EnTvRat_GenericLevel, lbfenattr2: i32, pensystem: *mut EnTvRat_System, penenlevel: *mut EnTvRat_GenericLevel, plbfenattr: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TestRating(&self, enshowsystem: EnTvRat_System, enshowlevel: EnTvRat_GenericLevel, lbfenshowattributes: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGenericDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, pbdesc: *const u8, bcount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetBody(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
}

impl IGenericDescriptor2_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, pbdesc: *const u8, wcount: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
}

impl IGpnvsCommonBase_Impl for DirectShowTvContractMock_Impl {
    fn GetValueUpdateName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IGuideData_Impl for DirectShowTvContractMock_Impl {
    fn GetServices(&self) -> windows_core::Result<IEnumTuneRequests> {
        self.not_implemented()
    }
    fn GetServiceProperties(&self, ptunerequest: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<IEnumGuideDataProperties> {
        self.not_implemented()
    }
    fn GetGuideProgramIDs(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn GetProgramProperties(&self, varprogramdescriptionid: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IEnumGuideDataProperties> {
        self.not_implemented()
    }
    fn GetScheduleEntryIDs(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn GetScheduleEntryProperties(&self, varscheduleentrydescriptionid: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IEnumGuideDataProperties> {
        self.not_implemented()
    }
}

impl IGuideDataEvent_Impl for DirectShowTvContractMock_Impl {
    fn GuideDataAcquired(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProgramChanged(&self, varprogramdescriptionid: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ServiceChanged(&self, varservicedescriptionid: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScheduleEntryChanged(&self, varscheduleentrydescriptionid: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProgramDeleted(&self, varprogramdescriptionid: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ServiceDeleted(&self, varservicedescriptionid: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScheduleDeleted(&self, varscheduleentrydescriptionid: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGuideDataLoader_Impl for DirectShowTvContractMock_Impl {
    fn Init(&self, pguidestore: windows_core::Ref<'_, IGuideData>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Terminate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGuideDataProperty_Impl for DirectShowTvContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Language(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IISDB_BIT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetOriginalNetworkId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetBroadcastViewPropriety(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordBroadcasterId(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionHash(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IISDB_CDT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>, bsectionnumber: u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetDownloadDataId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetSectionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetOriginalNetworkId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetDataType(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSizeOfDataModule(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDataModule(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetVersionHash(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IISDB_EMM_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTableIdExtension(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetDataBytes(&self, pwbufferlength: *mut u16, pbbuffer: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSharedEmmMessage(&self, pwlength: *mut u16, ppbmessage: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIndividualEmmMessage(&self, punknown: windows_core::Ref<'_, windows_core::IUnknown>, pwlength: *mut u16, ppbmessage: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionHash(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IISDB_LDT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetOriginalServiceId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetTransportStreamId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetOriginalNetworkId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptionId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionHash(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IISDB_NBIT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetOriginalNetworkId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordInformationId(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordInformationType(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordDescriptionBodyLocation(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordMessageSectionNumber(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordUserDefined(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordNumberOfKeys(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordKeys(&self, dwrecordindex: u32) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionHash(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IISDB_SDT_Impl for DirectShowTvContractMock_Impl {
    fn GetRecordEITUserDefinedFlags(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
}

impl IISDB_SDTT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTableIdExt(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetTransportStreamId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetOriginalNetworkId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetServiceId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordGroup(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordTargetVersion(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordNewVersion(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordDownloadLevel(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordVersionIndicator(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordScheduleTimeShiftInformation(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordCountOfSchedules(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordStartTimeByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<MPEG_DATE_AND_TIME> {
        self.not_implemented()
    }
    fn GetRecordDurationByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<MPEG_TIME> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionHash(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IIsdbAudioComponentDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetStreamContent(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetComponentType(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetComponentTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetStreamType(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSimulcastGroupTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetESMultiLingualFlag(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetMainComponentFlag(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetQualityIndicator(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSamplingRate(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLanguageCode(&self, pszcode: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLanguageCode2(&self, pszcode: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IIsdbCAContractInformationDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCASystemId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetCAUnitId(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordComponentTag(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetContractVerificationInfoLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetContractVerificationInfo(&self, bbuflength: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetFeeNameW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IIsdbCADescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCASystemId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetReservedBits(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCAPID(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetPrivateDataBytes(&self, pbbufferlength: *mut u8, pbbuffer: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IIsdbCAServiceDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCASystemId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetCABroadcasterGroupId(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetMessageControl(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetServiceIds(&self, pbnumserviceids: *mut u8, pwserviceids: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IIsdbComponentGroupDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetComponentGroupType(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordGroupId(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordNumberOfCAUnit(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordCAUnitCAUnitId(&self, brecordindex: u8, bcaunitindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordCAUnitNumberOfComponents(&self, brecordindex: u8, bcaunitindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordCAUnitComponentTag(&self, brecordindex: u8, bcaunitindex: u8, bcomponentindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordTotalBitRate(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordTextW(&self, brecordindex: u8, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IIsdbDataContentDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetDataComponentId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetEntryComponent(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSelectorLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSelectorBytes(&self, bbuflength: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordComponentRef(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLanguageCode(&self, pszcode: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IIsdbDigitalCopyControlDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCopyControl(&self, pbdigitalrecordingcontroldata: *mut u8, pbcopycontroltype: *mut u8, pbapscontroldata: *mut u8, pbmaximumbitrate: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordCopyControl(&self, brecordindex: u8, pbcomponenttag: *mut u8, pbdigitalrecordingcontroldata: *mut u8, pbcopycontroltype: *mut u8, pbapscontroldata: *mut u8, pbmaximumbitrate: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IIsdbDownloadContentDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetFlags(&self, pfreboot: *mut windows_core::BOOL, pfaddon: *mut windows_core::BOOL, pfcompatibility: *mut windows_core::BOOL, pfmoduleinfo: *mut windows_core::BOOL, pftextinfo: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetComponentSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDownloadId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTimeOutValueDII(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLeakRate(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetComponentTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCompatiblityDescriptorLength(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetCompatiblityDescriptor(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordModuleId(&self, wrecordindex: u16) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordModuleSize(&self, wrecordindex: u16) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordModuleInfoLength(&self, wrecordindex: u16) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordModuleInfo(&self, wrecordindex: u16) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
    fn GetTextLanguageCode(&self, szcode: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IIsdbEmergencyInformationDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetServiceId(&self, brecordindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetStartEndFlag(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSignalLevel(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetAreaCode(&self, brecordindex: u8, ppwval: *mut *mut u16, pbnumareacodes: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IIsdbEventGroupDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetGroupType(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordEvent(&self, brecordindex: u8, pwserviceid: *mut u16, pweventid: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfRefRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRefRecordEvent(&self, brecordindex: u8, pworiginalnetworkid: *mut u16, pwtransportstreamid: *mut u16, pwserviceid: *mut u16, pweventid: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IIsdbHierarchicalTransmissionDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetFutureUse1(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetQualityLevel(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetFutureUse2(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetReferencePid(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
}

impl IIsdbLogoTransmissionDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLogoTransmissionType(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLogoId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetLogoVersion(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetDownloadDataId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetLogoCharW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IIsdbSIParameterDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetParameterVersion(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetUpdateTime(&self) -> windows_core::Result<MPEG_DATE> {
        self.not_implemented()
    }
    fn GetRecordNumberOfTable(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTableId(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTableDescriptionLength(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTableDescriptionBytes(&self, brecordindex: u8, pbbufferlength: *mut u8, pbbuffer: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IIsdbSeriesDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSeriesId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRepeatLabel(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetProgramPattern(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetExpireDate(&self, pfvalid: *mut windows_core::BOOL, pmdtval: *mut MPEG_DATE_AND_TIME) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEpisodeNumber(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetLastEpisodeNumber(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetSeriesNameW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IIsdbSiParser2_Impl for DirectShowTvContractMock_Impl {
    fn GetSDT(&self, tableid: u8, pwtransportstreamid: *const u16) -> windows_core::Result<IISDB_SDT> {
        self.not_implemented()
    }
    fn GetBIT(&self, tableid: u8, pworiginalnetworkid: *const u16) -> windows_core::Result<IISDB_BIT> {
        self.not_implemented()
    }
    fn GetNBIT(&self, tableid: u8, pworiginalnetworkid: *const u16) -> windows_core::Result<IISDB_NBIT> {
        self.not_implemented()
    }
    fn GetLDT(&self, tableid: u8, pworiginalserviceid: *const u16) -> windows_core::Result<IISDB_LDT> {
        self.not_implemented()
    }
    fn GetSDTT(&self, tableid: u8, pwtableidext: *const u16) -> windows_core::Result<IISDB_SDTT> {
        self.not_implemented()
    }
    fn GetCDT(&self, tableid: u8, bsectionnumber: u8, pwdownloaddataid: *const u16) -> windows_core::Result<IISDB_CDT> {
        self.not_implemented()
    }
    fn GetEMM(&self, pid: u16, wtableidext: u16) -> windows_core::Result<IISDB_EMM> {
        self.not_implemented()
    }
}

impl IIsdbTSInformationDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRemoteControlKeyId(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTSNameW(&self, convmode: DVB_STRCONV_MODE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordTransmissionTypeInfo(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordNumberOfServices(&self, brecordindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordServiceIdByIndex(&self, brecordindex: u8, bserviceindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
}

impl IIsdbTerrestrialDeliverySystemDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetAreaCode(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetGuardInterval(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetTransmissionMode(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordFrequency(&self, brecordindex: u8) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMPEG2Component_Impl for DirectShowTvContractMock_Impl {
    fn PID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPID(&self, pid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PCRPID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPCRPID(&self, pcrpid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProgramNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetProgramNumber(&self, programnumber: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMPEG2TuneRequest_Impl for DirectShowTvContractMock_Impl {
    fn TSID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTSID(&self, tsid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProgNo(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetProgNo(&self, progno: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMPEG2TuneRequestFactory_Impl for DirectShowTvContractMock_Impl {
    fn CreateTuneRequest(&self, tuningspace: windows_core::Ref<'_, ITuningSpace>) -> windows_core::Result<IMPEG2TuneRequest> {
        self.not_implemented()
    }
}

impl IMPEG2_TIF_CONTROL_Impl for DirectShowTvContractMock_Impl {
    fn RegisterTIF(&self, punktif: windows_core::Ref<'_, windows_core::IUnknown>, ppvregistrationcontext: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterTIF(&self, pvregistrationcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPIDs(&self, ulcpids: u32, pulpids: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePIDs(&self, ulcpids: u32, pulpids: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPIDCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPIDs(&self, pulcpids: *mut u32, pulpids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSEventBinder_Impl for DirectShowTvContractMock_Impl {
    fn Bind(&self, peventobject: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>, eventname: &windows_core::BSTR, eventhandler: &windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Unbind(&self, cancelcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidAnalogTuner_Impl for DirectShowTvContractMock_Impl {
    fn Channel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetChannel(&self, channel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VideoFrequency(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AudioFrequency(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CountryCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCountryCode(&self, lcc: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SAP(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSAP(&self, fsapon: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChannelAvailable(&self, nchannel: i32, signalstrength: *mut i32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IMSVidTuner_Impl for DirectShowTvContractMock_Impl {
    fn Tune(&self) -> windows_core::Result<ITuneRequest> {
        self.not_implemented()
    }
    fn SetTune(&self, ptr: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TuningSpace(&self) -> windows_core::Result<ITuningSpace> {
        self.not_implemented()
    }
    fn SetTuningSpace(&self, plts: windows_core::Ref<'_, ITuningSpace>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidVideoInputDevice_Impl for DirectShowTvContractMock_Impl {
}

impl IMSVidInputDevice_Impl for DirectShowTvContractMock_Impl {
    fn IsViewable(&self, v: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn View(&self, v: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidDevice_Impl for DirectShowTvContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPower(&self, power: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Power(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Category(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ClassID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn _Category(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn _ClassID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn IsEqualDevice(&self, device: windows_core::Ref<'_, IMSVidDevice>) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IMSVidAnalogTuner2_Impl for DirectShowTvContractMock_Impl {
    fn TVFormats(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TunerModes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumAuxInputs(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IMSVidAudioRenderer_Impl for DirectShowTvContractMock_Impl {
    fn SetVolume(&self, lvol: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Volume(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBalance(&self, lbal: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Balance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IMSVidOutputDevice_Impl for DirectShowTvContractMock_Impl {
}

impl IMSVidAudioRendererDevices_Impl for DirectShowTvContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn get_Item(&self, v: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IMSVidAudioRenderer> {
        self.not_implemented()
    }
    fn Add(&self, pdb: windows_core::Ref<'_, IMSVidAudioRenderer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, v: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidAudioRendererEvent2_Impl for DirectShowTvContractMock_Impl {
    fn AVDecAudioDualMono(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AVAudioSampleRate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AVAudioChannelConfig(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AVAudioChannelCount(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AVDecCommonMeanBitRate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AVDDSurroundMode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AVDecCommonInputFormat(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AVDecCommonOutputFormat(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidAudioRendererEvent_Impl for DirectShowTvContractMock_Impl {
}

impl IMSVidOutputDeviceEvent_Impl for DirectShowTvContractMock_Impl {
}

impl IMSVidDeviceEvent_Impl for DirectShowTvContractMock_Impl {
    fn StateChange(&self, lpd: windows_core::Ref<'_, IMSVidDevice>, oldstate: i32, newstate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidClosedCaptioning_Impl for DirectShowTvContractMock_Impl {
    fn Enable(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnable(&self, on: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidFeature_Impl for DirectShowTvContractMock_Impl {
}

impl IMSVidClosedCaptioning2_Impl for DirectShowTvContractMock_Impl {
    fn Service(&self) -> windows_core::Result<MSVidCCService> {
        self.not_implemented()
    }
    fn SetService(&self, on: MSVidCCService) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidClosedCaptioning3_Impl for DirectShowTvContractMock_Impl {
    fn TeleTextFilter(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMSVidCompositionSegment_Impl for DirectShowTvContractMock_Impl {
    fn Compose(&self, upstream: windows_core::Ref<'_, IMSVidGraphSegment>, downstream: windows_core::Ref<'_, IMSVidGraphSegment>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Up(&self) -> windows_core::Result<IMSVidGraphSegment> {
        self.not_implemented()
    }
    fn Down(&self) -> windows_core::Result<IMSVidGraphSegment> {
        self.not_implemented()
    }
}

impl IMSVidGraphSegment_Impl for DirectShowTvContractMock_Impl {
    fn Init(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn SetInit(&self, pinit: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumFilters(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::IEnumFilters> {
        self.not_implemented()
    }
    fn Container(&self) -> windows_core::Result<IMSVidGraphSegmentContainer> {
        self.not_implemented()
    }
    fn SetContainer(&self, pctl: windows_core::Ref<'_, IMSVidGraphSegmentContainer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<MSVidSegmentType> {
        self.not_implemented()
    }
    fn Category(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Build(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostBuild(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreRun(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostRun(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreStop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostStop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEventNotify(&self, leventcode: i32, leventparm1: isize, leventparm2: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Decompose(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPersist_Impl for DirectShowTvContractMock_Impl {
    fn GetClassID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IMSVidCtl_Impl for DirectShowTvContractMock_Impl {
    fn AutoSize(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoSize(&self, vbool: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackColor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBackColor(&self, backcolor: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(&self, vbool: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TabStop(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetTabStop(&self, vbool: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Window(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplaySize(&self) -> windows_core::Result<DisplaySizeList> {
        self.not_implemented()
    }
    fn SetDisplaySize(&self, newvalue: DisplaySizeList) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaintainAspectRatio(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMaintainAspectRatio(&self, newvalue: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ColorKey(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetColorKey(&self, newvalue: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_InputsAvailable(&self, categoryguid: &windows_core::BSTR) -> windows_core::Result<IMSVidInputDevices> {
        self.not_implemented()
    }
    fn get_OutputsAvailable(&self, categoryguid: &windows_core::BSTR) -> windows_core::Result<IMSVidOutputDevices> {
        self.not_implemented()
    }
    fn get__InputsAvailable(&self, categoryguid: *const windows_core::GUID) -> windows_core::Result<IMSVidInputDevices> {
        self.not_implemented()
    }
    fn get__OutputsAvailable(&self, categoryguid: *const windows_core::GUID) -> windows_core::Result<IMSVidOutputDevices> {
        self.not_implemented()
    }
    fn VideoRenderersAvailable(&self) -> windows_core::Result<IMSVidVideoRendererDevices> {
        self.not_implemented()
    }
    fn AudioRenderersAvailable(&self) -> windows_core::Result<IMSVidAudioRendererDevices> {
        self.not_implemented()
    }
    fn FeaturesAvailable(&self) -> windows_core::Result<IMSVidFeatures> {
        self.not_implemented()
    }
    fn InputActive(&self) -> windows_core::Result<IMSVidInputDevice> {
        self.not_implemented()
    }
    fn SetInputActive(&self, pval: windows_core::Ref<'_, IMSVidInputDevice>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputsActive(&self) -> windows_core::Result<IMSVidOutputDevices> {
        self.not_implemented()
    }
    fn SetOutputsActive(&self, pval: windows_core::Ref<'_, IMSVidOutputDevices>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VideoRendererActive(&self) -> windows_core::Result<IMSVidVideoRenderer> {
        self.not_implemented()
    }
    fn SetVideoRendererActive(&self, pval: windows_core::Ref<'_, IMSVidVideoRenderer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioRendererActive(&self) -> windows_core::Result<IMSVidAudioRenderer> {
        self.not_implemented()
    }
    fn SetAudioRendererActive(&self, pval: windows_core::Ref<'_, IMSVidAudioRenderer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeaturesActive(&self) -> windows_core::Result<IMSVidFeatures> {
        self.not_implemented()
    }
    fn SetFeaturesActive(&self, pval: windows_core::Ref<'_, IMSVidFeatures>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<MSVidCtlStateList> {
        self.not_implemented()
    }
    fn View(&self, v: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Build(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Run(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Decompose(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableVideo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableAudio(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ViewNext(&self, v: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidDevice2_Impl for DirectShowTvContractMock_Impl {
    fn DevicePath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IMSVidEVR_Impl for DirectShowTvContractMock_Impl {
    fn Presenter(&self) -> windows_core::Result<windows::Win32::Media::MediaFoundation::IMFVideoPresenter> {
        self.not_implemented()
    }
    fn SetPresenter(&self, pallocpresent: windows_core::Ref<'_, windows::Win32::Media::MediaFoundation::IMFVideoPresenter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSuppressEffects(&self, bsuppress: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SuppressEffects(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IMSVidVideoRenderer_Impl for DirectShowTvContractMock_Impl {
    fn CustomCompositorClass(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCustomCompositorClass(&self, compositorclsid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _CustomCompositorClass(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Set_CustomCompositorClass(&self, compositorclsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _CustomCompositor(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::IVMRImageCompositor> {
        self.not_implemented()
    }
    fn Set_CustomCompositor(&self, compositor: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IVMRImageCompositor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MixerBitmap(&self) -> windows_core::Result<windows::Win32::System::Ole::IPictureDisp> {
        self.not_implemented()
    }
    fn _MixerBitmap(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::IVMRMixerBitmap> {
        self.not_implemented()
    }
    fn SetMixerBitmap(&self, mixerpicturedisp: windows_core::Ref<'_, windows::Win32::System::Ole::IPictureDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Set_MixerBitmap(&self, mixerpicture: *const windows::Win32::Media::DirectShow::VMRALPHABITMAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MixerBitmapPositionRect(&self) -> windows_core::Result<IMSVidRect> {
        self.not_implemented()
    }
    fn SetMixerBitmapPositionRect(&self, rdest: windows_core::Ref<'_, IMSVidRect>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MixerBitmapOpacity(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMixerBitmapOpacity(&self, opacity: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetupMixerBitmap(&self, mixerpicturedisp: windows_core::Ref<'_, windows::Win32::System::Ole::IPictureDisp>, opacity: i32, rdest: windows_core::Ref<'_, IMSVidRect>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SourceSize(&self) -> windows_core::Result<SourceSizeList> {
        self.not_implemented()
    }
    fn SetSourceSize(&self, newsize: SourceSizeList) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OverScan(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetOverScan(&self, lpercent: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AvailableSourceRect(&self) -> windows_core::Result<IMSVidRect> {
        self.not_implemented()
    }
    fn MaxVidRect(&self) -> windows_core::Result<IMSVidRect> {
        self.not_implemented()
    }
    fn MinVidRect(&self) -> windows_core::Result<IMSVidRect> {
        self.not_implemented()
    }
    fn ClippedSourceRect(&self) -> windows_core::Result<IMSVidRect> {
        self.not_implemented()
    }
    fn SetClippedSourceRect(&self, prect: windows_core::Ref<'_, IMSVidRect>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UsingOverlay(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUsingOverlay(&self, useoverlayval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Capture(&self) -> windows_core::Result<windows::Win32::System::Ole::IPictureDisp> {
        self.not_implemented()
    }
    fn FramesPerSecond(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DecimateInput(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDecimateInput(&self, pdeci: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidEVREvent_Impl for DirectShowTvContractMock_Impl {
    fn OnUserEvent(&self, leventcode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidEncoder_Impl for DirectShowTvContractMock_Impl {
    fn VideoEncoderInterface(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn AudioEncoderInterface(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMSVidFeatures_Impl for DirectShowTvContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn get_Item(&self, v: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IMSVidFeature> {
        self.not_implemented()
    }
    fn Add(&self, pdb: windows_core::Ref<'_, IMSVidFeature>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, v: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidFilePlayback_Impl for DirectShowTvContractMock_Impl {
    fn FileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFileName(&self, filename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidPlayback_Impl for DirectShowTvContractMock_Impl {
    fn EnableResetOnStop(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnableResetOnStop(&self, newval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Run(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_CanStep(&self, fbackwards: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Step(&self, lstep: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRate(&self, plrate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetCurrentPosition(&self, lposition: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentPosition(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPositionMode(&self, lpositionmode: PositionModeList) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PositionMode(&self) -> windows_core::Result<PositionModeList> {
        self.not_implemented()
    }
    fn Length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IMSVidFilePlayback2_Impl for DirectShowTvContractMock_Impl {
    fn Set_SourceFilter(&self, filename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Set__SourceFilter(&self, filename: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidGenericSink_Impl for DirectShowTvContractMock_Impl {
    fn SetSinkFilter(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SinkStreams(&self) -> windows_core::Result<MSVidSinkStreams> {
        self.not_implemented()
    }
    fn SetSinkStreams(&self, streams: MSVidSinkStreams) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidGenericSink2_Impl for DirectShowTvContractMock_Impl {
    fn AddFilter(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetFilterList(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidGraphSegmentContainer_Impl for DirectShowTvContractMock_Impl {
    fn Graph(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::IGraphBuilder> {
        self.not_implemented()
    }
    fn Input(&self) -> windows_core::Result<IMSVidGraphSegment> {
        self.not_implemented()
    }
    fn Outputs(&self) -> windows_core::Result<IEnumMSVidGraphSegment> {
        self.not_implemented()
    }
    fn VideoRenderer(&self) -> windows_core::Result<IMSVidGraphSegment> {
        self.not_implemented()
    }
    fn AudioRenderer(&self) -> windows_core::Result<IMSVidGraphSegment> {
        self.not_implemented()
    }
    fn Features(&self) -> windows_core::Result<IEnumMSVidGraphSegment> {
        self.not_implemented()
    }
    fn Composites(&self) -> windows_core::Result<IEnumMSVidGraphSegment> {
        self.not_implemented()
    }
    fn ParentContainer(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Decompose(&self, psegment: windows_core::Ref<'_, IMSVidGraphSegment>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsWindowless(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFocus(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidGraphSegmentUserInput_Impl for DirectShowTvContractMock_Impl {
    fn Click(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DblClick(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeyDown(&self, keycode: *const i16, shiftstate: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeyPress(&self, keyascii: *const i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeyUp(&self, keycode: *const i16, shiftstate: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MouseDown(&self, buttonstate: i16, shiftstate: i16, x: i32, y: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MouseMove(&self, buttonstate: i16, shiftstate: i16, x: i32, y: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MouseUp(&self, buttonstate: i16, shiftstate: i16, x: i32, y: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidInputDevices_Impl for DirectShowTvContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn get_Item(&self, v: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IMSVidInputDevice> {
        self.not_implemented()
    }
    fn Add(&self, pdb: windows_core::Ref<'_, IMSVidInputDevice>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, v: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidOutputDevices_Impl for DirectShowTvContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn get_Item(&self, v: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IMSVidOutputDevice> {
        self.not_implemented()
    }
    fn Add(&self, pdb: windows_core::Ref<'_, IMSVidOutputDevice>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, v: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidPlaybackEvent_Impl for DirectShowTvContractMock_Impl {
    fn EndOfMedia(&self, lpd: windows_core::Ref<'_, IMSVidPlayback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidInputDeviceEvent_Impl for DirectShowTvContractMock_Impl {
}

impl IMSVidRect_Impl for DirectShowTvContractMock_Impl {
    fn Top(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTop(&self, topval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Left(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLeft(&self, leftval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Width(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetWidth(&self, widthval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Height(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHeight(&self, heightval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HWnd(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn SetHWnd(&self, hwndval: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRect(&self, rectval: windows_core::Ref<'_, IMSVidRect>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferRecordingControl_Impl for DirectShowTvContractMock_Impl {
    fn StartTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetStartTime(&self, rtstart: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetStopTime(&self, rtstop: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecordingStopped(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn RecordingStarted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn RecordingType(&self) -> windows_core::Result<RecordingType> {
        self.not_implemented()
    }
    fn RecordingAttribute(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferSink_Impl for DirectShowTvContractMock_Impl {
    fn get_ContentRecorder(&self, pszfilename: &windows_core::BSTR) -> windows_core::Result<IMSVidStreamBufferRecordingControl> {
        self.not_implemented()
    }
    fn get_ReferenceRecorder(&self, pszfilename: &windows_core::BSTR) -> windows_core::Result<IMSVidStreamBufferRecordingControl> {
        self.not_implemented()
    }
    fn SinkName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSinkName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NameSetLock(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SBESink(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferSink2_Impl for DirectShowTvContractMock_Impl {
    fn UnlockProfile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferSink3_Impl for DirectShowTvContractMock_Impl {
    fn SetMinSeek(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AudioCounter(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn VideoCounter(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn CCCounter(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn WSTCounter(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn SetAudioAnalysisFilter(&self, szclsid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioAnalysisFilter(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Set_AudioAnalysisFilter(&self, guid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _AudioAnalysisFilter(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetVideoAnalysisFilter(&self, szclsid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VideoAnalysisFilter(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Set_VideoAnalysisFilter(&self, guid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _VideoAnalysisFilter(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetDataAnalysisFilter(&self, szclsid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DataAnalysisFilter(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Set_DataAnalysisFilter(&self, guid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _DataAnalysisFilter(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn LicenseErrorCode(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferSinkEvent_Impl for DirectShowTvContractMock_Impl {
    fn CertificateFailure(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CertificateSuccess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteFailure(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferSinkEvent2_Impl for DirectShowTvContractMock_Impl {
    fn EncryptionOn(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncryptionOff(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferSinkEvent3_Impl for DirectShowTvContractMock_Impl {
    fn LicenseChange(&self, dwprot: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferSinkEvent4_Impl for DirectShowTvContractMock_Impl {
    fn WriteFailureClear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferSource_Impl for DirectShowTvContractMock_Impl {
    fn Start(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RecordingAttribute(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn CurrentRatings(&self, pensystem: *mut EnTvRat_System, penrating: *mut EnTvRat_GenericLevel, pbfenattr: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxRatingsLevel(&self, ensystem: EnTvRat_System, enrating: EnTvRat_GenericLevel, lbfenattr: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBlockUnrated(&self, bblock: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUnratedDelay(&self, dwdelay: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SBESource(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferSource2_Impl for DirectShowTvContractMock_Impl {
    fn put_RateEx(&self, dwrate: f64, dwframespersecond: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioCounter(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn VideoCounter(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn CCCounter(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn WSTCounter(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferSourceEvent_Impl for DirectShowTvContractMock_Impl {
    fn CertificateFailure(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CertificateSuccess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RatingsBlocked(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RatingsUnblocked(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RatingsChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TimeHole(&self, streamoffsetms: i32, sizems: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StaleDataRead(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContentBecomingStale(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StaleFileDeleted(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidFilePlaybackEvent_Impl for DirectShowTvContractMock_Impl {
}

impl IMSVidStreamBufferSourceEvent2_Impl for DirectShowTvContractMock_Impl {
    fn RateChange(&self, qwnewrate: f64, qwoldrate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferSourceEvent3_Impl for DirectShowTvContractMock_Impl {
    fn BroadcastEvent(&self, guid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BroadcastEventEx(&self, guid: &windows_core::BSTR, param1: u32, param2: u32, param3: u32, param4: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn COPPBlocked(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn COPPUnblocked(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContentPrimarilyAudio(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidStreamBufferV2SourceEvent_Impl for DirectShowTvContractMock_Impl {
    fn RatingsChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TimeHole(&self, streamoffsetms: i32, sizems: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StaleDataRead(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContentBecomingStale(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StaleFileDeleted(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RateChange(&self, qwnewrate: f64, qwoldrate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BroadcastEvent(&self, guid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BroadcastEventEx(&self, guid: &windows_core::BSTR, param1: u32, param2: u32, param3: u32, param4: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContentPrimarilyAudio(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidTunerEvent_Impl for DirectShowTvContractMock_Impl {
    fn TuneChanged(&self, lpd: windows_core::Ref<'_, IMSVidTuner>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidVMR9_Impl for DirectShowTvContractMock_Impl {
    fn Allocator_ID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAllocator(&self, allocpresent: windows_core::Ref<'_, windows_core::IUnknown>, id: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSuppressEffects(&self, bsuppress: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SuppressEffects(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Allocator(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMSVidVRGraphSegment_Impl for DirectShowTvContractMock_Impl {
    fn Set_VMRendererMode(&self, dwmode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOwner(&self, window: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Owner(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn UseOverlay(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUseOverlay(&self, useoverlayval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Visible(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetVisible(&self, visible: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ColorKey(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetColorKey(&self, colorkey: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Source(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn SetSource(&self, r: &windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Destination(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn SetDestination(&self, r: &windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_NativeSize(&self, sizeval: *mut windows::Win32::Foundation::SIZE, aspectratio: *mut windows::Win32::Foundation::SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BorderColor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBorderColor(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaintainAspectRatio(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMaintainAspectRatio(&self, fmaintain: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayChange(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RePaint(&self, hdc: windows::Win32::Graphics::Gdi::HDC) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidVideoRenderer2_Impl for DirectShowTvContractMock_Impl {
    fn Allocator(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn _Allocator(&self) -> windows_core::Result<windows::Win32::Media::DirectShow::IVMRSurfaceAllocator> {
        self.not_implemented()
    }
    fn Allocator_ID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAllocator(&self, allocpresent: windows_core::Ref<'_, windows_core::IUnknown>, id: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _SetAllocator2(&self, allocpresent: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IVMRSurfaceAllocator>, id: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSuppressEffects(&self, bsuppress: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SuppressEffects(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IMSVidVideoRendererDevices_Impl for DirectShowTvContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn get_Item(&self, v: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IMSVidVideoRenderer> {
        self.not_implemented()
    }
    fn Add(&self, pdb: windows_core::Ref<'_, IMSVidVideoRenderer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, v: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidVideoRendererEvent_Impl for DirectShowTvContractMock_Impl {
    fn OverlayUnavailable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidVideoRendererEvent2_Impl for DirectShowTvContractMock_Impl {
    fn OverlayUnavailable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidWebDVD_Impl for DirectShowTvContractMock_Impl {
    fn OnDVDEvent(&self, levent: i32, lparam1: isize, lparam2: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayTitle(&self, ltitle: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayChapterInTitle(&self, ltitle: i32, lchapter: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayChapter(&self, lchapter: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayChaptersAutoStop(&self, ltitle: i32, lstrchapter: i32, lchaptercount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayAtTime(&self, strtime: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayAtTimeInTitle(&self, ltitle: i32, strtime: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayPeriodInTitleAutoStop(&self, ltitle: i32, strstarttime: &windows_core::BSTR, strendtime: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReplayChapter(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayPrevChapter(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayNextChapter(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StillOff(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AudioLanguage(&self, lstream: i32, fformat: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ShowMenu(&self, menuid: DVDMenuIDConstants) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnFromSubmenu(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ButtonsAvailable(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentButton(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SelectAndActivateButton(&self, lbutton: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivateButton(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectRightButton(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectLeftButton(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectLowerButton(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectUpperButton(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivateAtPosition(&self, xpos: i32, ypos: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectAtPosition(&self, xpos: i32, ypos: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ButtonAtPosition(&self, xpos: i32, ypos: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_NumberOfChapters(&self, ltitle: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalTitleTime(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TitlesAvailable(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn VolumesAvailable(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentVolume(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentDiscSide(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentDomain(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentChapter(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentTitle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentTime(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DVDTimeCode2bstr(&self, timecode: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DVDDirectory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDVDDirectory(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSubpictureStreamEnabled(&self, lstream: i32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsAudioStreamEnabled(&self, lstream: i32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CurrentSubpictureStream(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCurrentSubpictureStream(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_SubpictureLanguage(&self, lstream: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentAudioStream(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCurrentAudioStream(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioStreamsAvailable(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AnglesAvailable(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentAngle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCurrentAngle(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SubpictureStreamsAvailable(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SubpictureOn(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSubpictureOn(&self, newval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DVDUniqueID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AcceptParentalLevelChange(&self, faccept: windows::Win32::Foundation::VARIANT_BOOL, strusername: &windows_core::BSTR, strpassword: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyParentalLevelChange(&self, newval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectParentalCountry(&self, lcountry: i32, strusername: &windows_core::BSTR, strpassword: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectParentalLevel(&self, lparentallevel: i32, strusername: &windows_core::BSTR, strpassword: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_TitleParentalLevels(&self, ltitle: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PlayerParentalCountry(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PlayerParentalLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Eject(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UOPValid(&self, luop: i32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn get_SPRM(&self, lindex: i32) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn get_GPRM(&self, lindex: i32) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn put_GPRM(&self, lindex: i32, svalue: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_DVDTextStringType(&self, llangindex: i32, lstringindex: i32) -> windows_core::Result<DVDTextStringType> {
        self.not_implemented()
    }
    fn get_DVDTextString(&self, llangindex: i32, lstringindex: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_DVDTextNumberOfStrings(&self, llangindex: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DVDTextNumberOfLanguages(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_DVDTextLanguageLCID(&self, llangindex: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RegionChange(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DVDAdm(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn DeleteBookmark(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestoreBookmark(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveBookmark(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectDefaultAudioLanguage(&self, lang: i32, ext: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectDefaultSubpictureLanguage(&self, lang: i32, ext: DVDSPExt) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreferredSubpictureStream(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DefaultMenuLanguage(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDefaultMenuLanguage(&self, lang: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefaultSubpictureLanguage(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DefaultAudioLanguage(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DefaultSubpictureLanguageExt(&self) -> windows_core::Result<DVDSPExt> {
        self.not_implemented()
    }
    fn DefaultAudioLanguageExt(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_LanguageFromLCID(&self, lcid: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn KaraokeAudioPresentationMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetKaraokeAudioPresentationMode(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_KaraokeChannelContent(&self, lstream: i32, lchan: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_KaraokeChannelAssignment(&self, lstream: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RestorePreferredSettings(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ButtonRect(&self, lbutton: i32) -> windows_core::Result<IMSVidRect> {
        self.not_implemented()
    }
    fn DVDScreenInMouseCoordinates(&self) -> windows_core::Result<IMSVidRect> {
        self.not_implemented()
    }
    fn SetDVDScreenInMouseCoordinates(&self, prect: windows_core::Ref<'_, IMSVidRect>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidWebDVD2_Impl for DirectShowTvContractMock_Impl {
    fn get_Bookmark(&self, ppdata: *mut *mut u8, pdatalength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_Bookmark(&self, pdata: *const u8, dwdatalength: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidWebDVDAdm_Impl for DirectShowTvContractMock_Impl {
    fn ChangePassword(&self, strusername: &windows_core::BSTR, strold: &windows_core::BSTR, strnew: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveParentalLevel(&self, level: i32, strusername: &windows_core::BSTR, strpassword: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveParentalCountry(&self, country: i32, strusername: &windows_core::BSTR, strpassword: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConfirmPassword(&self, strusername: &windows_core::BSTR, strpassword: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetParentalLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetParentalCountry(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DefaultAudioLCID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDefaultAudioLCID(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefaultSubpictureLCID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDefaultSubpictureLCID(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefaultMenuLCID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDefaultMenuLCID(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BookmarkOnStop(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetBookmarkOnStop(&self, newval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidWebDVDEvent_Impl for DirectShowTvContractMock_Impl {
    fn DVDNotify(&self, leventcode: i32, lparam1: &windows::Win32::System::Variant::VARIANT, lparam2: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayForwards(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayBackwards(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowMenu(&self, menuid: DVDMenuIDConstants, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectOrActivateButton(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StillOff(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PauseOn(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeCurrentAudioStream(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeCurrentSubpictureStream(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeCurrentAngle(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayAtTimeInTitle(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayAtTime(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayChapterInTitle(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayChapter(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReplayChapter(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayNextChapter(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnFromSubmenu(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayTitle(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlayPrevChapter(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeKaraokePresMode(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeVideoPresMode(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidXDS_Impl for DirectShowTvContractMock_Impl {
    fn ChannelChangeInterface(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMSVidXDSEvent_Impl for DirectShowTvContractMock_Impl {
    fn RatingChange(&self, prevratingsystem: EnTvRat_System, prevlevel: EnTvRat_GenericLevel, prevattributes: BfEnTvRat_GenericAttributes, newratingsystem: EnTvRat_System, newlevel: EnTvRat_GenericLevel, newattributes: BfEnTvRat_GenericAttributes) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMSVidFeatureEvent_Impl for DirectShowTvContractMock_Impl {
}

impl IMceBurnerControl_Impl for DirectShowTvContractMock_Impl {
    fn GetBurnerNoDecryption(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMpeg2Data_Impl for DirectShowTvContractMock_Impl {
    fn GetSection(&self, pid: u16, tid: u8, pfilter: *const MPEG2_FILTER, dwtimeout: u32) -> windows_core::Result<ISectionList> {
        self.not_implemented()
    }
    fn GetTable(&self, pid: u16, tid: u8, pfilter: *const MPEG2_FILTER, dwtimeout: u32) -> windows_core::Result<ISectionList> {
        self.not_implemented()
    }
    fn GetStreamOfSections(&self, pid: u16, tid: u8, pfilter: *const MPEG2_FILTER, hdatareadyevent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<IMpeg2Stream> {
        self.not_implemented()
    }
}

impl IMpeg2Stream_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, requesttype: MPEG_REQUEST_TYPE, pmpeg2data: windows_core::Ref<'_, IMpeg2Data>, pcontext: *const MPEG_CONTEXT, pid: u16, tid: u8, pfilter: *const MPEG2_FILTER, hdatareadyevent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SupplyDataBuffer(&self, pstreambuffer: *const MPEG_STREAM_BUFFER) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMpeg2TableFilter_Impl for DirectShowTvContractMock_Impl {
    fn AddPID(&self, p: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTable(&self, p: u16, t: u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtension(&self, p: u16, t: u8, e: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemovePID(&self, p: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTable(&self, p: u16, t: u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveExtension(&self, p: u16, t: u8, e: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPAT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransportStreamId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordProgramNumber(&self, dwindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordProgramMapPid(&self, dwindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn FindRecordProgramMapPid(&self, wprogramnumber: u16) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn RegisterForNextTable(&self, hnexttableavailable: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextTable(&self) -> windows_core::Result<IPAT> {
        self.not_implemented()
    }
    fn RegisterForWhenCurrent(&self, hnexttableiscurrent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertNextToCurrent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPBDAAttributesDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetAttributePayload(&self, ppbattributebuffer: *mut *mut u8, pdwattributelength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPBDAEntitlementDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetTag(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLength(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetToken(&self, ppbtokenbuffer: *mut *mut u8, pdwtokenlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPBDASiParser_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEIT(&self, dwsize: u32, pbuffer: *const u8) -> windows_core::Result<IPBDA_EIT> {
        self.not_implemented()
    }
    fn GetServices(&self, dwsize: u32, pbuffer: *const u8) -> windows_core::Result<IPBDA_Services> {
        self.not_implemented()
    }
}

impl IPBDA_EIT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, size: u32, pbuffer: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTableId(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetServiceIdx(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordEventId(&self, dwrecordindex: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetRecordStartTime(&self, dwrecordindex: u32) -> windows_core::Result<MPEG_DATE_AND_TIME> {
        self.not_implemented()
    }
    fn GetRecordDuration(&self, dwrecordindex: u32) -> windows_core::Result<MPEG_TIME> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPBDA_Services_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, size: u32, pbuffer: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordByIndex(&self, dwrecordindex: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IPMT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProgramNumber(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetPcrPid(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfRecords(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordStreamType(&self, dwrecordindex: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRecordElementaryPid(&self, dwrecordindex: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRecordCountOfDescriptors(&self, dwrecordindex: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByIndex(&self, dwrecordindex: u32, dwdescindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetRecordDescriptorByTag(&self, dwrecordindex: u32, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryServiceGatewayInfo(&self, ppdsmcclist: *mut *mut DSMCC_ELEMENT, puicount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryMPEInfo(&self, ppmpelist: *mut *mut MPE_ELEMENT, puicount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterForNextTable(&self, hnexttableavailable: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextTable(&self) -> windows_core::Result<IPMT> {
        self.not_implemented()
    }
    fn RegisterForWhenCurrent(&self, hnexttableiscurrent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertNextToCurrent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPSITables_Impl for DirectShowTvContractMock_Impl {
    fn GetTable(&self, dwtsid: u32, dwtid_pid: u32, dwhashedver: u32, dwpara4: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IPTFilterLicenseRenewal_Impl for DirectShowTvContractMock_Impl {
    fn RenewLicenses(&self, wszfilename: &windows_core::PCWSTR, wszexpiredkid: &windows_core::PCWSTR, dwcallersid: u32, bhighpriority: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelLicenseRenewal(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPersistTuneXml_Impl for DirectShowTvContractMock_Impl {
    fn InitNew(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Load(&self, varvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IPersistTuneXmlUtility_Impl for DirectShowTvContractMock_Impl {
    fn Deserialize(&self, varvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IPersistTuneXmlUtility2_Impl for DirectShowTvContractMock_Impl {
    fn Serialize(&self, pitunerequest: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IRegisterTuner_Impl for DirectShowTvContractMock_Impl {
    fn Register(&self, ptuner: windows_core::Ref<'_, ITuner>, pgraph: windows_core::Ref<'_, windows::Win32::Media::DirectShow::IGraphBuilder>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unregister(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISBE2Crossbar_Impl for DirectShowTvContractMock_Impl {
    fn EnableDefaultMode(&self, defaultflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInitialProfile(&self) -> windows_core::Result<ISBE2MediaTypeProfile> {
        self.not_implemented()
    }
    fn SetOutputProfile(&self, pprofile: windows_core::Ref<'_, ISBE2MediaTypeProfile>, pcoutputpins: *mut u32, ppoutputpins: windows_core::OutRef<'_, windows::Win32::Media::DirectShow::IPin>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumStreams(&self) -> windows_core::Result<ISBE2EnumStream> {
        self.not_implemented()
    }
}

impl ISBE2EnumStream_Impl for DirectShowTvContractMock_Impl {
    fn Next(&self, crequest: u32, pstreamdesc: *mut SBE2_STREAM_DESC, pcreceived: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, crecords: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ISBE2EnumStream> {
        self.not_implemented()
    }
}

impl ISBE2FileScan_Impl for DirectShowTvContractMock_Impl {
    fn RepairFile(&self, filename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISBE2GlobalEvent_Impl for DirectShowTvContractMock_Impl {
    fn GetEvent(&self, idevt: *const windows_core::GUID, param1: u32, param2: u32, param3: u32, param4: u32, pspanning: *mut windows_core::BOOL, pcb: *mut u32, pb: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISBE2GlobalEvent2_Impl for DirectShowTvContractMock_Impl {
    fn GetEventEx(&self, idevt: *const windows_core::GUID, param1: u32, param2: u32, param3: u32, param4: u32, pspanning: *mut windows_core::BOOL, pcb: *mut u32, pb: *mut u8, pstreamtime: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISBE2MediaTypeProfile_Impl for DirectShowTvContractMock_Impl {
    fn GetStreamCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStream(&self, index: u32) -> windows_core::Result<*mut windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE> {
        self.not_implemented()
    }
    fn AddStream(&self, pmediatype: *const windows::Win32::Media::MediaFoundation::AM_MEDIA_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteStream(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISBE2SpanningEvent_Impl for DirectShowTvContractMock_Impl {
    fn GetEvent(&self, idevt: *const windows_core::GUID, streamid: u32, pcb: *mut u32, pb: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISBE2StreamMap_Impl for DirectShowTvContractMock_Impl {
    fn MapStream(&self, stream: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnmapStream(&self, stream: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumMappedStreams(&self) -> windows_core::Result<ISBE2EnumStream> {
        self.not_implemented()
    }
}

impl ISCTE_EAS_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetSequencyNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetProtocolVersion(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetEASEventID(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetOriginatorCode(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetEASEventCodeLen(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetEASEventCode(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRawNatureOfActivationTextLen(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetRawNatureOfActivationText(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetNatureOfActivationText(&self, bstris0639code: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetTimeRemaining(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetStartTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDuration(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetAlertPriority(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetDetailsOOBSourceID(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetDetailsMajor(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetDetailsMinor(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetDetailsAudioOOBSourceID(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetAlertText(&self, bstris0639code: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRawAlertTextLen(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetRawAlertText(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLocationCount(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetLocationCodes(&self, bindex: u8, pbstate: *mut u8, pbcountysubdivision: *mut u8, pwcounty: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionCount(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetExceptionService(&self, bindex: u8, pbibref: *mut u8, pwfirst: *mut u16, pwsecond: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISIInbandEPG_Impl for DirectShowTvContractMock_Impl {
    fn StartSIEPGScan(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopSIEPGScan(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSIEPGScanRunning(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ISIInbandEPGEvent_Impl for DirectShowTvContractMock_Impl {
    fn SIObjectEvent(&self, pidvb_eit: windows_core::Ref<'_, IDVB_EIT2>, dwtable_id: u32, dwservice_id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IScanningTuner_Impl for DirectShowTvContractMock_Impl {
    fn SeekUp(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SeekDown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScanUp(&self, millisecondspause: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScanDown(&self, millisecondspause: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoProgram(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITuner_Impl for DirectShowTvContractMock_Impl {
    fn TuningSpace(&self) -> windows_core::Result<ITuningSpace> {
        self.not_implemented()
    }
    fn SetTuningSpace(&self, tuningspace: windows_core::Ref<'_, ITuningSpace>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumTuningSpaces(&self) -> windows_core::Result<IEnumTuningSpaces> {
        self.not_implemented()
    }
    fn TuneRequest(&self) -> windows_core::Result<ITuneRequest> {
        self.not_implemented()
    }
    fn SetTuneRequest(&self, tunerequest: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Validate(&self, tunerequest: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreferredComponentTypes(&self) -> windows_core::Result<IComponentTypes> {
        self.not_implemented()
    }
    fn SetPreferredComponentTypes(&self, componenttypes: windows_core::Ref<'_, IComponentTypes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignalStrength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TriggerSignalEvents(&self, interval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IScanningTunerEx_Impl for DirectShowTvContractMock_Impl {
    fn GetCurrentLocator(&self, pilocator: *const Option<ILocator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PerformExhaustiveScan(&self, dwlowerfreq: i32, dwhigherfreq: i32, bfinetune: windows::Win32::Foundation::VARIANT_BOOL, hevent: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateCurrentScan(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ResumeCurrentScan(&self, hevent: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTunerScanningCapability(&self, hardwareassistedscanning: *mut i32, numstandardssupported: *mut i32, broadcaststandards: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTunerStatus(&self, secondsleft: *mut i32, currentlocktype: *mut i32, autodetect: *mut i32, currentfreq: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentTunerStandardCapability(&self, currentbroadcaststandard: &windows_core::GUID, settlingtime: *mut i32, tvstandardssupported: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScanSignalTypeFilter(&self, scanmodulationtypes: i32, analogvideostandard: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISectionList_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, requesttype: MPEG_REQUEST_TYPE, pmpeg2data: windows_core::Ref<'_, IMpeg2Data>, pcontext: *const MPEG_CONTEXT, pid: u16, tid: u8, pfilter: *const MPEG2_FILTER, timeout: u32, hdoneevent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeWithRawSections(&self, pmplsections: *const MPEG_PACKET_LIST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelPendingRequest(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberOfSections(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetSectionData(&self, sectionnumber: u16, pdwrawpacketlength: *mut u32, ppsection: *mut *mut SECTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProgramIdentifier(&self, ppid: *const u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTableIdentifier(&self, ptableid: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceLocationDescriptor_Impl for DirectShowTvContractMock_Impl {
    fn GetPCR_PID(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetNumberOfElements(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetElementStreamType(&self, bindex: u8) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetElementPID(&self, bindex: u8) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetElementLanguageCode(&self, bindex: u8, langcode: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamBufferConfigure_Impl for DirectShowTvContractMock_Impl {
    fn SetDirectory(&self, pszdirectoryname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDirectory(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetBackingFileCount(&self, dwmin: u32, dwmax: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackingFileCount(&self, pdwmin: *mut u32, pdwmax: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBackingFileDuration(&self, dwseconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackingFileDuration(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IStreamBufferConfigure2_Impl for DirectShowTvContractMock_Impl {
    fn SetMultiplexedPacketSize(&self, cbbytesperpacket: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMultiplexedPacketSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFFTransitionRates(&self, dwmaxfullframerate: u32, dwmaxnonskippingrate: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFFTransitionRates(&self, pdwmaxfullframerate: *mut u32, pdwmaxnonskippingrate: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamBufferConfigure3_Impl for DirectShowTvContractMock_Impl {
    fn SetStartRecConfig(&self, fstartstopscur: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStartRecConfig(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetNamespace(&self, psznamespace: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNamespace(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IStreamBufferDataCounters_Impl for DirectShowTvContractMock_Impl {
    fn GetData(&self, ppindata: *mut SBE_PIN_DATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetData(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamBufferInitialize_Impl for DirectShowTvContractMock_Impl {
    fn SetHKEY(&self, hkeyroot: windows::Win32::System::Registry::HKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSIDs(&self, csids: u32, ppsid: *mut windows::Win32::Security::PSID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamBufferMediaSeeking2_Impl for DirectShowTvContractMock_Impl {
    fn SetRateEx(&self, drate: f64, dwframespersec: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamBufferMediaSeeking_Impl for DirectShowTvContractMock_Impl {
}

impl IMediaSeeking_Impl for DirectShowTvContractMock_Impl {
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

impl IStreamBufferRecComp_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psztargetfilename: &windows_core::PCWSTR, pszsbrecprofileref: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(&self, pszsbrecording: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendEx(&self, pszsbrecording: &windows_core::PCWSTR, rtstart: i64, rtstop: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamBufferRecordControl_Impl for DirectShowTvContractMock_Impl {
    fn Start(&self, prtstart: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self, rtstop: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecordingStatus(&self, phresult: *mut windows_core::HRESULT, pbstarted: *mut windows_core::BOOL, pbstopped: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamBufferRecordingAttribute_Impl for DirectShowTvContractMock_Impl {
    fn SetAttribute(&self, ulreserved: u32, pszattributename: &windows_core::PCWSTR, streambufferattributetype: STREAMBUFFER_ATTR_DATATYPE, pbattribute: *const u8, cbattributelength: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttributeCount(&self, ulreserved: u32) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetAttributeByName(&self, pszattributename: &windows_core::PCWSTR, pulreserved: *const u32, pstreambufferattributetype: *mut STREAMBUFFER_ATTR_DATATYPE, pbattribute: *mut u8, pcblength: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttributeByIndex(&self, windex: u16, pulreserved: *const u32, pszattributename: windows_core::PWSTR, pcchnamelength: *mut u16, pstreambufferattributetype: *mut STREAMBUFFER_ATTR_DATATYPE, pbattribute: *mut u8, pcblength: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumAttributes(&self) -> windows_core::Result<IEnumStreamBufferRecordingAttrib> {
        self.not_implemented()
    }
}

impl IStreamBufferSink_Impl for DirectShowTvContractMock_Impl {
    fn LockProfile(&self, pszstreambufferfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateRecorder(&self, pszfilename: &windows_core::PCWSTR, dwrecordtype: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn IsProfileLocked(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamBufferSink2_Impl for DirectShowTvContractMock_Impl {
    fn UnlockProfile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamBufferSink3_Impl for DirectShowTvContractMock_Impl {
    fn SetAvailableFilter(&self, prtmin: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStreamBufferSource_Impl for DirectShowTvContractMock_Impl {
    fn SetStreamSink(&self, pistreambuffersink: windows_core::Ref<'_, IStreamBufferSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITSDT_Impl for DirectShowTvContractMock_Impl {
    fn Initialize(&self, psectionlist: windows_core::Ref<'_, ISectionList>, pmpegdata: windows_core::Ref<'_, IMpeg2Data>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionNumber(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn GetCountOfTableDescriptors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTableDescriptorByIndex(&self, dwindex: u32) -> windows_core::Result<IGenericDescriptor> {
        self.not_implemented()
    }
    fn GetTableDescriptorByTag(&self, btag: u8, pdwcookie: *mut u32, ppdescriptor: windows_core::OutRef<'_, IGenericDescriptor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterForNextTable(&self, hnexttableavailable: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextTable(&self) -> windows_core::Result<ITSDT> {
        self.not_implemented()
    }
    fn RegisterForWhenCurrent(&self, hnexttableiscurrent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertNextToCurrent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITuneRequestInfo_Impl for DirectShowTvContractMock_Impl {
    fn GetLocatorData(&self, request: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetComponentData(&self, currentrequest: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateComponentList(&self, currentrequest: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextProgram(&self, currentrequest: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<ITuneRequest> {
        self.not_implemented()
    }
    fn GetPreviousProgram(&self, currentrequest: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<ITuneRequest> {
        self.not_implemented()
    }
    fn GetNextLocator(&self, currentrequest: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<ITuneRequest> {
        self.not_implemented()
    }
    fn GetPreviousLocator(&self, currentrequest: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<ITuneRequest> {
        self.not_implemented()
    }
}

impl ITuneRequestInfoEx_Impl for DirectShowTvContractMock_Impl {
    fn CreateComponentListEx(&self, currentrequest: windows_core::Ref<'_, ITuneRequest>) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ITunerCap_Impl for DirectShowTvContractMock_Impl {
    fn get_SupportedNetworkTypes(&self, ulcnetworktypesmax: u32, pulcnetworktypes: *mut u32, pguidnetworktypes: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_SupportedVideoFormats(&self, pulamtunermodetype: *mut u32, pulanalogvideostandard: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AuxInputCount(&self, pulcompositecount: *mut u32, pulsvideocount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITunerCapEx_Impl for DirectShowTvContractMock_Impl {
    fn Has608_708Caption(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ITuningSpaceContainer_Impl for DirectShowTvContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ITuningSpace> {
        self.not_implemented()
    }
    fn put_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT, tuningspace: windows_core::Ref<'_, ITuningSpace>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TuningSpacesForCLSID(&self, spaceclsid: &windows_core::BSTR) -> windows_core::Result<ITuningSpaces> {
        self.not_implemented()
    }
    fn _TuningSpacesForCLSID2(&self, spaceclsid: *const windows_core::GUID) -> windows_core::Result<ITuningSpaces> {
        self.not_implemented()
    }
    fn TuningSpacesForName(&self, name: &windows_core::BSTR) -> windows_core::Result<ITuningSpaces> {
        self.not_implemented()
    }
    fn FindID(&self, tuningspace: windows_core::Ref<'_, ITuningSpace>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(&self, tuningspace: windows_core::Ref<'_, ITuningSpace>) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn EnumTuningSpaces(&self) -> windows_core::Result<IEnumTuningSpaces> {
        self.not_implemented()
    }
    fn Remove(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxCount(&self, maxcount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITuningSpaces_Impl for DirectShowTvContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ITuningSpace> {
        self.not_implemented()
    }
    fn EnumTuningSpaces(&self) -> windows_core::Result<IEnumTuningSpaces> {
        self.not_implemented()
    }
}

impl IXDSCodec_Impl for DirectShowTvContractMock_Impl {
    fn XDSToRatObjOK(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn SetCCSubstreamService(&self, substreammask: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CCSubstreamService(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetContentAdvisoryRating(&self, prat: *mut i32, ppktseqid: *mut i32, pcallseqid: *mut i32, ptimestart: *mut i64, ptimeend: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetXDSPacket(&self, pxdsclasspkt: *mut i32, pxdstypepkt: *mut i32, pbstrxdspkt: *mut windows_core::BSTR, ppktseqid: *mut i32, pcallseqid: *mut i32, ptimestart: *mut i64, ptimeend: *mut i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrLicenseExpDate(&self, prottype: *const ProtType) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetLastErrorCode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXDSCodecConfig_Impl for DirectShowTvContractMock_Impl {
    fn GetSecureChannelObject(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn SetPauseBufferTime(&self, dwpausebuffertime: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXDSToRat_Impl for DirectShowTvContractMock_Impl {
    fn Init(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParseXDSBytePair(&self, byte1: u8, byte2: u8, pensystem: *mut EnTvRat_System, penlevel: *mut EnTvRat_GenericLevel, plbfenattributes: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn directshow_tv_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(DirectShowTvContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IATSCChannelTuneRequest>();
            let _ = (interface.vtable().MinorChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinorChannel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IChannelTuneRequest>();
            let _ = (interface.vtable().Channel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChannel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITuneRequest>();
            let _ = (interface.vtable().TuningSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Components)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Locator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IATSCComponentType>();
            let _ = (interface.vtable().Flags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMPEG2ComponentType>();
            let _ = (interface.vtable().StreamType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStreamType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILanguageComponentType>();
            let _ = (interface.vtable().LangID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLangID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IComponentType>();
            let _ = (interface.vtable().Category)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaMajorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMediaMajorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._MediaMajorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Set_MediaMajorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaSubType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMediaSubType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._MediaSubType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Set_MediaSubType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaFormatType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMediaFormatType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._MediaFormatType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Set_MediaFormatType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMediaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IATSCLocator>();
            let _ = (interface.vtable().PhysicalChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPhysicalChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTSID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDigitalLocator>();
        }
        {
            let interface = object.as_interface::<ILocator>();
            let _ = (interface.vtable().CarrierFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCarrierFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InnerFEC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInnerFEC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InnerFECRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInnerFECRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OuterFEC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOuterFEC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OuterFECRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOuterFECRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Modulation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetModulation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SymbolRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSymbolRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IATSCLocator2>();
            let _ = (interface.vtable().ProgramNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProgramNumber)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IATSCTuningSpace>();
            let _ = (interface.vtable().MinMinorChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinMinorChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxMinorChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxMinorChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinPhysicalChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinPhysicalChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxPhysicalChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxPhysicalChannel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAnalogTVTuningSpace>();
            let _ = (interface.vtable().MinChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InputType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCountryCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITuningSpace>();
            let _ = (interface.vtable().UniqueName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUniqueName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetworkType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNetworkType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NetworkType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Set_NetworkType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTuneRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumCategoryGUIDs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumDeviceMonikers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultPreferredComponentTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultPreferredComponentTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FrequencyMapping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFrequencyMapping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultLocator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultLocator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IATSC_EIT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProtocolVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordEventId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordStartTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordEtmLocation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDuration)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordTitleText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IATSC_ETT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProtocolVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEtmId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtendedMessageText)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IATSC_MGT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProtocolVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordTypePid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordVersionNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IATSC_STT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProtocolVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGpsUtcOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDaylightSavings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IATSC_VCT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransportStreamId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProtocolVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordMajorChannelNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordMinorChannelNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordModulationMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCarrierFrequency)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordTransportStreamId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordProgramNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordEtmLocation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordIsAccessControlledBitSet)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordIsHiddenBitSet)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordIsPathSelectBitSet)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordIsOutOfBandBitSet)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordIsHideGuideBitSet)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordServiceType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordSourceId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAnalogAudioComponentType>();
            let _ = (interface.vtable().AnalogAudioMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAnalogAudioMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAnalogLocator>();
            let _ = (interface.vtable().VideoStandard)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVideoStandard)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAnalogRadioTuningSpace>();
            let _ = (interface.vtable().MinFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Step)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStep)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAnalogRadioTuningSpace2>();
            let _ = (interface.vtable().CountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCountryCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAtscContentAdvisoryDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRatingRegionCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordRatingRegion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordRatedDimensions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordRatingDimension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordRatingValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordRatingDescriptionText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAtscPsipParser>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPAT)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCAT)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPMT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTSDT)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMGT)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVCT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEIT)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetETT)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSTT)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEAS)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAttributeGet>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttribIndexed)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttrib)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAttributeSet>();
            let _ = (interface.vtable().SetAttrib)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAuxInTuningSpace2>();
            let _ = (interface.vtable().CountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCountryCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAuxInTuningSpace>();
        }
        {
            let interface = object.as_interface::<IBDAComparable>();
            let _ = (interface.vtable().CompareExact)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CompareEquivalent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HashExact)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashExactIncremental)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HashEquivalent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HashEquivalentIncremental)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDACreateTuneRequestEx>();
            let _ = (interface.vtable().CreateTuneRequestEx)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBDA_TIF_REGISTRATION>();
            let _ = (interface.vtable().RegisterTIFEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterTIF)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICAT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForWhenCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertNextToCurrent)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICaptionServiceDescriptor>();
            let _ = (interface.vtable().GetNumberOfServices)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguageCode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCaptionServiceNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCCType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEasyReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWideAspectRatio)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IChannelIDTuneRequest>();
            let _ = (interface.vtable().ChannelID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChannelID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IComponent>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DescLangID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescLangID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IComponentTypes>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumComponentTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IComponents>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumComponents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().put_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IComponentsOld>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumComponents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICreatePropBagOnRegKey>();
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDTFilter>();
            let _ = (interface.vtable().EvalRatObjOK)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrRating)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_BlockedRatingAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().put_BlockedRatingAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BlockUnRated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBlockUnRated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BlockUnRatedDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBlockUnRatedDelay)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDTFilter2>();
            let _ = (interface.vtable().ChallengeUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrLicenseExpDate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastErrorCode)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDTFilter3>();
            let _ = (interface.vtable().GetProtectionType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LicenseHasExpirationDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRights)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDTFilterConfig>();
            let _ = (interface.vtable().GetSecureChannelObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDTFilterLicenseRenewal>();
            let _ = (interface.vtable().GetLicenseRenewalData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVBSLocator>();
            let _ = (interface.vtable().SignalPolarisation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignalPolarisation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WestPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWestPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OrbitalPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOrbitalPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Azimuth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAzimuth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Elevation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetElevation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVBSLocator2>();
            let _ = (interface.vtable().DiseqLNBSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDiseqLNBSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalOscillatorOverrideLow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalOscillatorOverrideLow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalOscillatorOverrideHigh)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalOscillatorOverrideHigh)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalLNBSwitchOverride)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalLNBSwitchOverride)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalSpectralInversionOverride)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalSpectralInversionOverride)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignalRollOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignalRollOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignalPilot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignalPilot)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVBSTuningSpace>();
            let _ = (interface.vtable().LowOscillator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLowOscillator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HighOscillator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHighOscillator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LNBSwitch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLNBSwitch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InputRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SpectralInversion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSpectralInversion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVBTuningSpace2>();
            let _ = (interface.vtable().NetworkID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNetworkID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVBTuningSpace>();
            let _ = (interface.vtable().SystemType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSystemType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVBTLocator>();
            let _ = (interface.vtable().Bandwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBandwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LPInnerFEC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLPInnerFEC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LPInnerFECRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLPInnerFECRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HAlpha)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHAlpha)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Guard)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGuard)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Mode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OtherFrequencyInUse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOtherFrequencyInUse)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVBTLocator2>();
            let _ = (interface.vtable().PhysicalLayerPipeId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPhysicalLayerPipeId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVBTuneRequest>();
            let _ = (interface.vtable().ONID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetONID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVB_BAT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBouquetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordTransportStreamId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordOriginalNetworkId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterForWhenCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertNextToCurrent)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDVB_DIT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransitionFlag)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVB_EIT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransportStreamId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginalNetworkId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSegmentLastSectionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastTableId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordEventId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordStartTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDuration)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordRunningStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordFreeCAMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterForWhenCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertNextToCurrent)(interface.as_raw());
            let _ = (interface.vtable().GetVersionHash)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVB_EIT2>();
            let _ = (interface.vtable().GetSegmentInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordSection)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVB_NIT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNetworkId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordTransportStreamId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordOriginalNetworkId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterForWhenCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertNextToCurrent)(interface.as_raw());
            let _ = (interface.vtable().GetVersionHash)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVB_RST>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordTransportStreamId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordOriginalNetworkId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordServiceId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordEventId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordRunningStatus)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVB_SDT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransportStreamId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginalNetworkId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordServiceId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordEITScheduleFlag)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordEITPresentFollowingFlag)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordRunningStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordFreeCAMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterForWhenCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertNextToCurrent)(interface.as_raw());
            let _ = (interface.vtable().GetVersionHash)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVB_SIT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordServiceId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordRunningStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForWhenCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertNextToCurrent)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDVB_ST>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVB_TDT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUTCTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDVB_TOT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUTCTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDigitalCableTuneRequest>();
            let _ = (interface.vtable().MajorChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMajorChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourceID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDigitalCableTuningSpace>();
            let _ = (interface.vtable().MinMajorChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinMajorChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxMajorChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxMajorChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinSourceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinSourceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxSourceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxSourceID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbCableDeliverySystemDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFECOuter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetModulation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFECInner)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbComponentDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComponentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComponentTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguageCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextW)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbContentDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordContentNibbles)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordUserNibbles)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbContentIdentifierDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordCrid)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbDataBroadcastDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataBroadcastID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComponentTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectorLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectorBytes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLangID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbDataBroadcastIDDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataBroadcastID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIDSelectorBytes)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbDefaultAuthorityDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultAuthority)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbExtendedEventDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescriptorNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastDescriptorNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguageCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordItemW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConcatenatedItemW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextW)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConcatenatedTextW)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordItemRawBytes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbFrequencyListDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodingType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordCentreFrequency)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbLinkageDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTSId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetONId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLinkageType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrivateDataLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrivateData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbLogicalChannel2Descriptor>();
            let _ = (interface.vtable().GetCountOfLists)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetListId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetListNameW)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetListCountryCode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetListCountOfRecords)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetListRecordServiceId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetListRecordLogicalChannelNumber)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetListRecordLogicalChannelAndVisibility)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbLogicalChannelDescriptor2>();
            let _ = (interface.vtable().GetRecordLogicalChannelAndVisibility)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbLogicalChannelDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordServiceId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordLogicalChannelNumber)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbMultilingualServiceNameDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordLangId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordServiceProviderNameW)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordServiceNameW)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbNetworkNameDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNetworkName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNetworkNameW)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbParentalRatingDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordRating)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbPrivateDataSpecifierDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrivateDataSpecifier)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbSatelliteDeliverySystemDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOrbitalPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWestEastFlag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPolarization)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetModulation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFECInner)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbServiceAttributeDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordServiceId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordNumericSelectionFlag)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordVisibleServiceFlag)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbServiceDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceProviderNameW)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessedServiceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceNameEmphasized)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbServiceDescriptor2>();
            let _ = (interface.vtable().GetServiceProviderNameW)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetServiceNameW)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbServiceListDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordServiceId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordServiceType)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbShortEventDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguageCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventNameW)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextW)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbSiParser>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPAT)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCAT)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPMT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTSDT)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNIT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSDT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEIT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBAT)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRST)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetST)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTDT)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTOT)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDIT)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSIT)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbSiParser2>();
            let _ = (interface.vtable().GetEIT2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbSubtitlingDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordLangId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordSubtitlingType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCompositionPageID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordAncillaryPageID)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbTeletextDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordLangId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordTeletextType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordMagazineNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordPageNumber)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbTerrestrial2DeliverySystemDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTagExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCentreFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPLPId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetT2SystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMultipleInputMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBandwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGuardInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransmissionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCellId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOtherFrequencyFlag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTFSFlag)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDvbTerrestrialDeliverySystemDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCentreFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBandwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConstellation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHierarchyInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodeRateHPStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodeRateLPStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGuardInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransmissionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOtherFrequencyFlag)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IESCloseMmiEvent>();
            let _ = (interface.vtable().GetDialogNumber)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IESEventFactory>();
            let _ = (interface.vtable().CreateESEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IESEventService>();
            let _ = (interface.vtable().FireESEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IESEventServiceConfiguration>();
            let _ = (interface.vtable().SetParent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveParent)(interface.as_raw());
            let _ = (interface.vtable().SetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveOwner)(interface.as_raw());
            let _ = (interface.vtable().SetGraph)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveGraph)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IESFileExpiryDateEvent>();
            let _ = (interface.vtable().GetTunerId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpiryDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFinalExpiryDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxRenewalCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEntitlementTokenPresent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DoesExpireAfterFirstUse)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IESIsdbCasResponseEvent>();
            let _ = (interface.vtable().GetRequestId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetResponseData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IESLicenseRenewalResultEvent>();
            let _ = (interface.vtable().GetCallersId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRenewalSuccessful)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsCheckEntitlementCallRequired)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescrambledStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRenewalResultCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCASFailureCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRenewalHResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEntitlementTokenLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEntitlementToken)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpiryDate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IESOpenMmiEvent>();
            let _ = (interface.vtable().GetDialogNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDialogType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDialogData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDialogStringData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IESRequestTunerEvent>();
            let _ = (interface.vtable().GetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReason)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConsequences)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEstimatedTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IESValueUpdatedEvent>();
            let _ = (interface.vtable().GetValueNames)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IETFilter>();
            let _ = (interface.vtable().EvalRatObjOK)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrRating)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrLicenseExpDate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastErrorCode)(interface.as_raw());
            let _ = (interface.vtable().SetRecordingOn)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IETFilterConfig>();
            let _ = (interface.vtable().InitLicense)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSecureChannelObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumComponentTypes>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumComponents>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumGuideDataProperties>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumMSVidGraphSegment>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumStreamBufferRecordingAttrib>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTuneRequests>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTuningSpaces>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEvalRat>();
            let _ = (interface.vtable().get_BlockedRatingAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().put_BlockedRatingAttributes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BlockUnRated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBlockUnRated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MostRestrictiveRating)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TestRating)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGenericDescriptor>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBody)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGenericDescriptor2>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGpnvsCommonBase>();
            let _ = (interface.vtable().GetValueUpdateName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGuideData>();
            let _ = (interface.vtable().GetServices)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGuideProgramIDs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProgramProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScheduleEntryIDs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScheduleEntryProperties)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGuideDataEvent>();
            let _ = (interface.vtable().GuideDataAcquired)(interface.as_raw());
            let _ = (interface.vtable().ProgramChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScheduleEntryChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProgramDeleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceDeleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScheduleDeleted)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGuideDataLoader>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminate)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IGuideDataProperty>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Language)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IISDB_BIT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginalNetworkId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBroadcastViewPropriety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordBroadcasterId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionHash)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IISDB_CDT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDownloadDataId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSectionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginalNetworkId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSizeOfDataModule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataModule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVersionHash)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IISDB_EMM>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableIdExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataBytes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSharedEmmMessage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIndividualEmmMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionHash)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IISDB_LDT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginalServiceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransportStreamId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginalNetworkId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptionId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionHash)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IISDB_NBIT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginalNetworkId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordInformationId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordInformationType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptionBodyLocation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordMessageSectionNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordUserDefined)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordNumberOfKeys)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordKeys)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionHash)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IISDB_SDT>();
            let _ = (interface.vtable().GetRecordEITUserDefinedFlags)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IISDB_SDTT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableIdExt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransportStreamId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginalNetworkId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordGroup)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordTargetVersion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordNewVersion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDownloadLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordVersionIndicator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordScheduleTimeShiftInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfSchedules)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordStartTimeByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDurationByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionHash)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbAudioComponentDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComponentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComponentTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStreamType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSimulcastGroupTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetESMultiLingualFlag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMainComponentFlag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQualityIndicator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSamplingRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguageCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguageCode2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextW)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbCAContractInformationDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCASystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCAUnitId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordComponentTag)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContractVerificationInfoLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContractVerificationInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFeeNameW)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbCADescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCASystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReservedBits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCAPID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrivateDataBytes)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbCAServiceDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCASystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCABroadcasterGroupId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMessageControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceIds)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbComponentGroupDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComponentGroupType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordGroupId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordNumberOfCAUnit)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCAUnitCAUnitId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCAUnitNumberOfComponents)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCAUnitComponentTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordTotalBitRate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordTextW)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbDataContentDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataComponentId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEntryComponent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectorLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectorBytes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordComponentRef)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLanguageCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextW)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbDigitalCopyControlDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCopyControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordCopyControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbDownloadContentDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetComponentSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDownloadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimeOutValueDII)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLeakRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComponentTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCompatiblityDescriptorLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCompatiblityDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordModuleId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordModuleSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordModuleInfoLength)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordModuleInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextLanguageCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextW)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbEmergencyInformationDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStartEndFlag)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSignalLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAreaCode)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbEventGroupDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGroupType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfRefRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRefRecordEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbHierarchicalTransmissionDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFutureUse1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQualityLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFutureUse2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReferencePid)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbLogoTransmissionDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogoTransmissionType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogoId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogoVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDownloadDataId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogoCharW)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbSIParameterDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParameterVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUpdateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordNumberOfTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptionLength)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptionBytes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbSeriesDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSeriesId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRepeatLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProgramPattern)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpireDate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEpisodeNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastEpisodeNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSeriesNameW)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbSiParser2>();
            let _ = (interface.vtable().GetSDT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBIT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNBIT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLDT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSDTT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCDT)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEMM)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbTSInformationDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRemoteControlKeyId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTSNameW)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordTransmissionTypeInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordNumberOfServices)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordServiceIdByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIsdbTerrestrialDeliverySystemDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAreaCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGuardInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransmissionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordFrequency)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMPEG2Component>();
            let _ = (interface.vtable().PID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PCRPID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPCRPID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProgramNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProgramNumber)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMPEG2TuneRequest>();
            let _ = (interface.vtable().TSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProgNo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProgNo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMPEG2TuneRequestFactory>();
            let _ = (interface.vtable().CreateTuneRequest)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMPEG2_TIF_CONTROL>();
            let _ = (interface.vtable().RegisterTIF)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterTIF)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPIDs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePIDs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPIDCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPIDs)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSEventBinder>();
            let _ = (interface.vtable().Bind)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unbind)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidAnalogTuner>();
            let _ = (interface.vtable().Channel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChannel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VideoFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioFrequency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCountryCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SAP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSAP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChannelAvailable)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidTuner>();
            let _ = (interface.vtable().Tune)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTune)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TuningSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTuningSpace)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidVideoInputDevice>();
        }
        {
            let interface = object.as_interface::<IMSVidInputDevice>();
            let _ = (interface.vtable().IsViewable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().View)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidDevice>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPower)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Power)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Category)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClassID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._Category)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._ClassID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEqualDevice)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidAnalogTuner2>();
            let _ = (interface.vtable().TVFormats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TunerModes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumAuxInputs)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidAudioRenderer>();
            let _ = (interface.vtable().SetVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Volume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBalance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Balance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidOutputDevice>();
        }
        {
            let interface = object.as_interface::<IMSVidAudioRendererDevices>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidAudioRendererEvent2>();
            let _ = (interface.vtable().AVDecAudioDualMono)(interface.as_raw());
            let _ = (interface.vtable().AVAudioSampleRate)(interface.as_raw());
            let _ = (interface.vtable().AVAudioChannelConfig)(interface.as_raw());
            let _ = (interface.vtable().AVAudioChannelCount)(interface.as_raw());
            let _ = (interface.vtable().AVDecCommonMeanBitRate)(interface.as_raw());
            let _ = (interface.vtable().AVDDSurroundMode)(interface.as_raw());
            let _ = (interface.vtable().AVDecCommonInputFormat)(interface.as_raw());
            let _ = (interface.vtable().AVDecCommonOutputFormat)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSVidAudioRendererEvent>();
        }
        {
            let interface = object.as_interface::<IMSVidOutputDeviceEvent>();
        }
        {
            let interface = object.as_interface::<IMSVidDeviceEvent>();
            let _ = (interface.vtable().StateChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidClosedCaptioning>();
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidFeature>();
        }
        {
            let interface = object.as_interface::<IMSVidClosedCaptioning2>();
            let _ = (interface.vtable().Service)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetService)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidClosedCaptioning3>();
            let _ = (interface.vtable().TeleTextFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidCompositionSegment>();
            let _ = (interface.vtable().Compose)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Up)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Down)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidGraphSegment>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumFilters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Container)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Category)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Build)(interface.as_raw());
            let _ = (interface.vtable().PostBuild)(interface.as_raw());
            let _ = (interface.vtable().PreRun)(interface.as_raw());
            let _ = (interface.vtable().PostRun)(interface.as_raw());
            let _ = (interface.vtable().PreStop)(interface.as_raw());
            let _ = (interface.vtable().PostStop)(interface.as_raw());
            let _ = (interface.vtable().OnEventNotify)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Decompose)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPersist>();
            let _ = (interface.vtable().GetClassID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidCtl>();
            let _ = (interface.vtable().AutoSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TabStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTabStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Window)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().DisplaySize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplaySize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaintainAspectRatio)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaintainAspectRatio)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ColorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetColorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_InputsAvailable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_OutputsAvailable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get__InputsAvailable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get__OutputsAvailable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().VideoRenderersAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioRenderersAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeaturesAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InputActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputsActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputsActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VideoRendererActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVideoRendererActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioRendererActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAudioRendererActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FeaturesActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFeaturesActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().View)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Build)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Run)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Decompose)(interface.as_raw());
            let _ = (interface.vtable().DisableVideo)(interface.as_raw());
            let _ = (interface.vtable().DisableAudio)(interface.as_raw());
            let _ = (interface.vtable().ViewNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidDevice2>();
            let _ = (interface.vtable().DevicePath)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidEVR>();
            let _ = (interface.vtable().Presenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPresenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSuppressEffects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SuppressEffects)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidVideoRenderer>();
            let _ = (interface.vtable().CustomCompositorClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCustomCompositorClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._CustomCompositorClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Set_CustomCompositorClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._CustomCompositor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Set_CustomCompositor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MixerBitmap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._MixerBitmap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMixerBitmap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Set_MixerBitmap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MixerBitmapPositionRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMixerBitmapPositionRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MixerBitmapOpacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMixerBitmapOpacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetupMixerBitmap)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SourceSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourceSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OverScan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOverScan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AvailableSourceRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxVidRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinVidRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClippedSourceRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClippedSourceRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UsingOverlay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUsingOverlay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Capture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FramesPerSecond)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DecimateInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDecimateInput)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidEVREvent>();
            let _ = (interface.vtable().OnUserEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidEncoder>();
            let _ = (interface.vtable().VideoEncoderInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioEncoderInterface)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidFeatures>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidFilePlayback>();
            let _ = (interface.vtable().FileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFileName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidPlayback>();
            let _ = (interface.vtable().EnableResetOnStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableResetOnStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Run)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().get_CanStep)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Step)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPositionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PositionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidFilePlayback2>();
            let _ = (interface.vtable().Set_SourceFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Set__SourceFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidGenericSink>();
            let _ = (interface.vtable().SetSinkFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SinkStreams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSinkStreams)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidGenericSink2>();
            let _ = (interface.vtable().AddFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResetFilterList)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSVidGraphSegmentContainer>();
            let _ = (interface.vtable().Graph)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Input)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Outputs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VideoRenderer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioRenderer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Features)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Composites)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Decompose)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsWindowless)(interface.as_raw());
            let _ = (interface.vtable().GetFocus)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSVidGraphSegmentUserInput>();
            let _ = (interface.vtable().Click)(interface.as_raw());
            let _ = (interface.vtable().DblClick)(interface.as_raw());
            let _ = (interface.vtable().KeyDown)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().KeyPress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeyUp)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MouseDown)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MouseMove)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MouseUp)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidInputDevices>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidOutputDevices>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidPlaybackEvent>();
            let _ = (interface.vtable().EndOfMedia)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidInputDeviceEvent>();
        }
        {
            let interface = object.as_interface::<IMSVidRect>();
            let _ = (interface.vtable().Top)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Left)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HWnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHWnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRect)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferRecordingControl>();
            let _ = (interface.vtable().StartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStopTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecordingStopped)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecordingStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecordingType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecordingAttribute)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferSink>();
            let _ = (interface.vtable().get_ContentRecorder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ReferenceRecorder)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SinkName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSinkName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NameSetLock)(interface.as_raw());
            let _ = (interface.vtable().SBESink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferSink2>();
            let _ = (interface.vtable().UnlockProfile)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferSink3>();
            let _ = (interface.vtable().SetMinSeek)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioCounter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VideoCounter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CCCounter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WSTCounter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAudioAnalysisFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioAnalysisFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Set_AudioAnalysisFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._AudioAnalysisFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVideoAnalysisFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VideoAnalysisFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Set_VideoAnalysisFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._VideoAnalysisFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDataAnalysisFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataAnalysisFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Set_DataAnalysisFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._DataAnalysisFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LicenseErrorCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferSinkEvent>();
            let _ = (interface.vtable().CertificateFailure)(interface.as_raw());
            let _ = (interface.vtable().CertificateSuccess)(interface.as_raw());
            let _ = (interface.vtable().WriteFailure)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferSinkEvent2>();
            let _ = (interface.vtable().EncryptionOn)(interface.as_raw());
            let _ = (interface.vtable().EncryptionOff)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferSinkEvent3>();
            let _ = (interface.vtable().LicenseChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferSinkEvent4>();
            let _ = (interface.vtable().WriteFailureClear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferSource>();
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecordingAttribute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentRatings)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MaxRatingsLevel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBlockUnrated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUnratedDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SBESource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferSource2>();
            let _ = (interface.vtable().put_RateEx)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AudioCounter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VideoCounter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CCCounter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WSTCounter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferSourceEvent>();
            let _ = (interface.vtable().CertificateFailure)(interface.as_raw());
            let _ = (interface.vtable().CertificateSuccess)(interface.as_raw());
            let _ = (interface.vtable().RatingsBlocked)(interface.as_raw());
            let _ = (interface.vtable().RatingsUnblocked)(interface.as_raw());
            let _ = (interface.vtable().RatingsChanged)(interface.as_raw());
            let _ = (interface.vtable().TimeHole)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StaleDataRead)(interface.as_raw());
            let _ = (interface.vtable().ContentBecomingStale)(interface.as_raw());
            let _ = (interface.vtable().StaleFileDeleted)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSVidFilePlaybackEvent>();
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferSourceEvent2>();
            let _ = (interface.vtable().RateChange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferSourceEvent3>();
            let _ = (interface.vtable().BroadcastEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BroadcastEventEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().COPPBlocked)(interface.as_raw());
            let _ = (interface.vtable().COPPUnblocked)(interface.as_raw());
            let _ = (interface.vtable().ContentPrimarilyAudio)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSVidStreamBufferV2SourceEvent>();
            let _ = (interface.vtable().RatingsChanged)(interface.as_raw());
            let _ = (interface.vtable().TimeHole)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StaleDataRead)(interface.as_raw());
            let _ = (interface.vtable().ContentBecomingStale)(interface.as_raw());
            let _ = (interface.vtable().StaleFileDeleted)(interface.as_raw());
            let _ = (interface.vtable().RateChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BroadcastEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BroadcastEventEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ContentPrimarilyAudio)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSVidTunerEvent>();
            let _ = (interface.vtable().TuneChanged)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidVMR9>();
            let _ = (interface.vtable().Allocator_ID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllocator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSuppressEffects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SuppressEffects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Allocator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidVRGraphSegment>();
            let _ = (interface.vtable().Set_VMRendererMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Owner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseOverlay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseOverlay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Visible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ColorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetColorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Source)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Destination)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDestination)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_NativeSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BorderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBorderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaintainAspectRatio)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaintainAspectRatio)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().DisplayChange)(interface.as_raw());
            let _ = (interface.vtable().RePaint)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidVideoRenderer2>();
            let _ = (interface.vtable().Allocator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._Allocator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Allocator_ID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllocator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._SetAllocator2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSuppressEffects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SuppressEffects)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidVideoRendererDevices>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidVideoRendererEvent>();
            let _ = (interface.vtable().OverlayUnavailable)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSVidVideoRendererEvent2>();
            let _ = (interface.vtable().OverlayUnavailable)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMSVidWebDVD>();
            let _ = (interface.vtable().OnDVDEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayChapterInTitle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayChapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayChaptersAutoStop)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayAtTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayAtTimeInTitle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayPeriodInTitleAutoStop)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReplayChapter)(interface.as_raw());
            let _ = (interface.vtable().PlayPrevChapter)(interface.as_raw());
            let _ = (interface.vtable().PlayNextChapter)(interface.as_raw());
            let _ = (interface.vtable().StillOff)(interface.as_raw());
            let _ = (interface.vtable().get_AudioLanguage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().ReturnFromSubmenu)(interface.as_raw());
            let _ = (interface.vtable().ButtonsAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentButton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectAndActivateButton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActivateButton)(interface.as_raw());
            let _ = (interface.vtable().SelectRightButton)(interface.as_raw());
            let _ = (interface.vtable().SelectLeftButton)(interface.as_raw());
            let _ = (interface.vtable().SelectLowerButton)(interface.as_raw());
            let _ = (interface.vtable().SelectUpperButton)(interface.as_raw());
            let _ = (interface.vtable().ActivateAtPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectAtPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_ButtonAtPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_NumberOfChapters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TotalTitleTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TitlesAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VolumesAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentDiscSide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentDomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentChapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DVDTimeCode2bstr)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DVDDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDVDDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSubpictureStreamEnabled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsAudioStreamEnabled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CurrentSubpictureStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentSubpictureStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_SubpictureLanguage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CurrentAudioStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentAudioStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioStreamsAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AnglesAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAngle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentAngle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubpictureStreamsAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubpictureOn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubpictureOn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DVDUniqueID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AcceptParentalLevelChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyParentalLevelChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectParentalCountry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectParentalLevel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_TitleParentalLevels)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayerParentalCountry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayerParentalLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Eject)(interface.as_raw());
            let _ = (interface.vtable().UOPValid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_SPRM)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_GPRM)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_GPRM)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_DVDTextStringType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_DVDTextString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_DVDTextNumberOfStrings)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DVDTextNumberOfLanguages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_DVDTextLanguageLCID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegionChange)(interface.as_raw());
            let _ = (interface.vtable().DVDAdm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteBookmark)(interface.as_raw());
            let _ = (interface.vtable().RestoreBookmark)(interface.as_raw());
            let _ = (interface.vtable().SaveBookmark)(interface.as_raw());
            let _ = (interface.vtable().SelectDefaultAudioLanguage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SelectDefaultSubpictureLanguage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PreferredSubpictureStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultMenuLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultMenuLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultSubpictureLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultAudioLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultSubpictureLanguageExt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultAudioLanguageExt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_LanguageFromLCID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().KaraokeAudioPresentationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKaraokeAudioPresentationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_KaraokeChannelContent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_KaraokeChannelAssignment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RestorePreferredSettings)(interface.as_raw());
            let _ = (interface.vtable().get_ButtonRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DVDScreenInMouseCoordinates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDVDScreenInMouseCoordinates)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidWebDVD2>();
            let _ = (interface.vtable().get_Bookmark)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Bookmark)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidWebDVDAdm>();
            let _ = (interface.vtable().ChangePassword)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveParentalLevel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveParentalCountry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConfirmPassword)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParentalLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParentalCountry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultAudioLCID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultAudioLCID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultSubpictureLCID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultSubpictureLCID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultMenuLCID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultMenuLCID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BookmarkOnStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBookmarkOnStop)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidWebDVDEvent>();
            let _ = (interface.vtable().DVDNotify)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PlayForwards)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayBackwards)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowMenu)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Resume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectOrActivateButton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StillOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PauseOn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeCurrentAudioStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeCurrentSubpictureStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeCurrentAngle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayAtTimeInTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayAtTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayChapterInTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayChapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReplayChapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayNextChapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReturnFromSubmenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlayPrevChapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeKaraokePresMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeVideoPresMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidXDS>();
            let _ = (interface.vtable().ChannelChangeInterface)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidXDSEvent>();
            let _ = (interface.vtable().RatingChange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMSVidFeatureEvent>();
        }
        {
            let interface = object.as_interface::<IMceBurnerControl>();
            let _ = (interface.vtable().GetBurnerNoDecryption)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMpeg2Data>();
            let _ = (interface.vtable().GetSection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTable)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStreamOfSections)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMpeg2Stream>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SupplyDataBuffer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMpeg2TableFilter>();
            let _ = (interface.vtable().AddPID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemovePID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPAT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTransportStreamId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordProgramNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordProgramMapPid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindRecordProgramMapPid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterForWhenCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertNextToCurrent)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPBDAAttributesDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttributePayload)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPBDAEntitlementDescriptor>();
            let _ = (interface.vtable().GetTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetToken)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPBDASiParser>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEIT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetServices)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPBDA_EIT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceIdx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordEventId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordStartTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDuration)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPBDA_Services>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordByIndex)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProgramNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPcrPid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordStreamType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordElementaryPid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCountOfDescriptors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryServiceGatewayInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryMPEInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterForWhenCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertNextToCurrent)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPSITables>();
            let _ = (interface.vtable().GetTable)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPTFilterLicenseRenewal>();
            let _ = (interface.vtable().RenewLicenses)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelLicenseRenewal)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPersistTuneXml>();
            let _ = (interface.vtable().InitNew)(interface.as_raw());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistTuneXmlUtility>();
            let _ = (interface.vtable().Deserialize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistTuneXmlUtility2>();
            let _ = (interface.vtable().Serialize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRegisterTuner>();
            let _ = (interface.vtable().Register)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unregister)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISBE2Crossbar>();
            let _ = (interface.vtable().EnableDefaultMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInitialProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumStreams)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISBE2EnumStream>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISBE2FileScan>();
            let _ = (interface.vtable().RepairFile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISBE2GlobalEvent>();
            let _ = (interface.vtable().GetEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISBE2GlobalEvent2>();
            let _ = (interface.vtable().GetEventEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISBE2MediaTypeProfile>();
            let _ = (interface.vtable().GetStreamCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISBE2SpanningEvent>();
            let _ = (interface.vtable().GetEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISBE2StreamMap>();
            let _ = (interface.vtable().MapStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnmapStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumMappedStreams)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISCTE_EAS>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSequencyNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProtocolVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEASEventID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginatorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEASEventCodeLen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEASEventCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRawNatureOfActivationTextLen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRawNatureOfActivationText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNatureOfActivationText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTimeRemaining)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlertPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDetailsOOBSourceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDetailsMajor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDetailsMinor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDetailsAudioOOBSourceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlertText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRawAlertTextLen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRawAlertText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocationCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocationCodes)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExceptionService)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISIInbandEPG>();
            let _ = (interface.vtable().StartSIEPGScan)(interface.as_raw());
            let _ = (interface.vtable().StopSIEPGScan)(interface.as_raw());
            let _ = (interface.vtable().IsSIEPGScanRunning)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISIInbandEPGEvent>();
            let _ = (interface.vtable().SIObjectEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IScanningTuner>();
            let _ = (interface.vtable().SeekUp)(interface.as_raw());
            let _ = (interface.vtable().SeekDown)(interface.as_raw());
            let _ = (interface.vtable().ScanUp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScanDown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoProgram)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITuner>();
            let _ = (interface.vtable().TuningSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTuningSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumTuningSpaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TuneRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTuneRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Validate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PreferredComponentTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPreferredComponentTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignalStrength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TriggerSignalEvents)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IScanningTunerEx>();
            let _ = (interface.vtable().GetCurrentLocator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PerformExhaustiveScan)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TerminateCurrentScan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResumeCurrentScan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTunerScanningCapability)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTunerStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentTunerStandardCapability)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScanSignalTypeFilter)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISectionList>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeWithRawSections)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelPendingRequest)(interface.as_raw());
            let _ = (interface.vtable().GetNumberOfSections)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSectionData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProgramIdentifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableIdentifier)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IServiceLocationDescriptor>();
            let _ = (interface.vtable().GetPCR_PID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOfElements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetElementStreamType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetElementPID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetElementLanguageCode)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamBufferConfigure>();
            let _ = (interface.vtable().SetDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackingFileCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBackingFileCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBackingFileDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackingFileDuration)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamBufferConfigure2>();
            let _ = (interface.vtable().SetMultiplexedPacketSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMultiplexedPacketSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFFTransitionRates)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFFTransitionRates)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamBufferConfigure3>();
            let _ = (interface.vtable().SetStartRecConfig)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStartRecConfig)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNamespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNamespace)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamBufferDataCounters>();
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResetData)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IStreamBufferInitialize>();
            let _ = (interface.vtable().SetHKEY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSIDs)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamBufferMediaSeeking2>();
            let _ = (interface.vtable().SetRateEx)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamBufferMediaSeeking>();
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
            let interface = object.as_interface::<IStreamBufferRecComp>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IStreamBufferRecordControl>();
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecordingStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamBufferRecordingAttribute>();
            let _ = (interface.vtable().SetAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttributeCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttributeByName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttributeByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumAttributes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamBufferSink>();
            let _ = (interface.vtable().LockProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRecorder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsProfileLocked)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IStreamBufferSink2>();
            let _ = (interface.vtable().UnlockProfile)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IStreamBufferSink3>();
            let _ = (interface.vtable().SetAvailableFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStreamBufferSource>();
            let _ = (interface.vtable().SetStreamSink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITSDT>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCountOfTableDescriptors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTableDescriptorByTag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterForWhenCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertNextToCurrent)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITuneRequestInfo>();
            let _ = (interface.vtable().GetLocatorData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComponentData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateComponentList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextProgram)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreviousProgram)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextLocator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreviousLocator)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITuneRequestInfoEx>();
            let _ = (interface.vtable().CreateComponentListEx)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITunerCap>();
            let _ = (interface.vtable().get_SupportedNetworkTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_SupportedVideoFormats)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_AuxInputCount)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITunerCapEx>();
            let _ = (interface.vtable().Has608_708Caption)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITuningSpaceContainer>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TuningSpacesForCLSID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable()._TuningSpacesForCLSID2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TuningSpacesForName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumTuningSpaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITuningSpaces>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumTuningSpaces)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXDSCodec>();
            let _ = (interface.vtable().XDSToRatObjOK)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCCSubstreamService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CCSubstreamService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContentAdvisoryRating)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetXDSPacket)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrLicenseExpDate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastErrorCode)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IXDSCodecConfig>();
            let _ = (interface.vtable().GetSecureChannelObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPauseBufferTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXDSToRat>();
            let _ = (interface.vtable().Init)(interface.as_raw());
            let _ = (interface.vtable().ParseXDSBytePair)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1723,
        "every cataloged Windows.Win32.Media.DirectShow.Tv COM method and required base vtable slot was dispatched"
    );
}
