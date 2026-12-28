#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::GroupPolicy::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IGPEInformation,
    IGPM,
    IDispatch,
    IGPM2,
    IGPMAsyncCancel,
    IGPMAsyncProgress,
    IGPMBackup,
    IGPMBackupCollection,
    IGPMBackupDir,
    IGPMBackupDirEx,
    IGPMCSECollection,
    IGPMClientSideExtension,
    IGPMConstants,
    IGPMConstants2,
    IGPMDomain,
    IGPMDomain2,
    IGPMDomain3,
    IGPMGPO,
    IGPMGPO2,
    IGPMGPO3,
    IGPMGPOCollection,
    IGPMGPOLink,
    IGPMGPOLinksCollection,
    IGPMMapEntry,
    IGPMMapEntryCollection,
    IGPMMigrationTable,
    IGPMPermission,
    IGPMRSOP,
    IGPMResult,
    IGPMSOM,
    IGPMSOMCollection,
    IGPMSearchCriteria,
    IGPMSecurityInfo,
    IGPMSitesContainer,
    IGPMStarterGPO,
    IGPMStarterGPOBackup,
    IGPMStarterGPOBackupCollection,
    IGPMStarterGPOCollection,
    IGPMStatusMessage,
    IGPMStatusMsgCollection,
    IGPMTrustee,
    IGPMWMIFilter,
    IGPMWMIFilterCollection,
    IGroupPolicyObject,
    IRSOPInformation
)]
#[derive(Default)]
struct GroupPolicyContractMock {
    invocations: AtomicUsize,
}

impl GroupPolicyContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(GroupPolicyContractMock_Impl);

