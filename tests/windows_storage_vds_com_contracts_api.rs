#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Storage::VirtualDiskService::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IEnumVdsObject,
    IVdsAdmin,
    IVdsAdvancedDisk,
    IVdsAdvancedDisk2,
    IVdsAdvancedDisk3,
    IVdsAdviseSink,
    IVdsAsync,
    IVdsController,
    IVdsControllerControllerPort,
    IVdsControllerPort,
    IVdsCreatePartitionEx,
    IVdsDisk,
    IVdsDisk2,
    IVdsDisk3,
    IVdsDiskOnline,
    IVdsDiskPartitionMF,
    IVdsDiskPartitionMF2,
    IVdsDrive,
    IVdsDrive2,
    IVdsHbaPort,
    IVdsHwProvider,
    IVdsHwProviderPrivate,
    IVdsHwProviderPrivateMpio,
    IVdsHwProviderStoragePools,
    IVdsHwProviderType,
    IVdsHwProviderType2,
    IVdsIscsiInitiatorAdapter,
    IVdsIscsiInitiatorPortal,
    IVdsIscsiPortal,
    IVdsIscsiPortalGroup,
    IVdsIscsiPortalLocal,
    IVdsIscsiTarget,
    IVdsLun,
    IVdsLun2,
    IVdsLunControllerPorts,
    IVdsLunIscsi,
    IVdsLunMpio,
    IVdsLunNaming,
    IVdsLunNumber,
    IVdsLunPlex,
    IVdsMaintenance,
    IVdsOpenVDisk,
    IVdsPack,
    IVdsPack2,
    IVdsProvider,
    IVdsProviderPrivate,
    IVdsProviderSupport,
    IVdsRemovable,
    IVdsService,
    IVdsServiceHba,
    IVdsServiceInitialization,
    IVdsServiceIscsi,
    IVdsServiceLoader,
    IVdsServiceSAN,
    IVdsServiceSw,
    IVdsServiceUninstallDisk,
    IVdsStoragePool,
    IVdsSubSystem,
    IVdsSubSystem2,
    IVdsSubSystemImportTarget,
    IVdsSubSystemInterconnect,
    IVdsSubSystemIscsi,
    IVdsSubSystemNaming,
    IVdsSwProvider,
    IVdsVDisk,
    IVdsVdProvider,
    IVdsVolume,
    IVdsVolume2,
    IVdsVolumeMF,
    IVdsVolumeMF2,
    IVdsVolumeMF3,
    IVdsVolumeOnline,
    IVdsVolumePlex,
    IVdsVolumeShrink
)]
#[derive(Default)]
struct VdsContractMock {
    invocations: AtomicUsize,
}

impl VdsContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IEnumVdsObject_Impl for VdsContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        ppobjectarray: *mut Option<windows_core::IUnknown>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
}

