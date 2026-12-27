#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::UpdateAgent::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IAutomaticUpdates,
    IDispatch,
    IAutomaticUpdates2,
    IAutomaticUpdatesResults,
    IAutomaticUpdatesSettings,
    IAutomaticUpdatesSettings2,
    IAutomaticUpdatesSettings3,
    ICategory,
    ICategoryCollection,
    IDownloadCompletedCallback,
    IDownloadJob,
    IDownloadProgress,
    IDownloadProgressChangedCallback,
    IDownloadProgressChangedCallbackArgs,
    IDownloadResult,
    IImageInformation,
    IInstallationAgent,
    IInstallationBehavior,
    IInstallationCompletedCallback,
    IInstallationJob,
    IInstallationProgress,
    IInstallationProgressChangedCallback,
    IInstallationProgressChangedCallbackArgs,
    IInstallationResult,
    IInvalidProductLicenseException,
    IUpdateException,
    ISearchCompletedCallback,
    ISearchJob,
    ISearchResult,
    IStringCollection,
    ISystemInformation,
    IUpdate,
    IUpdate2,
    IUpdate3,
    IUpdate4,
    IUpdate5,
    IUpdateCollection,
    IUpdateDownloadContent,
    IUpdateDownloadContent2,
    IUpdateDownloadContentCollection,
    IUpdateDownloadResult,
    IUpdateDownloader,
    IUpdateExceptionCollection,
    IUpdateHistoryEntry,
    IUpdateHistoryEntry2,
    IUpdateHistoryEntryCollection,
    IUpdateIdentity,
    IUpdateInstallationResult,
    IUpdateInstaller,
    IUpdateInstaller2,
    IUpdateInstaller3,
    IUpdateInstaller4,
    IUpdateLockdown,
    IUpdateSearcher,
    IUpdateSearcher2,
    IUpdateSearcher3,
    IUpdateService,
    IUpdateService2,
    IUpdateServiceCollection,
    IUpdateServiceManager,
    IUpdateServiceManager2,
    IUpdateServiceRegistration,
    IUpdateSession,
    IUpdateSession2,
    IUpdateSession3,
    IWebProxy,
    IWindowsDriverUpdate,
    IWindowsDriverUpdate2,
    IWindowsDriverUpdate3,
    IWindowsDriverUpdate4,
    IWindowsDriverUpdate5,
    IWindowsDriverUpdateEntry,
    IWindowsDriverUpdateEntryCollection,
    IWindowsUpdateAgentInfo
)]
#[derive(Default)]
struct UpdateAgentContractMock {
    invocations: AtomicUsize,
}

impl UpdateAgentContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(UpdateAgentContractMock_Impl);