impl IGPEInformation_Impl for GroupPolicyContractMock_Impl {
    fn GetName(&self, pszname: windows_core::PWSTR, cchmaxlength: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisplayName(
        &self,
        pszname: windows_core::PWSTR,
        cchmaxlength: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRegistryKey(
        &self,
        dwsection: u32,
        hkey: *mut windows::Win32::System::Registry::HKEY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDSPath(
        &self,
        dwsection: u32,
        pszpath: windows_core::PWSTR,
        cchmaxpath: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFileSysPath(
        &self,
        dwsection: u32,
        pszpath: windows_core::PWSTR,
        cchmaxpath: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOptions(&self, dwoptions: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetType(&self, gpotype: *mut GROUP_POLICY_OBJECT_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHint(&self, gphint: *mut GROUP_POLICY_HINT_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PolicyChanged(
        &self,
        bmachine: windows_core::BOOL,
        badd: windows_core::BOOL,
        pguidextension: *mut windows_core::GUID,
        pguidsnapin: *mut windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPM_Impl for GroupPolicyContractMock_Impl {
    fn GetDomain(
        &self,
        bstrdomain: &windows_core::BSTR,
        bstrdomaincontroller: &windows_core::BSTR,
        ldcflags: i32,
    ) -> windows_core::Result<IGPMDomain> {
        self.not_implemented()
    }
    fn GetBackupDir(
        &self,
        bstrbackupdir: &windows_core::BSTR,
    ) -> windows_core::Result<IGPMBackupDir> {
        self.not_implemented()
    }
    fn GetSitesContainer(
        &self,
        bstrforest: &windows_core::BSTR,
        bstrdomain: &windows_core::BSTR,
        bstrdomaincontroller: &windows_core::BSTR,
        ldcflags: i32,
    ) -> windows_core::Result<IGPMSitesContainer> {
        self.not_implemented()
    }
    fn GetRSOP(
        &self,
        gpmrsopmode: GPMRSOPMode,
        bstrnamespace: &windows_core::BSTR,
        lflags: i32,
    ) -> windows_core::Result<IGPMRSOP> {
        self.not_implemented()
    }
    fn CreatePermission(
        &self,
        bstrtrustee: &windows_core::BSTR,
        perm: GPMPermissionType,
        binheritable: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<IGPMPermission> {
        self.not_implemented()
    }
    fn CreateSearchCriteria(&self) -> windows_core::Result<IGPMSearchCriteria> {
        self.not_implemented()
    }
    fn CreateTrustee(&self, bstrtrustee: &windows_core::BSTR) -> windows_core::Result<IGPMTrustee> {
        self.not_implemented()
    }
    fn GetClientSideExtensions(&self) -> windows_core::Result<IGPMCSECollection> {
        self.not_implemented()
    }
    fn GetConstants(&self) -> windows_core::Result<IGPMConstants> {
        self.not_implemented()
    }
    fn GetMigrationTable(
        &self,
        bstrmigrationtablepath: &windows_core::BSTR,
    ) -> windows_core::Result<IGPMMigrationTable> {
        self.not_implemented()
    }
    fn CreateMigrationTable(&self) -> windows_core::Result<IGPMMigrationTable> {
        self.not_implemented()
    }
    fn InitializeReporting(&self, bstradmpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPM2_Impl for GroupPolicyContractMock_Impl {
    fn GetBackupDirEx(
        &self,
        bstrbackupdir: &windows_core::BSTR,
        backupdirtype: GPMBackupType,
    ) -> windows_core::Result<IGPMBackupDirEx> {
        self.not_implemented()
    }
    fn InitializeReportingEx(
        &self,
        bstradmpath: &windows_core::BSTR,
        reportingoptions: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMAsyncCancel_Impl for GroupPolicyContractMock_Impl {
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMAsyncProgress_Impl for GroupPolicyContractMock_Impl {
    fn Status(
        &self,
        lprogressnumerator: i32,
        lprogressdenominator: i32,
        hrstatus: windows_core::HRESULT,
        presult: *const windows::Win32::System::Variant::VARIANT,
        ppigpmstatusmsgcollection: windows_core::Ref<'_, IGPMStatusMsgCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMBackup_Impl for GroupPolicyContractMock_Impl {
    fn ID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GPOID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GPODomain(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GPODisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Timestamp(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Comment(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn BackupDir(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateReport(
        &self,
        gpmreporttype: GPMReportType,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn GenerateReportToFile(
        &self,
        gpmreporttype: GPMReportType,
        bstrtargetfilepath: &windows_core::BSTR,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
}

impl IGPMBackupCollection_Impl for GroupPolicyContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lindex: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
}

impl IGPMBackupDir_Impl for GroupPolicyContractMock_Impl {
    fn BackupDirectory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetBackup(&self, bstrid: &windows_core::BSTR) -> windows_core::Result<IGPMBackup> {
        self.not_implemented()
    }
    fn SearchBackups(
        &self,
        pigpmsearchcriteria: windows_core::Ref<'_, IGPMSearchCriteria>,
    ) -> windows_core::Result<IGPMBackupCollection> {
        self.not_implemented()
    }
}

impl IGPMBackupDirEx_Impl for GroupPolicyContractMock_Impl {
    fn BackupDir(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn BackupType(&self) -> windows_core::Result<GPMBackupType> {
        self.not_implemented()
    }
    fn GetBackup(
        &self,
        bstrid: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SearchBackups(
        &self,
        pigpmsearchcriteria: windows_core::Ref<'_, IGPMSearchCriteria>,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IGPMCSECollection_Impl for GroupPolicyContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lindex: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
}

impl IGPMClientSideExtension_Impl for GroupPolicyContractMock_Impl {
    fn ID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsUserEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsComputerEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IGPMConstants_Impl for GroupPolicyContractMock_Impl {
    fn PermGPOApply(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermGPORead(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermGPOEdit(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermGPOEditSecurityAndDelete(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermGPOCustom(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermWMIFilterEdit(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermWMIFilterFullControl(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermWMIFilterCustom(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermSOMLink(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermSOMLogging(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermSOMPlanning(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermSOMGPOCreate(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermSOMWMICreate(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermSOMWMIFullControl(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn SearchPropertyGPOPermissions(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertyGPOEffectivePermissions(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertyGPODisplayName(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertyGPOWMIFilter(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertyGPOID(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertyGPOComputerExtensions(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertyGPOUserExtensions(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertySOMLinks(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertyGPODomain(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertyBackupMostRecent(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchOpEquals(&self) -> windows_core::Result<GPMSearchOperation> {
        self.not_implemented()
    }
    fn SearchOpContains(&self) -> windows_core::Result<GPMSearchOperation> {
        self.not_implemented()
    }
    fn SearchOpNotContains(&self) -> windows_core::Result<GPMSearchOperation> {
        self.not_implemented()
    }
    fn SearchOpNotEquals(&self) -> windows_core::Result<GPMSearchOperation> {
        self.not_implemented()
    }
    fn UsePDC(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn UseAnyDC(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DoNotUseW2KDC(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SOMSite(&self) -> windows_core::Result<GPMSOMType> {
        self.not_implemented()
    }
    fn SOMDomain(&self) -> windows_core::Result<GPMSOMType> {
        self.not_implemented()
    }
    fn SOMOU(&self) -> windows_core::Result<GPMSOMType> {
        self.not_implemented()
    }
    fn get_SecurityFlags(
        &self,
        vbowner: windows::Win32::Foundation::VARIANT_BOOL,
        vbgroup: windows::Win32::Foundation::VARIANT_BOOL,
        vbdacl: windows::Win32::Foundation::VARIANT_BOOL,
        vbsacl: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DoNotValidateDC(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ReportHTML(&self) -> windows_core::Result<GPMReportType> {
        self.not_implemented()
    }
    fn ReportXML(&self) -> windows_core::Result<GPMReportType> {
        self.not_implemented()
    }
    fn RSOPModeUnknown(&self) -> windows_core::Result<GPMRSOPMode> {
        self.not_implemented()
    }
    fn RSOPModePlanning(&self) -> windows_core::Result<GPMRSOPMode> {
        self.not_implemented()
    }
    fn RSOPModeLogging(&self) -> windows_core::Result<GPMRSOPMode> {
        self.not_implemented()
    }
    fn EntryTypeUser(&self) -> windows_core::Result<GPMEntryType> {
        self.not_implemented()
    }
    fn EntryTypeComputer(&self) -> windows_core::Result<GPMEntryType> {
        self.not_implemented()
    }
    fn EntryTypeLocalGroup(&self) -> windows_core::Result<GPMEntryType> {
        self.not_implemented()
    }
    fn EntryTypeGlobalGroup(&self) -> windows_core::Result<GPMEntryType> {
        self.not_implemented()
    }
    fn EntryTypeUniversalGroup(&self) -> windows_core::Result<GPMEntryType> {
        self.not_implemented()
    }
    fn EntryTypeUNCPath(&self) -> windows_core::Result<GPMEntryType> {
        self.not_implemented()
    }
    fn EntryTypeUnknown(&self) -> windows_core::Result<GPMEntryType> {
        self.not_implemented()
    }
    fn DestinationOptionSameAsSource(&self) -> windows_core::Result<GPMDestinationOption> {
        self.not_implemented()
    }
    fn DestinationOptionNone(&self) -> windows_core::Result<GPMDestinationOption> {
        self.not_implemented()
    }
    fn DestinationOptionByRelativeName(&self) -> windows_core::Result<GPMDestinationOption> {
        self.not_implemented()
    }
    fn DestinationOptionSet(&self) -> windows_core::Result<GPMDestinationOption> {
        self.not_implemented()
    }
    fn MigrationTableOnly(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ProcessSecurity(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RsopLoggingNoComputer(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RsopLoggingNoUser(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RsopPlanningAssumeSlowLink(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_RsopPlanningLoopbackOption(
        &self,
        vbmerge: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RsopPlanningAssumeUserWQLFilterTrue(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RsopPlanningAssumeCompWQLFilterTrue(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IGPMConstants2_Impl for GroupPolicyContractMock_Impl {
    fn BackupTypeGPO(&self) -> windows_core::Result<GPMBackupType> {
        self.not_implemented()
    }
    fn BackupTypeStarterGPO(&self) -> windows_core::Result<GPMBackupType> {
        self.not_implemented()
    }
    fn StarterGPOTypeSystem(&self) -> windows_core::Result<GPMStarterGPOType> {
        self.not_implemented()
    }
    fn StarterGPOTypeCustom(&self) -> windows_core::Result<GPMStarterGPOType> {
        self.not_implemented()
    }
    fn SearchPropertyStarterGPOPermissions(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertyStarterGPOEffectivePermissions(
        &self,
    ) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertyStarterGPODisplayName(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertyStarterGPOID(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn SearchPropertyStarterGPODomain(&self) -> windows_core::Result<GPMSearchProperty> {
        self.not_implemented()
    }
    fn PermStarterGPORead(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermStarterGPOEdit(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermStarterGPOFullControl(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn PermStarterGPOCustom(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn ReportLegacy(&self) -> windows_core::Result<GPMReportingOptions> {
        self.not_implemented()
    }
    fn ReportComments(&self) -> windows_core::Result<GPMReportingOptions> {
        self.not_implemented()
    }
}

impl IGPMDomain_Impl for GroupPolicyContractMock_Impl {
    fn DomainController(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Domain(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreateGPO(&self) -> windows_core::Result<IGPMGPO> {
        self.not_implemented()
    }
    fn GetGPO(&self, bstrguid: &windows_core::BSTR) -> windows_core::Result<IGPMGPO> {
        self.not_implemented()
    }
    fn SearchGPOs(
        &self,
        pigpmsearchcriteria: windows_core::Ref<'_, IGPMSearchCriteria>,
    ) -> windows_core::Result<IGPMGPOCollection> {
        self.not_implemented()
    }
    fn RestoreGPO(
        &self,
        pigpmbackup: windows_core::Ref<'_, IGPMBackup>,
        ldcflags: i32,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn GetSOM(&self, bstrpath: &windows_core::BSTR) -> windows_core::Result<IGPMSOM> {
        self.not_implemented()
    }
    fn SearchSOMs(
        &self,
        pigpmsearchcriteria: windows_core::Ref<'_, IGPMSearchCriteria>,
    ) -> windows_core::Result<IGPMSOMCollection> {
        self.not_implemented()
    }
    fn GetWMIFilter(&self, bstrpath: &windows_core::BSTR) -> windows_core::Result<IGPMWMIFilter> {
        self.not_implemented()
    }
    fn SearchWMIFilters(
        &self,
        pigpmsearchcriteria: windows_core::Ref<'_, IGPMSearchCriteria>,
    ) -> windows_core::Result<IGPMWMIFilterCollection> {
        self.not_implemented()
    }
}

impl IGPMDomain2_Impl for GroupPolicyContractMock_Impl {
    fn CreateStarterGPO(&self) -> windows_core::Result<IGPMStarterGPO> {
        self.not_implemented()
    }
    fn CreateGPOFromStarterGPO(
        &self,
        pgpotemplate: windows_core::Ref<'_, IGPMStarterGPO>,
    ) -> windows_core::Result<IGPMGPO> {
        self.not_implemented()
    }
    fn GetStarterGPO(&self, bstrguid: &windows_core::BSTR) -> windows_core::Result<IGPMStarterGPO> {
        self.not_implemented()
    }
    fn SearchStarterGPOs(
        &self,
        pigpmsearchcriteria: windows_core::Ref<'_, IGPMSearchCriteria>,
    ) -> windows_core::Result<IGPMStarterGPOCollection> {
        self.not_implemented()
    }
    fn LoadStarterGPO(
        &self,
        bstrloadfile: &windows_core::BSTR,
        boverwrite: windows::Win32::Foundation::VARIANT_BOOL,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn RestoreStarterGPO(
        &self,
        pigpmtmplbackup: windows_core::Ref<'_, IGPMStarterGPOBackup>,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
}

impl IGPMDomain3_Impl for GroupPolicyContractMock_Impl {
    fn GenerateReport(
        &self,
        gpmreporttype: GPMReportType,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn InfrastructureDC(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetInfrastructureDC(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInfrastructureFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMGPO_Impl for GroupPolicyContractMock_Impl {
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DomainName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreationTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn ModificationTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn UserDSVersionNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ComputerDSVersionNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn UserSysvolVersionNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ComputerSysvolVersionNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetWMIFilter(&self) -> windows_core::Result<IGPMWMIFilter> {
        self.not_implemented()
    }
    fn SetWMIFilter(
        &self,
        pigpmwmifilter: windows_core::Ref<'_, IGPMWMIFilter>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUserEnabled(
        &self,
        vbenabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetComputerEnabled(
        &self,
        vbenabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsUserEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsComputerEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetSecurityInfo(&self) -> windows_core::Result<IGPMSecurityInfo> {
        self.not_implemented()
    }
    fn SetSecurityInfo(
        &self,
        psecurityinfo: windows_core::Ref<'_, IGPMSecurityInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Backup(
        &self,
        bstrbackupdir: &windows_core::BSTR,
        bstrcomment: &windows_core::BSTR,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn Import(
        &self,
        lflags: i32,
        pigpmbackup: windows_core::Ref<'_, IGPMBackup>,
        pvarmigrationtable: *const windows::Win32::System::Variant::VARIANT,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn GenerateReport(
        &self,
        gpmreporttype: GPMReportType,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn GenerateReportToFile(
        &self,
        gpmreporttype: GPMReportType,
        bstrtargetfilepath: &windows_core::BSTR,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn CopyTo(
        &self,
        lflags: i32,
        pigpmdomain: windows_core::Ref<'_, IGPMDomain>,
        pvarnewdisplayname: *const windows::Win32::System::Variant::VARIANT,
        pvarmigrationtable: *const windows::Win32::System::Variant::VARIANT,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn SetSecurityDescriptor(
        &self,
        lflags: i32,
        psd: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSecurityDescriptor(
        &self,
        lflags: i32,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn IsACLConsistent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MakeACLConsistent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMGPO2_Impl for GroupPolicyContractMock_Impl {
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMGPO3_Impl for GroupPolicyContractMock_Impl {
    fn InfrastructureDC(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetInfrastructureDC(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInfrastructureFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMGPOCollection_Impl for GroupPolicyContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lindex: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
}

impl IGPMGPOLink_Impl for GroupPolicyContractMock_Impl {
    fn GPOID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GPODomain(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enforced(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnforced(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SOMLinkOrder(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SOM(&self) -> windows_core::Result<IGPMSOM> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMGPOLinksCollection_Impl for GroupPolicyContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lindex: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
}

impl IGPMMapEntry_Impl for GroupPolicyContractMock_Impl {
    fn Source(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Destination(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DestinationOption(&self) -> windows_core::Result<GPMDestinationOption> {
        self.not_implemented()
    }
    fn EntryType(&self) -> windows_core::Result<GPMEntryType> {
        self.not_implemented()
    }
}

impl IGPMMapEntryCollection_Impl for GroupPolicyContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lindex: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
}

impl IGPMMigrationTable_Impl for GroupPolicyContractMock_Impl {
    fn Save(&self, bstrmigrationtablepath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Add(
        &self,
        lflags: i32,
        var: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddEntry(
        &self,
        bstrsource: &windows_core::BSTR,
        gpmentrytype: GPMEntryType,
        pvardestination: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMMapEntry> {
        self.not_implemented()
    }
    fn GetEntry(&self, bstrsource: &windows_core::BSTR) -> windows_core::Result<IGPMMapEntry> {
        self.not_implemented()
    }
    fn DeleteEntry(&self, bstrsource: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateDestination(
        &self,
        bstrsource: &windows_core::BSTR,
        pvardestination: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMMapEntry> {
        self.not_implemented()
    }
    fn Validate(&self) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn GetEntries(&self) -> windows_core::Result<IGPMMapEntryCollection> {
        self.not_implemented()
    }
}

impl IGPMPermission_Impl for GroupPolicyContractMock_Impl {
    fn Inherited(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Inheritable(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Denied(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Permission(&self) -> windows_core::Result<GPMPermissionType> {
        self.not_implemented()
    }
    fn Trustee(&self) -> windows_core::Result<IGPMTrustee> {
        self.not_implemented()
    }
}

impl IGPMRSOP_Impl for GroupPolicyContractMock_Impl {
    fn Mode(&self) -> windows_core::Result<GPMRSOPMode> {
        self.not_implemented()
    }
    fn Namespace(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLoggingComputer(&self, bstrval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoggingComputer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLoggingUser(&self, bstrval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoggingUser(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLoggingFlags(&self, lval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoggingFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPlanningFlags(&self, lval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlanningFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPlanningDomainController(
        &self,
        bstrval: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlanningDomainController(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPlanningSiteName(&self, bstrval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlanningSiteName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPlanningUser(&self, bstrval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlanningUser(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPlanningUserSOM(&self, bstrval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlanningUserSOM(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPlanningUserWMIFilters(
        &self,
        varval: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlanningUserWMIFilters(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetPlanningUserSecurityGroups(
        &self,
        varval: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlanningUserSecurityGroups(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetPlanningComputer(&self, bstrval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlanningComputer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPlanningComputerSOM(&self, bstrval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlanningComputerSOM(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPlanningComputerWMIFilters(
        &self,
        varval: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlanningComputerWMIFilters(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetPlanningComputerSecurityGroups(
        &self,
        varval: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PlanningComputerSecurityGroups(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn LoggingEnumerateUsers(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CreateQueryResults(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseQueryResults(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateReport(
        &self,
        gpmreporttype: GPMReportType,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn GenerateReportToFile(
        &self,
        gpmreporttype: GPMReportType,
        bstrtargetfilepath: &windows_core::BSTR,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
}

impl IGPMResult_Impl for GroupPolicyContractMock_Impl {
    fn Status(&self) -> windows_core::Result<IGPMStatusMsgCollection> {
        self.not_implemented()
    }
    fn Result(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn OverallStatus(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMSOM_Impl for GroupPolicyContractMock_Impl {
    fn GPOInheritanceBlocked(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetGPOInheritanceBlocked(
        &self,
        newval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreateGPOLink(
        &self,
        llinkpos: i32,
        pgpo: windows_core::Ref<'_, IGPMGPO>,
    ) -> windows_core::Result<IGPMGPOLink> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<GPMSOMType> {
        self.not_implemented()
    }
    fn GetGPOLinks(&self) -> windows_core::Result<IGPMGPOLinksCollection> {
        self.not_implemented()
    }
    fn GetInheritedGPOLinks(&self) -> windows_core::Result<IGPMGPOLinksCollection> {
        self.not_implemented()
    }
    fn GetSecurityInfo(&self) -> windows_core::Result<IGPMSecurityInfo> {
        self.not_implemented()
    }
    fn SetSecurityInfo(
        &self,
        psecurityinfo: windows_core::Ref<'_, IGPMSecurityInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMSOMCollection_Impl for GroupPolicyContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lindex: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
}

impl IGPMSearchCriteria_Impl for GroupPolicyContractMock_Impl {
    fn Add(
        &self,
        searchproperty: GPMSearchProperty,
        searchoperation: GPMSearchOperation,
        varvalue: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMSecurityInfo_Impl for GroupPolicyContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lindex: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
    fn Add(&self, pperm: windows_core::Ref<'_, IGPMPermission>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, pperm: windows_core::Ref<'_, IGPMPermission>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTrustee(&self, bstrtrustee: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMSitesContainer_Impl for GroupPolicyContractMock_Impl {
    fn DomainController(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Domain(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Forest(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSite(&self, bstrsitename: &windows_core::BSTR) -> windows_core::Result<IGPMSOM> {
        self.not_implemented()
    }
    fn SearchSites(
        &self,
        pigpmsearchcriteria: windows_core::Ref<'_, IGPMSearchCriteria>,
    ) -> windows_core::Result<IGPMSOMCollection> {
        self.not_implemented()
    }
}

impl IGPMStarterGPO_Impl for GroupPolicyContractMock_Impl {
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Author(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Product(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreationTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn ID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ModifiedTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<GPMStarterGPOType> {
        self.not_implemented()
    }
    fn ComputerVersion(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn UserVersion(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn StarterGPOVersion(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(
        &self,
        bstrsavefile: &windows_core::BSTR,
        boverwrite: windows::Win32::Foundation::VARIANT_BOOL,
        bsaveassystem: windows::Win32::Foundation::VARIANT_BOOL,
        bstrlanguage: *const windows::Win32::System::Variant::VARIANT,
        bstrauthor: *const windows::Win32::System::Variant::VARIANT,
        bstrproduct: *const windows::Win32::System::Variant::VARIANT,
        bstruniqueid: *const windows::Win32::System::Variant::VARIANT,
        bstrversion: *const windows::Win32::System::Variant::VARIANT,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn Backup(
        &self,
        bstrbackupdir: &windows_core::BSTR,
        bstrcomment: &windows_core::BSTR,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn CopyTo(
        &self,
        pvarnewdisplayname: *const windows::Win32::System::Variant::VARIANT,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn GenerateReport(
        &self,
        gpmreporttype: GPMReportType,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn GenerateReportToFile(
        &self,
        gpmreporttype: GPMReportType,
        bstrtargetfilepath: &windows_core::BSTR,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn GetSecurityInfo(&self) -> windows_core::Result<IGPMSecurityInfo> {
        self.not_implemented()
    }
    fn SetSecurityInfo(
        &self,
        psecurityinfo: windows_core::Ref<'_, IGPMSecurityInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMStarterGPOBackup_Impl for GroupPolicyContractMock_Impl {
    fn BackupDir(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Comment(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Domain(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn StarterGPOID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Timestamp(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<GPMStarterGPOType> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateReport(
        &self,
        gpmreporttype: GPMReportType,
        pvargpmprogress: *const windows::Win32::System::Variant::VARIANT,
        pvargpmcancel: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
    fn GenerateReportToFile(
        &self,
        gpmreporttype: GPMReportType,
        bstrtargetfilepath: &windows_core::BSTR,
    ) -> windows_core::Result<IGPMResult> {
        self.not_implemented()
    }
}

impl IGPMStarterGPOBackupCollection_Impl for GroupPolicyContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lindex: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
}

impl IGPMStarterGPOCollection_Impl for GroupPolicyContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lindex: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
}

impl IGPMStatusMessage_Impl for GroupPolicyContractMock_Impl {
    fn ObjectPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ErrorCode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExtensionName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SettingsName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn OperationCode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Message(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IGPMStatusMsgCollection_Impl for GroupPolicyContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lindex: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
}

impl IGPMTrustee_Impl for GroupPolicyContractMock_Impl {
    fn TrusteeSid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TrusteeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TrusteeDomain(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TrusteeDSPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TrusteeType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IGPMWMIFilter_Impl for GroupPolicyContractMock_Impl {
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetQueryList(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetSecurityInfo(&self) -> windows_core::Result<IGPMSecurityInfo> {
        self.not_implemented()
    }
    fn SetSecurityInfo(
        &self,
        psecurityinfo: windows_core::Ref<'_, IGPMSecurityInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGPMWMIFilterCollection_Impl for GroupPolicyContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lindex: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows::Win32::System::Ole::IEnumVARIANT> {
        self.not_implemented()
    }
}

impl IGroupPolicyObject_Impl for GroupPolicyContractMock_Impl {
    fn New(
        &self,
        pszdomainname: &windows_core::PCWSTR,
        pszdisplayname: &windows_core::PCWSTR,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDSGPO(
        &self,
        pszpath: &windows_core::PCWSTR,
        dwflags: GPO_OPEN_FLAGS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLocalMachineGPO(&self, dwflags: GPO_OPEN_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenRemoteMachineGPO(
        &self,
        pszcomputername: &windows_core::PCWSTR,
        dwflags: GPO_OPEN_FLAGS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(
        &self,
        bmachine: windows_core::BOOL,
        badd: windows_core::BOOL,
        pguidextension: *mut windows_core::GUID,
        pguid: *mut windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self, pszname: windows_core::PWSTR, cchmaxlength: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisplayName(
        &self,
        pszname: windows_core::PWSTR,
        cchmaxlength: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPath(&self, pszpath: windows_core::PWSTR, cchmaxlength: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDSPath(
        &self,
        dwsection: u32,
        pszpath: windows_core::PWSTR,
        cchmaxpath: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFileSysPath(
        &self,
        dwsection: u32,
        pszpath: windows_core::PWSTR,
        cchmaxpath: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRegistryKey(
        &self,
        dwsection: GPO_SECTION,
        hkey: *mut windows::Win32::System::Registry::HKEY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOptions(&self, dwoptions: *mut GPO_OPTIONS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOptions(&self, dwoptions: GPO_OPTIONS, dwmask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetType(&self, gpotype: *mut GROUP_POLICY_OBJECT_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMachineName(
        &self,
        pszname: windows_core::PWSTR,
        cchmaxlength: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertySheetPages(
        &self,
        hpages: *mut *mut windows::Win32::UI::Controls::HPROPSHEETPAGE,
        upagecount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRSOPInformation_Impl for GroupPolicyContractMock_Impl {
    fn GetNamespace(
        &self,
        dwsection: u32,
        pszname: windows_core::PWSTR,
        cchmaxlength: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self, pdwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventLogEntryText(
        &self,
        pszeventsource: &windows_core::PCWSTR,
        pszeventlogname: &windows_core::PCWSTR,
        pszeventtime: &windows_core::PCWSTR,
        dweventid: u32,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

#[test]
fn group_policy_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(GroupPolicyContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IGPEInformation>();
            let _ = (interface.vtable().GetName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDisplayName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRegistryKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDSPath)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFileSysPath)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PolicyChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPM>();
            let _ = (interface.vtable().GetDomain)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBackupDir)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSitesContainer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRSOP)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePermission)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().CreateSearchCriteria)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTrustee)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetClientSideExtensions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetConstants)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMigrationTable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().CreateMigrationTable)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().InitializeReporting)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IGPM2>();
            let _ = (interface.vtable().GetBackupDirEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeReportingEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPMAsyncCancel>();
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IGPMAsyncProgress>();
            let _ = (interface.vtable().Status)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPMBackup>();
            let _ = (interface.vtable().ID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GPOID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GPODomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GPODisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Timestamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Comment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackupDir)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().GenerateReport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GenerateReportToFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPMBackupCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMBackupDir>();
            let _ = (interface.vtable().BackupDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchBackups)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPMBackupDirEx>();
            let _ = (interface.vtable().BackupDir)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackupType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchBackups)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPMCSECollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMClientSideExtension>();
            let _ = (interface.vtable().ID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUserEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsComputerEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMConstants>();
            let _ = (interface.vtable().PermGPOApply)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PermGPORead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PermGPOEdit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PermGPOEditSecurityAndDelete)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PermGPOCustom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PermWMIFilterEdit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PermWMIFilterFullControl)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().PermWMIFilterCustom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PermSOMLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PermSOMLogging)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PermSOMPlanning)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PermSOMGPOCreate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PermSOMWMICreate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().PermSOMWMIFullControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SearchPropertyGPOPermissions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchPropertyGPOEffectivePermissions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchPropertyGPODisplayName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchPropertyGPOWMIFilter)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SearchPropertyGPOID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SearchPropertyGPOComputerExtensions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchPropertyGPOUserExtensions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SearchPropertySOMLinks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SearchPropertyGPODomain)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchPropertyBackupMostRecent)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchOpEquals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SearchOpContains)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SearchOpNotContains)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SearchOpNotEquals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UsePDC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseAnyDC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DoNotUseW2KDC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SOMSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SOMDomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SOMOU)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_SecurityFlags)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DoNotValidateDC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportHTML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportXML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RSOPModeUnknown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RSOPModePlanning)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RSOPModeLogging)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EntryTypeUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EntryTypeComputer)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().EntryTypeLocalGroup)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().EntryTypeGlobalGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EntryTypeUniversalGroup)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EntryTypeUNCPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EntryTypeUnknown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestinationOptionSameAsSource)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().DestinationOptionNone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestinationOptionByRelativeName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().DestinationOptionSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MigrationTableOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProcessSecurity)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RsopLoggingNoComputer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RsopLoggingNoUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RsopPlanningAssumeSlowLink)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().get_RsopPlanningLoopbackOption)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RsopPlanningAssumeUserWQLFilterTrue)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RsopPlanningAssumeCompWQLFilterTrue)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPMConstants2>();
            let _ = (interface.vtable().BackupTypeGPO)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().BackupTypeStarterGPO)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().StarterGPOTypeSystem)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().StarterGPOTypeCustom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SearchPropertyStarterGPOPermissions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .SearchPropertyStarterGPOEffectivePermissions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchPropertyStarterGPODisplayName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchPropertyStarterGPOID)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchPropertyStarterGPODomain)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PermStarterGPORead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PermStarterGPOEdit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PermStarterGPOFullControl)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().PermStarterGPOCustom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportLegacy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportComments)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMDomain>();
            let _ = (interface.vtable().DomainController)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Domain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateGPO)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGPO)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchGPOs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RestoreGPO)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSOM)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchSOMs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetWMIFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchWMIFilters)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPMDomain2>();
            let _ = (interface.vtable().CreateStarterGPO)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateGPOFromStarterGPO)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStarterGPO)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchStarterGPOs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadStarterGPO)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RestoreStarterGPO)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPMDomain3>();
            let _ = (interface.vtable().GenerateReport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InfrastructureDC)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetInfrastructureDC)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetInfrastructureFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMGPO>();
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DomainName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreationTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModificationTime)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().UserDSVersionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ComputerDSVersionNumber)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().UserSysvolVersionNumber)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ComputerSysvolVersionNumber)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetWMIFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWMIFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetComputerEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUserEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsComputerEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSecurityInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurityInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Backup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Import)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GenerateReport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GenerateReportToFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CopyTo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSecurityDescriptor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSecurityDescriptor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsACLConsistent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MakeACLConsistent)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IGPMGPO2>();
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMGPO3>();
            let _ = (interface.vtable().InfrastructureDC)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetInfrastructureDC)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetInfrastructureFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMGPOCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMGPOLink>();
            let _ = (interface.vtable().GPOID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GPODomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enforced)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnforced)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SOMLinkOrder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SOM)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IGPMGPOLinksCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMMapEntry>();
            let _ = (interface.vtable().Source)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Destination)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestinationOption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EntryType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMMapEntryCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMMigrationTable>();
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddEntry)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEntry)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteEntry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateDestination)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Validate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEntries)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMPermission>();
            let _ = (interface.vtable().Inherited)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Inheritable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Denied)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Permission)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Trustee)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMRSOP>();
            let _ = (interface.vtable().Mode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Namespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLoggingComputer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoggingComputer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLoggingUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoggingUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLoggingFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoggingFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlanningFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlanningFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlanningDomainController)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PlanningDomainController)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetPlanningSiteName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlanningSiteName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlanningUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlanningUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlanningUserSOM)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlanningUserSOM)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlanningUserWMIFilters)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().PlanningUserWMIFilters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlanningUserSecurityGroups)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PlanningUserSecurityGroups)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetPlanningComputer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlanningComputer)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetPlanningComputerSOM)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().PlanningComputerSOM)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPlanningComputerWMIFilters)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PlanningComputerWMIFilters)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPlanningComputerSecurityGroups)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PlanningComputerSecurityGroups)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().LoggingEnumerateUsers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateQueryResults)(interface.as_raw());
            let _ = (interface.vtable().ReleaseQueryResults)(interface.as_raw());
            let _ = (interface.vtable().GenerateReport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GenerateReportToFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPMResult>();
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Result)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OverallStatus)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IGPMSOM>();
            let _ =
                (interface.vtable().GPOInheritanceBlocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGPOInheritanceBlocked)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateGPOLink)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGPOLinks)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetInheritedGPOLinks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSecurityInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurityInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMSOMCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMSearchCriteria>();
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPMSecurityInfo>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveTrustee)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMSitesContainer>();
            let _ = (interface.vtable().DomainController)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Domain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Forest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSite)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SearchSites)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPMStarterGPO>();
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Author)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Product)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreationTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModifiedTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ComputerVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StarterGPOVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Save)(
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
            let _ = (interface.vtable().Backup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CopyTo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GenerateReport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GenerateReportToFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSecurityInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurityInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMStarterGPOBackup>();
            let _ = (interface.vtable().BackupDir)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Comment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Domain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StarterGPOID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Timestamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().GenerateReport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GenerateReportToFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGPMStarterGPOBackupCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMStarterGPOCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMStatusMessage>();
            let _ = (interface.vtable().ObjectPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ErrorCode)(interface.as_raw());
            let _ = (interface.vtable().ExtensionName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettingsName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OperationCode)(interface.as_raw());
            let _ = (interface.vtable().Message)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMStatusMsgCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMTrustee>();
            let _ = (interface.vtable().TrusteeSid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TrusteeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TrusteeDomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TrusteeDSPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TrusteeType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMWMIFilter>();
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQueryList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSecurityInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurityInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGPMWMIFilterCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGroupPolicyObject>();
            let _ = (interface.vtable().New)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OpenDSGPO)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OpenLocalMachineGPO)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenRemoteMachineGPO)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Save)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().GetName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDisplayName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPath)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDSPath)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFileSysPath)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRegistryKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMachineName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertySheetPages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRSOPInformation>();
            let _ = (interface.vtable().GetNamespace)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventLogEntryText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        367,
        "every cataloged Windows.Win32.System.GroupPolicy COM method and required base vtable slot was dispatched"
    );
}
