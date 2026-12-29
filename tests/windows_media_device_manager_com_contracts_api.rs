#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Media::DeviceManager::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IComponentAuthenticate,
    IMDSPDevice,
    IMDSPDevice2,
    IMDSPDevice3,
    IMDSPDeviceControl,
    IMDSPDirectTransfer,
    IMDSPEnumDevice,
    IMDSPEnumStorage,
    IMDSPObject,
    IMDSPObject2,
    IMDSPObjectInfo,
    IMDSPRevoked,
    IMDSPStorage,
    IMDSPStorage2,
    IMDSPStorage3,
    IMDSPStorage4,
    IMDSPStorageGlobals,
    IMDServiceProvider,
    IMDServiceProvider2,
    IMDServiceProvider3,
    ISCPSecureAuthenticate,
    ISCPSecureAuthenticate2,
    ISCPSecureExchange,
    ISCPSecureExchange2,
    ISCPSecureExchange3,
    ISCPSecureQuery,
    ISCPSecureQuery2,
    ISCPSecureQuery3,
    ISCPSession,
    IWMDMDevice,
    IWMDMDevice2,
    IWMDMDevice3,
    IWMDMDeviceControl,
    IWMDMDeviceSession,
    IWMDMEnumDevice,
    IWMDMEnumStorage,
    IWMDMLogger,
    IWMDMMetaData,
    IWMDMNotification,
    IWMDMObjectInfo,
    IWMDMOperation,
    IWMDMOperation2,
    IWMDMOperation3,
    IWMDMProgress,
    IWMDMProgress2,
    IWMDMProgress3,
    IWMDMRevoked,
    IWMDMStorage,
    IWMDMStorage2,
    IWMDMStorage3,
    IWMDMStorage4,
    IWMDMStorageControl,
    IWMDMStorageControl2,
    IWMDMStorageControl3,
    IWMDMStorageGlobals,
    IWMDeviceManager,
    IWMDeviceManager2,
    IWMDeviceManager3
)]
#[derive(Default)]
struct MediaDeviceManagerContractMock {
    invocations: AtomicUsize,
}

