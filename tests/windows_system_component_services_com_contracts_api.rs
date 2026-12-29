#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::ComponentServices::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    ContextInfo,
    IDispatch,
    ContextInfo2,
    IAppDomainHelper,
    IAssemblyLocator,
    IAsyncErrorNotify,
    ICOMAdminCatalog,
    ICOMAdminCatalog2,
    ICOMLBArguments,
    ICatalogCollection,
    ICatalogObject,
    ICheckSxsConfig,
    IComActivityEvents,
    IComApp2Events,
    IComAppEvents,
    IComCRMEvents,
    IComExceptionEvents,
    IComIdentityEvents,
    IComInstance2Events,
    IComInstanceEvents,
    IComLTxEvents,
    IComMethod2Events,
    IComMethodEvents,
    IComMtaThreadPoolKnobs,
    IComObjectConstruction2Events,
    IComObjectConstructionEvents,
    IComObjectEvents,
    IComObjectPool2Events,
    IComObjectPoolEvents,
    IComObjectPoolEvents2,
    IComQCEvents,
    IComResourceEvents,
    IComSecurityEvents,
    IComStaThreadPoolKnobs,
    IComStaThreadPoolKnobs2,
    IComThreadEvents,
    IComTrackingInfoCollection,
    IComTrackingInfoEvents,
    IComTrackingInfoObject,
    IComTrackingInfoProperties,
    IComTransaction2Events,
    IComTransactionEvents,
    IComUserEvent,
    IContextProperties,
    IContextSecurityPerimeter,
    IContextState,
    ICreateWithLocalTransaction,
    ICreateWithTipTransactionEx,
    ICreateWithTransactionEx,
    ICrmCompensator,
    ICrmCompensatorVariants,
    ICrmFormatLogRecords,
    ICrmLogControl,
    ICrmMonitor,
    ICrmMonitorClerks,
    ICrmMonitorLogRecords,
    IDispenserDriver,
    IDispenserManager,
    IEnumNames,
    IEventServerTrace,
    IGetAppTrackerData,
    IGetContextProperties,
    IGetSecurityCallContext,
    IHolder,
    ILBEvents,
    IMTSActivity,
    IMTSCall,
    IMTSLocator,
    IManagedActivationEvents,
    IManagedObjectInfo,
    IManagedPoolAction,
    IManagedPooledObj,
    IMessageMover,
    IMtsEventInfo,
    IMtsEvents,
    IMtsGrp,
    IObjPool,
    IObjectConstruct,
    IObjectConstructString,
    IObjectContext,
    IObjectContextActivity,
    IObjectContextInfo,
    IObjectContextInfo2,
    IObjectContextTip,
    IObjectControl,
    IPlaybackControl,
    IPoolManager,
    IProcessInitializer,
    ISecurityCallContext,
    ISecurityCallersColl,
    ISecurityIdentityColl,
    ISecurityProperty,
    ISelectCOMLBServer,
    ISendMethodEvents,
    IServiceActivity,
    IServiceCall,
    IServiceComTIIntrinsicsConfig,
    IServiceIISIntrinsicsConfig,
    IServiceInheritanceConfig,
    IServicePartitionConfig,
    IServicePool,
    IServicePoolConfig,
    IServiceSxsConfig,
    IServiceSynchronizationConfig,
    IServiceSysTxnConfig,
    IServiceTransactionConfig,
    IServiceTransactionConfigBase,
    IServiceThreadPoolConfig,
    IServiceTrackerConfig,
    ISharedProperty,
    ISharedPropertyGroup,
    ISharedPropertyGroupManager,
    ISystemAppEventData,
    IThreadPoolKnobs,
    ITransactionContext,
    ITransactionContextEx,
    ITransactionProperty,
    ITransactionProxy,
    ITransactionResourcePool,
    ITransactionStatus,
    ITxProxyHolder,
    ObjectContext,
    ObjectControl,
    SecurityProperty
)]
#[derive(Default)]
struct ComponentServicesContractMock {
    invocations: AtomicUsize,
}

impl ComponentServicesContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(ComponentServicesContractMock_Impl);