impl IAutomaticUpdates_Impl for UpdateAgentContractMock_Impl {
    fn DetectNow(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowSettingsDialog(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Settings(&self) -> windows_core::Result<IAutomaticUpdatesSettings> {
        self.not_implemented()
    }
    fn ServiceEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn EnableService(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAutomaticUpdates2_Impl for UpdateAgentContractMock_Impl {
    fn Results(&self) -> windows_core::Result<IAutomaticUpdatesResults> {
        self.not_implemented()
    }
}

impl IAutomaticUpdatesResults_Impl for UpdateAgentContractMock_Impl {
    fn LastSearchSuccessDate(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn LastInstallationSuccessDate(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IAutomaticUpdatesSettings_Impl for UpdateAgentContractMock_Impl {
    fn NotificationLevel(&self) -> windows_core::Result<AutomaticUpdatesNotificationLevel> {
        self.not_implemented()
    }
    fn SetNotificationLevel(
        &self,
        value: AutomaticUpdatesNotificationLevel,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadOnly(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Required(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ScheduledInstallationDay(
        &self,
    ) -> windows_core::Result<AutomaticUpdatesScheduledInstallationDay> {
        self.not_implemented()
    }
    fn SetScheduledInstallationDay(
        &self,
        value: AutomaticUpdatesScheduledInstallationDay,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScheduledInstallationTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetScheduledInstallationTime(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAutomaticUpdatesSettings2_Impl for UpdateAgentContractMock_Impl {
    fn IncludeRecommendedUpdates(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIncludeRecommendedUpdates(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckPermission(
        &self,
        usertype: AutomaticUpdatesUserType,
        permissiontype: AutomaticUpdatesPermissionType,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IAutomaticUpdatesSettings3_Impl for UpdateAgentContractMock_Impl {
    fn NonAdministratorsElevated(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetNonAdministratorsElevated(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FeaturedUpdatesEnabled(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetFeaturedUpdatesEnabled(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICategory_Impl for UpdateAgentContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CategoryID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Children(&self) -> windows_core::Result<ICategoryCollection> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Image(&self) -> windows_core::Result<IImageInformation> {
        self.not_implemented()
    }
    fn Order(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<ICategory> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Updates(&self) -> windows_core::Result<IUpdateCollection> {
        self.not_implemented()
    }
}

impl ICategoryCollection_Impl for UpdateAgentContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<ICategory> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IDownloadCompletedCallback_Impl for UpdateAgentContractMock_Impl {
    fn Invoke(
        &self,
        downloadjob: windows_core::Ref<'_, IDownloadJob>,
        callbackargs: windows_core::Ref<'_, IDownloadCompletedCallbackArgs>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDownloadJob_Impl for UpdateAgentContractMock_Impl {
    fn AsyncState(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn IsCompleted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Updates(&self) -> windows_core::Result<IUpdateCollection> {
        self.not_implemented()
    }
    fn CleanUp(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProgress(&self) -> windows_core::Result<IDownloadProgress> {
        self.not_implemented()
    }
    fn RequestAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDownloadProgress_Impl for UpdateAgentContractMock_Impl {
    fn CurrentUpdateBytesDownloaded(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::DECIMAL> {
        self.not_implemented()
    }
    fn CurrentUpdateBytesToDownload(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::DECIMAL> {
        self.not_implemented()
    }
    fn CurrentUpdateIndex(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PercentComplete(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TotalBytesDownloaded(&self) -> windows_core::Result<windows::Win32::Foundation::DECIMAL> {
        self.not_implemented()
    }
    fn TotalBytesToDownload(&self) -> windows_core::Result<windows::Win32::Foundation::DECIMAL> {
        self.not_implemented()
    }
    fn GetUpdateResult(&self, updateindex: i32) -> windows_core::Result<IUpdateDownloadResult> {
        self.not_implemented()
    }
    fn CurrentUpdateDownloadPhase(&self) -> windows_core::Result<DownloadPhase> {
        self.not_implemented()
    }
    fn CurrentUpdatePercentComplete(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IDownloadProgressChangedCallback_Impl for UpdateAgentContractMock_Impl {
    fn Invoke(
        &self,
        downloadjob: windows_core::Ref<'_, IDownloadJob>,
        callbackargs: windows_core::Ref<'_, IDownloadProgressChangedCallbackArgs>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDownloadProgressChangedCallbackArgs_Impl for UpdateAgentContractMock_Impl {
    fn Progress(&self) -> windows_core::Result<IDownloadProgress> {
        self.not_implemented()
    }
}

impl IDownloadResult_Impl for UpdateAgentContractMock_Impl {
    fn HResult(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ResultCode(&self) -> windows_core::Result<OperationResultCode> {
        self.not_implemented()
    }
    fn GetUpdateResult(&self, updateindex: i32) -> windows_core::Result<IUpdateDownloadResult> {
        self.not_implemented()
    }
}

impl IImageInformation_Impl for UpdateAgentContractMock_Impl {
    fn AltText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Height(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Source(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Width(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IInstallationAgent_Impl for UpdateAgentContractMock_Impl {
    fn RecordInstallationResult(
        &self,
        installationresultcookie: &windows_core::BSTR,
        hresult: i32,
        extendedreportingdata: windows_core::Ref<'_, IStringCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInstallationBehavior_Impl for UpdateAgentContractMock_Impl {
    fn CanRequestUserInput(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Impact(&self) -> windows_core::Result<InstallationImpact> {
        self.not_implemented()
    }
    fn RebootBehavior(&self) -> windows_core::Result<InstallationRebootBehavior> {
        self.not_implemented()
    }
    fn RequiresNetworkConnectivity(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IInstallationCompletedCallback_Impl for UpdateAgentContractMock_Impl {
    fn Invoke(
        &self,
        installationjob: windows_core::Ref<'_, IInstallationJob>,
        callbackargs: windows_core::Ref<'_, IInstallationCompletedCallbackArgs>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInstallationJob_Impl for UpdateAgentContractMock_Impl {
    fn AsyncState(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn IsCompleted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Updates(&self) -> windows_core::Result<IUpdateCollection> {
        self.not_implemented()
    }
    fn CleanUp(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProgress(&self) -> windows_core::Result<IInstallationProgress> {
        self.not_implemented()
    }
    fn RequestAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInstallationProgress_Impl for UpdateAgentContractMock_Impl {
    fn CurrentUpdateIndex(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentUpdatePercentComplete(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PercentComplete(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetUpdateResult(&self, updateindex: i32) -> windows_core::Result<IUpdateInstallationResult> {
        self.not_implemented()
    }
}

impl IInstallationProgressChangedCallback_Impl for UpdateAgentContractMock_Impl {
    fn Invoke(
        &self,
        installationjob: windows_core::Ref<'_, IInstallationJob>,
        callbackargs: windows_core::Ref<'_, IInstallationProgressChangedCallbackArgs>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInstallationProgressChangedCallbackArgs_Impl for UpdateAgentContractMock_Impl {
    fn Progress(&self) -> windows_core::Result<IInstallationProgress> {
        self.not_implemented()
    }
}

impl IInstallationResult_Impl for UpdateAgentContractMock_Impl {
    fn HResult(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RebootRequired(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ResultCode(&self) -> windows_core::Result<OperationResultCode> {
        self.not_implemented()
    }
    fn GetUpdateResult(&self, updateindex: i32) -> windows_core::Result<IUpdateInstallationResult> {
        self.not_implemented()
    }
}

impl IInvalidProductLicenseException_Impl for UpdateAgentContractMock_Impl {
    fn Product(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IUpdateException_Impl for UpdateAgentContractMock_Impl {
    fn Message(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn HResult(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Context(&self) -> windows_core::Result<UpdateExceptionContext> {
        self.not_implemented()
    }
}

impl ISearchCompletedCallback_Impl for UpdateAgentContractMock_Impl {
    fn Invoke(
        &self,
        searchjob: windows_core::Ref<'_, ISearchJob>,
        callbackargs: windows_core::Ref<'_, ISearchCompletedCallbackArgs>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchJob_Impl for UpdateAgentContractMock_Impl {
    fn AsyncState(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn IsCompleted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CleanUp(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchResult_Impl for UpdateAgentContractMock_Impl {
    fn ResultCode(&self) -> windows_core::Result<OperationResultCode> {
        self.not_implemented()
    }
    fn RootCategories(&self) -> windows_core::Result<ICategoryCollection> {
        self.not_implemented()
    }
    fn Updates(&self) -> windows_core::Result<IUpdateCollection> {
        self.not_implemented()
    }
    fn Warnings(&self) -> windows_core::Result<IUpdateExceptionCollection> {
        self.not_implemented()
    }
}

impl IStringCollection_Impl for UpdateAgentContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_Item(&self, index: i32, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ReadOnly(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Add(&self, value: &windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Copy(&self) -> windows_core::Result<IStringCollection> {
        self.not_implemented()
    }
    fn Insert(&self, index: i32, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISystemInformation_Impl for UpdateAgentContractMock_Impl {
    fn OemHardwareSupportLink(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RebootRequired(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IUpdate_Impl for UpdateAgentContractMock_Impl {
    fn Title(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AutoSelectOnWebSites(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn BundledUpdates(&self) -> windows_core::Result<IUpdateCollection> {
        self.not_implemented()
    }
    fn CanRequireSource(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Categories(&self) -> windows_core::Result<ICategoryCollection> {
        self.not_implemented()
    }
    fn Deadline(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn DeltaCompressedContentAvailable(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn DeltaCompressedContentPreferred(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EulaAccepted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn EulaText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn HandlerID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Identity(&self) -> windows_core::Result<IUpdateIdentity> {
        self.not_implemented()
    }
    fn Image(&self) -> windows_core::Result<IImageInformation> {
        self.not_implemented()
    }
    fn InstallationBehavior(&self) -> windows_core::Result<IInstallationBehavior> {
        self.not_implemented()
    }
    fn IsBeta(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsDownloaded(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsHidden(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIsHidden(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsInstalled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsMandatory(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsUninstallable(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Languages(&self) -> windows_core::Result<IStringCollection> {
        self.not_implemented()
    }
    fn LastDeploymentChangeTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn MaxDownloadSize(&self) -> windows_core::Result<windows::Win32::Foundation::DECIMAL> {
        self.not_implemented()
    }
    fn MinDownloadSize(&self) -> windows_core::Result<windows::Win32::Foundation::DECIMAL> {
        self.not_implemented()
    }
    fn MoreInfoUrls(&self) -> windows_core::Result<IStringCollection> {
        self.not_implemented()
    }
    fn MsrcSeverity(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RecommendedCpuSpeed(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RecommendedHardDiskSpace(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RecommendedMemory(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ReleaseNotes(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SecurityBulletinIDs(&self) -> windows_core::Result<IStringCollection> {
        self.not_implemented()
    }
    fn SupersededUpdateIDs(&self) -> windows_core::Result<IStringCollection> {
        self.not_implemented()
    }
    fn SupportUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<UpdateType> {
        self.not_implemented()
    }
    fn UninstallationNotes(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UninstallationBehavior(&self) -> windows_core::Result<IInstallationBehavior> {
        self.not_implemented()
    }
    fn UninstallationSteps(&self) -> windows_core::Result<IStringCollection> {
        self.not_implemented()
    }
    fn KBArticleIDs(&self) -> windows_core::Result<IStringCollection> {
        self.not_implemented()
    }
    fn AcceptEula(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeploymentAction(&self) -> windows_core::Result<DeploymentAction> {
        self.not_implemented()
    }
    fn CopyFromCache(
        &self,
        path: &windows_core::BSTR,
        toextractcabfiles: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DownloadPriority(&self) -> windows_core::Result<DownloadPriority> {
        self.not_implemented()
    }
    fn DownloadContents(&self) -> windows_core::Result<IUpdateDownloadContentCollection> {
        self.not_implemented()
    }
}

impl IUpdate2_Impl for UpdateAgentContractMock_Impl {
    fn RebootRequired(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsPresent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CveIDs(&self) -> windows_core::Result<IStringCollection> {
        self.not_implemented()
    }
    fn CopyToCache(
        &self,
        pfiles: windows_core::Ref<'_, IStringCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUpdate3_Impl for UpdateAgentContractMock_Impl {
    fn BrowseOnly(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IUpdate4_Impl for UpdateAgentContractMock_Impl {
    fn PerUser(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IUpdate5_Impl for UpdateAgentContractMock_Impl {
    fn AutoSelection(&self) -> windows_core::Result<AutoSelectionMode> {
        self.not_implemented()
    }
    fn AutoDownload(&self) -> windows_core::Result<AutoDownloadMode> {
        self.not_implemented()
    }
}

impl IUpdateCollection_Impl for UpdateAgentContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<IUpdate> {
        self.not_implemented()
    }
    fn put_Item(
        &self,
        index: i32,
        value: windows_core::Ref<'_, IUpdate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ReadOnly(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Add(&self, value: windows_core::Ref<'_, IUpdate>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Copy(&self) -> windows_core::Result<IUpdateCollection> {
        self.not_implemented()
    }
    fn Insert(
        &self,
        index: i32,
        value: windows_core::Ref<'_, IUpdate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUpdateDownloadContent_Impl for UpdateAgentContractMock_Impl {
    fn DownloadUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IUpdateDownloadContent2_Impl for UpdateAgentContractMock_Impl {
    fn IsDeltaCompressedContent(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IUpdateDownloadContentCollection_Impl for UpdateAgentContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<IUpdateDownloadContent> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IUpdateDownloadResult_Impl for UpdateAgentContractMock_Impl {
    fn HResult(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ResultCode(&self) -> windows_core::Result<OperationResultCode> {
        self.not_implemented()
    }
}

impl IUpdateDownloader_Impl for UpdateAgentContractMock_Impl {
    fn ClientApplicationID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetClientApplicationID(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsForced(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIsForced(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<DownloadPriority> {
        self.not_implemented()
    }
    fn SetPriority(&self, value: DownloadPriority) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Updates(&self) -> windows_core::Result<IUpdateCollection> {
        self.not_implemented()
    }
    fn SetUpdates(
        &self,
        value: windows_core::Ref<'_, IUpdateCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginDownload(
        &self,
        onprogresschanged: windows_core::Ref<'_, windows_core::IUnknown>,
        oncompleted: windows_core::Ref<'_, windows_core::IUnknown>,
        state: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IDownloadJob> {
        self.not_implemented()
    }
    fn Download(&self) -> windows_core::Result<IDownloadResult> {
        self.not_implemented()
    }
    fn EndDownload(
        &self,
        value: windows_core::Ref<'_, IDownloadJob>,
    ) -> windows_core::Result<IDownloadResult> {
        self.not_implemented()
    }
}

impl IUpdateExceptionCollection_Impl for UpdateAgentContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<IUpdateException> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IUpdateHistoryEntry_Impl for UpdateAgentContractMock_Impl {
    fn Operation(&self) -> windows_core::Result<UpdateOperation> {
        self.not_implemented()
    }
    fn ResultCode(&self) -> windows_core::Result<OperationResultCode> {
        self.not_implemented()
    }
    fn HResult(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Date(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn UpdateIdentity(&self) -> windows_core::Result<IUpdateIdentity> {
        self.not_implemented()
    }
    fn Title(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UnmappedResultCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ClientApplicationID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ServerSelection(&self) -> windows_core::Result<ServerSelection> {
        self.not_implemented()
    }
    fn ServiceID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UninstallationSteps(&self) -> windows_core::Result<IStringCollection> {
        self.not_implemented()
    }
    fn UninstallationNotes(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SupportUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IUpdateHistoryEntry2_Impl for UpdateAgentContractMock_Impl {
    fn Categories(&self) -> windows_core::Result<ICategoryCollection> {
        self.not_implemented()
    }
}

impl IUpdateHistoryEntryCollection_Impl for UpdateAgentContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<IUpdateHistoryEntry> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IUpdateIdentity_Impl for UpdateAgentContractMock_Impl {
    fn RevisionNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn UpdateID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IUpdateInstallationResult_Impl for UpdateAgentContractMock_Impl {
    fn HResult(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RebootRequired(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ResultCode(&self) -> windows_core::Result<OperationResultCode> {
        self.not_implemented()
    }
}

impl IUpdateInstaller_Impl for UpdateAgentContractMock_Impl {
    fn ClientApplicationID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetClientApplicationID(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsForced(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIsForced(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParentHwnd(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn SetParentHwnd(&self, value: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetParentWindow(
        &self,
        value: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParentWindow(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Updates(&self) -> windows_core::Result<IUpdateCollection> {
        self.not_implemented()
    }
    fn SetUpdates(
        &self,
        value: windows_core::Ref<'_, IUpdateCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginInstall(
        &self,
        onprogresschanged: windows_core::Ref<'_, windows_core::IUnknown>,
        oncompleted: windows_core::Ref<'_, windows_core::IUnknown>,
        state: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IInstallationJob> {
        self.not_implemented()
    }
    fn BeginUninstall(
        &self,
        onprogresschanged: windows_core::Ref<'_, windows_core::IUnknown>,
        oncompleted: windows_core::Ref<'_, windows_core::IUnknown>,
        state: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IInstallationJob> {
        self.not_implemented()
    }
    fn EndInstall(
        &self,
        value: windows_core::Ref<'_, IInstallationJob>,
    ) -> windows_core::Result<IInstallationResult> {
        self.not_implemented()
    }
    fn EndUninstall(
        &self,
        value: windows_core::Ref<'_, IInstallationJob>,
    ) -> windows_core::Result<IInstallationResult> {
        self.not_implemented()
    }
    fn Install(&self) -> windows_core::Result<IInstallationResult> {
        self.not_implemented()
    }
    fn RunWizard(
        &self,
        dialogtitle: &windows_core::BSTR,
    ) -> windows_core::Result<IInstallationResult> {
        self.not_implemented()
    }
    fn IsBusy(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Uninstall(&self) -> windows_core::Result<IInstallationResult> {
        self.not_implemented()
    }
    fn AllowSourcePrompts(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAllowSourcePrompts(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RebootRequiredBeforeInstallation(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IUpdateInstaller2_Impl for UpdateAgentContractMock_Impl {
    fn ForceQuiet(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetForceQuiet(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUpdateInstaller3_Impl for UpdateAgentContractMock_Impl {
    fn AttemptCloseAppsIfNecessary(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAttemptCloseAppsIfNecessary(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUpdateInstaller4_Impl for UpdateAgentContractMock_Impl {
    fn Commit(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUpdateLockdown_Impl for UpdateAgentContractMock_Impl {
    fn LockDown(&self, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUpdateSearcher_Impl for UpdateAgentContractMock_Impl {
    fn CanAutomaticallyUpgradeService(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetCanAutomaticallyUpgradeService(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClientApplicationID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetClientApplicationID(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IncludePotentiallySupersededUpdates(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIncludePotentiallySupersededUpdates(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ServerSelection(&self) -> windows_core::Result<ServerSelection> {
        self.not_implemented()
    }
    fn SetServerSelection(&self, value: ServerSelection) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginSearch(
        &self,
        criteria: &windows_core::BSTR,
        oncompleted: windows_core::Ref<'_, windows_core::IUnknown>,
        state: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<ISearchJob> {
        self.not_implemented()
    }
    fn EndSearch(
        &self,
        searchjob: windows_core::Ref<'_, ISearchJob>,
    ) -> windows_core::Result<ISearchResult> {
        self.not_implemented()
    }
    fn EscapeString(
        &self,
        unescaped: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn QueryHistory(
        &self,
        startindex: i32,
        count: i32,
    ) -> windows_core::Result<IUpdateHistoryEntryCollection> {
        self.not_implemented()
    }
    fn Search(&self, criteria: &windows_core::BSTR) -> windows_core::Result<ISearchResult> {
        self.not_implemented()
    }
    fn Online(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetOnline(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTotalHistoryCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ServiceID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetServiceID(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUpdateSearcher2_Impl for UpdateAgentContractMock_Impl {
    fn IgnoreDownloadPriority(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIgnoreDownloadPriority(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUpdateSearcher3_Impl for UpdateAgentContractMock_Impl {
    fn SearchScope(&self) -> windows_core::Result<SearchScope> {
        self.not_implemented()
    }
    fn SetSearchScope(&self, value: SearchScope) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUpdateService_Impl for UpdateAgentContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ContentValidationCert(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ExpirationDate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn IsManaged(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsRegisteredWithAU(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IssueDate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn OffersWindowsUpdates(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn RedirectUrls(&self) -> windows_core::Result<IStringCollection> {
        self.not_implemented()
    }
    fn ServiceID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsScanPackageService(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CanRegisterWithAU(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ServiceUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetupPrefix(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IUpdateService2_Impl for UpdateAgentContractMock_Impl {
    fn IsDefaultAUService(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IUpdateServiceCollection_Impl for UpdateAgentContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<IUpdateService> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IUpdateServiceManager_Impl for UpdateAgentContractMock_Impl {
    fn Services(&self) -> windows_core::Result<IUpdateServiceCollection> {
        self.not_implemented()
    }
    fn AddService(
        &self,
        serviceid: &windows_core::BSTR,
        authorizationcabpath: &windows_core::BSTR,
    ) -> windows_core::Result<IUpdateService> {
        self.not_implemented()
    }
    fn RegisterServiceWithAU(&self, serviceid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveService(&self, serviceid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterServiceWithAU(&self, serviceid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddScanPackageService(
        &self,
        servicename: &windows_core::BSTR,
        scanfilelocation: &windows_core::BSTR,
        flags: i32,
    ) -> windows_core::Result<IUpdateService> {
        self.not_implemented()
    }
    fn SetOption(
        &self,
        optionname: &windows_core::BSTR,
        optionvalue: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUpdateServiceManager2_Impl for UpdateAgentContractMock_Impl {
    fn ClientApplicationID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetClientApplicationID(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryServiceRegistration(
        &self,
        serviceid: &windows_core::BSTR,
    ) -> windows_core::Result<IUpdateServiceRegistration> {
        self.not_implemented()
    }
    fn AddService2(
        &self,
        serviceid: &windows_core::BSTR,
        flags: i32,
        authorizationcabpath: &windows_core::BSTR,
    ) -> windows_core::Result<IUpdateServiceRegistration> {
        self.not_implemented()
    }
}

impl IUpdateServiceRegistration_Impl for UpdateAgentContractMock_Impl {
    fn RegistrationState(&self) -> windows_core::Result<UpdateServiceRegistrationState> {
        self.not_implemented()
    }
    fn ServiceID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsPendingRegistrationWithAU(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Service(&self) -> windows_core::Result<IUpdateService2> {
        self.not_implemented()
    }
}

impl IUpdateSession_Impl for UpdateAgentContractMock_Impl {
    fn ClientApplicationID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetClientApplicationID(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadOnly(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn WebProxy(&self) -> windows_core::Result<IWebProxy> {
        self.not_implemented()
    }
    fn SetWebProxy(&self, value: windows_core::Ref<'_, IWebProxy>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateUpdateSearcher(&self) -> windows_core::Result<IUpdateSearcher> {
        self.not_implemented()
    }
    fn CreateUpdateDownloader(&self) -> windows_core::Result<IUpdateDownloader> {
        self.not_implemented()
    }
    fn CreateUpdateInstaller(&self) -> windows_core::Result<IUpdateInstaller> {
        self.not_implemented()
    }
}

impl IUpdateSession2_Impl for UpdateAgentContractMock_Impl {
    fn UserLocale(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetUserLocale(&self, lcid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUpdateSession3_Impl for UpdateAgentContractMock_Impl {
    fn CreateUpdateServiceManager(&self) -> windows_core::Result<IUpdateServiceManager2> {
        self.not_implemented()
    }
    fn QueryHistory(
        &self,
        criteria: &windows_core::BSTR,
        startindex: i32,
        count: i32,
    ) -> windows_core::Result<IUpdateHistoryEntryCollection> {
        self.not_implemented()
    }
}

impl IWebProxy_Impl for UpdateAgentContractMock_Impl {
    fn Address(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetAddress(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BypassList(&self) -> windows_core::Result<IStringCollection> {
        self.not_implemented()
    }
    fn SetBypassList(
        &self,
        value: windows_core::Ref<'_, IStringCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BypassProxyOnLocal(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetBypassProxyOnLocal(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadOnly(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn UserName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetUserName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPassword(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PromptForCredentials(
        &self,
        parentwindow: windows_core::Ref<'_, windows_core::IUnknown>,
        title: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PromptForCredentialsFromHwnd(
        &self,
        parentwindow: windows::Win32::Foundation::HWND,
        title: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoDetect(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoDetect(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWindowsDriverUpdate_Impl for UpdateAgentContractMock_Impl {
    fn DriverClass(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DriverHardwareID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DriverManufacturer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DriverModel(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DriverProvider(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DriverVerDate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn DeviceProblemNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DeviceStatus(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IWindowsDriverUpdate2_Impl for UpdateAgentContractMock_Impl {
    fn RebootRequired(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsPresent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CveIDs(&self) -> windows_core::Result<IStringCollection> {
        self.not_implemented()
    }
    fn CopyToCache(
        &self,
        pfiles: windows_core::Ref<'_, IStringCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWindowsDriverUpdate3_Impl for UpdateAgentContractMock_Impl {
    fn BrowseOnly(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IWindowsDriverUpdate4_Impl for UpdateAgentContractMock_Impl {
    fn WindowsDriverUpdateEntries(
        &self,
    ) -> windows_core::Result<IWindowsDriverUpdateEntryCollection> {
        self.not_implemented()
    }
    fn PerUser(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IWindowsDriverUpdate5_Impl for UpdateAgentContractMock_Impl {
    fn AutoSelection(&self) -> windows_core::Result<AutoSelectionMode> {
        self.not_implemented()
    }
    fn AutoDownload(&self) -> windows_core::Result<AutoDownloadMode> {
        self.not_implemented()
    }
}

impl IWindowsDriverUpdateEntry_Impl for UpdateAgentContractMock_Impl {
    fn DriverClass(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DriverHardwareID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DriverManufacturer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DriverModel(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DriverProvider(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DriverVerDate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn DeviceProblemNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DeviceStatus(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IWindowsDriverUpdateEntryCollection_Impl for UpdateAgentContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<IWindowsDriverUpdateEntry> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IWindowsUpdateAgentInfo_Impl for UpdateAgentContractMock_Impl {
    fn GetInfo(
        &self,
        varinfoidentifier: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

#[test]
fn update_agent_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(UpdateAgentContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAutomaticUpdates>();
            let _ = (interface.vtable().DetectNow)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().ShowSettingsDialog)(interface.as_raw());
            let _ = (interface.vtable().Settings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableService)(interface.as_raw());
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
            let interface = object.as_interface::<IAutomaticUpdates2>();
            let _ = (interface.vtable().Results)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAutomaticUpdatesResults>();
            let _ =
                (interface.vtable().LastSearchSuccessDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastInstallationSuccessDate)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IAutomaticUpdatesSettings>();
            let _ = (interface.vtable().NotificationLevel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetNotificationLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Required)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScheduledInstallationDay)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetScheduledInstallationDay)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ScheduledInstallationTime)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetScheduledInstallationTime)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAutomaticUpdatesSettings2>();
            let _ = (interface.vtable().IncludeRecommendedUpdates)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetIncludeRecommendedUpdates)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CheckPermission)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IAutomaticUpdatesSettings3>();
            let _ = (interface.vtable().NonAdministratorsElevated)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNonAdministratorsElevated)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().FeaturedUpdatesEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFeaturedUpdatesEnabled)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICategory>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CategoryID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Children)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Image)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Order)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Updates)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICategoryCollection>();
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDownloadCompletedCallback>();
            let _ = (interface.vtable().Invoke)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDownloadJob>();
            let _ = (interface.vtable().AsyncState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Updates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CleanUp)(interface.as_raw());
            let _ = (interface.vtable().GetProgress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestAbort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDownloadProgress>();
            let _ = (interface.vtable().CurrentUpdateBytesDownloaded)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CurrentUpdateBytesToDownload)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CurrentUpdateIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PercentComplete)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().TotalBytesDownloaded)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().TotalBytesToDownload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUpdateResult)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CurrentUpdateDownloadPhase)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CurrentUpdatePercentComplete)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDownloadProgressChangedCallback>();
            let _ = (interface.vtable().Invoke)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDownloadProgressChangedCallbackArgs>();
            let _ = (interface.vtable().Progress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDownloadResult>();
            let _ = (interface.vtable().HResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResultCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUpdateResult)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IImageInformation>();
            let _ = (interface.vtable().AltText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Source)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Width)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInstallationAgent>();
            let _ = (interface.vtable().RecordInstallationResult)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IInstallationBehavior>();
            let _ =
                (interface.vtable().CanRequestUserInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Impact)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RebootBehavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequiresNetworkConnectivity)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IInstallationCompletedCallback>();
            let _ = (interface.vtable().Invoke)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IInstallationJob>();
            let _ = (interface.vtable().AsyncState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Updates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CleanUp)(interface.as_raw());
            let _ = (interface.vtable().GetProgress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestAbort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInstallationProgress>();
            let _ = (interface.vtable().CurrentUpdateIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentUpdatePercentComplete)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PercentComplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUpdateResult)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IInstallationProgressChangedCallback>();
            let _ = (interface.vtable().Invoke)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IInstallationProgressChangedCallbackArgs>();
            let _ = (interface.vtable().Progress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInstallationResult>();
            let _ = (interface.vtable().HResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RebootRequired)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResultCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUpdateResult)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IInvalidProductLicenseException>();
            let _ = (interface.vtable().Product)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateException>();
            let _ = (interface.vtable().Message)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Context)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchCompletedCallback>();
            let _ = (interface.vtable().Invoke)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISearchJob>();
            let _ = (interface.vtable().AsyncState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CleanUp)(interface.as_raw());
            let _ = (interface.vtable().RequestAbort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISearchResult>();
            let _ = (interface.vtable().ResultCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RootCategories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Updates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Warnings)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStringCollection>();
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().Copy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Insert)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISystemInformation>();
            let _ =
                (interface.vtable().OemHardwareSupportLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RebootRequired)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdate>();
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AutoSelectOnWebSites)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BundledUpdates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanRequireSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Categories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Deadline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeltaCompressedContentAvailable)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DeltaCompressedContentPreferred)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EulaAccepted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EulaText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HandlerID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Identity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Image)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().InstallationBehavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsBeta)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDownloaded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsHidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsHidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsInstalled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsMandatory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUninstallable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Languages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastDeploymentChangeTime)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().MaxDownloadSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinDownloadSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoreInfoUrls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MsrcSeverity)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RecommendedCpuSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecommendedHardDiskSpace)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RecommendedMemory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseNotes)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SecurityBulletinIDs)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SupersededUpdateIDs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().UninstallationNotes)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().UninstallationBehavior)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().UninstallationSteps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KBArticleIDs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AcceptEula)(interface.as_raw());
            let _ = (interface.vtable().DeploymentAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyFromCache)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DownloadPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DownloadContents)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdate2>();
            let _ = (interface.vtable().RebootRequired)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPresent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CveIDs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyToCache)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdate3>();
            let _ = (interface.vtable().BrowseOnly)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdate4>();
            let _ = (interface.vtable().PerUser)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdate5>();
            let _ = (interface.vtable().AutoSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoDownload)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateCollection>();
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().Copy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Insert)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateDownloadContent>();
            let _ = (interface.vtable().DownloadUrl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateDownloadContent2>();
            let _ = (interface.vtable().IsDeltaCompressedContent)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUpdateDownloadContentCollection>();
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateDownloadResult>();
            let _ = (interface.vtable().HResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResultCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateDownloader>();
            let _ =
                (interface.vtable().ClientApplicationID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetClientApplicationID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsForced)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsForced)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Updates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUpdates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginDownload)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Download)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndDownload)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUpdateExceptionCollection>();
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateHistoryEntry>();
            let _ = (interface.vtable().Operation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResultCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Date)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateIdentity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnmappedResultCode)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ClientApplicationID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServerSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().UninstallationSteps)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().UninstallationNotes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportUrl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateHistoryEntry2>();
            let _ = (interface.vtable().Categories)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateHistoryEntryCollection>();
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateIdentity>();
            let _ = (interface.vtable().RevisionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateInstallationResult>();
            let _ = (interface.vtable().HResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RebootRequired)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResultCode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateInstaller>();
            let _ =
                (interface.vtable().ClientApplicationID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetClientApplicationID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsForced)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsForced)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentHwnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParentHwnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Updates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUpdates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginInstall)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginUninstall)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndInstall)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndUninstall)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Install)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunWizard)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsBusy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Uninstall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllowSourcePrompts)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAllowSourcePrompts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RebootRequiredBeforeInstallation)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUpdateInstaller2>();
            let _ = (interface.vtable().ForceQuiet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetForceQuiet)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateInstaller3>();
            let _ = (interface.vtable().AttemptCloseAppsIfNecessary)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAttemptCloseAppsIfNecessary)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUpdateInstaller4>();
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateLockdown>();
            let _ = (interface.vtable().LockDown)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateSearcher>();
            let _ = (interface.vtable().CanAutomaticallyUpgradeService)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCanAutomaticallyUpgradeService)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ClientApplicationID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetClientApplicationID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IncludePotentiallySupersededUpdates)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetIncludePotentiallySupersededUpdates)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ServerSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServerSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginSearch)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndSearch)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EscapeString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryHistory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Search)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Online)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOnline)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetTotalHistoryCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServiceID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateSearcher2>();
            let _ =
                (interface.vtable().IgnoreDownloadPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIgnoreDownloadPriority)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUpdateSearcher3>();
            let _ = (interface.vtable().SearchScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSearchScope)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateService>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ContentValidationCert)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExpirationDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsManaged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRegisteredWithAU)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IssueDate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OffersWindowsUpdates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RedirectUrls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsScanPackageService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanRegisterWithAU)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetupPrefix)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateService2>();
            let _ = (interface.vtable().IsDefaultAUService)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateServiceCollection>();
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateServiceManager>();
            let _ = (interface.vtable().Services)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddService)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().RegisterServiceWithAU)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterServiceWithAU)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AddScanPackageService)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetOption)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUpdateServiceManager2>();
            let _ =
                (interface.vtable().ClientApplicationID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetClientApplicationID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryServiceRegistration)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddService2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUpdateServiceRegistration>();
            let _ = (interface.vtable().RegistrationState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPendingRegistrationWithAU)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Service)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateSession>();
            let _ =
                (interface.vtable().ClientApplicationID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetClientApplicationID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WebProxy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWebProxy)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CreateUpdateSearcher)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CreateUpdateDownloader)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CreateUpdateInstaller)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateSession2>();
            let _ = (interface.vtable().UserLocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserLocale)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUpdateSession3>();
            let _ = (interface.vtable().CreateUpdateServiceManager)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryHistory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWebProxy>();
            let _ = (interface.vtable().Address)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BypassList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBypassList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BypassProxyOnLocal)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetBypassProxyOnLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PromptForCredentials)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PromptForCredentialsFromHwnd)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AutoDetect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoDetect)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsDriverUpdate>();
            let _ = (interface.vtable().DriverClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DriverHardwareID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DriverManufacturer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DriverModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DriverProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DriverVerDate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DeviceProblemNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsDriverUpdate2>();
            let _ = (interface.vtable().RebootRequired)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPresent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CveIDs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyToCache)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsDriverUpdate3>();
            let _ = (interface.vtable().BrowseOnly)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsDriverUpdate4>();
            let _ = (interface.vtable().WindowsDriverUpdateEntries)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PerUser)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsDriverUpdate5>();
            let _ = (interface.vtable().AutoSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoDownload)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsDriverUpdateEntry>();
            let _ = (interface.vtable().DriverClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DriverHardwareID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DriverManufacturer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DriverModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DriverProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DriverVerDate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DeviceProblemNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsDriverUpdateEntryCollection>();
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsUpdateAgentInfo>();
            let _ = (interface.vtable().GetInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        358,
        "every cataloged Windows.Win32.System.UpdateAgent COM method and required base vtable slot was dispatched"
    );
}