impl IVdsAdmin_Impl for VdsContractMock_Impl {
    fn RegisterProvider(
        &self,
        providerid: &windows_core::GUID,
        providerclsid: &windows_core::GUID,
        pwszname: &windows_core::PCWSTR,
        r#type: VDS_PROVIDER_TYPE,
        pwszmachinename: &windows_core::PCWSTR,
        pwszversion: &windows_core::PCWSTR,
        guidversionid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterProvider(&self, providerid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsAdvancedDisk_Impl for VdsContractMock_Impl {
    fn GetPartitionProperties(
        &self,
        ulloffset: u64,
        ppartitionprop: *mut VDS_PARTITION_PROP,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryPartitions(
        &self,
        pppartitionproparray: *mut *mut VDS_PARTITION_PROP,
        plnumberofpartitions: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreatePartition(
        &self,
        ulloffset: u64,
        ullsize: u64,
        para: *const CREATE_PARTITION_PARAMETERS,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn DeletePartition(
        &self,
        ulloffset: u64,
        bforce: windows_core::BOOL,
        bforceprotected: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeAttributes(
        &self,
        ulloffset: u64,
        para: *const CHANGE_ATTRIBUTES_PARAMETERS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssignDriveLetter(&self, ulloffset: u64, wcletter: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteDriveLetter(&self, ulloffset: u64, wcletter: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDriveLetter(
        &self,
        ulloffset: u64,
        pwcletter: windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FormatPartition(
        &self,
        ulloffset: u64,
        r#type: VDS_FILE_SYSTEM_TYPE,
        pwszlabel: &windows_core::PCWSTR,
        dwunitallocationsize: u32,
        bforce: windows_core::BOOL,
        bquickformat: windows_core::BOOL,
        benablecompression: windows_core::BOOL,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn Clean(
        &self,
        bforce: windows_core::BOOL,
        bforceoem: windows_core::BOOL,
        bfullclean: windows_core::BOOL,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
}

impl IVdsAdvancedDisk2_Impl for VdsContractMock_Impl {
    fn ChangePartitionType(
        &self,
        ulloffset: u64,
        bforce: windows_core::BOOL,
        para: *const CHANGE_PARTITION_TYPE_PARAMETERS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsAdvancedDisk3_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, padvdiskprop: *mut VDS_ADVANCEDDISK_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUniqueId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IVdsAdviseSink_Impl for VdsContractMock_Impl {
    fn OnNotify(
        &self,
        lnumberofnotifications: i32,
        pnotificationarray: *const VDS_NOTIFICATION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsAsync_Impl for VdsContractMock_Impl {
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Wait(
        &self,
        phrresult: *mut windows_core::HRESULT,
        pasyncout: *mut VDS_ASYNC_OUTPUT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryStatus(
        &self,
        phrresult: *mut windows_core::HRESULT,
        pulpercentcompleted: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsController_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, pcontrollerprop: *mut VDS_CONTROLLER_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubSystem(&self) -> windows_core::Result<IVdsSubSystem> {
        self.not_implemented()
    }
    fn GetPortProperties(
        &self,
        sportnumber: i16,
        pportprop: *mut VDS_PORT_PROP,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushCache(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvalidateCache(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryAssociatedLuns(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn SetStatus(&self, status: VDS_CONTROLLER_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsControllerControllerPort_Impl for VdsContractMock_Impl {
    fn QueryControllerPorts(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
}

impl IVdsControllerPort_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, pportprop: *mut VDS_PORT_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetController(&self) -> windows_core::Result<IVdsController> {
        self.not_implemented()
    }
    fn QueryAssociatedLuns(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStatus(&self, status: VDS_PORT_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsCreatePartitionEx_Impl for VdsContractMock_Impl {
    fn CreatePartitionEx(
        &self,
        ulloffset: u64,
        ullsize: u64,
        ulalign: u32,
        para: *const CREATE_PARTITION_PARAMETERS,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
}

impl IVdsDisk_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, pdiskproperties: *mut VDS_DISK_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPack(&self) -> windows_core::Result<IVdsPack> {
        self.not_implemented()
    }
    fn GetIdentificationData(
        &self,
        pluninfo: *mut VDS_LUN_INFORMATION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryExtents(
        &self,
        ppextentarray: *mut *mut VDS_DISK_EXTENT,
        plnumberofextents: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertStyle(&self, newstyle: VDS_PARTITION_STYLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFlags(&self, ulflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearFlags(&self, ulflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsDisk2_Impl for VdsContractMock_Impl {
    fn SetSANMode(&self, benable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsDisk3_Impl for VdsContractMock_Impl {
    fn GetProperties2(&self, pdiskproperties: *mut VDS_DISK_PROP2) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryFreeExtents(
        &self,
        ulalign: u32,
        ppfreeextentarray: *mut *mut VDS_DISK_FREE_EXTENT,
        plnumberoffreeextents: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsDiskOnline_Impl for VdsContractMock_Impl {
    fn Online(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Offline(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsDiskPartitionMF_Impl for VdsContractMock_Impl {
    fn GetPartitionFileSystemProperties(
        &self,
        ulloffset: u64,
        pfilesystemprop: *mut VDS_FILE_SYSTEM_PROP,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPartitionFileSystemTypeName(
        &self,
        ulloffset: u64,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn QueryPartitionFileSystemFormatSupport(
        &self,
        ulloffset: u64,
        ppfilesystemsupportprops: *mut *mut VDS_FILE_SYSTEM_FORMAT_SUPPORT_PROP,
        plnumberoffilesystems: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FormatPartitionEx(
        &self,
        ulloffset: u64,
        pwszfilesystemtypename: &windows_core::PCWSTR,
        usfilesystemrevision: u16,
        uldesiredunitallocationsize: u32,
        pwszlabel: &windows_core::PCWSTR,
        bforce: windows_core::BOOL,
        bquickformat: windows_core::BOOL,
        benablecompression: windows_core::BOOL,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
}

impl IVdsDiskPartitionMF2_Impl for VdsContractMock_Impl {
    fn FormatPartitionEx2(
        &self,
        ulloffset: u64,
        pwszfilesystemtypename: &windows_core::PCWSTR,
        usfilesystemrevision: u16,
        uldesiredunitallocationsize: u32,
        pwszlabel: &windows_core::PCWSTR,
        options: u32,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
}

impl IVdsDrive_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, pdriveprop: *mut VDS_DRIVE_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubSystem(&self) -> windows_core::Result<IVdsSubSystem> {
        self.not_implemented()
    }
    fn QueryExtents(
        &self,
        ppextentarray: *mut *mut VDS_DRIVE_EXTENT,
        plnumberofextents: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFlags(&self, ulflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearFlags(&self, ulflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStatus(&self, status: VDS_DRIVE_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsDrive2_Impl for VdsContractMock_Impl {
    fn GetProperties2(&self, pdriveprop2: *mut VDS_DRIVE_PROP2) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsHbaPort_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, phbaportprop: *mut VDS_HBAPORT_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllPathStatuses(&self, status: VDS_PATH_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsHwProvider_Impl for VdsContractMock_Impl {
    fn QuerySubSystems(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn Reenumerate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsHwProviderPrivate_Impl for VdsContractMock_Impl {
    fn QueryIfCreatedLun(
        &self,
        pwszdevicepath: &windows_core::PCWSTR,
        pvdsluninformation: *const VDS_LUN_INFORMATION,
    ) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IVdsHwProviderPrivateMpio_Impl for VdsContractMock_Impl {
    fn SetAllPathStatusesFromHbaPort(
        &self,
        hbaportprop: &VDS_HBAPORT_PROP,
        status: VDS_PATH_STATUS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsHwProviderStoragePools_Impl for VdsContractMock_Impl {
    fn QueryStoragePools(
        &self,
        ulflags: u32,
        ullremainingfreespace: u64,
        ppoolattributes: *const VDS_POOL_ATTRIBUTES,
    ) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn CreateLunInStoragePool(
        &self,
        r#type: VDS_LUN_TYPE,
        ullsizeinbytes: u64,
        storagepoolid: &windows_core::GUID,
        pwszunmaskinglist: &windows_core::PCWSTR,
        phints2: *const VDS_HINTS2,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn QueryMaxLunCreateSizeInStoragePool(
        &self,
        r#type: VDS_LUN_TYPE,
        storagepoolid: &windows_core::GUID,
        phints2: *const VDS_HINTS2,
    ) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IVdsHwProviderType_Impl for VdsContractMock_Impl {
    fn GetProviderType(&self) -> windows_core::Result<VDS_HWPROVIDER_TYPE> {
        self.not_implemented()
    }
}

impl IVdsHwProviderType2_Impl for VdsContractMock_Impl {
    fn GetProviderType2(&self) -> windows_core::Result<VDS_HWPROVIDER_TYPE> {
        self.not_implemented()
    }
}

impl IVdsIscsiInitiatorAdapter_Impl for VdsContractMock_Impl {
    fn GetProperties(
        &self,
        pinitiatoradapterprop: *mut VDS_ISCSI_INITIATOR_ADAPTER_PROP,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryInitiatorPortals(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn LoginToTarget(
        &self,
        logintype: VDS_ISCSI_LOGIN_TYPE,
        targetid: &windows_core::GUID,
        targetportalid: &windows_core::GUID,
        initiatorportalid: &windows_core::GUID,
        ulloginflags: u32,
        bheaderdigest: windows_core::BOOL,
        bdatadigest: windows_core::BOOL,
        authtype: VDS_ISCSI_AUTH_TYPE,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn LogoutFromTarget(&self, targetid: &windows_core::GUID) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
}

impl IVdsIscsiInitiatorPortal_Impl for VdsContractMock_Impl {
    fn GetProperties(
        &self,
        pinitiatorportalprop: *mut VDS_ISCSI_INITIATOR_PORTAL_PROP,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInitiatorAdapter(&self) -> windows_core::Result<IVdsIscsiInitiatorAdapter> {
        self.not_implemented()
    }
    fn SetIpsecTunnelAddress(
        &self,
        ptunneladdress: *const VDS_IPADDRESS,
        pdestinationaddress: *const VDS_IPADDRESS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIpsecSecurity(&self, targetportalid: &windows_core::GUID) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetIpsecSecurity(
        &self,
        targetportalid: &windows_core::GUID,
        ullsecurityflags: u64,
        pipseckey: *const VDS_ISCSI_IPSEC_KEY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsIscsiPortal_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, pportalprop: *mut VDS_ISCSI_PORTAL_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubSystem(&self) -> windows_core::Result<IVdsSubSystem> {
        self.not_implemented()
    }
    fn QueryAssociatedPortalGroups(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn SetStatus(&self, status: VDS_ISCSI_PORTAL_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIpsecTunnelAddress(
        &self,
        ptunneladdress: *const VDS_IPADDRESS,
        pdestinationaddress: *const VDS_IPADDRESS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIpsecSecurity(
        &self,
        pinitiatorportaladdress: *const VDS_IPADDRESS,
    ) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetIpsecSecurity(
        &self,
        pinitiatorportaladdress: *const VDS_IPADDRESS,
        ullsecurityflags: u64,
        pipseckey: *const VDS_ISCSI_IPSEC_KEY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsIscsiPortalGroup_Impl for VdsContractMock_Impl {
    fn GetProperties(
        &self,
        pportalgroupprop: *mut VDS_ISCSI_PORTALGROUP_PROP,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTarget(&self) -> windows_core::Result<IVdsIscsiTarget> {
        self.not_implemented()
    }
    fn QueryAssociatedPortals(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn AddPortal(&self, portalid: &windows_core::GUID) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn RemovePortal(&self, portalid: &windows_core::GUID) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
}

impl IVdsIscsiPortalLocal_Impl for VdsContractMock_Impl {
    fn SetIpsecSecurityLocal(
        &self,
        ullsecurityflags: u64,
        pipseckey: *const VDS_ISCSI_IPSEC_KEY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsIscsiTarget_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, ptargetprop: *mut VDS_ISCSI_TARGET_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubSystem(&self) -> windows_core::Result<IVdsSubSystem> {
        self.not_implemented()
    }
    fn QueryPortalGroups(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn QueryAssociatedLuns(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn CreatePortalGroup(&self) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn SetFriendlyName(&self, pwszfriendlyname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSharedSecret(
        &self,
        ptargetsharedsecret: *const VDS_ISCSI_SHARED_SECRET,
        pwszinitiatorname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RememberInitiatorSharedSecret(
        &self,
        pwszinitiatorname: &windows_core::PCWSTR,
        pinitiatorsharedsecret: *const VDS_ISCSI_SHARED_SECRET,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConnectedInitiators(
        &self,
        pppwszinitiatorlist: *mut *mut windows_core::PWSTR,
        plnumberofinitiators: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsLun_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, plunprop: *mut VDS_LUN_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubSystem(&self) -> windows_core::Result<IVdsSubSystem> {
        self.not_implemented()
    }
    fn GetIdentificationData(
        &self,
        pluninfo: *mut VDS_LUN_INFORMATION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryActiveControllers(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn Extend(
        &self,
        ullnumberofbytestoadd: u64,
        pdriveidarray: *const windows_core::GUID,
        lnumberofdrives: i32,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn Shrink(&self, ullnumberofbytestoremove: u64) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn QueryPlexes(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn AddPlex(&self, lunid: &windows_core::GUID) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn RemovePlex(&self, plexid: &windows_core::GUID) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn Recover(&self) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn SetMask(&self, pwszunmaskinglist: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssociateControllers(
        &self,
        pactivecontrolleridarray: *const windows_core::GUID,
        lnumberofactivecontrollers: i32,
        pinactivecontrolleridarray: *const windows_core::GUID,
        lnumberofinactivecontrollers: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryHints(&self, phints: *mut VDS_HINTS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplyHints(&self, phints: *const VDS_HINTS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStatus(&self, status: VDS_LUN_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryMaxLunExtendSize(
        &self,
        pdriveidarray: *const windows_core::GUID,
        lnumberofdrives: i32,
    ) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IVdsLun2_Impl for VdsContractMock_Impl {
    fn QueryHints2(&self, phints2: *mut VDS_HINTS2) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplyHints2(&self, phints2: *const VDS_HINTS2) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsLunControllerPorts_Impl for VdsContractMock_Impl {
    fn AssociateControllerPorts(
        &self,
        pactivecontrollerportidarray: *const windows_core::GUID,
        lnumberofactivecontrollerports: i32,
        pinactivecontrollerportidarray: *const windows_core::GUID,
        lnumberofinactivecontrollerports: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryActiveControllerPorts(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
}

impl IVdsLunIscsi_Impl for VdsContractMock_Impl {
    fn AssociateTargets(
        &self,
        ptargetidarray: *const windows_core::GUID,
        lnumberoftargets: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryAssociatedTargets(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
}

impl IVdsLunMpio_Impl for VdsContractMock_Impl {
    fn GetPathInfo(
        &self,
        pppaths: *mut *mut VDS_PATH_INFO,
        plnumberofpaths: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLoadBalancePolicy(
        &self,
        ppolicy: *mut VDS_LOADBALANCE_POLICY_ENUM,
        pppaths: *mut *mut VDS_PATH_POLICY,
        plnumberofpaths: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLoadBalancePolicy(
        &self,
        policy: VDS_LOADBALANCE_POLICY_ENUM,
        ppaths: *const VDS_PATH_POLICY,
        lnumberofpaths: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSupportedLbPolicies(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IVdsLunNaming_Impl for VdsContractMock_Impl {
    fn SetFriendlyName(&self, pwszfriendlyname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsLunNumber_Impl for VdsContractMock_Impl {
    fn GetLunNumber(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IVdsLunPlex_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, pplexprop: *mut VDS_LUN_PLEX_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLun(&self) -> windows_core::Result<IVdsLun> {
        self.not_implemented()
    }
    fn QueryExtents(
        &self,
        ppextentarray: *mut *mut VDS_DRIVE_EXTENT,
        plnumberofextents: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryHints(&self, phints: *mut VDS_HINTS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplyHints(&self, phints: *const VDS_HINTS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsMaintenance_Impl for VdsContractMock_Impl {
    fn StartMaintenance(&self, operation: VDS_MAINTENANCE_OPERATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopMaintenance(&self, operation: VDS_MAINTENANCE_OPERATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PulseMaintenance(
        &self,
        operation: VDS_MAINTENANCE_OPERATION,
        ulcount: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsOpenVDisk_Impl for VdsContractMock_Impl {
    fn Attach(
        &self,
        pstringsecuritydescriptor: &windows_core::PCWSTR,
        flags: windows::Win32::Storage::Vhd::ATTACH_VIRTUAL_DISK_FLAG,
        providerspecificflags: u32,
        timeoutinms: u32,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn Detach(
        &self,
        flags: windows::Win32::Storage::Vhd::DETACH_VIRTUAL_DISK_FLAG,
        providerspecificflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachAndDelete(
        &self,
        flags: windows::Win32::Storage::Vhd::DETACH_VIRTUAL_DISK_FLAG,
        providerspecificflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Compact(
        &self,
        flags: windows::Win32::Storage::Vhd::COMPACT_VIRTUAL_DISK_FLAG,
        reserved: u32,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn Merge(
        &self,
        flags: windows::Win32::Storage::Vhd::MERGE_VIRTUAL_DISK_FLAG,
        mergedepth: u32,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn Expand(
        &self,
        flags: windows::Win32::Storage::Vhd::EXPAND_VIRTUAL_DISK_FLAG,
        newsize: u64,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
}

impl IVdsPack_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, ppackprop: *mut VDS_PACK_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProvider(&self) -> windows_core::Result<IVdsProvider> {
        self.not_implemented()
    }
    fn QueryVolumes(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn QueryDisks(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn CreateVolume(
        &self,
        r#type: VDS_VOLUME_TYPE,
        pinputdiskarray: *const VDS_INPUT_DISK,
        lnumberofdisks: i32,
        ulstripesize: u32,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn AddDisk(
        &self,
        diskid: &windows_core::GUID,
        partitionstyle: VDS_PARTITION_STYLE,
        bashotspare: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MigrateDisks(
        &self,
        pdiskarray: *const windows_core::GUID,
        lnumberofdisks: i32,
        targetpack: &windows_core::GUID,
        bforce: windows_core::BOOL,
        bqueryonly: windows_core::BOOL,
        presults: *mut windows_core::HRESULT,
        pbrebootneeded: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReplaceDisk(
        &self,
        olddiskid: &windows_core::GUID,
        newdiskid: &windows_core::GUID,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn RemoveMissingDisk(&self, diskid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Recover(&self) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
}

impl IVdsPack2_Impl for VdsContractMock_Impl {
    fn CreateVolume2(
        &self,
        r#type: VDS_VOLUME_TYPE,
        pinputdiskarray: *const VDS_INPUT_DISK,
        lnumberofdisks: i32,
        ulstripesize: u32,
        ulalign: u32,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
}

impl IVdsProvider_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, pproviderprop: *mut VDS_PROVIDER_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsProviderPrivate_Impl for VdsContractMock_Impl {
    fn GetObject(
        &self,
        objectid: &windows_core::GUID,
        r#type: VDS_OBJECT_TYPE,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn OnLoad(
        &self,
        pwszmachinename: &windows_core::PCWSTR,
        pcallbackobject: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnUnload(&self, bforceunload: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsProviderSupport_Impl for VdsContractMock_Impl {
    fn GetVersionSupport(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IVdsRemovable_Impl for VdsContractMock_Impl {
    fn QueryMedia(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Eject(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsService_Impl for VdsContractMock_Impl {
    fn IsServiceReady(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForServiceReady(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperties(&self) -> windows_core::Result<VDS_SERVICE_PROP> {
        self.not_implemented()
    }
    fn QueryProviders(&self, masks: u32) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn QueryMaskedDisks(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn QueryUnallocatedDisks(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn GetObject(
        &self,
        objectid: &windows_core::GUID,
        r#type: VDS_OBJECT_TYPE,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn QueryDriveLetters(
        &self,
        wcfirstletter: u16,
        count: u32,
        pdriveletterproparray: *mut VDS_DRIVE_LETTER_PROP,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryFileSystemTypes(
        &self,
        ppfilesystemtypeprops: *mut *mut VDS_FILE_SYSTEM_TYPE_PROP,
        plnumberoffilesystems: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reenumerate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CleanupObsoleteMountPoints(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Advise(&self, psink: windows_core::Ref<'_, IVdsAdviseSink>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reboot(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFlags(&self, ulflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearFlags(&self, ulflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsServiceHba_Impl for VdsContractMock_Impl {
    fn QueryHbaPorts(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
}

impl IVdsServiceInitialization_Impl for VdsContractMock_Impl {
    fn Initialize(&self, pwszmachinename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsServiceIscsi_Impl for VdsContractMock_Impl {
    fn GetInitiatorName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn QueryInitiatorAdapters(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn SetIpsecGroupPresharedKey(
        &self,
        pipseckey: *const VDS_ISCSI_IPSEC_KEY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllIpsecTunnelAddresses(
        &self,
        ptunneladdress: *const VDS_IPADDRESS,
        pdestinationaddress: *const VDS_IPADDRESS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllIpsecSecurity(
        &self,
        targetportalid: &windows_core::GUID,
        ullsecurityflags: u64,
        pipseckey: *const VDS_ISCSI_IPSEC_KEY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInitiatorSharedSecret(
        &self,
        pinitiatorsharedsecret: *const VDS_ISCSI_SHARED_SECRET,
        targetid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RememberTargetSharedSecret(
        &self,
        targetid: &windows_core::GUID,
        ptargetsharedsecret: *const VDS_ISCSI_SHARED_SECRET,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsServiceLoader_Impl for VdsContractMock_Impl {
    fn LoadService(
        &self,
        pwszmachinename: &windows_core::PCWSTR,
    ) -> windows_core::Result<IVdsService> {
        self.not_implemented()
    }
}

impl IVdsServiceSAN_Impl for VdsContractMock_Impl {
    fn GetSANPolicy(&self) -> windows_core::Result<VDS_SAN_POLICY> {
        self.not_implemented()
    }
    fn SetSANPolicy(&self, sanpolicy: VDS_SAN_POLICY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsServiceSw_Impl for VdsContractMock_Impl {
    fn GetDiskObject(
        &self,
        pwszdeviceid: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IVdsServiceUninstallDisk_Impl for VdsContractMock_Impl {
    fn GetDiskIdFromLunInfo(
        &self,
        pluninfo: *const VDS_LUN_INFORMATION,
    ) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn UninstallDisks(
        &self,
        pdiskidarray: *const windows_core::GUID,
        ulcount: u32,
        bforce: bool,
        pbreboot: *mut u8,
        presults: *mut windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsStoragePool_Impl for VdsContractMock_Impl {
    fn GetProvider(&self) -> windows_core::Result<IVdsProvider> {
        self.not_implemented()
    }
    fn GetProperties(
        &self,
        pstoragepoolprop: *mut VDS_STORAGE_POOL_PROP,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttributes(
        &self,
        pstoragepoolattributes: *mut VDS_POOL_ATTRIBUTES,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryDriveExtents(
        &self,
        ppextentarray: *mut *mut VDS_STORAGE_POOL_DRIVE_EXTENT,
        plnumberofextents: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryAllocatedLuns(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn QueryAllocatedStoragePools(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
}

impl IVdsSubSystem_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, psubsystemprop: *mut VDS_SUB_SYSTEM_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProvider(&self) -> windows_core::Result<IVdsProvider> {
        self.not_implemented()
    }
    fn QueryControllers(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn QueryLuns(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn QueryDrives(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn GetDrive(&self, sbusnumber: i16, sslotnumber: i16) -> windows_core::Result<IVdsDrive> {
        self.not_implemented()
    }
    fn Reenumerate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetControllerStatus(
        &self,
        ponlinecontrolleridarray: *const windows_core::GUID,
        lnumberofonlinecontrollers: i32,
        pofflinecontrolleridarray: *const windows_core::GUID,
        lnumberofofflinecontrollers: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateLun(
        &self,
        r#type: VDS_LUN_TYPE,
        ullsizeinbytes: u64,
        pdriveidarray: *const windows_core::GUID,
        lnumberofdrives: i32,
        pwszunmaskinglist: &windows_core::PCWSTR,
        phints: *const VDS_HINTS,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn ReplaceDrive(
        &self,
        drivetobereplaced: &windows_core::GUID,
        replacementdrive: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStatus(&self, status: VDS_SUB_SYSTEM_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryMaxLunCreateSize(
        &self,
        r#type: VDS_LUN_TYPE,
        pdriveidarray: *const windows_core::GUID,
        lnumberofdrives: i32,
        phints: *const VDS_HINTS,
    ) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IVdsSubSystem2_Impl for VdsContractMock_Impl {
    fn GetProperties2(
        &self,
        psubsystemprop2: *mut VDS_SUB_SYSTEM_PROP2,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDrive2(
        &self,
        sbusnumber: i16,
        sslotnumber: i16,
        ulenclosurenumber: u32,
    ) -> windows_core::Result<IVdsDrive> {
        self.not_implemented()
    }
    fn CreateLun2(
        &self,
        r#type: VDS_LUN_TYPE,
        ullsizeinbytes: u64,
        pdriveidarray: *const windows_core::GUID,
        lnumberofdrives: i32,
        pwszunmaskinglist: &windows_core::PCWSTR,
        phints2: *const VDS_HINTS2,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn QueryMaxLunCreateSize2(
        &self,
        r#type: VDS_LUN_TYPE,
        pdriveidarray: *const windows_core::GUID,
        lnumberofdrives: i32,
        phints2: *const VDS_HINTS2,
    ) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IVdsSubSystemImportTarget_Impl for VdsContractMock_Impl {
    fn GetImportTarget(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetImportTarget(&self, pwsziscsiname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsSubSystemInterconnect_Impl for VdsContractMock_Impl {
    fn GetSupportedInterconnects(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IVdsSubSystemIscsi_Impl for VdsContractMock_Impl {
    fn QueryTargets(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn QueryPortals(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn CreateTarget(
        &self,
        pwsziscsiname: &windows_core::PCWSTR,
        pwszfriendlyname: &windows_core::PCWSTR,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn SetIpsecGroupPresharedKey(
        &self,
        pipseckey: *const VDS_ISCSI_IPSEC_KEY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsSubSystemNaming_Impl for VdsContractMock_Impl {
    fn SetFriendlyName(&self, pwszfriendlyname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsSwProvider_Impl for VdsContractMock_Impl {
    fn QueryPacks(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn CreatePack(&self) -> windows_core::Result<IVdsPack> {
        self.not_implemented()
    }
}

impl IVdsVDisk_Impl for VdsContractMock_Impl {
    fn Open(
        &self,
        accessmask: windows::Win32::Storage::Vhd::VIRTUAL_DISK_ACCESS_MASK,
        flags: windows::Win32::Storage::Vhd::OPEN_VIRTUAL_DISK_FLAG,
        readwritedepth: u32,
    ) -> windows_core::Result<IVdsOpenVDisk> {
        self.not_implemented()
    }
    fn GetProperties(
        &self,
        pdiskproperties: *mut VDS_VDISK_PROPERTIES,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHostVolume(&self) -> windows_core::Result<IVdsVolume> {
        self.not_implemented()
    }
    fn GetDeviceName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IVdsVdProvider_Impl for VdsContractMock_Impl {
    fn QueryVDisks(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn CreateVDisk(
        &self,
        virtualdevicetype: *const windows::Win32::Storage::Vhd::VIRTUAL_STORAGE_TYPE,
        ppath: &windows_core::PCWSTR,
        pstringsecuritydescriptor: &windows_core::PCWSTR,
        flags: windows::Win32::Storage::Vhd::CREATE_VIRTUAL_DISK_FLAG,
        providerspecificflags: u32,
        reserved: u32,
        pcreatediskparameters: *const VDS_CREATE_VDISK_PARAMETERS,
        ppasync: windows_core::OutRef<'_, IVdsAsync>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddVDisk(
        &self,
        virtualdevicetype: *const windows::Win32::Storage::Vhd::VIRTUAL_STORAGE_TYPE,
        ppath: &windows_core::PCWSTR,
        ppvdisk: windows_core::OutRef<'_, IVdsVDisk>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDiskFromVDisk(
        &self,
        pvdisk: windows_core::Ref<'_, IVdsVDisk>,
    ) -> windows_core::Result<IVdsDisk> {
        self.not_implemented()
    }
    fn GetVDiskFromDisk(
        &self,
        pdisk: windows_core::Ref<'_, IVdsDisk>,
    ) -> windows_core::Result<IVdsVDisk> {
        self.not_implemented()
    }
}

impl IVdsVolume_Impl for VdsContractMock_Impl {
    fn GetProperties(&self, pvolumeproperties: *mut VDS_VOLUME_PROP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPack(&self) -> windows_core::Result<IVdsPack> {
        self.not_implemented()
    }
    fn QueryPlexes(&self) -> windows_core::Result<IEnumVdsObject> {
        self.not_implemented()
    }
    fn Extend(
        &self,
        pinputdiskarray: *const VDS_INPUT_DISK,
        lnumberofdisks: i32,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn Shrink(&self, ullnumberofbytestoremove: u64) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn AddPlex(&self, volumeid: &windows_core::GUID) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn BreakPlex(&self, plexid: &windows_core::GUID) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn RemovePlex(&self, plexid: &windows_core::GUID) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn Delete(&self, bforce: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFlags(
        &self,
        ulflags: u32,
        brevertonclose: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearFlags(&self, ulflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsVolume2_Impl for VdsContractMock_Impl {
    fn GetProperties2(&self, pvolumeproperties: *mut VDS_VOLUME_PROP2) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsVolumeMF_Impl for VdsContractMock_Impl {
    fn GetFileSystemProperties(
        &self,
        pfilesystemprop: *mut VDS_FILE_SYSTEM_PROP,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Format(
        &self,
        r#type: VDS_FILE_SYSTEM_TYPE,
        pwszlabel: &windows_core::PCWSTR,
        dwunitallocationsize: u32,
        bforce: windows_core::BOOL,
        bquickformat: windows_core::BOOL,
        benablecompression: windows_core::BOOL,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn AddAccessPath(&self, pwszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryAccessPaths(
        &self,
        pwszpatharray: *mut *mut windows_core::PWSTR,
        plnumberofaccesspaths: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryReparsePoints(
        &self,
        ppreparsepointprops: *mut *mut VDS_REPARSE_POINT_PROP,
        plnumberofreparsepointprops: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAccessPath(
        &self,
        pwszpath: &windows_core::PCWSTR,
        bforce: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Mount(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Dismount(
        &self,
        bforce: windows_core::BOOL,
        bpermanent: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFileSystemFlags(&self, ulflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearFileSystemFlags(&self, ulflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsVolumeMF2_Impl for VdsContractMock_Impl {
    fn GetFileSystemTypeName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn QueryFileSystemFormatSupport(
        &self,
        ppfilesystemsupportprops: *mut *mut VDS_FILE_SYSTEM_FORMAT_SUPPORT_PROP,
        plnumberoffilesystems: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FormatEx(
        &self,
        pwszfilesystemtypename: &windows_core::PCWSTR,
        usfilesystemrevision: u16,
        uldesiredunitallocationsize: u32,
        pwszlabel: &windows_core::PCWSTR,
        bforce: windows_core::BOOL,
        bquickformat: windows_core::BOOL,
        benablecompression: windows_core::BOOL,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
}

impl IVdsVolumeMF3_Impl for VdsContractMock_Impl {
    fn QueryVolumeGuidPathnames(
        &self,
        pwszpatharray: *mut *mut windows_core::PWSTR,
        pulnumberofpaths: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FormatEx2(
        &self,
        pwszfilesystemtypename: &windows_core::PCWSTR,
        usfilesystemrevision: u16,
        uldesiredunitallocationsize: u32,
        pwszlabel: &windows_core::PCWSTR,
        options: u32,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
    fn OfflineVolume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsVolumeOnline_Impl for VdsContractMock_Impl {
    fn Online(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVdsVolumePlex_Impl for VdsContractMock_Impl {
    fn GetProperties(
        &self,
        pplexproperties: *mut VDS_VOLUME_PLEX_PROP,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVolume(&self) -> windows_core::Result<IVdsVolume> {
        self.not_implemented()
    }
    fn QueryExtents(
        &self,
        ppextentarray: *mut *mut VDS_DISK_EXTENT,
        plnumberofextents: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Repair(
        &self,
        pinputdiskarray: *const VDS_INPUT_DISK,
        lnumberofdisks: i32,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
}

impl IVdsVolumeShrink_Impl for VdsContractMock_Impl {
    fn QueryMaxReclaimableBytes(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn Shrink(
        &self,
        ulldesirednumberofreclaimablebytes: u64,
        ullminnumberofreclaimablebytes: u64,
    ) -> windows_core::Result<IVdsAsync> {
        self.not_implemented()
    }
}

#[test]
fn vds_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(VdsContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IEnumVdsObject>();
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
            let interface = object.as_interface::<IVdsAdmin>();
            let _ = (interface.vtable().RegisterProvider)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnregisterProvider)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsAdvancedDisk>();
            let _ = (interface.vtable().GetPartitionProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryPartitions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePartition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeletePartition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ChangeAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AssignDriveLetter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteDriveLetter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDriveLetter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FormatPartition)(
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
            let _ = (interface.vtable().Clean)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsAdvancedDisk2>();
            let _ = (interface.vtable().ChangePartitionType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsAdvancedDisk3>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUniqueId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsAdviseSink>();
            let _ = (interface.vtable().OnNotify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsAsync>();
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Wait)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsController>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubSystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPortProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FlushCache)(interface.as_raw());
            let _ = (interface.vtable().InvalidateCache)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ =
                (interface.vtable().QueryAssociatedLuns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsControllerControllerPort>();
            let _ =
                (interface.vtable().QueryControllerPorts)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsControllerPort>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetController)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().QueryAssociatedLuns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().SetStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsCreatePartitionEx>();
            let _ = (interface.vtable().CreatePartitionEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsDisk>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPack)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetIdentificationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryExtents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ConvertStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsDisk2>();
            let _ = (interface.vtable().SetSANMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsDisk3>();
            let _ = (interface.vtable().GetProperties2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryFreeExtents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsDiskOnline>();
            let _ = (interface.vtable().Online)(interface.as_raw());
            let _ = (interface.vtable().Offline)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IVdsDiskPartitionMF>();
            let _ = (interface.vtable().GetPartitionFileSystemProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPartitionFileSystemTypeName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryPartitionFileSystemFormatSupport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FormatPartitionEx)(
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
            let interface = object.as_interface::<IVdsDiskPartitionMF2>();
            let _ = (interface.vtable().FormatPartitionEx2)(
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
            let interface = object.as_interface::<IVdsDrive>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubSystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryExtents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsDrive2>();
            let _ = (interface.vtable().GetProperties2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsHbaPort>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllPathStatuses)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsHwProvider>();
            let _ = (interface.vtable().QuerySubSystems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reenumerate)(interface.as_raw());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IVdsHwProviderPrivate>();
            let _ = (interface.vtable().QueryIfCreatedLun)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsHwProviderPrivateMpio>();
            let _ = (interface.vtable().SetAllPathStatusesFromHbaPort)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsHwProviderStoragePools>();
            let _ = (interface.vtable().QueryStoragePools)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateLunInStoragePool)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryMaxLunCreateSizeInStoragePool)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsHwProviderType>();
            let _ = (interface.vtable().GetProviderType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsHwProviderType2>();
            let _ = (interface.vtable().GetProviderType2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsIscsiInitiatorAdapter>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().QueryInitiatorPortals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoginToTarget)(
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
            let _ = (interface.vtable().LogoutFromTarget)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsIscsiInitiatorPortal>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetInitiatorAdapter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIpsecTunnelAddress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIpsecSecurity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetIpsecSecurity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsIscsiPortal>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubSystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryAssociatedPortalGroups)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIpsecTunnelAddress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIpsecSecurity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetIpsecSecurity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsIscsiPortalGroup>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTarget)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().QueryAssociatedPortals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPortal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemovePortal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsIscsiPortalLocal>();
            let _ = (interface.vtable().SetIpsecSecurityLocal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsIscsiTarget>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubSystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryPortalGroups)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().QueryAssociatedLuns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreatePortalGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSharedSecret)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RememberInitiatorSharedSecret)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetConnectedInitiators)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsLun>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubSystem)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetIdentificationData)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().QueryActiveControllers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Extend)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Shrink)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryPlexes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPlex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemovePlex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Recover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().AssociateControllers)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryHints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplyHints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryMaxLunExtendSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsLun2>();
            let _ = (interface.vtable().QueryHints2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplyHints2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsLunControllerPorts>();
            let _ = (interface.vtable().AssociateControllerPorts)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryActiveControllerPorts)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsLunIscsi>();
            let _ = (interface.vtable().AssociateTargets)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().QueryAssociatedTargets)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsLunMpio>();
            let _ = (interface.vtable().GetPathInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLoadBalancePolicy)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLoadBalancePolicy)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetSupportedLbPolicies)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsLunNaming>();
            let _ = (interface.vtable().SetFriendlyName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsLunNumber>();
            let _ = (interface.vtable().GetLunNumber)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsLunPlex>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLun)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryExtents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryHints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplyHints)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsMaintenance>();
            let _ = (interface.vtable().StartMaintenance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopMaintenance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PulseMaintenance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsOpenVDisk>();
            let _ = (interface.vtable().Attach)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Detach)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DetachAndDelete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Compact)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Merge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Expand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsPack>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryVolumes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryDisks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateVolume)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddDisk)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MigrateDisks)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReplaceDisk)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveMissingDisk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recover)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsPack2>();
            let _ = (interface.vtable().CreateVolume2)(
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
            let interface = object.as_interface::<IVdsProvider>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsProviderPrivate>();
            let _ = (interface.vtable().GetObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnLoad)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnUnload)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsProviderSupport>();
            let _ = (interface.vtable().GetVersionSupport)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsRemovable>();
            let _ = (interface.vtable().QueryMedia)(interface.as_raw());
            let _ = (interface.vtable().Eject)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IVdsService>();
            let _ = (interface.vtable().IsServiceReady)(interface.as_raw());
            let _ = (interface.vtable().WaitForServiceReady)(interface.as_raw());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryProviders)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryMaskedDisks)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().QueryUnallocatedDisks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryDriveLetters)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryFileSystemTypes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reenumerate)(interface.as_raw());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().CleanupObsoleteMountPoints)(interface.as_raw());
            let _ = (interface.vtable().Advise)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reboot)(interface.as_raw());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsServiceHba>();
            let _ = (interface.vtable().QueryHbaPorts)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsServiceInitialization>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsServiceIscsi>();
            let _ = (interface.vtable().GetInitiatorName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().QueryInitiatorAdapters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIpsecGroupPresharedKey)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllIpsecTunnelAddresses)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllIpsecSecurity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetInitiatorSharedSecret)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RememberTargetSharedSecret)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsServiceLoader>();
            let _ = (interface.vtable().LoadService)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsServiceSAN>();
            let _ = (interface.vtable().GetSANPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSANPolicy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsServiceSw>();
            let _ = (interface.vtable().GetDiskObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsServiceUninstallDisk>();
            let _ = (interface.vtable().GetDiskIdFromLunInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UninstallDisks)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsStoragePool>();
            let _ = (interface.vtable().GetProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryDriveExtents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryAllocatedLuns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryAllocatedStoragePools)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsSubSystem>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryControllers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryLuns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryDrives)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDrive)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reenumerate)(interface.as_raw());
            let _ = (interface.vtable().SetControllerStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateLun)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReplaceDrive)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryMaxLunCreateSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsSubSystem2>();
            let _ = (interface.vtable().GetProperties2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDrive2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateLun2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryMaxLunCreateSize2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsSubSystemImportTarget>();
            let _ = (interface.vtable().GetImportTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImportTarget)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsSubSystemInterconnect>();
            let _ = (interface.vtable().GetSupportedInterconnects)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsSubSystemIscsi>();
            let _ = (interface.vtable().QueryTargets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryPortals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTarget)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetIpsecGroupPresharedKey)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsSubSystemNaming>();
            let _ = (interface.vtable().SetFriendlyName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsSwProvider>();
            let _ = (interface.vtable().QueryPacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreatePack)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsVDisk>();
            let _ = (interface.vtable().Open)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHostVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsVdProvider>();
            let _ = (interface.vtable().QueryVDisks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateVDisk)(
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
            let _ = (interface.vtable().AddVDisk)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDiskFromVDisk)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetVDiskFromDisk)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsVolume>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryPlexes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Extend)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Shrink)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddPlex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BreakPlex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemovePlex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ClearFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsVolume2>();
            let _ = (interface.vtable().GetProperties2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsVolumeMF>();
            let _ = (interface.vtable().GetFileSystemProperties)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Format)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddAccessPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryAccessPaths)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryReparsePoints)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteAccessPath)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Mount)(interface.as_raw());
            let _ = (interface.vtable().Dismount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFileSystemFlags)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ClearFileSystemFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVdsVolumeMF2>();
            let _ =
                (interface.vtable().GetFileSystemTypeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryFileSystemFormatSupport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FormatEx)(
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
            let interface = object.as_interface::<IVdsVolumeMF3>();
            let _ = (interface.vtable().QueryVolumeGuidPathnames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FormatEx2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OfflineVolume)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IVdsVolumeOnline>();
            let _ = (interface.vtable().Online)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IVdsVolumePlex>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryExtents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Repair)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IVdsVolumeShrink>();
            let _ = (interface.vtable().QueryMaxReclaimableBytes)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Shrink)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        276,
        "every cataloged Windows.Win32.Storage.VirtualDiskService COM method and required base vtable slot was dispatched"
    );
}
