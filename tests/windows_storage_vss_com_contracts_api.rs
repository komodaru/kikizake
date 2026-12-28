#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Storage::Vss::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IVssAdmin,
    IVssAdminEx,
    IVssAsync,
    IVssComponent,
    IVssComponentEx,
    IVssComponentEx2,
    IVssCreateExpressWriterMetadata,
    IVssDifferentialSoftwareSnapshotMgmt,
    IVssDifferentialSoftwareSnapshotMgmt2,
    IVssDifferentialSoftwareSnapshotMgmt3,
    IVssEnumMgmtObject,
    IVssEnumObject,
    IVssExpressWriter,
    IVssFileShareSnapshotProvider,
    IVssHardwareSnapshotProvider,
    IVssHardwareSnapshotProviderEx,
    IVssProviderCreateSnapshotSet,
    IVssProviderNotifications,
    IVssSnapshotMgmt,
    IVssSnapshotMgmt2,
    IVssSoftwareSnapshotProvider,
    IVssWMDependency,
    IVssWMFiledesc
)]
#[derive(Default)]
struct VssContractMock {
    invocations: AtomicUsize,
}

impl VssContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IVssAdmin_Impl for VssContractMock_Impl {
    fn RegisterProvider(&self, pproviderid: &windows_core::GUID, classid: &windows_core::GUID, pwszprovidername: *const u16, eprovidertype: VSS_PROVIDER_TYPE, pwszproviderversion: *const u16, providerversionid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterProvider(&self, providerid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryProviders(&self) -> windows_core::Result<IVssEnumObject> {
        self.not_implemented()
    }
    fn AbortAllSnapshotsInProgress(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssAdminEx_Impl for VssContractMock_Impl {
    fn GetProviderCapability(&self, pproviderid: &windows_core::GUID) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProviderContext(&self, providerid: &windows_core::GUID) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetProviderContext(&self, providerid: &windows_core::GUID, lcontext: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssAsync_Impl for VssContractMock_Impl {
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Wait(&self, dwmilliseconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryStatus(&self, phrresult: *mut windows_core::HRESULT, preserved: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssComponent_Impl for VssContractMock_Impl {
    fn GetLogicalPath(&self, pbstrpath: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetComponentType(&self, pct: *mut VSS_COMPONENT_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetComponentName(&self, pbstrname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackupSucceeded(&self, pbsucceeded: *mut bool) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAlternateLocationMappingCount(&self, pcmappings: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAlternateLocationMapping(&self, imapping: u32) -> windows_core::Result<IVssWMFiledesc> {
        self.not_implemented()
    }
    fn SetBackupMetadata(&self, wszdata: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackupMetadata(&self, pbstrdata: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPartialFile(&self, wszpath: &windows_core::PCWSTR, wszfilename: &windows_core::PCWSTR, wszranges: &windows_core::PCWSTR, wszmetadata: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPartialFileCount(&self, pcpartialfiles: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPartialFile(&self, ipartialfile: u32, pbstrpath: *mut windows_core::BSTR, pbstrfilename: *mut windows_core::BSTR, pbstrrange: *mut windows_core::BSTR, pbstrmetadata: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSelectedForRestore(&self, pbselectedforrestore: *mut bool) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAdditionalRestores(&self, pbadditionalrestores: *mut bool) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNewTargetCount(&self, pcnewtarget: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNewTarget(&self, inewtarget: u32) -> windows_core::Result<IVssWMFiledesc> {
        self.not_implemented()
    }
    fn AddDirectedTarget(&self, wszsourcepath: &windows_core::PCWSTR, wszsourcefilename: &windows_core::PCWSTR, wszsourcerangelist: &windows_core::PCWSTR, wszdestinationpath: &windows_core::PCWSTR, wszdestinationfilename: &windows_core::PCWSTR, wszdestinationrangelist: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDirectedTargetCount(&self, pcdirectedtarget: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDirectedTarget(&self, idirectedtarget: u32, pbstrsourcepath: *mut windows_core::BSTR, pbstrsourcefilename: *mut windows_core::BSTR, pbstrsourcerangelist: *mut windows_core::BSTR, pbstrdestinationpath: *mut windows_core::BSTR, pbstrdestinationfilename: *mut windows_core::BSTR, pbstrdestinationrangelist: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRestoreMetadata(&self, wszrestoremetadata: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRestoreMetadata(&self, pbstrrestoremetadata: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRestoreTarget(&self, target: VSS_RESTORE_TARGET) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRestoreTarget(&self, ptarget: *mut VSS_RESTORE_TARGET) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPreRestoreFailureMsg(&self, wszprerestorefailuremsg: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPreRestoreFailureMsg(&self, pbstrprerestorefailuremsg: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPostRestoreFailureMsg(&self, wszpostrestorefailuremsg: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPostRestoreFailureMsg(&self, pbstrpostrestorefailuremsg: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBackupStamp(&self, wszbackupstamp: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackupStamp(&self, pbstrbackupstamp: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPreviousBackupStamp(&self, pbstrbackupstamp: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackupOptions(&self, pbstrbackupoptions: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRestoreOptions(&self, pbstrrestoreoptions: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRestoreSubcomponentCount(&self, pcrestoresubcomponent: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRestoreSubcomponent(&self, icomponent: u32, pbstrlogicalpath: *mut windows_core::BSTR, pbstrcomponentname: *mut windows_core::BSTR, pbrepair: *mut bool) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFileRestoreStatus(&self, pstatus: *mut VSS_FILE_RESTORE_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDifferencedFilesByLastModifyTime(&self, wszpath: &windows_core::PCWSTR, wszfilespec: &windows_core::PCWSTR, brecursive: windows_core::BOOL, ftlastmodifytime: &windows::Win32::Foundation::FILETIME) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDifferencedFilesByLastModifyLSN(&self, wszpath: &windows_core::PCWSTR, wszfilespec: &windows_core::PCWSTR, brecursive: windows_core::BOOL, bstrlsnstring: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDifferencedFilesCount(&self, pcdifferencedfiles: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDifferencedFile(&self, idifferencedfile: u32, pbstrpath: *mut windows_core::BSTR, pbstrfilespec: *mut windows_core::BSTR, pbrecursive: *mut windows_core::BOOL, pbstrlsnstring: *mut windows_core::BSTR, pftlastmodifytime: *mut windows::Win32::Foundation::FILETIME) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssComponentEx_Impl for VssContractMock_Impl {
    fn SetPrepareForBackupFailureMsg(&self, wszfailuremsg: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPostSnapshotFailureMsg(&self, wszfailuremsg: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPrepareForBackupFailureMsg(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPostSnapshotFailureMsg(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetAuthoritativeRestore(&self) -> windows_core::Result<bool> {
        self.not_implemented()
    }
    fn GetRollForward(&self, prolltype: *mut VSS_ROLLFORWARD_TYPE, pbstrpoint: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRestoreName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IVssComponentEx2_Impl for VssContractMock_Impl {
    fn SetFailure(&self, hr: windows_core::HRESULT, hrapplication: windows_core::HRESULT, wszapplicationmessage: &windows_core::PCWSTR, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFailure(&self, phr: *mut windows_core::HRESULT, phrapplication: *mut windows_core::HRESULT, pbstrapplicationmessage: *mut windows_core::BSTR, pdwreserved: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssCreateExpressWriterMetadata_Impl for VssContractMock_Impl {
    fn AddExcludeFiles(&self, wszpath: &windows_core::PCWSTR, wszfilespec: &windows_core::PCWSTR, brecursive: u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddComponent(&self, ct: VSS_COMPONENT_TYPE, wszlogicalpath: &windows_core::PCWSTR, wszcomponentname: &windows_core::PCWSTR, wszcaption: &windows_core::PCWSTR, pbicon: *const u8, cbicon: u32, brestoremetadata: u8, bnotifyonbackupcomplete: u8, bselectable: u8, bselectableforrestore: u8, dwcomponentflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFilesToFileGroup(&self, wszlogicalpath: &windows_core::PCWSTR, wszgroupname: &windows_core::PCWSTR, wszpath: &windows_core::PCWSTR, wszfilespec: &windows_core::PCWSTR, brecursive: u8, wszalternatelocation: &windows_core::PCWSTR, dwbackuptypemask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRestoreMethod(&self, method: VSS_RESTOREMETHOD_ENUM, wszservice: &windows_core::PCWSTR, wszuserprocedure: &windows_core::PCWSTR, writerrestore: VSS_WRITERRESTORE_ENUM, brebootrequired: u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddComponentDependency(&self, wszforlogicalpath: &windows_core::PCWSTR, wszforcomponentname: &windows_core::PCWSTR, onwriterid: &windows_core::GUID, wszonlogicalpath: &windows_core::PCWSTR, wszoncomponentname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBackupSchema(&self, dwschemamask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveAsXML(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IVssDifferentialSoftwareSnapshotMgmt_Impl for VssContractMock_Impl {
    fn AddDiffArea(&self, pwszvolumename: *const u16, pwszdiffareavolumename: *const u16, llmaximumdiffspace: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeDiffAreaMaximumSize(&self, pwszvolumename: *const u16, pwszdiffareavolumename: *const u16, llmaximumdiffspace: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryVolumesSupportedForDiffAreas(&self, pwszoriginalvolumename: *const u16) -> windows_core::Result<IVssEnumMgmtObject> {
        self.not_implemented()
    }
    fn QueryDiffAreasForVolume(&self, pwszvolumename: *const u16) -> windows_core::Result<IVssEnumMgmtObject> {
        self.not_implemented()
    }
    fn QueryDiffAreasOnVolume(&self, pwszvolumename: *const u16) -> windows_core::Result<IVssEnumMgmtObject> {
        self.not_implemented()
    }
    fn QueryDiffAreasForSnapshot(&self, snapshotid: &windows_core::GUID) -> windows_core::Result<IVssEnumMgmtObject> {
        self.not_implemented()
    }
}

impl IVssDifferentialSoftwareSnapshotMgmt2_Impl for VssContractMock_Impl {
    fn ChangeDiffAreaMaximumSizeEx(&self, pwszvolumename: *const u16, pwszdiffareavolumename: *const u16, llmaximumdiffspace: i64, bvolatile: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MigrateDiffAreas(&self, pwszvolumename: *const u16, pwszdiffareavolumename: *const u16, pwsznewdiffareavolumename: *const u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryMigrationStatus(&self, pwszvolumename: *const u16, pwszdiffareavolumename: *const u16) -> windows_core::Result<IVssAsync> {
        self.not_implemented()
    }
    fn SetSnapshotPriority(&self, idsnapshot: &windows_core::GUID, priority: u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssDifferentialSoftwareSnapshotMgmt3_Impl for VssContractMock_Impl {
    fn SetVolumeProtectLevel(&self, pwszvolumename: *const u16, protectionlevel: VSS_PROTECTION_LEVEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVolumeProtectLevel(&self, pwszvolumename: *const u16, protectionlevel: *mut VSS_VOLUME_PROTECTION_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearVolumeProtectFault(&self, pwszvolumename: *const u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteUnusedDiffAreas(&self, pwszdiffareavolumename: *const u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QuerySnapshotDeltaBitmap(&self, idsnapshotolder: &windows_core::GUID, idsnapshotyounger: &windows_core::GUID, pcblocksizeperbit: *mut u32, pcbitmaplength: *mut u32, ppbbitmap: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssEnumMgmtObject_Impl for VssContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut VSS_MGMT_OBJECT_PROP, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self, ppenum: windows_core::OutRef<'_, IVssEnumMgmtObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssEnumObject_Impl for VssContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut VSS_OBJECT_PROP, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self, ppenum: windows_core::OutRef<'_, IVssEnumObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssExpressWriter_Impl for VssContractMock_Impl {
    fn CreateMetadata(&self, writerid: &windows_core::GUID, writername: &windows_core::PCWSTR, usagetype: VSS_USAGE_TYPE, versionmajor: u32, versionminor: u32, reserved: u32) -> windows_core::Result<IVssCreateExpressWriterMetadata> {
        self.not_implemented()
    }
    fn LoadMetadata(&self, metadata: &windows_core::PCWSTR, reserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Register(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unregister(&self, writerid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssFileShareSnapshotProvider_Impl for VssContractMock_Impl {
    fn SetContext(&self, lcontext: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSnapshotProperties(&self, snapshotid: &windows_core::GUID, pprop: *mut VSS_SNAPSHOT_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Query(&self, queriedobjectid: &windows_core::GUID, equeriedobjecttype: VSS_OBJECT_TYPE, ereturnedobjectstype: VSS_OBJECT_TYPE) -> windows_core::Result<IVssEnumObject> {
        self.not_implemented()
    }
    fn DeleteSnapshots(&self, sourceobjectid: &windows_core::GUID, esourceobjecttype: VSS_OBJECT_TYPE, bforcedelete: windows_core::BOOL, pldeletedsnapshots: *mut i32, pnondeletedsnapshotid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginPrepareSnapshot(&self, snapshotsetid: &windows_core::GUID, snapshotid: &windows_core::GUID, pwszsharepath: *const u16, lnewcontext: i32, providerid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPathSupported(&self, pwszsharepath: *const u16) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsPathSnapshotted(&self, pwszsharepath: *const u16, pbsnapshotspresent: *mut windows_core::BOOL, plsnapshotcompatibility: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSnapshotProperty(&self, snapshotid: &windows_core::GUID, esnapshotpropertyid: VSS_SNAPSHOT_PROPERTY_ID, vproperty: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssHardwareSnapshotProvider_Impl for VssContractMock_Impl {
    fn AreLunsSupported(&self, lluncount: i32, lcontext: i32, rgwszdevices: *const *const u16, pluninformation: *mut windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION, pbissupported: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FillInLunInfo(&self, wszdevicename: *const u16, pluninfo: *mut windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION, pbissupported: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginPrepareSnapshot(&self, snapshotsetid: &windows_core::GUID, snapshotid: &windows_core::GUID, lcontext: i32, lluncount: i32, rgdevicenames: *const *const u16, rgluninformation: *mut windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTargetLuns(&self, lluncount: i32, rgdevicenames: *const *const u16, rgsourceluns: *const windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION, rgdestinationluns: *mut windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocateLuns(&self, lluncount: i32, rgsourceluns: *const windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLunEmpty(&self, wszdevicename: *const u16, pinformation: *const windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssHardwareSnapshotProviderEx_Impl for VssContractMock_Impl {
    fn GetProviderCapabilities(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OnLunStateChange(&self, psnapshotluns: *const windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION, poriginalluns: *const windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION, dwcount: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResyncLuns(&self, psourceluns: *const windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION, ptargetluns: *const windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION, dwcount: u32) -> windows_core::Result<IVssAsync> {
        self.not_implemented()
    }
    fn OnReuseLuns(&self, psnapshotluns: *const windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION, poriginalluns: *const windows::Win32::Storage::VirtualDiskService::VDS_LUN_INFORMATION, dwcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssProviderCreateSnapshotSet_Impl for VssContractMock_Impl {
    fn EndPrepareSnapshots(&self, snapshotsetid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreCommitSnapshots(&self, snapshotsetid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitSnapshots(&self, snapshotsetid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostCommitSnapshots(&self, snapshotsetid: &windows_core::GUID, lsnapshotscount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreFinalCommitSnapshots(&self, snapshotsetid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostFinalCommitSnapshots(&self, snapshotsetid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbortSnapshots(&self, snapshotsetid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssProviderNotifications_Impl for VssContractMock_Impl {
    fn OnLoad(&self, pcallback: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnUnload(&self, bforceunload: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssSnapshotMgmt_Impl for VssContractMock_Impl {
    fn GetProviderMgmtInterface(&self, providerid: &windows_core::GUID, interfaceid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn QueryVolumesSupportedForSnapshots(&self, providerid: &windows_core::GUID, lcontext: i32) -> windows_core::Result<IVssEnumMgmtObject> {
        self.not_implemented()
    }
    fn QuerySnapshotsByVolume(&self, pwszvolumename: *const u16, providerid: &windows_core::GUID) -> windows_core::Result<IVssEnumObject> {
        self.not_implemented()
    }
}

impl IVssSnapshotMgmt2_Impl for VssContractMock_Impl {
    fn GetMinDiffAreaSize(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
}

impl IVssSoftwareSnapshotProvider_Impl for VssContractMock_Impl {
    fn SetContext(&self, lcontext: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSnapshotProperties(&self, snapshotid: &windows_core::GUID, pprop: *mut VSS_SNAPSHOT_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Query(&self, queriedobjectid: &windows_core::GUID, equeriedobjecttype: VSS_OBJECT_TYPE, ereturnedobjectstype: VSS_OBJECT_TYPE) -> windows_core::Result<IVssEnumObject> {
        self.not_implemented()
    }
    fn DeleteSnapshots(&self, sourceobjectid: &windows_core::GUID, esourceobjecttype: VSS_OBJECT_TYPE, bforcedelete: windows_core::BOOL, pldeletedsnapshots: *mut i32, pnondeletedsnapshotid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginPrepareSnapshot(&self, snapshotsetid: &windows_core::GUID, snapshotid: &windows_core::GUID, pwszvolumename: *const u16, lnewcontext: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsVolumeSupported(&self, pwszvolumename: *const u16) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsVolumeSnapshotted(&self, pwszvolumename: *const u16, pbsnapshotspresent: *mut windows_core::BOOL, plsnapshotcompatibility: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSnapshotProperty(&self, snapshotid: &windows_core::GUID, esnapshotpropertyid: VSS_SNAPSHOT_PROPERTY_ID, vproperty: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RevertToSnapshot(&self, snapshotid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryRevertStatus(&self, pwszvolume: *const u16) -> windows_core::Result<IVssAsync> {
        self.not_implemented()
    }
}

impl IVssWMDependency_Impl for VssContractMock_Impl {
    fn GetWriterId(&self, pwriterid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogicalPath(&self, pbstrlogicalpath: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetComponentName(&self, pbstrcomponentname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVssWMFiledesc_Impl for VssContractMock_Impl {
    fn GetPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetFilespec(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRecursive(&self) -> windows_core::Result<bool> {
        self.not_implemented()
    }
    fn GetAlternateLocation(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetBackupTypeMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

#[test]
fn vss_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(VssContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IVssAdmin>();
            let _ = (interface.vtable().RegisterProvider)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryProviders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AbortAllSnapshotsInProgress)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IVssAdminEx>();
            let _ = (interface.vtable().GetProviderCapability)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProviderContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProviderContext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssAsync>();
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Wait)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryStatus)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssComponent>();
            let _ = (interface.vtable().GetLogicalPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComponentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComponentName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackupSucceeded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlternateLocationMappingCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlternateLocationMapping)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBackupMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackupMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPartialFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPartialFileCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPartialFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsSelectedForRestore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAdditionalRestores)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNewTargetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNewTarget)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDirectedTarget)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDirectedTargetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDirectedTarget)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRestoreMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRestoreMetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRestoreTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRestoreTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPreRestoreFailureMsg)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreRestoreFailureMsg)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPostRestoreFailureMsg)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPostRestoreFailureMsg)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackupStamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackupStamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreviousBackupStamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackupOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRestoreOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRestoreSubcomponentCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRestoreSubcomponent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFileRestoreStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDifferencedFilesByLastModifyTime)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDifferencedFilesByLastModifyLSN)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDifferencedFilesCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDifferencedFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssComponentEx>();
            let _ = (interface.vtable().SetPrepareForBackupFailureMsg)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPostSnapshotFailureMsg)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrepareForBackupFailureMsg)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPostSnapshotFailureMsg)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAuthoritativeRestore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRollForward)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRestoreName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssComponentEx2>();
            let _ = (interface.vtable().SetFailure)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFailure)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssCreateExpressWriterMetadata>();
            let _ = (interface.vtable().AddExcludeFiles)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddComponent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddFilesToFileGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRestoreMethod)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddComponentDependency)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBackupSchema)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveAsXML)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssDifferentialSoftwareSnapshotMgmt>();
            let _ = (interface.vtable().AddDiffArea)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeDiffAreaMaximumSize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryVolumesSupportedForDiffAreas)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryDiffAreasForVolume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryDiffAreasOnVolume)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryDiffAreasForSnapshot)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssDifferentialSoftwareSnapshotMgmt2>();
            let _ = (interface.vtable().ChangeDiffAreaMaximumSizeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MigrateDiffAreas)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryMigrationStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSnapshotPriority)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssDifferentialSoftwareSnapshotMgmt3>();
            let _ = (interface.vtable().SetVolumeProtectLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVolumeProtectLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearVolumeProtectFault)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteUnusedDiffAreas)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QuerySnapshotDeltaBitmap)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssEnumMgmtObject>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssEnumObject>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssExpressWriter>();
            let _ = (interface.vtable().CreateMetadata)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadMetadata)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Register)(interface.as_raw());
            let _ = (interface.vtable().Unregister)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssFileShareSnapshotProvider>();
            let _ = (interface.vtable().SetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSnapshotProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Query)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteSnapshots)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginPrepareSnapshot)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsPathSupported)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsPathSnapshotted)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSnapshotProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssHardwareSnapshotProvider>();
            let _ = (interface.vtable().AreLunsSupported)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FillInLunInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginPrepareSnapshot)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTargetLuns)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LocateLuns)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnLunEmpty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssHardwareSnapshotProviderEx>();
            let _ = (interface.vtable().GetProviderCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnLunStateChange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResyncLuns)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnReuseLuns)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssProviderCreateSnapshotSet>();
            let _ = (interface.vtable().EndPrepareSnapshots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PreCommitSnapshots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitSnapshots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostCommitSnapshots)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PreFinalCommitSnapshots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostFinalCommitSnapshots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AbortSnapshots)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssProviderNotifications>();
            let _ = (interface.vtable().OnLoad)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnUnload)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssSnapshotMgmt>();
            let _ = (interface.vtable().GetProviderMgmtInterface)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryVolumesSupportedForSnapshots)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QuerySnapshotsByVolume)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssSnapshotMgmt2>();
            let _ = (interface.vtable().GetMinDiffAreaSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssSoftwareSnapshotProvider>();
            let _ = (interface.vtable().SetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSnapshotProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Query)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteSnapshots)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginPrepareSnapshot)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsVolumeSupported)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsVolumeSnapshotted)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSnapshotProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RevertToSnapshot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryRevertStatus)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssWMDependency>();
            let _ = (interface.vtable().GetWriterId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogicalPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComponentName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVssWMFiledesc>();
            let _ = (interface.vtable().GetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFilespec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecursive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlternateLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackupTypeMask)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        140,
        "every cataloged Windows.Win32.Storage.Vss COM method and required base vtable slot was dispatched"
    );
}