impl MediaDeviceManagerContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IComponentAuthenticate_Impl for MediaDeviceManagerContractMock_Impl {
    fn SACAuth(
        &self,
        dwprotocolid: u32,
        dwpass: u32,
        pbdatain: *const u8,
        dwdatainlen: u32,
        ppbdataout: *mut *mut u8,
        pdwdataoutlen: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SACGetProtocols(
        &self,
        ppdwprotocols: *mut *mut u32,
        pdwprotocolcount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMDSPDevice_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetName(&self, pwszname: windows_core::PWSTR, nmaxchars: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetManufacturer(
        &self,
        pwszname: windows_core::PWSTR,
        nmaxchars: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersion(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSerialNumber(
        &self,
        pserialnumber: *mut WMDMID,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPowerSource(
        &self,
        pdwpowersource: *mut u32,
        pdwpercentremaining: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDeviceIcon(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn EnumStorage(&self) -> windows_core::Result<IMDSPEnumStorage> {
        self.not_implemented()
    }
    fn GetFormatSupport(
        &self,
        pformatex: *mut *mut windows::Win32::Media::Audio::WAVEFORMATEX,
        pnformatcount: *mut u32,
        pppwszmimetype: *mut *mut windows_core::PWSTR,
        pnmimetypecount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendOpaqueCommand(&self, pcommand: *mut OPAQUECOMMAND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMDSPDevice2_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetStorage(
        &self,
        pszstoragename: &windows_core::PCWSTR,
    ) -> windows_core::Result<IMDSPStorage> {
        self.not_implemented()
    }
    fn GetFormatSupport2(
        &self,
        dwflags: u32,
        ppaudioformatex: *mut *mut windows::Win32::Media::Audio::WAVEFORMATEX,
        pnaudioformatcount: *mut u32,
        ppvideoformatex: *mut *mut windows::Win32::Media::MediaFoundation::VIDEOINFOHEADER,
        pnvideoformatcount: *mut u32,
        ppfiletype: *mut *mut WMFILECAPABILITIES,
        pnfiletypecount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecifyPropertyPages(
        &self,
        ppspecifyproppages: windows_core::OutRef<
            '_,
            windows::Win32::System::Ole::ISpecifyPropertyPages,
        >,
        pppunknowns: *mut *mut Option<windows_core::IUnknown>,
        pcunks: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCanonicalName(
        &self,
        pwszpnpname: windows_core::PWSTR,
        nmaxchars: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMDSPDevice3_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetProperty(
        &self,
        pwszpropname: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn SetProperty(
        &self,
        pwszpropname: &windows_core::PCWSTR,
        pvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFormatCapability(
        &self,
        format: WMDM_FORMATCODE,
    ) -> windows_core::Result<WMDM_FORMAT_CAPABILITY> {
        self.not_implemented()
    }
    fn DeviceIoControl(
        &self,
        dwiocontrolcode: u32,
        lpinbuffer: *const u8,
        ninbuffersize: u32,
        lpoutbuffer: *mut u8,
        pnoutbuffersize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindStorage(
        &self,
        findscope: WMDM_FIND_SCOPE,
        pwszuniqueid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IMDSPStorage> {
        self.not_implemented()
    }
}

impl IMDSPDeviceControl_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetDCStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCapabilities(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Play(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Record(
        &self,
        pformat: *const windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Seek(&self, fumode: u32, noffset: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMDSPDirectTransfer_Impl for MediaDeviceManagerContractMock_Impl {
    fn TransferToDevice(
        &self,
        pwszsourcefilepath: &windows_core::PCWSTR,
        psourceoperation: windows_core::Ref<'_, IWMDMOperation>,
        fuflags: u32,
        pwszdestinationname: &windows_core::PCWSTR,
        psourcemetadata: windows_core::Ref<'_, IWMDMMetaData>,
        ptransferprogress: windows_core::Ref<'_, IWMDMProgress>,
    ) -> windows_core::Result<IMDSPStorage> {
        self.not_implemented()
    }
}

impl IMDSPEnumDevice_Impl for MediaDeviceManagerContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        ppdevice: *mut Option<IMDSPDevice>,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IMDSPEnumDevice> {
        self.not_implemented()
    }
}

impl IMDSPEnumStorage_Impl for MediaDeviceManagerContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        ppstorage: *mut Option<IMDSPStorage>,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IMDSPEnumStorage> {
        self.not_implemented()
    }
}

impl IMDSPObject_Impl for MediaDeviceManagerContractMock_Impl {
    fn Open(&self, fumode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Read(&self, pdata: *mut u8, pdwsize: *mut u32, abmac: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Write(
        &self,
        pdata: *const u8,
        pdwsize: *mut u32,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(
        &self,
        fumode: u32,
        pprogress: windows_core::Ref<'_, IWMDMProgress>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Seek(&self, fuflags: u32, dwoffset: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rename(
        &self,
        pwsznewname: &windows_core::PCWSTR,
        pprogress: windows_core::Ref<'_, IWMDMProgress>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Move(
        &self,
        fumode: u32,
        pprogress: windows_core::Ref<'_, IWMDMProgress>,
        ptarget: windows_core::Ref<'_, IMDSPStorage>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMDSPObject2_Impl for MediaDeviceManagerContractMock_Impl {
    fn ReadOnClearChannel(&self, pdata: *mut u8, pdwsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteOnClearChannel(&self, pdata: *const u8, pdwsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMDSPObjectInfo_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetPlayLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetPlayLength(&self, dwlength: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPlayOffset(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetPlayOffset(&self, dwoffset: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTotalLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLastPlayPosition(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLongestPlayPosition(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMDSPRevoked_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetRevocationURL(
        &self,
        ppwszrevocationurl: *mut windows_core::PWSTR,
        pdwbufferlen: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMDSPStorage_Impl for MediaDeviceManagerContractMock_Impl {
    fn SetAttributes(
        &self,
        dwattributes: u32,
        pformat: *const windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStorageGlobals(&self) -> windows_core::Result<IMDSPStorageGlobals> {
        self.not_implemented()
    }
    fn GetAttributes(
        &self,
        pdwattributes: *mut u32,
        pformat: *mut windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self, pwszname: windows_core::PWSTR, nmaxchars: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDate(&self) -> windows_core::Result<WMDMDATETIME> {
        self.not_implemented()
    }
    fn GetSize(&self, pdwsizelow: *mut u32, pdwsizehigh: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRights(
        &self,
        pprights: *mut *mut WMDMRIGHTS,
        pnrightscount: *mut u32,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateStorage(
        &self,
        dwattributes: u32,
        pformat: *const windows::Win32::Media::Audio::WAVEFORMATEX,
        pwszname: &windows_core::PCWSTR,
    ) -> windows_core::Result<IMDSPStorage> {
        self.not_implemented()
    }
    fn EnumStorage(&self) -> windows_core::Result<IMDSPEnumStorage> {
        self.not_implemented()
    }
    fn SendOpaqueCommand(&self, pcommand: *mut OPAQUECOMMAND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMDSPStorage2_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetStorage(
        &self,
        pszstoragename: &windows_core::PCWSTR,
    ) -> windows_core::Result<IMDSPStorage> {
        self.not_implemented()
    }
    fn CreateStorage2(
        &self,
        dwattributes: u32,
        dwattributesex: u32,
        paudioformat: *const windows::Win32::Media::Audio::WAVEFORMATEX,
        pvideoformat: *const windows::Win32::Media::MediaFoundation::VIDEOINFOHEADER,
        pwszname: &windows_core::PCWSTR,
        qwfilesize: u64,
    ) -> windows_core::Result<IMDSPStorage> {
        self.not_implemented()
    }
    fn SetAttributes2(
        &self,
        dwattributes: u32,
        dwattributesex: u32,
        paudioformat: *const windows::Win32::Media::Audio::WAVEFORMATEX,
        pvideoformat: *const windows::Win32::Media::MediaFoundation::VIDEOINFOHEADER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttributes2(
        &self,
        pdwattributes: *mut u32,
        pdwattributesex: *mut u32,
        paudioformat: *mut windows::Win32::Media::Audio::WAVEFORMATEX,
        pvideoformat: *mut windows::Win32::Media::MediaFoundation::VIDEOINFOHEADER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMDSPStorage3_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetMetadata(
        &self,
        pmetadata: windows_core::Ref<'_, IWMDMMetaData>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMetadata(
        &self,
        pmetadata: windows_core::Ref<'_, IWMDMMetaData>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMDSPStorage4_Impl for MediaDeviceManagerContractMock_Impl {
    fn SetReferences(
        &self,
        dwrefs: u32,
        ppispstorage: *const Option<IMDSPStorage>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReferences(
        &self,
        pdwrefs: *mut u32,
        pppispstorage: *mut *mut Option<IMDSPStorage>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateStorageWithMetadata(
        &self,
        dwattributes: u32,
        pwszname: &windows_core::PCWSTR,
        pmetadata: windows_core::Ref<'_, IWMDMMetaData>,
        qwfilesize: u64,
    ) -> windows_core::Result<IMDSPStorage> {
        self.not_implemented()
    }
    fn GetSpecifiedMetadata(
        &self,
        cproperties: u32,
        ppwszpropnames: *const windows_core::PCWSTR,
        pmetadata: windows_core::Ref<'_, IWMDMMetaData>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindStorage(
        &self,
        findscope: WMDM_FIND_SCOPE,
        pwszuniqueid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IMDSPStorage> {
        self.not_implemented()
    }
    fn GetParent(&self) -> windows_core::Result<IMDSPStorage> {
        self.not_implemented()
    }
}

impl IMDSPStorageGlobals_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetCapabilities(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSerialNumber(&self, pserialnum: *mut WMDMID, abmac: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTotalSize(
        &self,
        pdwtotalsizelow: *mut u32,
        pdwtotalsizehigh: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTotalFree(
        &self,
        pdwfreelow: *mut u32,
        pdwfreehigh: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTotalBad(&self, pdwbadlow: *mut u32, pdwbadhigh: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Initialize(
        &self,
        fumode: u32,
        pprogress: windows_core::Ref<'_, IWMDMProgress>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDevice(&self) -> windows_core::Result<IMDSPDevice> {
        self.not_implemented()
    }
    fn GetRootStorage(&self) -> windows_core::Result<IMDSPStorage> {
        self.not_implemented()
    }
}

impl IMDServiceProvider_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetDeviceCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn EnumDevices(&self) -> windows_core::Result<IMDSPEnumDevice> {
        self.not_implemented()
    }
}

impl IMDServiceProvider2_Impl for MediaDeviceManagerContractMock_Impl {
    fn CreateDevice(
        &self,
        pwszdevicepath: &windows_core::PCWSTR,
        pdwcount: *mut u32,
        pppdevicearray: *mut *mut Option<IMDSPDevice>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMDServiceProvider3_Impl for MediaDeviceManagerContractMock_Impl {
    fn SetDeviceEnumPreference(&self, dwenumpref: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISCPSecureAuthenticate_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetSecureQuery(&self) -> windows_core::Result<ISCPSecureQuery> {
        self.not_implemented()
    }
}

impl ISCPSecureAuthenticate2_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetSCPSession(&self) -> windows_core::Result<ISCPSession> {
        self.not_implemented()
    }
}

impl ISCPSecureExchange_Impl for MediaDeviceManagerContractMock_Impl {
    fn TransferContainerData(
        &self,
        pdata: *const u8,
        dwsize: u32,
        pfureadyflags: *mut u32,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectData(
        &self,
        pdata: *mut u8,
        pdwsize: *mut u32,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransferComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISCPSecureExchange2_Impl for MediaDeviceManagerContractMock_Impl {
    fn TransferContainerData2(
        &self,
        pdata: *const u8,
        dwsize: u32,
        pprogresscallback: windows_core::Ref<'_, IWMDMProgress3>,
        pfureadyflags: *mut u32,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISCPSecureExchange3_Impl for MediaDeviceManagerContractMock_Impl {
    fn TransferContainerDataOnClearChannel(
        &self,
        pdevice: windows_core::Ref<'_, IMDSPDevice>,
        pdata: *const u8,
        dwsize: u32,
        pprogresscallback: windows_core::Ref<'_, IWMDMProgress3>,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetObjectDataOnClearChannel(
        &self,
        pdevice: windows_core::Ref<'_, IMDSPDevice>,
        pdata: *mut u8,
        pdwsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransferCompleteForDevice(
        &self,
        pdevice: windows_core::Ref<'_, IMDSPDevice>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISCPSecureQuery_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetDataDemands(
        &self,
        pfuflags: *mut u32,
        pdwminrightsdata: *mut u32,
        pdwminexaminedata: *mut u32,
        pdwmindecidedata: *mut u32,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExamineData(
        &self,
        fuflags: u32,
        pwszextension: &windows_core::PCWSTR,
        pdata: *const u8,
        dwsize: u32,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MakeDecision(
        &self,
        fuflags: u32,
        pdata: *const u8,
        dwsize: u32,
        dwappsec: u32,
        pbspsessionkey: *const u8,
        dwsessionkeylen: u32,
        pstorageglobals: windows_core::Ref<'_, IMDSPStorageGlobals>,
        ppexchange: windows_core::OutRef<'_, ISCPSecureExchange>,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRights(
        &self,
        pdata: *const u8,
        dwsize: u32,
        pbspsessionkey: *const u8,
        dwsessionkeylen: u32,
        pstgglobals: windows_core::Ref<'_, IMDSPStorageGlobals>,
        pprights: *mut *mut WMDMRIGHTS,
        pnrightscount: *mut u32,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISCPSecureQuery2_Impl for MediaDeviceManagerContractMock_Impl {
    fn MakeDecision2(
        &self,
        fuflags: u32,
        pdata: *const u8,
        dwsize: u32,
        dwappsec: u32,
        pbspsessionkey: *const u8,
        dwsessionkeylen: u32,
        pstorageglobals: windows_core::Ref<'_, IMDSPStorageGlobals>,
        pappcertapp: *const u8,
        dwappcertapplen: u32,
        pappcertsp: *const u8,
        dwappcertsplen: u32,
        pszrevocationurl: *mut windows_core::PWSTR,
        pdwrevocationurllen: *mut u32,
        pdwrevocationbitflag: *mut u32,
        pqwfilesize: *mut u64,
        punknown: windows_core::Ref<'_, windows_core::IUnknown>,
        ppexchange: windows_core::OutRef<'_, ISCPSecureExchange>,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISCPSecureQuery3_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetRightsOnClearChannel(
        &self,
        pdata: *const u8,
        dwsize: u32,
        pbspsessionkey: *const u8,
        dwsessionkeylen: u32,
        pstgglobals: windows_core::Ref<'_, IMDSPStorageGlobals>,
        pprogresscallback: windows_core::Ref<'_, IWMDMProgress3>,
        pprights: *mut *mut WMDMRIGHTS,
        pnrightscount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MakeDecisionOnClearChannel(
        &self,
        fuflags: u32,
        pdata: *const u8,
        dwsize: u32,
        dwappsec: u32,
        pbspsessionkey: *const u8,
        dwsessionkeylen: u32,
        pstorageglobals: windows_core::Ref<'_, IMDSPStorageGlobals>,
        pprogresscallback: windows_core::Ref<'_, IWMDMProgress3>,
        pappcertapp: *const u8,
        dwappcertapplen: u32,
        pappcertsp: *const u8,
        dwappcertsplen: u32,
        pszrevocationurl: *mut windows_core::PWSTR,
        pdwrevocationurllen: *mut u32,
        pdwrevocationbitflag: *mut u32,
        pqwfilesize: *mut u64,
        punknown: windows_core::Ref<'_, windows_core::IUnknown>,
        ppexchange: windows_core::OutRef<'_, ISCPSecureExchange>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISCPSession_Impl for MediaDeviceManagerContractMock_Impl {
    fn BeginSession(
        &self,
        pidevice: windows_core::Ref<'_, IMDSPDevice>,
        pctx: *const u8,
        dwsizectx: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSession(&self, pctx: *const u8, dwsizectx: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSecureQuery(&self) -> windows_core::Result<ISCPSecureQuery> {
        self.not_implemented()
    }
}

impl IWMDMDevice_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetName(&self, pwszname: windows_core::PWSTR, nmaxchars: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetManufacturer(
        &self,
        pwszname: windows_core::PWSTR,
        nmaxchars: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersion(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSerialNumber(
        &self,
        pserialnumber: *mut WMDMID,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPowerSource(
        &self,
        pdwpowersource: *mut u32,
        pdwpercentremaining: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDeviceIcon(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn EnumStorage(&self) -> windows_core::Result<IWMDMEnumStorage> {
        self.not_implemented()
    }
    fn GetFormatSupport(
        &self,
        ppformatex: *mut *mut windows::Win32::Media::Audio::WAVEFORMATEX,
        pnformatcount: *mut u32,
        pppwszmimetype: *mut *mut windows_core::PWSTR,
        pnmimetypecount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendOpaqueCommand(&self, pcommand: *mut OPAQUECOMMAND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMDevice2_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetStorage(
        &self,
        pszstoragename: &windows_core::PCWSTR,
    ) -> windows_core::Result<IWMDMStorage> {
        self.not_implemented()
    }
    fn GetFormatSupport2(
        &self,
        dwflags: u32,
        ppaudioformatex: *mut *mut windows::Win32::Media::Audio::WAVEFORMATEX,
        pnaudioformatcount: *mut u32,
        ppvideoformatex: *mut *mut windows::Win32::Media::MediaFoundation::VIDEOINFOHEADER,
        pnvideoformatcount: *mut u32,
        ppfiletype: *mut *mut WMFILECAPABILITIES,
        pnfiletypecount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecifyPropertyPages(
        &self,
        ppspecifyproppages: windows_core::OutRef<
            '_,
            windows::Win32::System::Ole::ISpecifyPropertyPages,
        >,
        pppunknowns: *mut *mut Option<windows_core::IUnknown>,
        pcunks: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCanonicalName(
        &self,
        pwszpnpname: windows_core::PWSTR,
        nmaxchars: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMDevice3_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetProperty(
        &self,
        pwszpropname: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn SetProperty(
        &self,
        pwszpropname: &windows_core::PCWSTR,
        pvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFormatCapability(
        &self,
        format: WMDM_FORMATCODE,
    ) -> windows_core::Result<WMDM_FORMAT_CAPABILITY> {
        self.not_implemented()
    }
    fn DeviceIoControl(
        &self,
        dwiocontrolcode: u32,
        lpinbuffer: *const u8,
        ninbuffersize: u32,
        lpoutbuffer: *mut u8,
        pnoutbuffersize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindStorage(
        &self,
        findscope: WMDM_FIND_SCOPE,
        pwszuniqueid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IWMDMStorage> {
        self.not_implemented()
    }
}

impl IWMDMDeviceControl_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCapabilities(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Play(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Record(
        &self,
        pformat: *const windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Seek(&self, fumode: u32, noffset: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMDeviceSession_Impl for MediaDeviceManagerContractMock_Impl {
    fn BeginSession(
        &self,
        r#type: WMDM_SESSION_TYPE,
        pctx: *const u8,
        dwsizectx: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSession(
        &self,
        r#type: WMDM_SESSION_TYPE,
        pctx: *const u8,
        dwsizectx: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMEnumDevice_Impl for MediaDeviceManagerContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        ppdevice: *mut Option<IWMDMDevice>,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IWMDMEnumDevice> {
        self.not_implemented()
    }
}

impl IWMDMEnumStorage_Impl for MediaDeviceManagerContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        ppstorage: *mut Option<IWMDMStorage>,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IWMDMEnumStorage> {
        self.not_implemented()
    }
}

impl IWMDMLogger_Impl for MediaDeviceManagerContractMock_Impl {
    fn IsEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Enable(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFileName(
        &self,
        pszfilename: windows_core::PSTR,
        nmaxchars: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLogFileName(&self, pszfilename: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogString(
        &self,
        dwflags: u32,
        pszsrcname: &windows_core::PCSTR,
        pszlog: &windows_core::PCSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogDword(
        &self,
        dwflags: u32,
        pszsrcname: &windows_core::PCSTR,
        pszlogformat: &windows_core::PCSTR,
        dwlog: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSizeParams(
        &self,
        pdwmaxsize: *mut u32,
        pdwshrinktosize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSizeParams(&self, dwmaxsize: u32, dwshrinktosize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMMetaData_Impl for MediaDeviceManagerContractMock_Impl {
    fn AddItem(
        &self,
        r#type: WMDM_TAG_DATATYPE,
        pwsztagname: &windows_core::PCWSTR,
        pvalue: *const u8,
        ilength: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryByName(
        &self,
        pwsztagname: &windows_core::PCWSTR,
        ptype: *mut WMDM_TAG_DATATYPE,
        pvalue: *mut *mut u8,
        pcblength: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryByIndex(
        &self,
        iindex: u32,
        ppwszname: *mut *mut u16,
        ptype: *mut WMDM_TAG_DATATYPE,
        ppvalue: *mut *mut u8,
        pcblength: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IWMDMNotification_Impl for MediaDeviceManagerContractMock_Impl {
    fn WMDMMessage(
        &self,
        dwmessagetype: u32,
        pwszcanonicalname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMObjectInfo_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetPlayLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetPlayLength(&self, dwlength: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPlayOffset(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetPlayOffset(&self, dwoffset: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTotalLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLastPlayPosition(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLongestPlayPosition(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IWMDMOperation_Impl for MediaDeviceManagerContractMock_Impl {
    fn BeginRead(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginWrite(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectName(
        &self,
        pwszname: windows_core::PWSTR,
        nmaxchars: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetObjectName(
        &self,
        pwszname: &windows_core::PCWSTR,
        nmaxchars: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectAttributes(
        &self,
        pdwattributes: *mut u32,
        pformat: *mut windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetObjectAttributes(
        &self,
        dwattributes: u32,
        pformat: *const windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectTotalSize(
        &self,
        pdwsize: *mut u32,
        pdwsizehigh: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetObjectTotalSize(&self, dwsize: u32, dwsizehigh: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransferObjectData(
        &self,
        pdata: *mut u8,
        pdwsize: *mut u32,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn End(
        &self,
        phcompletioncode: *const windows_core::HRESULT,
        pnewobject: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMOperation2_Impl for MediaDeviceManagerContractMock_Impl {
    fn SetObjectAttributes2(
        &self,
        dwattributes: u32,
        dwattributesex: u32,
        pformat: *const windows::Win32::Media::Audio::WAVEFORMATEX,
        pvideoformat: *const windows::Win32::Media::MediaFoundation::VIDEOINFOHEADER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectAttributes2(
        &self,
        pdwattributes: *mut u32,
        pdwattributesex: *mut u32,
        paudioformat: *mut windows::Win32::Media::Audio::WAVEFORMATEX,
        pvideoformat: *mut windows::Win32::Media::MediaFoundation::VIDEOINFOHEADER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMOperation3_Impl for MediaDeviceManagerContractMock_Impl {
    fn TransferObjectDataOnClearChannel(
        &self,
        pdata: *mut u8,
        pdwsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMProgress_Impl for MediaDeviceManagerContractMock_Impl {
    fn Begin(&self, dwestimatedticks: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Progress(&self, dwtranspiredticks: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn End(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMProgress2_Impl for MediaDeviceManagerContractMock_Impl {
    fn End2(&self, hrcompletioncode: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMProgress3_Impl for MediaDeviceManagerContractMock_Impl {
    fn Begin3(
        &self,
        eventid: &windows_core::GUID,
        dwestimatedticks: u32,
        pcontext: *mut OPAQUECOMMAND,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Progress3(
        &self,
        eventid: &windows_core::GUID,
        dwtranspiredticks: u32,
        pcontext: *mut OPAQUECOMMAND,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn End3(
        &self,
        eventid: &windows_core::GUID,
        hrcompletioncode: windows_core::HRESULT,
        pcontext: *mut OPAQUECOMMAND,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMRevoked_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetRevocationURL(
        &self,
        ppwszrevocationurl: *mut windows_core::PWSTR,
        pdwbufferlen: *mut u32,
        pdwrevokedbitflag: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMStorage_Impl for MediaDeviceManagerContractMock_Impl {
    fn SetAttributes(
        &self,
        dwattributes: u32,
        pformat: *const windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStorageGlobals(&self) -> windows_core::Result<IWMDMStorageGlobals> {
        self.not_implemented()
    }
    fn GetAttributes(
        &self,
        pdwattributes: *mut u32,
        pformat: *mut windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self, pwszname: windows_core::PWSTR, nmaxchars: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDate(&self) -> windows_core::Result<WMDMDATETIME> {
        self.not_implemented()
    }
    fn GetSize(&self, pdwsizelow: *mut u32, pdwsizehigh: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRights(
        &self,
        pprights: *mut *mut WMDMRIGHTS,
        pnrightscount: *mut u32,
        abmac: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumStorage(&self) -> windows_core::Result<IWMDMEnumStorage> {
        self.not_implemented()
    }
    fn SendOpaqueCommand(&self, pcommand: *mut OPAQUECOMMAND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMStorage2_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetStorage(
        &self,
        pszstoragename: &windows_core::PCWSTR,
    ) -> windows_core::Result<IWMDMStorage> {
        self.not_implemented()
    }
    fn SetAttributes2(
        &self,
        dwattributes: u32,
        dwattributesex: u32,
        pformat: *const windows::Win32::Media::Audio::WAVEFORMATEX,
        pvideoformat: *const windows::Win32::Media::MediaFoundation::VIDEOINFOHEADER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttributes2(
        &self,
        pdwattributes: *mut u32,
        pdwattributesex: *mut u32,
        paudioformat: *mut windows::Win32::Media::Audio::WAVEFORMATEX,
        pvideoformat: *mut windows::Win32::Media::MediaFoundation::VIDEOINFOHEADER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMStorage3_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetMetadata(&self) -> windows_core::Result<IWMDMMetaData> {
        self.not_implemented()
    }
    fn SetMetadata(
        &self,
        pmetadata: windows_core::Ref<'_, IWMDMMetaData>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateEmptyMetadataObject(&self) -> windows_core::Result<IWMDMMetaData> {
        self.not_implemented()
    }
    fn SetEnumPreference(
        &self,
        pmode: *mut WMDM_STORAGE_ENUM_MODE,
        nviews: u32,
        pviews: *const WMDMMetadataView,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMStorage4_Impl for MediaDeviceManagerContractMock_Impl {
    fn SetReferences(
        &self,
        dwrefs: u32,
        ppiwmdmstorage: *const Option<IWMDMStorage>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReferences(
        &self,
        pdwrefs: *mut u32,
        pppiwmdmstorage: *mut *mut Option<IWMDMStorage>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRightsWithProgress(
        &self,
        piprogresscallback: windows_core::Ref<'_, IWMDMProgress3>,
        pprights: *mut *mut WMDMRIGHTS,
        pnrightscount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecifiedMetadata(
        &self,
        cproperties: u32,
        ppwszpropnames: *const windows_core::PCWSTR,
    ) -> windows_core::Result<IWMDMMetaData> {
        self.not_implemented()
    }
    fn FindStorage(
        &self,
        findscope: WMDM_FIND_SCOPE,
        pwszuniqueid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IWMDMStorage> {
        self.not_implemented()
    }
    fn GetParent(&self) -> windows_core::Result<IWMDMStorage> {
        self.not_implemented()
    }
}

impl IWMDMStorageControl_Impl for MediaDeviceManagerContractMock_Impl {
    fn Insert(
        &self,
        fumode: u32,
        pwszfile: &windows_core::PCWSTR,
        poperation: windows_core::Ref<'_, IWMDMOperation>,
        pprogress: windows_core::Ref<'_, IWMDMProgress>,
    ) -> windows_core::Result<IWMDMStorage> {
        self.not_implemented()
    }
    fn Delete(
        &self,
        fumode: u32,
        pprogress: windows_core::Ref<'_, IWMDMProgress>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rename(
        &self,
        fumode: u32,
        pwsznewname: &windows_core::PCWSTR,
        pprogress: windows_core::Ref<'_, IWMDMProgress>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Read(
        &self,
        fumode: u32,
        pwszfile: &windows_core::PCWSTR,
        pprogress: windows_core::Ref<'_, IWMDMProgress>,
        poperation: windows_core::Ref<'_, IWMDMOperation>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Move(
        &self,
        fumode: u32,
        ptargetobject: windows_core::Ref<'_, IWMDMStorage>,
        pprogress: windows_core::Ref<'_, IWMDMProgress>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMStorageControl2_Impl for MediaDeviceManagerContractMock_Impl {
    fn Insert2(
        &self,
        fumode: u32,
        pwszfilesource: &windows_core::PCWSTR,
        pwszfiledest: &windows_core::PCWSTR,
        poperation: windows_core::Ref<'_, IWMDMOperation>,
        pprogress: windows_core::Ref<'_, IWMDMProgress>,
        punknown: windows_core::Ref<'_, windows_core::IUnknown>,
        ppnewobject: windows_core::OutRef<'_, IWMDMStorage>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMStorageControl3_Impl for MediaDeviceManagerContractMock_Impl {
    fn Insert3(
        &self,
        fumode: u32,
        futype: u32,
        pwszfilesource: &windows_core::PCWSTR,
        pwszfiledest: &windows_core::PCWSTR,
        poperation: windows_core::Ref<'_, IWMDMOperation>,
        pprogress: windows_core::Ref<'_, IWMDMProgress>,
        pmetadata: windows_core::Ref<'_, IWMDMMetaData>,
        punknown: windows_core::Ref<'_, windows_core::IUnknown>,
        ppnewobject: windows_core::OutRef<'_, IWMDMStorage>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDMStorageGlobals_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetCapabilities(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSerialNumber(&self, pserialnum: *mut WMDMID, abmac: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTotalSize(
        &self,
        pdwtotalsizelow: *mut u32,
        pdwtotalsizehigh: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTotalFree(
        &self,
        pdwfreelow: *mut u32,
        pdwfreehigh: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTotalBad(&self, pdwbadlow: *mut u32, pdwbadhigh: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Initialize(
        &self,
        fumode: u32,
        pprogress: windows_core::Ref<'_, IWMDMProgress>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDeviceManager_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetRevision(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDeviceCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn EnumDevices(&self) -> windows_core::Result<IWMDMEnumDevice> {
        self.not_implemented()
    }
}

impl IWMDeviceManager2_Impl for MediaDeviceManagerContractMock_Impl {
    fn GetDeviceFromCanonicalName(
        &self,
        pwszcanonicalname: &windows_core::PCWSTR,
    ) -> windows_core::Result<IWMDMDevice> {
        self.not_implemented()
    }
    fn EnumDevices2(&self) -> windows_core::Result<IWMDMEnumDevice> {
        self.not_implemented()
    }
    fn Reinitialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWMDeviceManager3_Impl for MediaDeviceManagerContractMock_Impl {
    fn SetDeviceEnumPreference(&self, dwenumpref: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn media_device_manager_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(MediaDeviceManagerContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IComponentAuthenticate>();
            let _ = (interface.vtable().SACAuth)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SACGetProtocols)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMDSPDevice>();
            let _ = (interface.vtable().GetName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetManufacturer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSerialNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPowerSource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumStorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormatSupport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SendOpaqueCommand)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMDSPDevice2>();
            let _ = (interface.vtable().GetStorage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFormatSupport2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSpecifyPropertyPages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCanonicalName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMDSPDevice3>();
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFormatCapability)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeviceIoControl)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindStorage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMDSPDeviceControl>();
            let _ = (interface.vtable().GetDCStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Play)(interface.as_raw());
            let _ = (interface.vtable().Record)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Seek)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMDSPDirectTransfer>();
            let _ = (interface.vtable().TransferToDevice)(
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
            let interface = object.as_interface::<IMDSPEnumDevice>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMDSPEnumStorage>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMDSPObject>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Read)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Write)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Seek)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Rename)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Move)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMDSPObject2>();
            let _ = (interface.vtable().ReadOnClearChannel)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteOnClearChannel)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMDSPObjectInfo>();
            let _ = (interface.vtable().GetPlayLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlayLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPlayOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlayOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTotalLength)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetLastPlayPosition)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetLongestPlayPosition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMDSPRevoked>();
            let _ = (interface.vtable().GetRevocationURL)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMDSPStorage>();
            let _ = (interface.vtable().SetAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStorageGlobals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRights)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateStorage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumStorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendOpaqueCommand)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMDSPStorage2>();
            let _ = (interface.vtable().GetStorage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateStorage2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAttributes2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAttributes2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMDSPStorage3>();
            let _ = (interface.vtable().GetMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMetadata)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMDSPStorage4>();
            let _ = (interface.vtable().SetReferences)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReferences)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateStorageWithMetadata)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSpecifiedMetadata)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindStorage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetParent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMDSPStorageGlobals>();
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSerialNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTotalSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTotalFree)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTotalBad)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRootStorage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMDServiceProvider>();
            let _ = (interface.vtable().GetDeviceCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumDevices)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMDServiceProvider2>();
            let _ = (interface.vtable().CreateDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMDServiceProvider3>();
            let _ = (interface.vtable().SetDeviceEnumPreference)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISCPSecureAuthenticate>();
            let _ = (interface.vtable().GetSecureQuery)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISCPSecureAuthenticate2>();
            let _ = (interface.vtable().GetSCPSession)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISCPSecureExchange>();
            let _ = (interface.vtable().TransferContainerData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ObjectData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TransferComplete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISCPSecureExchange2>();
            let _ = (interface.vtable().TransferContainerData2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISCPSecureExchange3>();
            let _ = (interface.vtable().TransferContainerDataOnClearChannel)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetObjectDataOnClearChannel)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TransferCompleteForDevice)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISCPSecureQuery>();
            let _ = (interface.vtable().GetDataDemands)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExamineData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MakeDecision)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRights)(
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
            let interface = object.as_interface::<ISCPSecureQuery2>();
            let _ = (interface.vtable().MakeDecision2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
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
            let interface = object.as_interface::<ISCPSecureQuery3>();
            let _ = (interface.vtable().GetRightsOnClearChannel)(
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
            let _ = (interface.vtable().MakeDecisionOnClearChannel)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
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
            let interface = object.as_interface::<ISCPSession>();
            let _ = (interface.vtable().BeginSession)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndSession)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSecureQuery)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMDMDevice>();
            let _ = (interface.vtable().GetName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetManufacturer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSerialNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPowerSource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumStorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormatSupport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SendOpaqueCommand)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMDMDevice2>();
            let _ = (interface.vtable().GetStorage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFormatSupport2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSpecifyPropertyPages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCanonicalName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMDevice3>();
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFormatCapability)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeviceIoControl)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindStorage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMDeviceControl>();
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Play)(interface.as_raw());
            let _ = (interface.vtable().Record)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Seek)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMDeviceSession>();
            let _ = (interface.vtable().BeginSession)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndSession)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMEnumDevice>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMDMEnumStorage>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMDMLogger>();
            let _ = (interface.vtable().IsEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogFileName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLogFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LogDword)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetSizeParams)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSizeParams)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMMetaData>();
            let _ = (interface.vtable().AddItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetItemCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMDMNotification>();
            let _ = (interface.vtable().WMDMMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMObjectInfo>();
            let _ = (interface.vtable().GetPlayLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlayLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPlayOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlayOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTotalLength)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetLastPlayPosition)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetLongestPlayPosition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMDMOperation>();
            let _ = (interface.vtable().BeginRead)(interface.as_raw());
            let _ = (interface.vtable().BeginWrite)(interface.as_raw());
            let _ = (interface.vtable().GetObjectName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetObjectName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetObjectAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetObjectAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetObjectTotalSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetObjectTotalSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TransferObjectData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().End)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMOperation2>();
            let _ = (interface.vtable().SetObjectAttributes2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetObjectAttributes2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMOperation3>();
            let _ = (interface.vtable().TransferObjectDataOnClearChannel)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMProgress>();
            let _ = (interface.vtable().Begin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Progress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().End)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMDMProgress2>();
            let _ = (interface.vtable().End2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMDMProgress3>();
            let _ = (interface.vtable().Begin3)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Progress3)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().End3)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMRevoked>();
            let _ = (interface.vtable().GetRevocationURL)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMStorage>();
            let _ = (interface.vtable().SetAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStorageGlobals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRights)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumStorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendOpaqueCommand)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMDMStorage2>();
            let _ = (interface.vtable().GetStorage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAttributes2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAttributes2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMStorage3>();
            let _ = (interface.vtable().GetMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateEmptyMetadataObject)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetEnumPreference)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMStorage4>();
            let _ = (interface.vtable().SetReferences)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReferences)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRightsWithProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSpecifiedMetadata)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindStorage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetParent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMDMStorageControl>();
            let _ = (interface.vtable().Insert)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Rename)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Read)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Move)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDMStorageControl2>();
            let _ = (interface.vtable().Insert2)(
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
            let interface = object.as_interface::<IWMDMStorageControl3>();
            let _ = (interface.vtable().Insert3)(
                interface.as_raw(),
                Default::default(),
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
            let interface = object.as_interface::<IWMDMStorageGlobals>();
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSerialNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTotalSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTotalFree)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTotalBad)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMDeviceManager>();
            let _ = (interface.vtable().GetRevision)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumDevices)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWMDeviceManager2>();
            let _ = (interface.vtable().GetDeviceFromCanonicalName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumDevices2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reinitialize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWMDeviceManager3>();
            let _ = (interface.vtable().SetDeviceEnumPreference)(
                interface.as_raw(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        234,
        "every cataloged Windows.Win32.Media.DeviceManager COM method and required base vtable slot was dispatched"
    );
}
