#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::ApplicationInstallationAndServicing::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IAssemblyCache,
    IAssemblyCacheItem,
    IAssemblyName,
    IEnumMsmDependency,
    IEnumMsmError,
    IEnumMsmString,
    IMsmDependencies,
    IDispatch,
    IMsmDependency,
    IMsmError,
    IMsmErrors,
    IMsmGetFiles,
    IMsmMerge,
    IMsmStrings,
    IPMApplicationInfo,
    IPMApplicationInfoEnumerator,
    IPMBackgroundServiceAgentInfo,
    IPMBackgroundServiceAgentInfoEnumerator,
    IPMBackgroundWorkerInfo,
    IPMBackgroundWorkerInfoEnumerator,
    IPMDeploymentManager,
    IPMEnumerationManager,
    IPMExtensionCachedFileUpdaterInfo,
    IPMExtensionContractInfo,
    IPMExtensionFileExtensionInfo,
    IPMExtensionFileOpenPickerInfo,
    IPMExtensionFileSavePickerInfo,
    IPMExtensionInfo,
    IPMExtensionInfoEnumerator,
    IPMExtensionProtocolInfo,
    IPMExtensionShareTargetInfo,
    IPMLiveTileJobInfo,
    IPMLiveTileJobInfoEnumerator,
    IPMTaskInfo,
    IPMTaskInfoEnumerator,
    IPMTileInfo,
    IPMTileInfoEnumerator,
    IPMTilePropertyEnumerator,
    IPMTilePropertyInfo,
    IValidate
)]
#[derive(Default)]
struct AppInstallContractMock {
    invocations: AtomicUsize,
}

impl AppInstallContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(AppInstallContractMock_Impl);