impl ContextInfo_Impl for ComponentServicesContractMock_Impl {
    fn IsInTransaction(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetTransaction(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetTransactionId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetActivityId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetContextId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ContextInfo2_Impl for ComponentServicesContractMock_Impl {
    fn GetPartitionId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetApplicationId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetApplicationInstanceId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IAppDomainHelper_Impl for ComponentServicesContractMock_Impl {
    fn Initialize(
        &self,
        punkad: windows_core::Ref<'_, windows_core::IUnknown>,
        __midl__iappdomainhelper0000: isize,
        ppool: *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DoCallback(
        &self,
        punkad: windows_core::Ref<'_, windows_core::IUnknown>,
        __midl__iappdomainhelper0001: isize,
        ppool: *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAssemblyLocator_Impl for ComponentServicesContractMock_Impl {
    fn GetModules(
        &self,
        applicationdir: &windows_core::BSTR,
        applicationname: &windows_core::BSTR,
        assemblyname: &windows_core::BSTR,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IAsyncErrorNotify_Impl for ComponentServicesContractMock_Impl {
    fn OnError(&self, hr: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICOMAdminCatalog_Impl for ComponentServicesContractMock_Impl {
    fn GetCollection(
        &self,
        bstrcollname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Connect(
        &self,
        bstrcatalogservername: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn MajorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MinorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetCollectionByQuery(
        &self,
        bstrcollname: &windows_core::BSTR,
        ppsavarquery: *const *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn ImportComponent(
        &self,
        bstrapplidorname: &windows_core::BSTR,
        bstrclsidorprogid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InstallComponent(
        &self,
        bstrapplidorname: &windows_core::BSTR,
        bstrdll: &windows_core::BSTR,
        bstrtlb: &windows_core::BSTR,
        bstrpsdll: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShutdownApplication(
        &self,
        bstrapplidorname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExportApplication(
        &self,
        bstrapplidorname: &windows_core::BSTR,
        bstrapplicationfile: &windows_core::BSTR,
        loptions: COMAdminApplicationExportOptions,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InstallApplication(
        &self,
        bstrapplicationfile: &windows_core::BSTR,
        bstrdestinationdirectory: &windows_core::BSTR,
        loptions: COMAdminApplicationInstallOptions,
        bstruserid: &windows_core::BSTR,
        bstrpassword: &windows_core::BSTR,
        bstrrsn: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopRouter(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RefreshRouter(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartRouter(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reserved1(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reserved2(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InstallMultipleComponents(
        &self,
        bstrapplidorname: &windows_core::BSTR,
        ppsavarfilenames: *const *const windows::Win32::System::Com::SAFEARRAY,
        ppsavarclsids: *const *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMultipleComponentsInfo(
        &self,
        bstrapplidorname: &windows_core::BSTR,
        ppsavarfilenames: *const *const windows::Win32::System::Com::SAFEARRAY,
        ppsavarclsids: *mut *mut windows::Win32::System::Com::SAFEARRAY,
        ppsavarclassnames: *mut *mut windows::Win32::System::Com::SAFEARRAY,
        ppsavarfileflags: *mut *mut windows::Win32::System::Com::SAFEARRAY,
        ppsavarcomponentflags: *mut *mut windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RefreshComponents(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackupREGDB(&self, bstrbackupfilepath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestoreREGDB(&self, bstrbackupfilepath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryApplicationFile(
        &self,
        bstrapplicationfile: &windows_core::BSTR,
        pbstrapplicationname: *mut windows_core::BSTR,
        pbstrapplicationdescription: *mut windows_core::BSTR,
        pbhasusers: *mut windows::Win32::Foundation::VARIANT_BOOL,
        pbisproxy: *mut windows::Win32::Foundation::VARIANT_BOOL,
        ppsavarfilenames: *mut *mut windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartApplication(&self, bstrapplidorname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ServiceCheck(&self, lservice: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InstallMultipleEventClasses(
        &self,
        bstrapplidorname: &windows_core::BSTR,
        ppsavarfilenames: *const *const windows::Win32::System::Com::SAFEARRAY,
        ppsavarclsids: *const *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InstallEventClass(
        &self,
        bstrapplidorname: &windows_core::BSTR,
        bstrdll: &windows_core::BSTR,
        bstrtlb: &windows_core::BSTR,
        bstrpsdll: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventClassesForIID(
        &self,
        bstriid: &windows_core::BSTR,
        ppsavarclsids: *mut *mut windows::Win32::System::Com::SAFEARRAY,
        ppsavarprogids: *mut *mut windows::Win32::System::Com::SAFEARRAY,
        ppsavardescriptions: *mut *mut windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICOMAdminCatalog2_Impl for ComponentServicesContractMock_Impl {
    fn GetCollectionByQuery2(
        &self,
        bstrcollectionname: &windows_core::BSTR,
        pvarquerystrings: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn GetApplicationInstanceIDFromProcessID(
        &self,
        lprocessid: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ShutdownApplicationInstances(
        &self,
        pvarapplicationinstanceid: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PauseApplicationInstances(
        &self,
        pvarapplicationinstanceid: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResumeApplicationInstances(
        &self,
        pvarapplicationinstanceid: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecycleApplicationInstances(
        &self,
        pvarapplicationinstanceid: *const windows::Win32::System::Variant::VARIANT,
        lreasoncode: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AreApplicationInstancesPaused(
        &self,
        pvarapplicationinstanceid: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn DumpApplicationInstance(
        &self,
        bstrapplicationinstanceid: &windows_core::BSTR,
        bstrdirectory: &windows_core::BSTR,
        lmaximages: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsApplicationInstanceDumpSupported(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CreateServiceForApplication(
        &self,
        bstrapplicationidorname: &windows_core::BSTR,
        bstrservicename: &windows_core::BSTR,
        bstrstarttype: &windows_core::BSTR,
        bstrerrorcontrol: &windows_core::BSTR,
        bstrdependencies: &windows_core::BSTR,
        bstrrunas: &windows_core::BSTR,
        bstrpassword: &windows_core::BSTR,
        bdesktopok: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteServiceForApplication(
        &self,
        bstrapplicationidorname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPartitionID(
        &self,
        bstrapplicationidorname: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPartitionName(
        &self,
        bstrapplicationidorname: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCurrentPartition(
        &self,
        bstrpartitionidorname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentPartitionID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentPartitionName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GlobalPartitionID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn FlushPartitionCache(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyApplications(
        &self,
        bstrsourcepartitionidorname: &windows_core::BSTR,
        pvarapplicationid: *const windows::Win32::System::Variant::VARIANT,
        bstrdestinationpartitionidorname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyComponents(
        &self,
        bstrsourceapplicationidorname: &windows_core::BSTR,
        pvarclsidorprogid: *const windows::Win32::System::Variant::VARIANT,
        bstrdestinationapplicationidorname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveComponents(
        &self,
        bstrsourceapplicationidorname: &windows_core::BSTR,
        pvarclsidorprogid: *const windows::Win32::System::Variant::VARIANT,
        bstrdestinationapplicationidorname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AliasComponent(
        &self,
        bstrsrcapplicationidorname: &windows_core::BSTR,
        bstrclsidorprogid: &windows_core::BSTR,
        bstrdestapplicationidorname: &windows_core::BSTR,
        bstrnewprogid: &windows_core::BSTR,
        bstrnewclsid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSafeToDelete(
        &self,
        bstrdllname: &windows_core::BSTR,
    ) -> windows_core::Result<COMAdminInUse> {
        self.not_implemented()
    }
    fn ImportUnconfiguredComponents(
        &self,
        bstrapplicationidorname: &windows_core::BSTR,
        pvarclsidorprogid: *const windows::Win32::System::Variant::VARIANT,
        pvarcomponenttype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PromoteUnconfiguredComponents(
        &self,
        bstrapplicationidorname: &windows_core::BSTR,
        pvarclsidorprogid: *const windows::Win32::System::Variant::VARIANT,
        pvarcomponenttype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImportComponents(
        &self,
        bstrapplicationidorname: &windows_core::BSTR,
        pvarclsidorprogid: *const windows::Win32::System::Variant::VARIANT,
        pvarcomponenttype: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Is64BitCatalogServer(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ExportPartition(
        &self,
        bstrpartitionidorname: &windows_core::BSTR,
        bstrpartitionfilename: &windows_core::BSTR,
        loptions: COMAdminApplicationExportOptions,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InstallPartition(
        &self,
        bstrfilename: &windows_core::BSTR,
        bstrdestdirectory: &windows_core::BSTR,
        loptions: COMAdminApplicationInstallOptions,
        bstruserid: &windows_core::BSTR,
        bstrpassword: &windows_core::BSTR,
        bstrrsn: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryApplicationFile2(
        &self,
        bstrapplicationfile: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn GetComponentVersionCount(
        &self,
        bstrclsidorprogid: &windows_core::BSTR,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ICOMLBArguments_Impl for ComponentServicesContractMock_Impl {
    fn GetCLSID(&self, pclsid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCLSID(&self, pclsid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMachineName(
        &self,
        cchsvr: u32,
        szservername: windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMachineName(
        &self,
        cchsvr: u32,
        szservername: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICatalogCollection_Impl for ComponentServicesContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        lindex: i32,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Remove(&self, lindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Add(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Populate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveChanges(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetCollection(
        &self,
        bstrcollname: &windows_core::BSTR,
        varobjectkey: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn RemoveEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetUtilInterface(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn DataStoreMajorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DataStoreMinorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PopulateByKey(
        &self,
        psakeys: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PopulateByQuery(
        &self,
        bstrquerystring: &windows_core::BSTR,
        lquerytype: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICatalogObject_Impl for ComponentServicesContractMock_Impl {
    fn get_Value(
        &self,
        bstrpropname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn put_Value(
        &self,
        bstrpropname: &windows_core::BSTR,
        val: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Key(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn IsPropertyReadOnly(
        &self,
        bstrpropname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Valid(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsPropertyWriteOnly(
        &self,
        bstrpropname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ICheckSxsConfig_Impl for ComponentServicesContractMock_Impl {
    fn IsSameSxsConfig(
        &self,
        wszsxsname: &windows_core::PCWSTR,
        wszsxsdirectory: &windows_core::PCWSTR,
        wszsxsappname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComActivityEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnActivityCreate(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnActivityDestroy(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnActivityEnter(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidcurrent: *const windows_core::GUID,
        guidentered: *const windows_core::GUID,
        dwthread: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnActivityTimeout(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidcurrent: *const windows_core::GUID,
        guidentered: *const windows_core::GUID,
        dwthread: u32,
        dwtimeout: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnActivityReenter(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidcurrent: *const windows_core::GUID,
        dwthread: u32,
        dwcalldepth: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnActivityLeave(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidcurrent: *const windows_core::GUID,
        guidleft: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnActivityLeaveSame(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidcurrent: *const windows_core::GUID,
        dwcalldepth: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComApp2Events_Impl for ComponentServicesContractMock_Impl {
    fn OnAppActivation2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidapp: &windows_core::GUID,
        guidprocess: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAppShutdown2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidapp: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAppForceShutdown2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidapp: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAppPaused2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidapp: &windows_core::GUID,
        bpaused: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAppRecycle2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidapp: &windows_core::GUID,
        guidprocess: &windows_core::GUID,
        lreason: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComAppEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnAppActivation(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidapp: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAppShutdown(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidapp: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAppForceShutdown(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidapp: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComCRMEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnCRMRecoveryStart(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidapp: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMRecoveryDone(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidapp: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMCheckpoint(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidapp: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMBegin(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidclerkclsid: &windows_core::GUID,
        guidactivity: &windows_core::GUID,
        guidtx: &windows_core::GUID,
        szprogidcompensator: &windows_core::PCWSTR,
        szdescription: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMPrepare(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidclerkclsid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMCommit(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidclerkclsid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMAbort(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidclerkclsid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMIndoubt(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidclerkclsid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMDone(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidclerkclsid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMRelease(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidclerkclsid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMAnalyze(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidclerkclsid: &windows_core::GUID,
        dwcrmrecordtype: u32,
        dwrecordsize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMWrite(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidclerkclsid: &windows_core::GUID,
        fvariants: windows_core::BOOL,
        dwrecordsize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMForget(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidclerkclsid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMForce(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidclerkclsid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCRMDeliver(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidclerkclsid: &windows_core::GUID,
        fvariants: windows_core::BOOL,
        dwrecordsize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComExceptionEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnExceptionUser(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        code: u32,
        address: u64,
        pszstacktrace: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComIdentityEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnIISRequestInfo(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        objid: u64,
        pszclientip: &windows_core::PCWSTR,
        pszserverip: &windows_core::PCWSTR,
        pszurl: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComInstance2Events_Impl for ComponentServicesContractMock_Impl {
    fn OnObjectCreate2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
        clsid: *const windows_core::GUID,
        tsid: *const windows_core::GUID,
        ctxtid: u64,
        objectid: u64,
        guidpartition: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjectDestroy2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        ctxtid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComInstanceEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnObjectCreate(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
        clsid: *const windows_core::GUID,
        tsid: *const windows_core::GUID,
        ctxtid: u64,
        objectid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjectDestroy(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        ctxtid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComLTxEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnLtxTransactionStart(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidltx: &windows_core::GUID,
        tsid: &windows_core::GUID,
        froot: windows_core::BOOL,
        nisolationlevel: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLtxTransactionPrepare(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidltx: &windows_core::GUID,
        fvote: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLtxTransactionAbort(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidltx: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLtxTransactionCommit(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidltx: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLtxTransactionPromote(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidltx: &windows_core::GUID,
        txnid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComMethod2Events_Impl for ComponentServicesContractMock_Impl {
    fn OnMethodCall2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        oid: u64,
        guidcid: *const windows_core::GUID,
        guidrid: *const windows_core::GUID,
        dwthread: u32,
        imeth: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnMethodReturn2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        oid: u64,
        guidcid: *const windows_core::GUID,
        guidrid: *const windows_core::GUID,
        dwthread: u32,
        imeth: u32,
        hresult: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnMethodException2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        oid: u64,
        guidcid: *const windows_core::GUID,
        guidrid: *const windows_core::GUID,
        dwthread: u32,
        imeth: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComMethodEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnMethodCall(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        oid: u64,
        guidcid: *const windows_core::GUID,
        guidrid: *const windows_core::GUID,
        imeth: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnMethodReturn(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        oid: u64,
        guidcid: *const windows_core::GUID,
        guidrid: *const windows_core::GUID,
        imeth: u32,
        hresult: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnMethodException(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        oid: u64,
        guidcid: *const windows_core::GUID,
        guidrid: *const windows_core::GUID,
        imeth: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComMtaThreadPoolKnobs_Impl for ComponentServicesContractMock_Impl {
    fn MTASetMaxThreadCount(&self, dwmaxthreads: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MTAGetMaxThreadCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn MTASetThrottleValue(&self, dwthrottle: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MTAGetThrottleValue(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IComObjectConstruction2Events_Impl for ComponentServicesContractMock_Impl {
    fn OnObjectConstruct2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidobject: *const windows_core::GUID,
        sconstructstring: &windows_core::PCWSTR,
        oid: u64,
        guidpartition: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComObjectConstructionEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnObjectConstruct(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidobject: *const windows_core::GUID,
        sconstructstring: &windows_core::PCWSTR,
        oid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComObjectEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnObjectActivate(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        ctxtid: u64,
        objectid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjectDeactivate(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        ctxtid: u64,
        objectid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDisableCommit(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        ctxtid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEnableCommit(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        ctxtid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSetComplete(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        ctxtid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSetAbort(&self, pinfo: *const COMSVCSEVENTINFO, ctxtid: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComObjectPool2Events_Impl for ComponentServicesContractMock_Impl {
    fn OnObjPoolPutObject2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidobject: *const windows_core::GUID,
        nreason: i32,
        dwavailable: u32,
        oid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjPoolGetObject2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
        guidobject: *const windows_core::GUID,
        dwavailable: u32,
        oid: u64,
        guidpartition: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjPoolRecycleToTx2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
        guidobject: *const windows_core::GUID,
        guidtx: *const windows_core::GUID,
        objid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjPoolGetFromTx2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
        guidobject: *const windows_core::GUID,
        guidtx: *const windows_core::GUID,
        objid: u64,
        guidpartition: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComObjectPoolEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnObjPoolPutObject(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidobject: *const windows_core::GUID,
        nreason: i32,
        dwavailable: u32,
        oid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjPoolGetObject(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
        guidobject: *const windows_core::GUID,
        dwavailable: u32,
        oid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjPoolRecycleToTx(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
        guidobject: *const windows_core::GUID,
        guidtx: *const windows_core::GUID,
        objid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjPoolGetFromTx(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
        guidobject: *const windows_core::GUID,
        guidtx: *const windows_core::GUID,
        objid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComObjectPoolEvents2_Impl for ComponentServicesContractMock_Impl {
    fn OnObjPoolCreateObject(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidobject: *const windows_core::GUID,
        dwobjscreated: u32,
        oid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjPoolDestroyObject(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidobject: *const windows_core::GUID,
        dwobjscreated: u32,
        oid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjPoolCreateDecision(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        dwthreadswaiting: u32,
        dwavail: u32,
        dwcreated: u32,
        dwmin: u32,
        dwmax: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjPoolTimeout(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidobject: *const windows_core::GUID,
        guidactivity: *const windows_core::GUID,
        dwtimeout: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjPoolCreatePool(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidobject: *const windows_core::GUID,
        dwmin: u32,
        dwmax: u32,
        dwtimeout: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComQCEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnQCRecord(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        objid: u64,
        szqueue: &windows_core::PCWSTR,
        guidmsgid: *const windows_core::GUID,
        guidworkflowid: *const windows_core::GUID,
        msmqhr: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnQCQueueOpen(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        szqueue: &windows_core::PCWSTR,
        queueid: u64,
        hr: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnQCReceive(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        queueid: u64,
        guidmsgid: *const windows_core::GUID,
        guidworkflowid: *const windows_core::GUID,
        hr: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnQCReceiveFail(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        queueid: u64,
        msmqhr: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnQCMoveToReTryQueue(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidmsgid: *const windows_core::GUID,
        guidworkflowid: *const windows_core::GUID,
        retryindex: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnQCMoveToDeadQueue(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidmsgid: *const windows_core::GUID,
        guidworkflowid: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnQCPlayback(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        objid: u64,
        guidmsgid: *const windows_core::GUID,
        guidworkflowid: *const windows_core::GUID,
        hr: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComResourceEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnResourceCreate(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        objectid: u64,
        psztype: &windows_core::PCWSTR,
        resid: u64,
        enlisted: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnResourceAllocate(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        objectid: u64,
        psztype: &windows_core::PCWSTR,
        resid: u64,
        enlisted: windows_core::BOOL,
        numrated: u32,
        rating: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnResourceRecycle(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        objectid: u64,
        psztype: &windows_core::PCWSTR,
        resid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnResourceDestroy(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        objectid: u64,
        hr: windows_core::HRESULT,
        psztype: &windows_core::PCWSTR,
        resid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnResourceTrack(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        objectid: u64,
        psztype: &windows_core::PCWSTR,
        resid: u64,
        enlisted: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComSecurityEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnAuthenticate(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
        objectid: u64,
        guidiid: *const windows_core::GUID,
        imeth: u32,
        cbbyteorig: u32,
        psidoriginaluser: *const u8,
        cbbytecur: u32,
        psidcurrentuser: *const u8,
        bcurrentuserinpersonatinginproc: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAuthenticateFail(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
        objectid: u64,
        guidiid: *const windows_core::GUID,
        imeth: u32,
        cbbyteorig: u32,
        psidoriginaluser: *const u8,
        cbbytecur: u32,
        psidcurrentuser: *const u8,
        bcurrentuserinpersonatinginproc: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComStaThreadPoolKnobs_Impl for ComponentServicesContractMock_Impl {
    fn SetMinThreadCount(&self, minthreads: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMinThreadCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMaxThreadCount(&self, maxthreads: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxThreadCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetActivityPerThread(&self, activitiesperthread: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActivityPerThread(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetActivityRatio(&self, activityratio: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActivityRatio(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetThreadCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetQueueDepth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetQueueDepth(&self, dwqdepth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComStaThreadPoolKnobs2_Impl for ComponentServicesContractMock_Impl {
    fn GetMaxCPULoad(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMaxCPULoad(&self, pdwload: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCPUMetricEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetCPUMetricEnabled(&self, bmetricenabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCreateThreadsAggressively(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetCreateThreadsAggressively(
        &self,
        bmetricenabled: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxCSR(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMaxCSR(&self, dwcsr: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWaitTimeForThreadCleanup(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetWaitTimeForThreadCleanup(
        &self,
        dwthreadcleanupwaittime: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComThreadEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnThreadStart(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        threadid: u64,
        dwthread: u32,
        dwtheadcnt: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadTerminate(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        threadid: u64,
        dwthread: u32,
        dwtheadcnt: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadBindToApartment(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        threadid: u64,
        aptid: u64,
        dwactcnt: u32,
        dwlowcnt: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadUnBind(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        threadid: u64,
        aptid: u64,
        dwactcnt: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadWorkEnque(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        threadid: u64,
        msgworkid: u64,
        queuelen: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadWorkPrivate(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        threadid: u64,
        msgworkid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadWorkPublic(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        threadid: u64,
        msgworkid: u64,
        queuelen: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadWorkRedirect(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        threadid: u64,
        msgworkid: u64,
        queuelen: u32,
        threadnum: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadWorkReject(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        threadid: u64,
        msgworkid: u64,
        queuelen: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadAssignApartment(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidactivity: *const windows_core::GUID,
        aptid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadUnassignApartment(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        aptid: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComTrackingInfoCollection_Impl for ComponentServicesContractMock_Impl {
    fn Type(&self) -> windows_core::Result<TRACKING_COLL_TYPE> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Item(
        &self,
        ulindex: u32,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComTrackingInfoEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnNewTrackingInfo(
        &self,
        ptoplevelcollection: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComTrackingInfoObject_Impl for ComponentServicesContractMock_Impl {
    fn GetValue(
        &self,
        szpropertyname: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IComTrackingInfoProperties_Impl for ComponentServicesContractMock_Impl {
    fn PropCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPropName(&self, ulindex: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IComTransaction2Events_Impl for ComponentServicesContractMock_Impl {
    fn OnTransactionStart2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidtx: *const windows_core::GUID,
        tsid: *const windows_core::GUID,
        froot: windows_core::BOOL,
        nisolationlevel: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTransactionPrepare2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidtx: *const windows_core::GUID,
        fvoteyes: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTransactionAbort2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidtx: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTransactionCommit2(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidtx: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComTransactionEvents_Impl for ComponentServicesContractMock_Impl {
    fn OnTransactionStart(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidtx: *const windows_core::GUID,
        tsid: *const windows_core::GUID,
        froot: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTransactionPrepare(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidtx: *const windows_core::GUID,
        fvoteyes: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTransactionAbort(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidtx: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTransactionCommit(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        guidtx: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComUserEvent_Impl for ComponentServicesContractMock_Impl {
    fn OnUserEvent(
        &self,
        pinfo: *const COMSVCSEVENTINFO,
        pvarevent: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContextProperties_Impl for ComponentServicesContractMock_Impl {
    fn Count(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(
        &self,
        name: &windows_core::BSTR,
        pproperty: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumNames(&self) -> windows_core::Result<IEnumNames> {
        self.not_implemented()
    }
    fn SetProperty(
        &self,
        name: &windows_core::BSTR,
        property: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProperty(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContextSecurityPerimeter_Impl for ComponentServicesContractMock_Impl {
    fn GetPerimeterFlag(&self, pflag: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPerimeterFlag(&self, fflag: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContextState_Impl for ComponentServicesContractMock_Impl {
    fn SetDeactivateOnReturn(
        &self,
        bdeactivate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeactivateOnReturn(
        &self,
        pbdeactivate: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMyTransactionVote(&self, txvote: TransactionVote) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMyTransactionVote(&self, ptxvote: *mut TransactionVote) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICreateWithLocalTransaction_Impl for ComponentServicesContractMock_Impl {
    fn CreateInstanceWithSysTx(
        &self,
        ptransaction: windows_core::Ref<'_, windows_core::IUnknown>,
        rclsid: *const windows_core::GUID,
        riid: *const windows_core::GUID,
        pobject: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICreateWithTipTransactionEx_Impl for ComponentServicesContractMock_Impl {
    fn CreateInstance(
        &self,
        bstrtipurl: &windows_core::BSTR,
        rclsid: *const windows_core::GUID,
        riid: *const windows_core::GUID,
        pobject: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICreateWithTransactionEx_Impl for ComponentServicesContractMock_Impl {
    fn CreateInstance(
        &self,
        ptransaction: windows_core::Ref<
            '_,
            windows::Win32::System::DistributedTransactionCoordinator::ITransaction,
        >,
        rclsid: *const windows_core::GUID,
        riid: *const windows_core::GUID,
        pobject: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICrmCompensator_Impl for ComponentServicesContractMock_Impl {
    fn SetLogControl(
        &self,
        plogcontrol: windows_core::Ref<'_, ICrmLogControl>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginPrepare(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrepareRecord(
        &self,
        crmlogrec: &CrmLogRecordRead,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn EndPrepare(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn BeginCommit(&self, frecovery: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitRecord(
        &self,
        crmlogrec: &CrmLogRecordRead,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn EndCommit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginAbort(&self, frecovery: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbortRecord(
        &self,
        crmlogrec: &CrmLogRecordRead,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn EndAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICrmCompensatorVariants_Impl for ComponentServicesContractMock_Impl {
    fn SetLogControlVariants(
        &self,
        plogcontrol: windows_core::Ref<'_, ICrmLogControl>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginPrepareVariants(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrepareRecordVariants(
        &self,
        plogrecord: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn EndPrepareVariants(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn BeginCommitVariants(
        &self,
        brecovery: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitRecordVariants(
        &self,
        plogrecord: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn EndCommitVariants(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginAbortVariants(
        &self,
        brecovery: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbortRecordVariants(
        &self,
        plogrecord: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn EndAbortVariants(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICrmFormatLogRecords_Impl for ComponentServicesContractMock_Impl {
    fn GetColumnCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetColumnHeaders(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetColumn(
        &self,
        crmlogrec: &CrmLogRecordRead,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetColumnVariants(
        &self,
        logrecord: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ICrmLogControl_Impl for ComponentServicesContractMock_Impl {
    fn TransactionUOW(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RegisterCompensator(
        &self,
        lpcwstrprogidcompensator: &windows_core::PCWSTR,
        lpcwstrdescription: &windows_core::PCWSTR,
        lcrmregflags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteLogRecordVariants(
        &self,
        plogrecord: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ForceLog(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ForgetLogRecord(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ForceTransactionToAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteLogRecord(
        &self,
        rgblob: *const windows::Win32::System::Com::BLOB,
        cblob: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICrmMonitor_Impl for ComponentServicesContractMock_Impl {
    fn GetClerks(&self) -> windows_core::Result<ICrmMonitorClerks> {
        self.not_implemented()
    }
    fn HoldClerk(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ICrmMonitorClerks_Impl for ComponentServicesContractMock_Impl {
    fn Item(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ProgIdCompensator(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Description(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn TransactionUOW(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ActivityId(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ICrmMonitorLogRecords_Impl for ComponentServicesContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TransactionState(&self) -> windows_core::Result<CrmTransactionState> {
        self.not_implemented()
    }
    fn StructuredRecords(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetLogRecord(
        &self,
        dwindex: u32,
        pcrmlogrec: *mut CrmLogRecordRead,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogRecordVariants(
        &self,
        indexnumber: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IDispenserDriver_Impl for ComponentServicesContractMock_Impl {
    fn CreateResource(
        &self,
        restypid: usize,
        presid: *mut usize,
        psecsfreebeforedestroy: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RateResource(
        &self,
        restypid: usize,
        resid: usize,
        frequirestransactionenlistment: windows_core::BOOL,
        prating: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnlistResource(&self, resid: usize, transid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetResource(&self, resid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestroyResource(&self, resid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestroyResourceS(&self, resid: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDispenserManager_Impl for ComponentServicesContractMock_Impl {
    fn RegisterDispenser(
        &self,
        __midl__idispensermanager0000: windows_core::Ref<'_, IDispenserDriver>,
        szdispensername: &windows_core::PCWSTR,
    ) -> windows_core::Result<IHolder> {
        self.not_implemented()
    }
    fn GetContext(
        &self,
        __midl__idispensermanager0002: *mut usize,
        __midl__idispensermanager0003: *mut usize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumNames_Impl for ComponentServicesContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgname: *mut windows_core::BSTR,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumNames> {
        self.not_implemented()
    }
}

impl IEventServerTrace_Impl for ComponentServicesContractMock_Impl {
    fn StartTraceGuid(
        &self,
        bstrguidevent: &windows_core::BSTR,
        bstrguidfilter: &windows_core::BSTR,
        lpidfilter: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopTraceGuid(
        &self,
        bstrguidevent: &windows_core::BSTR,
        bstrguidfilter: &windows_core::BSTR,
        lpidfilter: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumTraceGuid(
        &self,
        plcntguids: *mut i32,
        pbstrguidlist: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGetAppTrackerData_Impl for ComponentServicesContractMock_Impl {
    fn GetApplicationProcesses(
        &self,
        partitionid: *const windows_core::GUID,
        applicationid: *const windows_core::GUID,
        flags: u32,
        numapplicationprocesses: *mut u32,
        applicationprocesses: *mut *mut ApplicationProcessSummary,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetApplicationProcessDetails(
        &self,
        applicationinstanceid: *const windows_core::GUID,
        processid: u32,
        flags: u32,
        summary: *mut ApplicationProcessSummary,
        statistics: *mut ApplicationProcessStatistics,
        recycleinfo: *mut ApplicationProcessRecycleInfo,
        anycomponentshangmonitored: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetApplicationsInProcess(
        &self,
        applicationinstanceid: *const windows_core::GUID,
        processid: u32,
        partitionid: *const windows_core::GUID,
        flags: u32,
        numapplicationsinprocess: *mut u32,
        applications: *mut *mut ApplicationSummary,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetComponentsInProcess(
        &self,
        applicationinstanceid: *const windows_core::GUID,
        processid: u32,
        partitionid: *const windows_core::GUID,
        applicationid: *const windows_core::GUID,
        flags: u32,
        numcomponentsinprocess: *mut u32,
        components: *mut *mut ComponentSummary,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetComponentDetails(
        &self,
        applicationinstanceid: *const windows_core::GUID,
        processid: u32,
        clsid: *const windows_core::GUID,
        flags: u32,
        summary: *mut ComponentSummary,
        statistics: *mut ComponentStatistics,
        hangmonitorinfo: *mut ComponentHangMonitorInfo,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTrackerDataAsCollectionObject(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetSuggestedPollingInterval(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IGetContextProperties_Impl for ComponentServicesContractMock_Impl {
    fn Count(&self, plcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(
        &self,
        name: &windows_core::BSTR,
        pproperty: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumNames(&self) -> windows_core::Result<IEnumNames> {
        self.not_implemented()
    }
}

impl IGetSecurityCallContext_Impl for ComponentServicesContractMock_Impl {
    fn GetSecurityCallContext(&self) -> windows_core::Result<ISecurityCallContext> {
        self.not_implemented()
    }
}

impl IHolder_Impl for ComponentServicesContractMock_Impl {
    fn AllocResource(
        &self,
        __midl__iholder0000: usize,
        __midl__iholder0001: *mut usize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeResource(&self, __midl__iholder0002: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TrackResource(&self, __midl__iholder0003: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TrackResourceS(&self, __midl__iholder0004: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UntrackResource(
        &self,
        __midl__iholder0005: usize,
        __midl__iholder0006: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UntrackResourceS(
        &self,
        __midl__iholder0007: *mut u16,
        __midl__iholder0008: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestDestroyResource(&self, __midl__iholder0009: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ILBEvents_Impl for ComponentServicesContractMock_Impl {
    fn TargetUp(
        &self,
        bstrservername: &windows_core::BSTR,
        bstrclsideng: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TargetDown(
        &self,
        bstrservername: &windows_core::BSTR,
        bstrclsideng: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EngineDefined(
        &self,
        bstrpropname: &windows_core::BSTR,
        varpropvalue: *const windows::Win32::System::Variant::VARIANT,
        bstrclsideng: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMTSActivity_Impl for ComponentServicesContractMock_Impl {
    fn SynchronousCall(&self, pcall: windows_core::Ref<'_, IMTSCall>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AsyncCall(&self, pcall: windows_core::Ref<'_, IMTSCall>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reserved1(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn BindToCurrentThread(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnbindFromThread(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMTSCall_Impl for ComponentServicesContractMock_Impl {
    fn OnCall(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMTSLocator_Impl for ComponentServicesContractMock_Impl {
    fn GetEventDispatcher(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IManagedActivationEvents_Impl for ComponentServicesContractMock_Impl {
    fn CreateManagedStub(
        &self,
        pinfo: windows_core::Ref<'_, IManagedObjectInfo>,
        fdist: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestroyManagedStub(
        &self,
        pinfo: windows_core::Ref<'_, IManagedObjectInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IManagedObjectInfo_Impl for ComponentServicesContractMock_Impl {
    fn GetIUnknown(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetIObjectControl(&self) -> windows_core::Result<IObjectControl> {
        self.not_implemented()
    }
    fn SetInPool(
        &self,
        binpool: windows_core::BOOL,
        ppooledobj: windows_core::Ref<'_, IManagedPooledObj>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWrapperStrength(&self, bstrong: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IManagedPoolAction_Impl for ComponentServicesContractMock_Impl {
    fn LastRelease(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IManagedPooledObj_Impl for ComponentServicesContractMock_Impl {
    fn SetHeld(&self, m_bheld: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMessageMover_Impl for ComponentServicesContractMock_Impl {
    fn SourcePath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSourcePath(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDestPath(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitBatchSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCommitBatchSize(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveMessages(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IMtsEventInfo_Impl for ComponentServicesContractMock_Impl {
    fn Names(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EventID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Value(
        &self,
        skey: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IMtsEvents_Impl for ComponentServicesContractMock_Impl {
    fn PackageName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PackageGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PostEvent(
        &self,
        vevent: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FireEvents(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetProcessID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IMtsGrp_Impl for ComponentServicesContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, lindex: i32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjPool_Impl for ComponentServicesContractMock_Impl {
    fn Reserved1(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved2(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved3(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved4(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PutEndTx(&self, pobj: windows_core::Ref<'_, windows_core::IUnknown>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved5(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved6(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IObjectConstruct_Impl for ComponentServicesContractMock_Impl {
    fn Construct(
        &self,
        pctorobj: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectConstructString_Impl for ComponentServicesContractMock_Impl {
    fn ConstructString(&self, pval: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectContext_Impl for ComponentServicesContractMock_Impl {
    fn CreateInstance(
        &self,
        rclsid: *const windows_core::GUID,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableCommit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableCommit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsInTransaction(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn IsSecurityEnabled(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn IsCallerInRole(
        &self,
        bstrrole: &windows_core::BSTR,
        pfisinrole: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectContextActivity_Impl for ComponentServicesContractMock_Impl {
    fn GetActivityId(&self, pguid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectContextInfo_Impl for ComponentServicesContractMock_Impl {
    fn IsInTransaction(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetTransaction(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetTransactionId(&self, pguid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActivityId(&self, pguid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextId(&self, pguid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectContextInfo2_Impl for ComponentServicesContractMock_Impl {
    fn GetPartitionId(&self, pguid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetApplicationId(&self, pguid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetApplicationInstanceId(&self, pguid: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectContextTip_Impl for ComponentServicesContractMock_Impl {
    fn GetTipUrl(&self, ptipurl: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectControl_Impl for ComponentServicesContractMock_Impl {
    fn Activate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Deactivate(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn CanBePooled(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IPlaybackControl_Impl for ComponentServicesContractMock_Impl {
    fn FinalClientRetry(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FinalServerRetry(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPoolManager_Impl for ComponentServicesContractMock_Impl {
    fn ShutdownPool(&self, clsidorprogid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IProcessInitializer_Impl for ComponentServicesContractMock_Impl {
    fn Startup(
        &self,
        punkprocesscontrol: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISecurityCallContext_Impl for ComponentServicesContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        name: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn IsCallerInRole(
        &self,
        bstrrole: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsSecurityEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsUserInRole(
        &self,
        puser: *const windows::Win32::System::Variant::VARIANT,
        bstrrole: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ISecurityCallersColl_Impl for ComponentServicesContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(&self, lindex: i32) -> windows_core::Result<ISecurityIdentityColl> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISecurityIdentityColl_Impl for ComponentServicesContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        name: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISecurityProperty_Impl for ComponentServicesContractMock_Impl {
    fn GetDirectCreatorSID(
        &self,
        psid: *mut windows::Win32::Security::PSID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOriginalCreatorSID(
        &self,
        psid: *mut windows::Win32::Security::PSID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDirectCallerSID(
        &self,
        psid: *mut windows::Win32::Security::PSID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOriginalCallerSID(
        &self,
        psid: *mut windows::Win32::Security::PSID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseSID(&self, psid: windows::Win32::Security::PSID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISelectCOMLBServer_Impl for ComponentServicesContractMock_Impl {
    fn Init(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLBServer(
        &self,
        punk: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISendMethodEvents_Impl for ComponentServicesContractMock_Impl {
    fn SendMethodCall(
        &self,
        pidentity: *const core::ffi::c_void,
        riid: *const windows_core::GUID,
        dwmeth: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendMethodReturn(
        &self,
        pidentity: *const core::ffi::c_void,
        riid: *const windows_core::GUID,
        dwmeth: u32,
        hrcall: windows_core::HRESULT,
        hrserver: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceActivity_Impl for ComponentServicesContractMock_Impl {
    fn SynchronousCall(
        &self,
        piservicecall: windows_core::Ref<'_, IServiceCall>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AsynchronousCall(
        &self,
        piservicecall: windows_core::Ref<'_, IServiceCall>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BindToCurrentThread(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnbindFromThread(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceCall_Impl for ComponentServicesContractMock_Impl {
    fn OnCall(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceComTIIntrinsicsConfig_Impl for ComponentServicesContractMock_Impl {
    fn ComTIIntrinsicsConfig(
        &self,
        comtiintrinsicsconfig: CSC_COMTIIntrinsicsConfig,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceIISIntrinsicsConfig_Impl for ComponentServicesContractMock_Impl {
    fn IISIntrinsicsConfig(
        &self,
        iisintrinsicsconfig: CSC_IISIntrinsicsConfig,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceInheritanceConfig_Impl for ComponentServicesContractMock_Impl {
    fn ContainingContextTreatment(
        &self,
        inheritanceconfig: CSC_InheritanceConfig,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServicePartitionConfig_Impl for ComponentServicesContractMock_Impl {
    fn PartitionConfig(&self, partitionconfig: CSC_PartitionConfig) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PartitionID(&self, guidpartitionid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServicePool_Impl for ComponentServicesContractMock_Impl {
    fn Initialize(
        &self,
        ppoolconfig: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObject(
        &self,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServicePoolConfig_Impl for ComponentServicesContractMock_Impl {
    fn SetMaxPoolSize(&self, dwmaxpool: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxPoolSize(&self, pdwmaxpool: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMinPoolSize(&self, dwminpool: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MinPoolSize(&self, pdwminpool: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCreationTimeout(&self, dwcreationtimeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreationTimeout(&self, pdwcreationtimeout: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTransactionAffinity(&self, ftxaffinity: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransactionAffinity(
        &self,
        pftxaffinity: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClassFactory(
        &self,
        pfactory: windows_core::Ref<'_, windows::Win32::System::Com::IClassFactory>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClassFactory(&self) -> windows_core::Result<windows::Win32::System::Com::IClassFactory> {
        self.not_implemented()
    }
}

impl IServiceSxsConfig_Impl for ComponentServicesContractMock_Impl {
    fn SxsConfig(&self, scsconfig: CSC_SxsConfig) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SxsName(&self, szsxsname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SxsDirectory(&self, szsxsdirectory: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceSynchronizationConfig_Impl for ComponentServicesContractMock_Impl {
    fn ConfigureSynchronization(
        &self,
        synchconfig: CSC_SynchronizationConfig,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceSysTxnConfig_Impl for ComponentServicesContractMock_Impl {
    fn ConfigureBYOTSysTxn(
        &self,
        ptxproxy: windows_core::Ref<'_, ITransactionProxy>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceTransactionConfig_Impl for ComponentServicesContractMock_Impl {
    fn ConfigureBYOT(
        &self,
        pitxbyot: windows_core::Ref<
            '_,
            windows::Win32::System::DistributedTransactionCoordinator::ITransaction,
        >,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceTransactionConfigBase_Impl for ComponentServicesContractMock_Impl {
    fn ConfigureTransaction(
        &self,
        transactionconfig: CSC_TransactionConfig,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsolationLevel(&self, option: COMAdminTxIsolationLevelOptions) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransactionTimeout(&self, ultimeoutsec: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BringYourOwnTransaction(&self, sztipurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NewTransactionDescription(
        &self,
        sztxdesc: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceThreadPoolConfig_Impl for ComponentServicesContractMock_Impl {
    fn SelectThreadPool(&self, threadpool: CSC_ThreadPool) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBindingInfo(&self, binding: CSC_Binding) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceTrackerConfig_Impl for ComponentServicesContractMock_Impl {
    fn TrackerConfig(
        &self,
        trackerconfig: CSC_TrackerConfig,
        sztrackerappname: &windows_core::PCWSTR,
        sztrackerctxname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISharedProperty_Impl for ComponentServicesContractMock_Impl {
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(&self, val: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISharedPropertyGroup_Impl for ComponentServicesContractMock_Impl {
    fn CreatePropertyByPosition(
        &self,
        index: i32,
        fexists: *mut windows::Win32::Foundation::VARIANT_BOOL,
        ppprop: windows_core::OutRef<'_, ISharedProperty>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_PropertyByPosition(&self, index: i32) -> windows_core::Result<ISharedProperty> {
        self.not_implemented()
    }
    fn CreateProperty(
        &self,
        name: &windows_core::BSTR,
        fexists: *mut windows::Win32::Foundation::VARIANT_BOOL,
        ppprop: windows_core::OutRef<'_, ISharedProperty>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Property(&self, name: &windows_core::BSTR) -> windows_core::Result<ISharedProperty> {
        self.not_implemented()
    }
}

impl ISharedPropertyGroupManager_Impl for ComponentServicesContractMock_Impl {
    fn CreatePropertyGroup(
        &self,
        name: &windows_core::BSTR,
        dwisomode: *mut i32,
        dwrelmode: *mut i32,
        fexists: *mut windows::Win32::Foundation::VARIANT_BOOL,
        ppgroup: windows_core::OutRef<'_, ISharedPropertyGroup>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Group(&self, name: &windows_core::BSTR) -> windows_core::Result<ISharedPropertyGroup> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISystemAppEventData_Impl for ComponentServicesContractMock_Impl {
    fn Startup(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDataChanged(
        &self,
        dwpid: u32,
        dwmask: u32,
        dwnumbersinks: u32,
        bstrdwmethodmask: &windows_core::BSTR,
        dwreason: u32,
        u64tracehandle: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IThreadPoolKnobs_Impl for ComponentServicesContractMock_Impl {
    fn GetMaxThreads(&self, plcmaxthreads: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentThreads(&self, plccurrentthreads: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMaxThreads(&self, lcmaxthreads: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeleteDelay(&self, pmsecdeletedelay: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDeleteDelay(&self, msecdeletedelay: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxQueuedRequests(&self, plcmaxqueuedrequests: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentQueuedRequests(
        &self,
        plccurrentqueuedrequests: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMaxQueuedRequests(&self, lcmaxqueuedrequests: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMinThreads(&self, lcminthreads: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQueueDepth(&self, lcqueuedepth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionContext_Impl for ComponentServicesContractMock_Impl {
    fn CreateInstance(
        &self,
        pszprogid: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Commit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionContextEx_Impl for ComponentServicesContractMock_Impl {
    fn CreateInstance(
        &self,
        rclsid: *const windows_core::GUID,
        riid: *const windows_core::GUID,
        pobject: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionProperty_Impl for ComponentServicesContractMock_Impl {
    fn Reserved1(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved2(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved3(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved4(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved5(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved6(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved7(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved8(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved9(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn GetTransactionResourcePool(&self) -> windows_core::Result<ITransactionResourcePool> {
        self.not_implemented()
    }
    fn Reserved10(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved11(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved12(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved13(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved14(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved15(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved16(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Reserved17(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ITransactionProxy_Impl for ComponentServicesContractMock_Impl {
    fn Commit(&self, guid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Promote(
        &self,
    ) -> windows_core::Result<windows::Win32::System::DistributedTransactionCoordinator::ITransaction>
    {
        self.not_implemented()
    }
    fn CreateVoter(
        &self,
        ptxasync: windows_core::Ref<'_, windows::Win32::System::DistributedTransactionCoordinator::ITransactionVoterNotifyAsync2>,
    ) -> windows_core::Result<
        windows::Win32::System::DistributedTransactionCoordinator::ITransactionVoterBallotAsync2,
    > {
        self.not_implemented()
    }
    fn GetIsolationLevel(
        &self,
        __midl__itransactionproxy0000: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentifier(&self, pbstridentifier: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsReusable(&self, pfisreusable: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionResourcePool_Impl for ComponentServicesContractMock_Impl {
    fn PutResource(
        &self,
        ppool: windows_core::Ref<'_, IObjPool>,
        punk: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResource(
        &self,
        ppool: windows_core::Ref<'_, IObjPool>,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ITransactionStatus_Impl for ComponentServicesContractMock_Impl {
    fn SetTransactionStatus(&self, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransactionStatus(
        &self,
        phrstatus: *mut windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITxProxyHolder_Impl for ComponentServicesContractMock_Impl {
    fn GetIdentifier(&self, pguidltx: *mut windows_core::GUID) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ObjectContext_Impl for ComponentServicesContractMock_Impl {
    fn CreateInstance(
        &self,
        bstrprogid: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableCommit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableCommit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsInTransaction(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsSecurityEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsCallerInRole(
        &self,
        bstrrole: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        name: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Security(&self) -> windows_core::Result<SecurityProperty> {
        self.not_implemented()
    }
    fn ContextInfo(&self) -> windows_core::Result<ContextInfo> {
        self.not_implemented()
    }
}

impl ObjectControl_Impl for ComponentServicesContractMock_Impl {
    fn Activate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Deactivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanBePooled(
        &self,
        pbpoolable: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl SecurityProperty_Impl for ComponentServicesContractMock_Impl {
    fn GetDirectCallerName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDirectCreatorName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetOriginalCallerName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetOriginalCreatorName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

#[test]
fn component_services_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(ComponentServicesContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<ContextInfo>();
            let _ = (interface.vtable().IsInTransaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransactionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActivityId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContextId)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<ContextInfo2>();
            let _ = (interface.vtable().GetPartitionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetApplicationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetApplicationInstanceId)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IAppDomainHelper>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DoCallback)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IAssemblyLocator>();
            let _ = (interface.vtable().GetModules)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IAsyncErrorNotify>();
            let _ = (interface.vtable().OnError)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICOMAdminCatalog>();
            let _ = (interface.vtable().GetCollection)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Connect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MajorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCollectionByQuery)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportComponent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InstallComponent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ShutdownApplication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExportApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InstallApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().StopRouter)(interface.as_raw());
            let _ = (interface.vtable().RefreshRouter)(interface.as_raw());
            let _ = (interface.vtable().StartRouter)(interface.as_raw());
            let _ = (interface.vtable().Reserved1)(interface.as_raw());
            let _ = (interface.vtable().Reserved2)(interface.as_raw());
            let _ = (interface.vtable().InstallMultipleComponents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMultipleComponentsInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RefreshComponents)(interface.as_raw());
            let _ = (interface.vtable().BackupREGDB)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RestoreREGDB)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryApplicationFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().StartApplication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceCheck)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InstallMultipleEventClasses)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InstallEventClass)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEventClassesForIID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICOMAdminCatalog2>();
            let _ = (interface.vtable().GetCollectionByQuery2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetApplicationInstanceIDFromProcessID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ShutdownApplicationInstances)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PauseApplicationInstances)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ResumeApplicationInstances)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RecycleApplicationInstances)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AreApplicationInstancesPaused)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DumpApplicationInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsApplicationInstanceDumpSupported)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateServiceForApplication)(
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
            let _ = (interface.vtable().DeleteServiceForApplication)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPartitionID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPartitionName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetCurrentPartition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentPartitionID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CurrentPartitionName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GlobalPartitionID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FlushPartitionCache)(interface.as_raw());
            let _ = (interface.vtable().CopyApplications)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CopyComponents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveComponents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AliasComponent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsSafeToDelete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportUnconfiguredComponents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PromoteUnconfiguredComponents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportComponents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().Is64BitCatalogServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExportPartition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InstallPartition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryApplicationFile2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetComponentVersionCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICOMLBArguments>();
            let _ = (interface.vtable().GetCLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMachineName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetMachineName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICatalogCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Populate)(interface.as_raw());
            let _ = (interface.vtable().SaveChanges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCollection)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUtilInterface)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DataStoreMajorVersion)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DataStoreMinorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PopulateByKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PopulateByQuery)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICatalogObject>();
            let _ = (interface.vtable().get_Value)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_Value)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Key)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPropertyReadOnly)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Valid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPropertyWriteOnly)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICheckSxsConfig>();
            let _ = (interface.vtable().IsSameSxsConfig)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComActivityEvents>();
            let _ = (interface.vtable().OnActivityCreate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnActivityDestroy)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnActivityEnter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnActivityTimeout)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnActivityReenter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnActivityLeave)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnActivityLeaveSame)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComApp2Events>();
            let _ = (interface.vtable().OnAppActivation2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnAppShutdown2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnAppForceShutdown2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnAppPaused2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnAppRecycle2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComAppEvents>();
            let _ = (interface.vtable().OnAppActivation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnAppShutdown)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnAppForceShutdown)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComCRMEvents>();
            let _ = (interface.vtable().OnCRMRecoveryStart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMRecoveryDone)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMCheckpoint)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMBegin)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMPrepare)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMCommit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMAbort)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMIndoubt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMDone)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMRelease)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMAnalyze)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMWrite)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMForget)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMForce)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCRMDeliver)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComExceptionEvents>();
            let _ = (interface.vtable().OnExceptionUser)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComIdentityEvents>();
            let _ = (interface.vtable().OnIISRequestInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComInstance2Events>();
            let _ = (interface.vtable().OnObjectCreate2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjectDestroy2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComInstanceEvents>();
            let _ = (interface.vtable().OnObjectCreate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjectDestroy)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComLTxEvents>();
            let _ = (interface.vtable().OnLtxTransactionStart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnLtxTransactionPrepare)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnLtxTransactionAbort)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnLtxTransactionCommit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnLtxTransactionPromote)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComMethod2Events>();
            let _ = (interface.vtable().OnMethodCall2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnMethodReturn2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnMethodException2)(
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
            let interface = object.as_interface::<IComMethodEvents>();
            let _ = (interface.vtable().OnMethodCall)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnMethodReturn)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnMethodException)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComMtaThreadPoolKnobs>();
            let _ =
                (interface.vtable().MTASetMaxThreadCount)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MTAGetMaxThreadCount)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MTASetThrottleValue)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MTAGetThrottleValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IComObjectConstruction2Events>();
            let _ = (interface.vtable().OnObjectConstruct2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComObjectConstructionEvents>();
            let _ = (interface.vtable().OnObjectConstruct)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComObjectEvents>();
            let _ = (interface.vtable().OnObjectActivate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjectDeactivate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnDisableCommit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnEnableCommit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSetComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSetAbort)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComObjectPool2Events>();
            let _ = (interface.vtable().OnObjPoolPutObject2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjPoolGetObject2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjPoolRecycleToTx2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjPoolGetFromTx2)(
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
            let interface = object.as_interface::<IComObjectPoolEvents>();
            let _ = (interface.vtable().OnObjPoolPutObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjPoolGetObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjPoolRecycleToTx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjPoolGetFromTx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComObjectPoolEvents2>();
            let _ = (interface.vtable().OnObjPoolCreateObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjPoolDestroyObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjPoolCreateDecision)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjPoolTimeout)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnObjPoolCreatePool)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComQCEvents>();
            let _ = (interface.vtable().OnQCRecord)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnQCQueueOpen)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnQCReceive)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnQCReceiveFail)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnQCMoveToReTryQueue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnQCMoveToDeadQueue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnQCPlayback)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComResourceEvents>();
            let _ = (interface.vtable().OnResourceCreate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnResourceAllocate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnResourceRecycle)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnResourceDestroy)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnResourceTrack)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComSecurityEvents>();
            let _ = (interface.vtable().OnAuthenticate)(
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
            );
            let _ = (interface.vtable().OnAuthenticateFail)(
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
            );
        }
        {
            let interface = object.as_interface::<IComStaThreadPoolKnobs>();
            let _ = (interface.vtable().SetMinThreadCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMinThreadCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxThreadCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxThreadCount)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetActivityPerThread)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetActivityPerThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActivityRatio)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActivityRatio)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQueueDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQueueDepth)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IComStaThreadPoolKnobs2>();
            let _ = (interface.vtable().GetMaxCPULoad)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxCPULoad)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetCPUMetricEnabled)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetCPUMetricEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCreateThreadsAggressively)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCreateThreadsAggressively)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMaxCSR)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxCSR)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWaitTimeForThreadCleanup)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetWaitTimeForThreadCleanup)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComThreadEvents>();
            let _ = (interface.vtable().OnThreadStart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnThreadTerminate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnThreadBindToApartment)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnThreadUnBind)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnThreadWorkEnque)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnThreadWorkPrivate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnThreadWorkPublic)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnThreadWorkRedirect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnThreadWorkReject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnThreadAssignApartment)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnThreadUnassignApartment)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComTrackingInfoCollection>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComTrackingInfoEvents>();
            let _ = (interface.vtable().OnNewTrackingInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IComTrackingInfoObject>();
            let _ = (interface.vtable().GetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComTrackingInfoProperties>();
            let _ = (interface.vtable().PropCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComTransaction2Events>();
            let _ = (interface.vtable().OnTransactionStart2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnTransactionPrepare2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnTransactionAbort2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnTransactionCommit2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComTransactionEvents>();
            let _ = (interface.vtable().OnTransactionStart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnTransactionPrepare)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnTransactionAbort)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnTransactionCommit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComUserEvent>();
            let _ = (interface.vtable().OnUserEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IContextProperties>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumNames)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveProperty)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContextSecurityPerimeter>();
            let _ = (interface.vtable().GetPerimeterFlag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPerimeterFlag)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContextState>();
            let _ =
                (interface.vtable().SetDeactivateOnReturn)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetDeactivateOnReturn)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMyTransactionVote)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetMyTransactionVote)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICreateWithLocalTransaction>();
            let _ = (interface.vtable().CreateInstanceWithSysTx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICreateWithTipTransactionEx>();
            let _ = (interface.vtable().CreateInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICreateWithTransactionEx>();
            let _ = (interface.vtable().CreateInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICrmCompensator>();
            let _ = (interface.vtable().SetLogControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginPrepare)(interface.as_raw());
            let _ = (interface.vtable().PrepareRecord)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndPrepare)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginCommit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitRecord)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndCommit)(interface.as_raw());
            let _ = (interface.vtable().BeginAbort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AbortRecord)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndAbort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICrmCompensatorVariants>();
            let _ =
                (interface.vtable().SetLogControlVariants)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginPrepareVariants)(interface.as_raw());
            let _ = (interface.vtable().PrepareRecordVariants)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndPrepareVariants)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().BeginCommitVariants)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitRecordVariants)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndCommitVariants)(interface.as_raw());
            let _ = (interface.vtable().BeginAbortVariants)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AbortRecordVariants)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndAbortVariants)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICrmFormatLogRecords>();
            let _ = (interface.vtable().GetColumnCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColumnHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColumn)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetColumnVariants)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICrmLogControl>();
            let _ = (interface.vtable().TransactionUOW)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterCompensator)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().WriteLogRecordVariants)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ForceLog)(interface.as_raw());
            let _ = (interface.vtable().ForgetLogRecord)(interface.as_raw());
            let _ = (interface.vtable().ForceTransactionToAbort)(interface.as_raw());
            let _ = (interface.vtable().WriteLogRecord)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICrmMonitor>();
            let _ = (interface.vtable().GetClerks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HoldClerk)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICrmMonitorClerks>();
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProgIdCompensator)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Description)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TransactionUOW)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ActivityId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICrmMonitorLogRecords>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransactionState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StructuredRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogRecord)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLogRecordVariants)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDispenserDriver>();
            let _ = (interface.vtable().CreateResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RateResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnlistResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ResetResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestroyResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestroyResourceS)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispenserManager>();
            let _ = (interface.vtable().RegisterDispenser)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetContext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IEnumNames>();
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
            let interface = object.as_interface::<IEventServerTrace>();
            let _ = (interface.vtable().StartTraceGuid)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().StopTraceGuid)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumTraceGuid)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGetAppTrackerData>();
            let _ = (interface.vtable().GetApplicationProcesses)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetApplicationProcessDetails)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetApplicationsInProcess)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetComponentsInProcess)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetComponentDetails)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTrackerDataAsCollectionObject)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSuggestedPollingInterval)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IGetContextProperties>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumNames)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetSecurityCallContext>();
            let _ =
                (interface.vtable().GetSecurityCallContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHolder>();
            let _ = (interface.vtable().AllocResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FreeResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TrackResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TrackResourceS)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UntrackResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UntrackResourceS)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ =
                (interface.vtable().RequestDestroyResource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILBEvents>();
            let _ = (interface.vtable().TargetUp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TargetDown)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EngineDefined)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMTSActivity>();
            let _ = (interface.vtable().SynchronousCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AsyncCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reserved1)(interface.as_raw());
            let _ = (interface.vtable().BindToCurrentThread)(interface.as_raw());
            let _ = (interface.vtable().UnbindFromThread)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMTSCall>();
            let _ = (interface.vtable().OnCall)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMTSLocator>();
            let _ = (interface.vtable().GetEventDispatcher)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IManagedActivationEvents>();
            let _ = (interface.vtable().CreateManagedStub)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DestroyManagedStub)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IManagedObjectInfo>();
            let _ = (interface.vtable().GetIUnknown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIObjectControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInPool)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetWrapperStrength)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IManagedPoolAction>();
            let _ = (interface.vtable().LastRelease)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IManagedPooledObj>();
            let _ = (interface.vtable().SetHeld)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMessageMover>();
            let _ = (interface.vtable().SourcePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourcePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDestPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitBatchSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCommitBatchSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveMessages)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMtsEventInfo>();
            let _ = (interface.vtable().Names)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Value)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMtsEvents>();
            let _ = (interface.vtable().PackageName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PackageGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FireEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMtsGrp>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Refresh)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IObjPool>();
            let _ = (interface.vtable().Reserved1)(interface.as_raw());
            let _ = (interface.vtable().Reserved2)(interface.as_raw());
            let _ = (interface.vtable().Reserved3)(interface.as_raw());
            let _ = (interface.vtable().Reserved4)(interface.as_raw());
            let _ = (interface.vtable().PutEndTx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reserved5)(interface.as_raw());
            let _ = (interface.vtable().Reserved6)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IObjectConstruct>();
            let _ = (interface.vtable().Construct)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectConstructString>();
            let _ = (interface.vtable().ConstructString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectContext>();
            let _ = (interface.vtable().CreateInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetComplete)(interface.as_raw());
            let _ = (interface.vtable().SetAbort)(interface.as_raw());
            let _ = (interface.vtable().EnableCommit)(interface.as_raw());
            let _ = (interface.vtable().DisableCommit)(interface.as_raw());
            let _ = (interface.vtable().IsInTransaction)(interface.as_raw());
            let _ = (interface.vtable().IsSecurityEnabled)(interface.as_raw());
            let _ = (interface.vtable().IsCallerInRole)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IObjectContextActivity>();
            let _ = (interface.vtable().GetActivityId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectContextInfo>();
            let _ = (interface.vtable().IsInTransaction)(interface.as_raw());
            let _ = (interface.vtable().GetTransaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransactionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActivityId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContextId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectContextInfo2>();
            let _ = (interface.vtable().GetPartitionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetApplicationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetApplicationInstanceId)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IObjectContextTip>();
            let _ = (interface.vtable().GetTipUrl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectControl>();
            let _ = (interface.vtable().Activate)(interface.as_raw());
            let _ = (interface.vtable().Deactivate)(interface.as_raw());
            let _ = (interface.vtable().CanBePooled)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPlaybackControl>();
            let _ = (interface.vtable().FinalClientRetry)(interface.as_raw());
            let _ = (interface.vtable().FinalServerRetry)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPoolManager>();
            let _ = (interface.vtable().ShutdownPool)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProcessInitializer>();
            let _ = (interface.vtable().Startup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISecurityCallContext>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsCallerInRole)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsSecurityEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUserInRole)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISecurityCallersColl>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISecurityIdentityColl>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISecurityProperty>();
            let _ =
                (interface.vtable().GetDirectCreatorSID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetOriginalCreatorSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDirectCallerSID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetOriginalCallerSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseSID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISelectCOMLBServer>();
            let _ = (interface.vtable().Init)(interface.as_raw());
            let _ = (interface.vtable().GetLBServer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISendMethodEvents>();
            let _ = (interface.vtable().SendMethodCall)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SendMethodReturn)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IServiceActivity>();
            let _ = (interface.vtable().SynchronousCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AsynchronousCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BindToCurrentThread)(interface.as_raw());
            let _ = (interface.vtable().UnbindFromThread)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IServiceCall>();
            let _ = (interface.vtable().OnCall)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IServiceComTIIntrinsicsConfig>();
            let _ =
                (interface.vtable().ComTIIntrinsicsConfig)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IServiceIISIntrinsicsConfig>();
            let _ =
                (interface.vtable().IISIntrinsicsConfig)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IServiceInheritanceConfig>();
            let _ = (interface.vtable().ContainingContextTreatment)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IServicePartitionConfig>();
            let _ = (interface.vtable().PartitionConfig)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PartitionID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IServicePool>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IServicePoolConfig>();
            let _ = (interface.vtable().SetMaxPoolSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxPoolSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinPoolSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinPoolSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCreationTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreationTimeout)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetTransactionAffinity)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().TransactionAffinity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClassFactory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClassFactory)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IServiceSxsConfig>();
            let _ = (interface.vtable().SxsConfig)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SxsName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SxsDirectory)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IServiceSynchronizationConfig>();
            let _ = (interface.vtable().ConfigureSynchronization)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IServiceSysTxnConfig>();
            let _ =
                (interface.vtable().ConfigureBYOTSysTxn)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IServiceTransactionConfig>();
            let _ = (interface.vtable().ConfigureBYOT)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IServiceTransactionConfigBase>();
            let _ =
                (interface.vtable().ConfigureTransaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsolationLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransactionTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BringYourOwnTransaction)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().NewTransactionDescription)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IServiceThreadPoolConfig>();
            let _ = (interface.vtable().SelectThreadPool)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBindingInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IServiceTrackerConfig>();
            let _ = (interface.vtable().TrackerConfig)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISharedProperty>();
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISharedPropertyGroup>();
            let _ = (interface.vtable().CreatePropertyByPosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_PropertyByPosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_Property)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISharedPropertyGroupManager>();
            let _ = (interface.vtable().CreatePropertyGroup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_Group)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISystemAppEventData>();
            let _ = (interface.vtable().Startup)(interface.as_raw());
            let _ = (interface.vtable().OnDataChanged)(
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
            let interface = object.as_interface::<IThreadPoolKnobs>();
            let _ = (interface.vtable().GetMaxThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeleteDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDeleteDelay)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetMaxQueuedRequests)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentQueuedRequests)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetMaxQueuedRequests)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQueueDepth)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionContext>();
            let _ = (interface.vtable().CreateInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Commit)(interface.as_raw());
            let _ = (interface.vtable().Abort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITransactionContextEx>();
            let _ = (interface.vtable().CreateInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Commit)(interface.as_raw());
            let _ = (interface.vtable().Abort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITransactionProperty>();
            let _ = (interface.vtable().Reserved1)(interface.as_raw());
            let _ = (interface.vtable().Reserved2)(interface.as_raw());
            let _ = (interface.vtable().Reserved3)(interface.as_raw());
            let _ = (interface.vtable().Reserved4)(interface.as_raw());
            let _ = (interface.vtable().Reserved5)(interface.as_raw());
            let _ = (interface.vtable().Reserved6)(interface.as_raw());
            let _ = (interface.vtable().Reserved7)(interface.as_raw());
            let _ = (interface.vtable().Reserved8)(interface.as_raw());
            let _ = (interface.vtable().Reserved9)(interface.as_raw());
            let _ = (interface.vtable().GetTransactionResourcePool)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Reserved10)(interface.as_raw());
            let _ = (interface.vtable().Reserved11)(interface.as_raw());
            let _ = (interface.vtable().Reserved12)(interface.as_raw());
            let _ = (interface.vtable().Reserved13)(interface.as_raw());
            let _ = (interface.vtable().Reserved14)(interface.as_raw());
            let _ = (interface.vtable().Reserved15)(interface.as_raw());
            let _ = (interface.vtable().Reserved16)(interface.as_raw());
            let _ = (interface.vtable().Reserved17)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITransactionProxy>();
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().Promote)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateVoter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIsolationLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsReusable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionResourcePool>();
            let _ = (interface.vtable().PutResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITransactionStatus>();
            let _ =
                (interface.vtable().SetTransactionStatus)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetTransactionStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITxProxyHolder>();
            let _ = (interface.vtable().GetIdentifier)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ObjectContext>();
            let _ = (interface.vtable().CreateInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetComplete)(interface.as_raw());
            let _ = (interface.vtable().SetAbort)(interface.as_raw());
            let _ = (interface.vtable().EnableCommit)(interface.as_raw());
            let _ = (interface.vtable().DisableCommit)(interface.as_raw());
            let _ = (interface.vtable().IsInTransaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSecurityEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsCallerInRole)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Security)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContextInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ObjectControl>();
            let _ = (interface.vtable().Activate)(interface.as_raw());
            let _ = (interface.vtable().Deactivate)(interface.as_raw());
            let _ = (interface.vtable().CanBePooled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<SecurityProperty>();
            let _ =
                (interface.vtable().GetDirectCallerName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetDirectCreatorName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetOriginalCallerName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetOriginalCreatorName)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        536,
        "every cataloged Windows.Win32.System.ComponentServices COM method and required base vtable slot was dispatched"
    );
}