impl IAssemblyCache_Impl for AppInstallContractMock_Impl {
    fn UninstallAssembly(
        &self,
        dwflags: u32,
        pszassemblyname: &windows_core::PCWSTR,
        prefdata: *mut FUSION_INSTALL_REFERENCE,
        puldisposition: *mut IASSEMBLYCACHE_UNINSTALL_DISPOSITION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryAssemblyInfo(
        &self,
        dwflags: QUERYASMINFO_FLAGS,
        pszassemblyname: &windows_core::PCWSTR,
        pasminfo: *mut ASSEMBLY_INFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateAssemblyCacheItem(
        &self,
        dwflags: u32,
        pvreserved: *mut core::ffi::c_void,
        ppasmitem: windows_core::OutRef<'_, IAssemblyCacheItem>,
        pszassemblyname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reserved(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn InstallAssembly(
        &self,
        dwflags: u32,
        pszmanifestfilepath: &windows_core::PCWSTR,
        prefdata: *mut FUSION_INSTALL_REFERENCE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAssemblyCacheItem_Impl for AppInstallContractMock_Impl {
    fn CreateStream(
        &self,
        dwflags: u32,
        pszstreamname: &windows_core::PCWSTR,
        dwformat: u32,
        dwformatflags: u32,
        ppistream: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>,
        pulimaxsize: *mut u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(&self, dwflags: u32, puldisposition: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbortItem(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAssemblyName_Impl for AppInstallContractMock_Impl {
    fn SetProperty(
        &self,
        propertyid: u32,
        pvproperty: *mut core::ffi::c_void,
        cbproperty: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(
        &self,
        propertyid: u32,
        pvproperty: *mut core::ffi::c_void,
        pcbproperty: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finalize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisplayName(
        &self,
        szdisplayname: windows_core::PWSTR,
        pccdisplayname: *mut u32,
        dwdisplayflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reserved(
        &self,
        refiid: *const windows_core::GUID,
        punkreserved1: windows_core::Ref<'_, windows_core::IUnknown>,
        punkreserved2: windows_core::Ref<'_, windows_core::IUnknown>,
        szreserved: &windows_core::PCWSTR,
        llreserved: i64,
        pvreserved: *mut core::ffi::c_void,
        cbreserved: u32,
        ppreserved: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(
        &self,
        lpcwbuffer: *mut u32,
        pwzname: windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersion(
        &self,
        pdwversionhi: *mut u32,
        pdwversionlow: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEqual(
        &self,
        pname: windows_core::Ref<'_, IAssemblyName>,
        dwcmpflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IAssemblyName> {
        self.not_implemented()
    }
}

impl IEnumMsmDependency_Impl for AppInstallContractMock_Impl {
    fn Next(
        &self,
        cfetch: u32,
        rgmsmdependencies: windows_core::OutRef<'_, IMsmDependency>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, cskip: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumMsmDependency> {
        self.not_implemented()
    }
}

impl IEnumMsmError_Impl for AppInstallContractMock_Impl {
    fn Next(
        &self,
        cfetch: u32,
        rgmsmerrors: windows_core::OutRef<'_, IMsmError>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, cskip: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumMsmError> {
        self.not_implemented()
    }
}

impl IEnumMsmString_Impl for AppInstallContractMock_Impl {
    fn Next(
        &self,
        cfetch: u32,
        rgbstrstrings: *mut windows_core::BSTR,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, cskip: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumMsmString> {
        self.not_implemented()
    }
}

impl IMsmDependencies_Impl for AppInstallContractMock_Impl {
    fn get_Item(&self, item: i32) -> windows_core::Result<IMsmDependency> {
        self.not_implemented()
    }
    fn Count(&self, count: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMsmDependency_Impl for AppInstallContractMock_Impl {
    fn Module(&self, module: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Language(&self, language: *mut i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Version(&self, version: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMsmError_Impl for AppInstallContractMock_Impl {
    fn Type(&self, errortype: *mut msmErrorType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Path(&self, errorpath: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Language(&self, errorlanguage: *mut i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DatabaseTable(&self, errortable: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DatabaseKeys(&self) -> windows_core::Result<IMsmStrings> {
        self.not_implemented()
    }
    fn ModuleTable(&self, errortable: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModuleKeys(&self) -> windows_core::Result<IMsmStrings> {
        self.not_implemented()
    }
}

impl IMsmErrors_Impl for AppInstallContractMock_Impl {
    fn get_Item(&self, item: i32) -> windows_core::Result<IMsmError> {
        self.not_implemented()
    }
    fn Count(&self, count: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMsmGetFiles_Impl for AppInstallContractMock_Impl {
    fn ModuleFiles(&self) -> windows_core::Result<IMsmStrings> {
        self.not_implemented()
    }
}

impl IMsmMerge_Impl for AppInstallContractMock_Impl {
    fn OpenDatabase(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenModule(&self, path: &windows_core::BSTR, language: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseDatabase(
        &self,
        commit: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseModule(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLog(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseLog(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Log(&self, message: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Errors(&self) -> windows_core::Result<IMsmErrors> {
        self.not_implemented()
    }
    fn Dependencies(&self) -> windows_core::Result<IMsmDependencies> {
        self.not_implemented()
    }
    fn Merge(
        &self,
        feature: &windows_core::BSTR,
        redirectdir: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Connect(&self, feature: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExtractCAB(&self, filename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExtractFiles(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMsmStrings_Impl for AppInstallContractMock_Impl {
    fn get_Item(&self, item: i32, r#return: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Count(&self, count: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IPMApplicationInfo_Impl for AppInstallContractMock_Impl {
    fn ProductID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn InstanceID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn OfferID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn DefaultTask(&self, pdefaulttask: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppTitle(&self, papptitle: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IconPath(&self, pappiconpath: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotificationState(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn AppInstallType(&self) -> windows_core::Result<PM_APPLICATION_INSTALL_TYPE> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<PM_APPLICATION_STATE> {
        self.not_implemented()
    }
    fn IsRevoked(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn UpdateAvailable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn InstallDate(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn IsUninstallable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsThemable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsTrial(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn InstallPath(&self, pinstallpath: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DataRoot(&self, pdataroot: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Genre(&self) -> windows_core::Result<PM_APP_GENRE> {
        self.not_implemented()
    }
    fn Publisher(&self, ppublisher: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Author(&self, pauthor: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self, pdescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Version(&self, pversion: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_InvocationInfo(
        &self,
        pimageurn: *mut windows_core::BSTR,
        pparameters: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppPlatMajorVersion(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn AppPlatMinorVersion(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn PublisherID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn IsMultiCore(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SID(&self, psid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppPlatMajorVersionLightUp(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn AppPlatMinorVersionLightUp(&self) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn set_UpdateAvailable(
        &self,
        isupdateavailable: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_NotificationState(&self, isnotified: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_IconPath(&self, appiconpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_UninstallableState(
        &self,
        isuninstallable: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPinableOnKidZone(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsOriginallyPreInstalled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsInstallOnSD(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsOptoutOnSD(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsOptoutBackupRestore(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn set_EnterpriseDisabled(&self, isdisabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_EnterpriseUninstallable(
        &self,
        isuninstallable: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnterpriseDisabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn EnterpriseUninstallable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsVisibleOnAppList(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsInboxApp(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn StorageID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn StartAppBlob(&self, pblob: *mut PM_STARTAPPBLOB) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsMovable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn DeploymentAppEnumerationHubFilter(&self) -> windows_core::Result<PM_TILE_HUBTYPE> {
        self.not_implemented()
    }
    fn ModifiedDate(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn IsOriginallyRestored(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn ShouldDeferMdilBind(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsFullyPreInstall(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn set_IsMdilMaintenanceNeeded(
        &self,
        fismdilmaintenanceneeded: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_Title(&self, apptitle: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPMApplicationInfoEnumerator_Impl for AppInstallContractMock_Impl {
    fn Next(&self) -> windows_core::Result<IPMApplicationInfo> {
        self.not_implemented()
    }
}

impl IPMBackgroundServiceAgentInfo_Impl for AppInstallContractMock_Impl {
    fn ProductID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn TaskID(&self, ptaskid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BSAID(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn BGSpecifier(&self, pbgspecifier: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BGName(&self, pbgname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BGSource(&self, pbgsource: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BGType(&self, pbgtype: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPeriodic(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsScheduled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsScheduleAllowed(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Description(&self, pdescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsLaunchOnBoot(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn set_IsScheduled(&self, isscheduled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_IsScheduleAllowed(
        &self,
        isscheduleallowed: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPMBackgroundServiceAgentInfoEnumerator_Impl for AppInstallContractMock_Impl {
    fn Next(&self) -> windows_core::Result<IPMBackgroundServiceAgentInfo> {
        self.not_implemented()
    }
}

impl IPMBackgroundWorkerInfo_Impl for AppInstallContractMock_Impl {
    fn ProductID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn TaskID(&self, ptaskid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BGName(&self, pbgname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxStartupLatency(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ExpectedRuntime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsBootWorker(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IPMBackgroundWorkerInfoEnumerator_Impl for AppInstallContractMock_Impl {
    fn Next(&self) -> windows_core::Result<IPMBackgroundWorkerInfo> {
        self.not_implemented()
    }
}

impl IPMDeploymentManager_Impl for AppInstallContractMock_Impl {
    fn ReportDownloadBegin(&self, productid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReportDownloadProgress(
        &self,
        productid: &windows_core::GUID,
        usprogress: u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReportDownloadComplete(
        &self,
        productid: &windows_core::GUID,
        hrresult: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginInstall(&self, pinstallinfo: *const PM_INSTALLINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginUpdate(&self, pupdateinfo: *const PM_UPDATEINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginDeployPackage(&self, pinstallinfo: *const PM_INSTALLINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginUpdateDeployedPackageLegacy(
        &self,
        pupdateinfo: *const PM_UPDATEINFO_LEGACY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginUninstall(&self, productid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginEnterpriseAppInstall(
        &self,
        pinstallinfo: *const PM_INSTALLINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginEnterpriseAppUpdate(
        &self,
        pupdateinfo: *const PM_UPDATEINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginUpdateLicense(
        &self,
        productid: &windows_core::GUID,
        offerid: &windows_core::GUID,
        pblicense: *const u8,
        cblicense: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLicenseChallenge(
        &self,
        packagepath: &windows_core::BSTR,
        ppbchallenge: *mut *mut u8,
        pcbchallenge: *mut u32,
        ppbkid: *mut *mut u8,
        pcbkid: *mut u32,
        ppbdeviceid: *mut *mut u8,
        pcbdeviceid: *mut u32,
        ppbsaltvalue: *mut *mut u8,
        pcbsaltvalue: *mut u32,
        ppbkgvvalue: *mut *mut u8,
        pcbkgvvalue: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLicenseChallengeByProductID(
        &self,
        productid: &windows_core::GUID,
        ppbchallenge: *mut *mut u8,
        pcblicense: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLicenseChallengeByProductID2(
        &self,
        productid: &windows_core::GUID,
        ppbchallenge: *mut *mut u8,
        pcblicense: *mut u32,
        ppbkid: *mut *mut u8,
        pcbkid: *mut u32,
        ppbdeviceid: *mut *mut u8,
        pcbdeviceid: *mut u32,
        ppbsaltvalue: *mut *mut u8,
        pcbsaltvalue: *mut u32,
        ppbkgvvalue: *mut *mut u8,
        pcbkgvvalue: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RevokeLicense(&self, productid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RebindMdilBinaries(
        &self,
        productid: &windows_core::GUID,
        filenames: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RebindAllMdilBinaries(
        &self,
        productid: &windows_core::GUID,
        instanceid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegenerateXbf(
        &self,
        productid: &windows_core::GUID,
        assemblypaths: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateXbfForCurrentLocale(
        &self,
        productid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginProvision(
        &self,
        productid: &windows_core::GUID,
        xmlpath: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginDeprovision(&self, productid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReindexSQLCEDatabases(&self, productid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetApplicationsNeedMaintenance(
        &self,
        requiredmaintenanceoperations: u32,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn UpdateChamberProfile(&self, productid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnterprisePolicyIsApplicationAllowed(
        &self,
        productid: &windows_core::GUID,
        publishername: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn BeginUpdateDeployedPackage(
        &self,
        pupdateinfo: *const PM_UPDATEINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReportRestoreCancelled(&self, productid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResolveResourceString(
        &self,
        resourcestring: &windows_core::PCWSTR,
        presolvedresourcestring: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateCapabilitiesForModernApps(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReportDownloadStatusUpdate(
        &self,
        productid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginUninstallWithOptions(
        &self,
        productid: &windows_core::GUID,
        removaloptions: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BindDeferredMdilBinaries(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateXamlLightupXbfForCurrentLocale(
        &self,
        packagefamilyname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddLicenseForAppx(
        &self,
        productid: &windows_core::GUID,
        pblicense: *const u8,
        cblicense: u32,
        pbplayreadyheader: *const u8,
        cbplayreadyheader: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FixJunctionsForAppsOnSDCard(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPMEnumerationManager_Impl for AppInstallContractMock_Impl {
    fn get_AllApplications(
        &self,
        ppappenum: windows_core::OutRef<'_, IPMApplicationInfoEnumerator>,
        filter: &PM_ENUM_FILTER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AllTiles(
        &self,
        pptileenum: windows_core::OutRef<'_, IPMTileInfoEnumerator>,
        filter: &PM_ENUM_FILTER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AllTasks(
        &self,
        pptaskenum: windows_core::OutRef<'_, IPMTaskInfoEnumerator>,
        filter: &PM_ENUM_FILTER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AllExtensions(
        &self,
        ppextensionenum: windows_core::OutRef<'_, IPMExtensionInfoEnumerator>,
        filter: &PM_ENUM_FILTER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AllBackgroundServiceAgents(
        &self,
        ppbsaenum: windows_core::OutRef<'_, IPMBackgroundServiceAgentInfoEnumerator>,
        filter: &PM_ENUM_FILTER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AllBackgroundWorkers(
        &self,
        ppbswenum: windows_core::OutRef<'_, IPMBackgroundWorkerInfoEnumerator>,
        filter: &PM_ENUM_FILTER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ApplicationInfo(
        &self,
        productid: &windows_core::GUID,
    ) -> windows_core::Result<IPMApplicationInfo> {
        self.not_implemented()
    }
    fn get_TileInfo(
        &self,
        productid: &windows_core::GUID,
        tileid: &windows_core::BSTR,
    ) -> windows_core::Result<IPMTileInfo> {
        self.not_implemented()
    }
    fn get_TaskInfo(
        &self,
        productid: &windows_core::GUID,
        taskid: &windows_core::BSTR,
    ) -> windows_core::Result<IPMTaskInfo> {
        self.not_implemented()
    }
    fn get_TaskInfoEx(
        &self,
        productid: &windows_core::GUID,
        taskid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IPMTaskInfo> {
        self.not_implemented()
    }
    fn get_BackgroundServiceAgentInfo(
        &self,
        bsaid: u32,
    ) -> windows_core::Result<IPMBackgroundServiceAgentInfo> {
        self.not_implemented()
    }
    fn AllLiveTileJobs(&self) -> windows_core::Result<IPMLiveTileJobInfoEnumerator> {
        self.not_implemented()
    }
    fn get_LiveTileJob(
        &self,
        productid: &windows_core::GUID,
        tileid: &windows_core::BSTR,
        recurrencetype: PM_LIVETILE_RECURRENCE_TYPE,
    ) -> windows_core::Result<IPMLiveTileJobInfo> {
        self.not_implemented()
    }
    fn get_ApplicationInfoExternal(
        &self,
        productid: &windows_core::GUID,
    ) -> windows_core::Result<IPMApplicationInfo> {
        self.not_implemented()
    }
    fn get_FileHandlerGenericLogo(
        &self,
        filetype: &windows_core::BSTR,
        logosize: PM_LOGO_SIZE,
        plogo: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ApplicationInfoFromAccessClaims(
        &self,
        sysappid0: &windows_core::BSTR,
        sysappid1: &windows_core::BSTR,
    ) -> windows_core::Result<IPMApplicationInfo> {
        self.not_implemented()
    }
    fn get_StartTileEnumeratorBlob(
        &self,
        filter: &PM_ENUM_FILTER,
        pctiles: *mut u32,
        pptileblobs: *mut *mut PM_STARTTILEBLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_StartAppEnumeratorBlob(
        &self,
        filter: &PM_ENUM_FILTER,
        pcapps: *mut u32,
        ppappblobs: *mut *mut PM_STARTAPPBLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPMExtensionCachedFileUpdaterInfo_Impl for AppInstallContractMock_Impl {
    fn SupportsUpdates(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IPMExtensionContractInfo_Impl for AppInstallContractMock_Impl {
    fn get_InvocationInfo(
        &self,
        paumid: *mut windows_core::BSTR,
        pargs: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPMExtensionFileExtensionInfo_Impl for AppInstallContractMock_Impl {
    fn Name(&self, pname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayName(&self, pdisplayname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Logo(
        &self,
        logosize: PM_LOGO_SIZE,
        plogo: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ContentType(
        &self,
        filetype: &windows_core::BSTR,
        pcontenttype: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_FileType(
        &self,
        contenttype: &windows_core::BSTR,
        pfiletype: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_InvocationInfo(
        &self,
        pimageurn: *mut windows_core::BSTR,
        pparameters: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AllFileTypes(
        &self,
        pcbtypes: *mut u32,
        pptypes: *mut *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPMExtensionFileOpenPickerInfo_Impl for AppInstallContractMock_Impl {
    fn get_AllFileTypes(
        &self,
        pctypes: *mut u32,
        pptypes: *mut *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SupportsAllFileTypes(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IPMExtensionFileSavePickerInfo_Impl for AppInstallContractMock_Impl {
    fn get_AllFileTypes(
        &self,
        pctypes: *mut u32,
        pptypes: *mut *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SupportsAllFileTypes(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IPMExtensionInfo_Impl for AppInstallContractMock_Impl {
    fn SupplierPID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SupplierTaskID(&self, psuppliertid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Title(&self, ptitle: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IconPath(&self, piconpath: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExtraFile(&self, pfilepath: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_InvocationInfo(
        &self,
        pimageurn: *mut windows_core::BSTR,
        pparameters: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPMExtensionInfoEnumerator_Impl for AppInstallContractMock_Impl {
    fn Next(&self) -> windows_core::Result<IPMExtensionInfo> {
        self.not_implemented()
    }
}

impl IPMExtensionProtocolInfo_Impl for AppInstallContractMock_Impl {
    fn Protocol(&self, pprotocol: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_InvocationInfo(
        &self,
        pimageurn: *mut windows_core::BSTR,
        pparameters: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPMExtensionShareTargetInfo_Impl for AppInstallContractMock_Impl {
    fn get_AllFileTypes(
        &self,
        pctypes: *mut u32,
        pptypes: *mut *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AllDataFormats(
        &self,
        pcdataformats: *mut u32,
        ppdataformats: *mut *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SupportsAllFileTypes(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IPMLiveTileJobInfo_Impl for AppInstallContractMock_Impl {
    fn ProductID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn TileID(&self, ptileid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NextSchedule(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn set_NextSchedule(
        &self,
        ftnextschedule: &windows::Win32::Foundation::FILETIME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartSchedule(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn set_StartSchedule(
        &self,
        ftstartschedule: &windows::Win32::Foundation::FILETIME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IntervalDuration(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn set_IntervalDuration(&self, ulintervalduration: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RunForever(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn set_RunForever(&self, frunforever: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxRunCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn set_MaxRunCount(&self, ulmaxruncount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RunCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn set_RunCount(&self, ulruncount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecurrenceType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn set_RecurrenceType(&self, ulrecurrencetype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_TileXML(
        &self,
        ptilexml: *mut *mut u8,
        pcbtilexml: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_TileXML(&self, ptilexml: *const u8, cbtilexml: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_UrlXML(&self, purlxml: *mut *mut u8, pcburlxml: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_UrlXML(&self, purlxml: *const u8, cburlxml: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttemptCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn set_AttemptCount(&self, ulattemptcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadState(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn set_DownloadState(&self, uldownloadstate: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPMLiveTileJobInfoEnumerator_Impl for AppInstallContractMock_Impl {
    fn Next(&self) -> windows_core::Result<IPMLiveTileJobInfo> {
        self.not_implemented()
    }
}

impl IPMTaskInfo_Impl for AppInstallContractMock_Impl {
    fn ProductID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn TaskID(&self, ptaskid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NavigationPage(&self, pnavigationpage: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TaskTransition(&self) -> windows_core::Result<PM_TASK_TRANSITION> {
        self.not_implemented()
    }
    fn RuntimeType(&self) -> windows_core::Result<PACKMAN_RUNTIME> {
        self.not_implemented()
    }
    fn ActivationPolicy(&self) -> windows_core::Result<PM_ACTIVATION_POLICY> {
        self.not_implemented()
    }
    fn TaskType(&self) -> windows_core::Result<PM_TASK_TYPE> {
        self.not_implemented()
    }
    fn get_InvocationInfo(
        &self,
        pimageurn: *mut windows_core::BSTR,
        pparameters: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImagePath(&self, pimagepath: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImageParams(&self, pimageparams: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InstallRootFolder(
        &self,
        pinstallrootfolder: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DataRootFolder(&self, pdatarootfolder: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSingleInstanceHost(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsInteropEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn ApplicationState(&self) -> windows_core::Result<PM_APPLICATION_STATE> {
        self.not_implemented()
    }
    fn InstallType(&self) -> windows_core::Result<PM_APPLICATION_INSTALL_TYPE> {
        self.not_implemented()
    }
    fn get_Version(
        &self,
        ptargetmajorversion: *mut u8,
        ptargetminorversion: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BitsPerPixel(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn SuppressesDehydration(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn BackgroundExecutionAbilities(
        &self,
        pbackgroundexecutionabilities: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsOptedForExtendedMem(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IPMTaskInfoEnumerator_Impl for AppInstallContractMock_Impl {
    fn Next(&self) -> windows_core::Result<IPMTaskInfo> {
        self.not_implemented()
    }
}

impl IPMTileInfo_Impl for AppInstallContractMock_Impl {
    fn ProductID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn TileID(&self, ptileid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TemplateType(&self) -> windows_core::Result<TILE_TEMPLATE_TYPE> {
        self.not_implemented()
    }
    fn get_HubPinnedState(
        &self,
        hubtype: PM_TILE_HUBTYPE,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn get_HubPosition(&self, hubtype: PM_TILE_HUBTYPE) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsNotified(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsDefault(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn TaskID(&self, ptaskid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TileType(&self) -> windows_core::Result<PM_STARTTILE_TYPE> {
        self.not_implemented()
    }
    fn IsThemable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn get_PropertyById(&self, propid: u32) -> windows_core::Result<IPMTilePropertyInfo> {
        self.not_implemented()
    }
    fn get_InvocationInfo(
        &self,
        pimageurn: *mut windows_core::BSTR,
        pparameters: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PropertyEnum(&self) -> windows_core::Result<IPMTilePropertyEnumerator> {
        self.not_implemented()
    }
    fn get_HubTileSize(&self, hubtype: PM_TILE_HUBTYPE) -> windows_core::Result<PM_TILE_SIZE> {
        self.not_implemented()
    }
    fn set_HubPosition(&self, hubtype: PM_TILE_HUBTYPE, position: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_NotifiedState(&self, notified: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_HubPinnedState(
        &self,
        hubtype: PM_TILE_HUBTYPE,
        pinned: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_HubTileSize(
        &self,
        hubtype: PM_TILE_HUBTYPE,
        size: PM_TILE_SIZE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_InvocationInfo(
        &self,
        taskname: &windows_core::BSTR,
        taskparameters: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartTileBlob(&self, pblob: *mut PM_STARTTILEBLOB) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRestoring(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsAutoRestoreDisabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn set_IsRestoring(&self, restoring: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_IsAutoRestoreDisabled(
        &self,
        autorestoredisabled: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPMTileInfoEnumerator_Impl for AppInstallContractMock_Impl {
    fn Next(&self) -> windows_core::Result<IPMTileInfo> {
        self.not_implemented()
    }
}

impl IPMTilePropertyEnumerator_Impl for AppInstallContractMock_Impl {
    fn Next(&self) -> windows_core::Result<IPMTilePropertyInfo> {
        self.not_implemented()
    }
}

impl IPMTilePropertyInfo_Impl for AppInstallContractMock_Impl {
    fn PropertyID(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn PropertyValue(&self, ppropvalue: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_Property(&self, propvalue: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IValidate_Impl for AppInstallContractMock_Impl {
    fn OpenDatabase(&self, szdatabase: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenCUB(&self, szcubfile: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseDatabase(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseCUB(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDisplay(
        &self,
        pdisplayfunction: LPDISPLAYVAL,
        pcontext: *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStatus(
        &self,
        pstatusfunction: LPEVALCOMCALLBACK,
        pcontext: *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Validate(&self, wzices: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn appinstall_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(AppInstallContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAssemblyCache>();
            let _ = (interface.vtable().UninstallAssembly)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryAssemblyInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateAssemblyCacheItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reserved)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InstallAssembly)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IAssemblyCacheItem>();
            let _ = (interface.vtable().CreateStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Commit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AbortItem)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAssemblyName>();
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
            let _ = (interface.vtable().Finalize)(interface.as_raw());
            let _ = (interface.vtable().GetDisplayName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reserved)(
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
            let _ = (interface.vtable().GetName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetVersion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsEqual)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumMsmDependency>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumMsmError>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumMsmString>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMsmDependencies>();
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIDsOfNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Invoke)(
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
            let interface = object.as_interface::<IMsmDependency>();
            let _ = (interface.vtable().Module)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Language)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMsmError>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Language)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DatabaseTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DatabaseKeys)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModuleTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModuleKeys)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMsmErrors>();
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMsmGetFiles>();
            let _ = (interface.vtable().ModuleFiles)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMsmMerge>();
            let _ = (interface.vtable().OpenDatabase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenModule)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CloseDatabase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloseModule)(interface.as_raw());
            let _ = (interface.vtable().OpenLog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloseLog)(interface.as_raw());
            let _ = (interface.vtable().Log)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Errors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Dependencies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Merge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtractCAB)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtractFiles)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMsmStrings>();
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMApplicationInfo>();
            let _ = (interface.vtable().ProductID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InstanceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OfferID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultTask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IconPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotificationState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppInstallType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRevoked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InstallDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUninstallable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsThemable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsTrial)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InstallPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Genre)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Publisher)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Author)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_InvocationInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().AppPlatMajorVersion)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AppPlatMinorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PublisherID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsMultiCore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppPlatMajorVersionLightUp)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AppPlatMinorVersionLightUp)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().set_UpdateAvailable)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().set_NotificationState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_IconPath)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().set_UninstallableState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPinableOnKidZone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsOriginallyPreInstalled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().IsInstallOnSD)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsOptoutOnSD)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsOptoutBackupRestore)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().set_EnterpriseDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_EnterpriseUninstallable)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EnterpriseDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnterpriseUninstallable)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().IsVisibleOnAppList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsInboxApp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StorageID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartAppBlob)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsMovable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeploymentAppEnumerationHubFilter)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ModifiedDate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsOriginallyRestored)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ShouldDeferMdilBind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsFullyPreInstall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_IsMdilMaintenanceNeeded)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().set_Title)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMApplicationInfoEnumerator>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMBackgroundServiceAgentInfo>();
            let _ = (interface.vtable().ProductID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TaskID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BSAID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BGSpecifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BGName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BGSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BGType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPeriodic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsScheduled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsScheduleAllowed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsLaunchOnBoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_IsScheduled)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().set_IsScheduleAllowed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMBackgroundServiceAgentInfoEnumerator>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMBackgroundWorkerInfo>();
            let _ = (interface.vtable().ProductID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TaskID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BGName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxStartupLatency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExpectedRuntime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsBootWorker)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMBackgroundWorkerInfoEnumerator>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMDeploymentManager>();
            let _ =
                (interface.vtable().ReportDownloadBegin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportDownloadProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReportDownloadComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginInstall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginUpdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginDeployPackage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginUpdateDeployedPackageLegacy)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginUninstall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginEnterpriseAppInstall)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginEnterpriseAppUpdate)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginUpdateLicense)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLicenseChallenge)(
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
            );
            let _ = (interface.vtable().GetLicenseChallengeByProductID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLicenseChallengeByProductID2)(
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
            );
            let _ = (interface.vtable().RevokeLicense)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RebindMdilBinaries)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RebindAllMdilBinaries)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RegenerateXbf)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GenerateXbfForCurrentLocale)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginProvision)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginDeprovision)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ReindexSQLCEDatabases)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplicationsNeedMaintenance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().UpdateChamberProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnterprisePolicyIsApplicationAllowed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginUpdateDeployedPackage)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ReportRestoreCancelled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResolveResourceString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UpdateCapabilitiesForModernApps)(interface.as_raw());
            let _ = (interface.vtable().ReportDownloadStatusUpdate)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginUninstallWithOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BindDeferredMdilBinaries)(interface.as_raw());
            let _ = (interface.vtable().GenerateXamlLightupXbfForCurrentLocale)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AddLicenseForAppx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FixJunctionsForAppsOnSDCard)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPMEnumerationManager>();
            let _ = (interface.vtable().get_AllApplications)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_AllTiles)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_AllTasks)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_AllExtensions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_AllBackgroundServiceAgents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_AllBackgroundWorkers)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_ApplicationInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_TileInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_TaskInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_TaskInfoEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_BackgroundServiceAgentInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AllLiveTileJobs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_LiveTileJob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_ApplicationInfoExternal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_FileHandlerGenericLogo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_ApplicationInfoFromAccessClaims)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_StartTileEnumeratorBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_StartAppEnumeratorBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPMExtensionCachedFileUpdaterInfo>();
            let _ = (interface.vtable().SupportsUpdates)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMExtensionContractInfo>();
            let _ = (interface.vtable().get_InvocationInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPMExtensionFileExtensionInfo>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Logo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_ContentType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_FileType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_InvocationInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_AllFileTypes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPMExtensionFileOpenPickerInfo>();
            let _ = (interface.vtable().get_AllFileTypes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SupportsAllFileTypes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMExtensionFileSavePickerInfo>();
            let _ = (interface.vtable().get_AllFileTypes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SupportsAllFileTypes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMExtensionInfo>();
            let _ = (interface.vtable().SupplierPID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupplierTaskID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IconPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtraFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_InvocationInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPMExtensionInfoEnumerator>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMExtensionProtocolInfo>();
            let _ = (interface.vtable().Protocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_InvocationInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPMExtensionShareTargetInfo>();
            let _ = (interface.vtable().get_AllFileTypes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_AllDataFormats)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SupportsAllFileTypes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMLiveTileJobInfo>();
            let _ = (interface.vtable().ProductID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TileID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NextSchedule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_NextSchedule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartSchedule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_StartSchedule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IntervalDuration)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().set_IntervalDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunForever)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_RunForever)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxRunCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_MaxRunCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_RunCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecurrenceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_RecurrenceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_TileXML)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().set_TileXML)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_UrlXML)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().set_UrlXML)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AttemptCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_AttemptCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DownloadState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_DownloadState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMLiveTileJobInfoEnumerator>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMTaskInfo>();
            let _ = (interface.vtable().ProductID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TaskID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NavigationPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TaskTransition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RuntimeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActivationPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TaskType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_InvocationInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImagePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ImageParams)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InstallRootFolder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataRootFolder)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsSingleInstanceHost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsInteropEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplicationState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InstallType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Version)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BitsPerPixel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SuppressesDehydration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackgroundExecutionAbilities)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().IsOptedForExtendedMem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMTaskInfoEnumerator>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMTileInfo>();
            let _ = (interface.vtable().ProductID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TileID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TemplateType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_HubPinnedState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_HubPosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsNotified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDefault)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TaskID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TileType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsThemable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_PropertyById)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_InvocationInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PropertyEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_HubTileSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().set_HubPosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().set_NotifiedState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_HubPinnedState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().set_HubTileSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().set_InvocationInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().StartTileBlob)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRestoring)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsAutoRestoreDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_IsRestoring)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_IsAutoRestoreDisabled)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPMTileInfoEnumerator>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMTilePropertyEnumerator>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPMTilePropertyInfo>();
            let _ = (interface.vtable().PropertyID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PropertyValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().set_Property)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IValidate>();
            let _ = (interface.vtable().OpenDatabase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenCUB)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloseDatabase)(interface.as_raw());
            let _ = (interface.vtable().CloseCUB)(interface.as_raw());
            let _ = (interface.vtable().SetDisplay)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Validate)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        305,
        "every cataloged Windows.Win32.System.ApplicationInstallationAndServicing COM method and required base vtable slot was dispatched"
    );
}
