#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::ClrHosting::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IActionOnCLREvent,
    IApartmentCallback,
    IAppDomainBinding,
    ICLRAppDomainResourceMonitor,
    ICLRAssemblyIdentityManager,
    ICLRAssemblyReferenceList,
    ICLRControl,
    ICLRDebugManager,
    ICLRDebugging,
    ICLRDebuggingLibraryProvider,
    ICLRDomainManager,
    ICLRErrorReportingManager,
    ICLRGCManager,
    ICLRGCManager2,
    ICLRHostBindingPolicyManager,
    ICLRHostProtectionManager,
    ICLRIoCompletionManager,
    ICLRMemoryNotificationCallback,
    ICLRMetaHost,
    ICLRMetaHostPolicy,
    ICLROnEventManager,
    ICLRPolicyManager,
    ICLRProbingAssemblyEnum,
    ICLRProfiling,
    ICLRReferenceAssemblyEnum,
    ICLRRuntimeHost,
    ICLRRuntimeInfo,
    ICLRStrongName,
    ICLRStrongName2,
    ICLRStrongName3,
    ICLRSyncManager,
    ICLRTask,
    ICLRTask2,
    ICLRTaskManager,
    ICatalogServices,
    ICorConfiguration,
    ICorRuntimeHost,
    ICorThreadpool,
    IDebuggerInfo,
    IDebuggerThreadControl,
    IGCHost,
    IGCHost2,
    IGCHostControl,
    IGCThreadControl,
    IHostAssemblyManager,
    IHostAssemblyStore,
    IHostAutoEvent,
    IHostControl,
    IHostCrst,
    IHostGCManager,
    IHostIoCompletionManager,
    IHostMalloc,
    IHostManualEvent,
    IHostMemoryManager,
    IHostPolicyManager,
    IHostSecurityContext,
    IHostSecurityManager,
    IHostSemaphore,
    IHostSyncManager,
    IHostTask,
    IHostTaskManager,
    IHostThreadpoolManager,
    IManagedObject,
    IObjectHandle,
    ITypeName,
    ITypeNameBuilder,
    ITypeNameFactory
)]
#[derive(Default)]
struct ClrHostingContractMock {
    invocations: AtomicUsize,
}

impl ClrHostingContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IActionOnCLREvent_Impl for ClrHostingContractMock_Impl {
    fn OnEvent(&self, event: EClrEvent, data: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IApartmentCallback_Impl for ClrHostingContractMock_Impl {
    fn DoCallback(&self, pfunc: usize, pdata: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAppDomainBinding_Impl for ClrHostingContractMock_Impl {
    fn OnAppDomain(&self, pappdomain: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRAppDomainResourceMonitor_Impl for ClrHostingContractMock_Impl {
    fn GetCurrentAllocated(&self, dwappdomainid: u32, pbytesallocated: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentSurvived(&self, dwappdomainid: u32, pappdomainbytessurvived: *mut u64, ptotalbytessurvived: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentCpuTime(&self, dwappdomainid: u32, pmilliseconds: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRAssemblyIdentityManager_Impl for ClrHostingContractMock_Impl {
    fn GetCLRAssemblyReferenceList(&self, ppwzassemblyreferences: *const windows_core::PCWSTR, dwnumofreferences: u32) -> windows_core::Result<ICLRAssemblyReferenceList> {
        self.not_implemented()
    }
    fn GetBindingIdentityFromFile(&self, pwzfilepath: &windows_core::PCWSTR, dwflags: u32, pwzbuffer: windows_core::PWSTR, pcchbuffersize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBindingIdentityFromStream(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, dwflags: u32, pwzbuffer: windows_core::PWSTR, pcchbuffersize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReferencedAssembliesFromFile(&self, pwzfilepath: &windows_core::PCWSTR, dwflags: u32, pexcludeassemblieslist: windows_core::Ref<'_, ICLRAssemblyReferenceList>) -> windows_core::Result<ICLRReferenceAssemblyEnum> {
        self.not_implemented()
    }
    fn GetReferencedAssembliesFromStream(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, dwflags: u32, pexcludeassemblieslist: windows_core::Ref<'_, ICLRAssemblyReferenceList>) -> windows_core::Result<ICLRReferenceAssemblyEnum> {
        self.not_implemented()
    }
    fn GetProbingAssembliesFromReference(&self, dwmachinetype: u32, dwflags: u32, pwzreferenceidentity: &windows_core::PCWSTR) -> windows_core::Result<ICLRProbingAssemblyEnum> {
        self.not_implemented()
    }
    fn IsStronglyNamed(&self, pwzassemblyidentity: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ICLRAssemblyReferenceList_Impl for ClrHostingContractMock_Impl {
    fn IsStringAssemblyReferenceInList(&self, pwzassemblyname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsAssemblyReferenceInList(&self, pname: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRControl_Impl for ClrHostingContractMock_Impl {
    fn GetCLRManager(&self, riid: *const windows_core::GUID, ppobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAppDomainManagerType(&self, pwzappdomainmanagerassembly: &windows_core::PCWSTR, pwzappdomainmanagertype: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRDebugManager_Impl for ClrHostingContractMock_Impl {
    fn BeginConnection(&self, dwconnectionid: u32, szconnectionname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetConnectionTasks(&self, id: u32, dwcount: u32, ppclrtask: *const Option<ICLRTask>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndConnection(&self, dwconnectionid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDacl(&self, pacl: *const windows::Win32::Security::ACL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDacl(&self) -> windows_core::Result<*mut windows::Win32::Security::ACL> {
        self.not_implemented()
    }
    fn IsDebuggerAttached(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetSymbolReadingPolicy(&self, policy: ESymbolReadingPolicy) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRDebugging_Impl for ClrHostingContractMock_Impl {
    fn OpenVirtualProcess(&self, modulebaseaddress: u64, pdatatarget: windows_core::Ref<'_, windows_core::IUnknown>, plibraryprovider: windows_core::Ref<'_, ICLRDebuggingLibraryProvider>, pmaxdebuggersupportedversion: *const CLR_DEBUGGING_VERSION, riidprocess: *const windows_core::GUID, ppprocess: windows_core::OutRef<'_, windows_core::IUnknown>, pversion: *mut CLR_DEBUGGING_VERSION, pdwflags: *mut CLR_DEBUGGING_PROCESS_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanUnloadNow(&self, hmodule: windows::Win32::Foundation::HMODULE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRDebuggingLibraryProvider_Impl for ClrHostingContractMock_Impl {
    fn ProvideLibrary(&self, pwszfilename: &windows_core::PCWSTR, dwtimestamp: u32, dwsizeofimage: u32) -> windows_core::Result<windows::Win32::Foundation::HMODULE> {
        self.not_implemented()
    }
}

impl ICLRDomainManager_Impl for ClrHostingContractMock_Impl {
    fn SetAppDomainManagerType(&self, wszappdomainmanagerassembly: &windows_core::PCWSTR, wszappdomainmanagertype: &windows_core::PCWSTR, dwinitializedomainflags: EInitializeNewDomainFlags) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPropertiesForDefaultAppDomain(&self, nproperties: u32, pwszpropertynames: *const windows_core::PCWSTR, pwszpropertyvalues: *const windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRErrorReportingManager_Impl for ClrHostingContractMock_Impl {
    fn GetBucketParametersForCurrentException(&self, pparams: *mut BucketParameters) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginCustomDump(&self, dwflavor: ECustomDumpFlavor, dwnumitems: u32, items: *const CustomDumpItem, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndCustomDump(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRGCManager_Impl for ClrHostingContractMock_Impl {
    fn Collect(&self, generation: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStats(&self, pstats: *mut COR_GC_STATS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGCStartupLimits(&self, segmentsize: u32, maxgen0size: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRGCManager2_Impl for ClrHostingContractMock_Impl {
    fn SetGCStartupLimitsEx(&self, segmentsize: usize, maxgen0size: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRHostBindingPolicyManager_Impl for ClrHostingContractMock_Impl {
    fn ModifyApplicationPolicy(&self, pwzsourceassemblyidentity: &windows_core::PCWSTR, pwztargetassemblyidentity: &windows_core::PCWSTR, pbapplicationpolicy: *const u8, cbapppolicysize: u32, dwpolicymodifyflags: u32, pbnewapplicationpolicy: *mut u8, pcbnewapppolicysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EvaluatePolicy(&self, pwzreferenceidentity: &windows_core::PCWSTR, pbapplicationpolicy: *const u8, cbapppolicysize: u32, pwzpostpolicyreferenceidentity: windows_core::PWSTR, pcchpostpolicyreferenceidentity: *mut u32, pdwpoliciesapplied: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRHostProtectionManager_Impl for ClrHostingContractMock_Impl {
    fn SetProtectedCategories(&self, categories: EApiCategories) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEagerSerializeGrantSets(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRIoCompletionManager_Impl for ClrHostingContractMock_Impl {
    fn OnComplete(&self, dwerrorcode: u32, numberofbytestransferred: u32, pvoverlapped: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRMemoryNotificationCallback_Impl for ClrHostingContractMock_Impl {
    fn OnMemoryNotification(&self, ememoryavailable: EMemoryAvailable) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRMetaHost_Impl for ClrHostingContractMock_Impl {
    fn GetRuntime(&self, pwzversion: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppruntime: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersionFromFile(&self, pwzfilepath: &windows_core::PCWSTR, pwzbuffer: windows_core::PWSTR, pcchbuffer: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateInstalledRuntimes(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumUnknown> {
        self.not_implemented()
    }
    fn EnumerateLoadedRuntimes(&self, hndprocess: windows::Win32::Foundation::HANDLE) -> windows_core::Result<windows::Win32::System::Com::IEnumUnknown> {
        self.not_implemented()
    }
    fn RequestRuntimeLoadedNotification(&self, pcallbackfunction: RuntimeLoadedCallbackFnPtr) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryLegacyV2RuntimeBinding(&self, riid: *const windows_core::GUID, ppunk: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitProcess(&self, iexitcode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRMetaHostPolicy_Impl for ClrHostingContractMock_Impl {
    fn GetRequestedRuntime(&self, dwpolicyflags: METAHOST_POLICY_FLAGS, pwzbinary: &windows_core::PCWSTR, pcfgstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, pwzversion: windows_core::PWSTR, pcchversion: *mut u32, pwzimageversion: windows_core::PWSTR, pcchimageversion: *mut u32, pdwconfigflags: *mut u32, riid: *const windows_core::GUID, ppruntime: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLROnEventManager_Impl for ClrHostingContractMock_Impl {
    fn RegisterActionOnEvent(&self, event: EClrEvent, paction: windows_core::Ref<'_, IActionOnCLREvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterActionOnEvent(&self, event: EClrEvent, paction: windows_core::Ref<'_, IActionOnCLREvent>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRPolicyManager_Impl for ClrHostingContractMock_Impl {
    fn SetDefaultAction(&self, operation: EClrOperation, action: EPolicyAction) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTimeout(&self, operation: EClrOperation, dwmilliseconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetActionOnTimeout(&self, operation: EClrOperation, action: EPolicyAction) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTimeoutAndAction(&self, operation: EClrOperation, dwmilliseconds: u32, action: EPolicyAction) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetActionOnFailure(&self, failure: EClrFailure, action: EPolicyAction) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUnhandledExceptionPolicy(&self, policy: EClrUnhandledException) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRProbingAssemblyEnum_Impl for ClrHostingContractMock_Impl {
    fn Get(&self, dwindex: u32, pwzbuffer: windows_core::PWSTR, pcchbuffersize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRProfiling_Impl for ClrHostingContractMock_Impl {
    fn AttachProfiler(&self, dwprofileeprocessid: u32, dwmillisecondsmax: u32, pclsidprofiler: *const windows_core::GUID, wszprofilerpath: &windows_core::PCWSTR, pvclientdata: *const core::ffi::c_void, cbclientdata: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRReferenceAssemblyEnum_Impl for ClrHostingContractMock_Impl {
    fn Get(&self, dwindex: u32, pwzbuffer: windows_core::PWSTR, pcchbuffersize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRRuntimeHost_Impl for ClrHostingContractMock_Impl {
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHostControl(&self, phostcontrol: windows_core::Ref<'_, IHostControl>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCLRControl(&self) -> windows_core::Result<ICLRControl> {
        self.not_implemented()
    }
    fn UnloadAppDomain(&self, dwappdomainid: u32, fwaituntildone: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteInAppDomain(&self, dwappdomainid: u32, pcallback: FExecuteInAppDomainCallback, cookie: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentAppDomainId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ExecuteApplication(&self, pwzappfullname: &windows_core::PCWSTR, dwmanifestpaths: u32, ppwzmanifestpaths: *const windows_core::PCWSTR, dwactivationdata: u32, ppwzactivationdata: *const windows_core::PCWSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ExecuteInDefaultAppDomain(&self, pwzassemblypath: &windows_core::PCWSTR, pwztypename: &windows_core::PCWSTR, pwzmethodname: &windows_core::PCWSTR, pwzargument: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ICLRRuntimeInfo_Impl for ClrHostingContractMock_Impl {
    fn GetVersionString(&self, pwzbuffer: windows_core::PWSTR, pcchbuffer: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRuntimeDirectory(&self, pwzbuffer: windows_core::PWSTR, pcchbuffer: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsLoaded(&self, hndprocess: windows::Win32::Foundation::HANDLE) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn LoadErrorString(&self, iresourceid: u32, pwzbuffer: windows_core::PWSTR, pcchbuffer: *mut u32, ilocaleid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadLibraryA(&self, pwzdllname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Foundation::HMODULE> {
        self.not_implemented()
    }
    fn GetProcAddress(&self, pszprocname: &windows_core::PCSTR) -> windows_core::Result<*mut core::ffi::c_void> {
        self.not_implemented()
    }
    fn GetInterface(&self, rclsid: *const windows_core::GUID, riid: *const windows_core::GUID, ppunk: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsLoadable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetDefaultStartupFlags(&self, dwstartupflags: u32, pwzhostconfigfile: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultStartupFlags(&self, pdwstartupflags: *mut u32, pwzhostconfigfile: windows_core::PWSTR, pcchhostconfigfile: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BindAsLegacyV2Runtime(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsStarted(&self, pbstarted: *mut windows_core::BOOL, pdwstartupflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRStrongName_Impl for ClrHostingContractMock_Impl {
    fn GetHashFromAssemblyFile(&self, pszfilepath: &windows_core::PCSTR, pihashalg: *mut u32, pbhash: *mut u8, cchhash: u32, pchhash: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHashFromAssemblyFileW(&self, pwzfilepath: &windows_core::PCWSTR, pihashalg: *mut u32, pbhash: *mut u8, cchhash: u32, pchhash: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHashFromBlob(&self, pbblob: *const u8, cchblob: u32, pihashalg: *mut u32, pbhash: *mut u8, cchhash: u32, pchhash: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHashFromFile(&self, pszfilepath: &windows_core::PCSTR, pihashalg: *mut u32, pbhash: *mut u8, cchhash: u32, pchhash: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHashFromFileW(&self, pwzfilepath: &windows_core::PCWSTR, pihashalg: *mut u32, pbhash: *mut u8, cchhash: u32, pchhash: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHashFromHandle(&self, hfile: windows::Win32::Foundation::HANDLE, pihashalg: *mut u32, pbhash: *mut u8, cchhash: u32, pchhash: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameCompareAssemblies(&self, pwzassembly1: &windows_core::PCWSTR, pwzassembly2: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn StrongNameFreeBuffer(&self, pbmemory: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameGetBlob(&self, pwzfilepath: &windows_core::PCWSTR, pbblob: *mut u8, pcbblob: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameGetBlobFromImage(&self, pbbase: *const u8, dwlength: u32, pbblob: *mut u8, pcbblob: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameGetPublicKey(&self, pwzkeycontainer: &windows_core::PCWSTR, pbkeyblob: *const u8, cbkeyblob: u32, ppbpublickeyblob: *mut *mut u8, pcbpublickeyblob: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameHashSize(&self, ulhashalg: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn StrongNameKeyDelete(&self, pwzkeycontainer: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameKeyGen(&self, pwzkeycontainer: &windows_core::PCWSTR, dwflags: u32, ppbkeyblob: *mut *mut u8, pcbkeyblob: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameKeyGenEx(&self, pwzkeycontainer: &windows_core::PCWSTR, dwflags: u32, dwkeysize: u32, ppbkeyblob: *mut *mut u8, pcbkeyblob: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameKeyInstall(&self, pwzkeycontainer: &windows_core::PCWSTR, pbkeyblob: *const u8, cbkeyblob: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameSignatureGeneration(&self, pwzfilepath: &windows_core::PCWSTR, pwzkeycontainer: &windows_core::PCWSTR, pbkeyblob: *const u8, cbkeyblob: u32, ppbsignatureblob: *mut *mut u8, pcbsignatureblob: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameSignatureGenerationEx(&self, wszfilepath: &windows_core::PCWSTR, wszkeycontainer: &windows_core::PCWSTR, pbkeyblob: *const u8, cbkeyblob: u32, ppbsignatureblob: *mut *mut u8, pcbsignatureblob: *mut u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameSignatureSize(&self, pbpublickeyblob: *const u8, cbpublickeyblob: u32, pcbsize: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameSignatureVerification(&self, pwzfilepath: &windows_core::PCWSTR, dwinflags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn StrongNameSignatureVerificationEx(&self, pwzfilepath: &windows_core::PCWSTR, fforceverification: bool) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn StrongNameSignatureVerificationFromImage(&self, pbbase: *const u8, dwlength: u32, dwinflags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn StrongNameTokenFromAssembly(&self, pwzfilepath: &windows_core::PCWSTR, ppbstrongnametoken: *mut *mut u8, pcbstrongnametoken: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameTokenFromAssemblyEx(&self, pwzfilepath: &windows_core::PCWSTR, ppbstrongnametoken: *mut *mut u8, pcbstrongnametoken: *mut u32, ppbpublickeyblob: *mut *mut u8, pcbpublickeyblob: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameTokenFromPublicKey(&self, pbpublickeyblob: *const u8, cbpublickeyblob: u32, ppbstrongnametoken: *mut *mut u8, pcbstrongnametoken: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRStrongName2_Impl for ClrHostingContractMock_Impl {
    fn StrongNameGetPublicKeyEx(&self, pwzkeycontainer: &windows_core::PCWSTR, pbkeyblob: *const u8, cbkeyblob: u32, ppbpublickeyblob: *mut *mut u8, pcbpublickeyblob: *mut u32, uhashalgid: u32, ureserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameSignatureVerificationEx2(&self, wszfilepath: &windows_core::PCWSTR, fforceverification: bool, pbecmapublickey: *const u8, cbecmapublickey: u32) -> windows_core::Result<u8> {
        self.not_implemented()
    }
}

impl ICLRStrongName3_Impl for ClrHostingContractMock_Impl {
    fn StrongNameDigestGenerate(&self, wszfilepath: &windows_core::PCWSTR, ppbdigestblob: *mut *mut u8, pcbdigestblob: *mut u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameDigestSign(&self, wszkeycontainer: &windows_core::PCWSTR, pbkeyblob: *const u8, cbkeyblob: u32, pbdigestblob: *const u8, cbdigestblob: u32, hashalgid: u32, ppbsignatureblob: *mut *mut u8, pcbsignatureblob: *mut u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StrongNameDigestEmbed(&self, wszfilepath: &windows_core::PCWSTR, pbsignatureblob: *const u8, cbsignatureblob: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRSyncManager_Impl for ClrHostingContractMock_Impl {
    fn GetMonitorOwner(&self, cookie: usize) -> windows_core::Result<IHostTask> {
        self.not_implemented()
    }
    fn CreateRWLockOwnerIterator(&self, cookie: usize) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn GetRWLockOwnerNext(&self, iterator: usize) -> windows_core::Result<IHostTask> {
        self.not_implemented()
    }
    fn DeleteRWLockOwnerIterator(&self, iterator: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRTask_Impl for ClrHostingContractMock_Impl {
    fn SwitchIn(&self, threadhandle: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SwitchOut(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMemStats(&self) -> windows_core::Result<COR_GC_THREAD_STATS> {
        self.not_implemented()
    }
    fn Reset(&self, ffull: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitTask(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RudeAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NeedsPriorityScheduling(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn YieldTask(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocksHeld(&self) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn SetTaskIdentifier(&self, asked: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRTask2_Impl for ClrHostingContractMock_Impl {
    fn BeginPreventAsyncAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndPreventAsyncAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICLRTaskManager_Impl for ClrHostingContractMock_Impl {
    fn CreateTask(&self) -> windows_core::Result<ICLRTask> {
        self.not_implemented()
    }
    fn GetCurrentTask(&self) -> windows_core::Result<ICLRTask> {
        self.not_implemented()
    }
    fn SetUILocale(&self, lcid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLocale(&self, lcid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentTaskType(&self) -> windows_core::Result<ETaskType> {
        self.not_implemented()
    }
}

impl ICatalogServices_Impl for ClrHostingContractMock_Impl {
    fn Autodone(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotAutodone(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorConfiguration_Impl for ClrHostingContractMock_Impl {
    fn SetGCThreadControl(&self, pgcthreadcontrol: windows_core::Ref<'_, IGCThreadControl>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGCHostControl(&self, pgchostcontrol: windows_core::Ref<'_, IGCHostControl>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDebuggerThreadControl(&self, pdebuggerthreadcontrol: windows_core::Ref<'_, IDebuggerThreadControl>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDebuggerSpecialThread(&self, dwspecialthreadid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorRuntimeHost_Impl for ClrHostingContractMock_Impl {
    fn CreateLogicalThreadState(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteLogicalThreadState(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SwitchInLogicalThreadState(&self, pfibercookie: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SwitchOutLogicalThreadState(&self) -> windows_core::Result<*mut u32> {
        self.not_implemented()
    }
    fn LocksHeldByLogicalThread(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn MapFile(&self, hfile: windows::Win32::Foundation::HANDLE) -> windows_core::Result<windows::Win32::Foundation::HMODULE> {
        self.not_implemented()
    }
    fn GetConfiguration(&self) -> windows_core::Result<ICorConfiguration> {
        self.not_implemented()
    }
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDomain(&self, pwzfriendlyname: &windows_core::PCWSTR, pidentityarray: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetDefaultDomain(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn EnumDomains(&self, henum: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NextDomain(&self, henum: *const core::ffi::c_void) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn CloseEnum(&self, henum: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDomainEx(&self, pwzfriendlyname: &windows_core::PCWSTR, psetup: windows_core::Ref<'_, windows_core::IUnknown>, pevidence: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn CreateDomainSetup(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn CreateEvidence(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn UnloadDomain(&self, pappdomain: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentDomain(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ICorThreadpool_Impl for ClrHostingContractMock_Impl {
    fn CorRegisterWaitForSingleObject(&self, phnewwaitobject: *const windows::Win32::Foundation::HANDLE, hwaitobject: windows::Win32::Foundation::HANDLE, callback: windows::Win32::System::Threading::WAITORTIMERCALLBACK, context: *const core::ffi::c_void, timeout: u32, executeonlyonce: windows_core::BOOL) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CorUnregisterWait(&self, hwaitobject: windows::Win32::Foundation::HANDLE, completionevent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CorQueueUserWorkItem(&self, function: windows::Win32::System::Threading::LPTHREAD_START_ROUTINE, context: *const core::ffi::c_void, executeonlyonce: windows_core::BOOL) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CorCreateTimer(&self, phnewtimer: *const windows::Win32::Foundation::HANDLE, callback: windows::Win32::System::Threading::WAITORTIMERCALLBACK, parameter: *const core::ffi::c_void, duetime: u32, period: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CorChangeTimer(&self, timer: windows::Win32::Foundation::HANDLE, duetime: u32, period: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CorDeleteTimer(&self, timer: windows::Win32::Foundation::HANDLE, completionevent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CorBindIoCompletionCallback(&self, filehandle: windows::Win32::Foundation::HANDLE, callback: windows::Win32::System::IO::LPOVERLAPPED_COMPLETION_ROUTINE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CorCallOrQueueUserWorkItem(&self, function: windows::Win32::System::Threading::LPTHREAD_START_ROUTINE, context: *const core::ffi::c_void) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CorSetMaxThreads(&self, maxworkerthreads: u32, maxiocompletionthreads: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CorGetMaxThreads(&self, maxworkerthreads: *mut u32, maxiocompletionthreads: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CorGetAvailableThreads(&self, availableworkerthreads: *mut u32, availableiocompletionthreads: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebuggerInfo_Impl for ClrHostingContractMock_Impl {
    fn IsDebuggerAttached(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IDebuggerThreadControl_Impl for ClrHostingContractMock_Impl {
    fn ThreadIsBlockingForDebugger(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseAllRuntimeThreads(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartBlockingForDebugger(&self, dwunused: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGCHost_Impl for ClrHostingContractMock_Impl {
    fn SetGCStartupLimits(&self, segmentsize: u32, maxgen0size: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Collect(&self, generation: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStats(&self, pstats: *mut COR_GC_STATS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadStats(&self, pfibercookie: *const u32, pstats: *mut COR_GC_THREAD_STATS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVirtualMemLimit(&self, sztmaxvirtualmemmb: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGCHost2_Impl for ClrHostingContractMock_Impl {
    fn SetGCStartupLimitsEx(&self, segmentsize: usize, maxgen0size: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGCHostControl_Impl for ClrHostingContractMock_Impl {
    fn RequestVirtualMemLimit(&self, sztmaxvirtualmemmb: usize, psztnewmaxvirtualmemmb: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGCThreadControl_Impl for ClrHostingContractMock_Impl {
    fn ThreadIsBlockingForSuspension(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SuspensionStarting(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SuspensionEnding(&self, generation: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostAssemblyManager_Impl for ClrHostingContractMock_Impl {
    fn GetNonHostStoreAssemblies(&self) -> windows_core::Result<ICLRAssemblyReferenceList> {
        self.not_implemented()
    }
    fn GetAssemblyStore(&self) -> windows_core::Result<IHostAssemblyStore> {
        self.not_implemented()
    }
}

impl IHostAssemblyStore_Impl for ClrHostingContractMock_Impl {
    fn ProvideAssembly(&self, pbindinfo: *const AssemblyBindInfo, passemblyid: *mut u64, pcontext: *mut u64, ppstmassemblyimage: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>, ppstmpdb: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProvideModule(&self, pbindinfo: *const ModuleBindInfo, pdwmoduleid: *mut u32, ppstmmoduleimage: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>, ppstmpdb: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostAutoEvent_Impl for ClrHostingContractMock_Impl {
    fn Wait(&self, dwmilliseconds: u32, option: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Set(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostControl_Impl for ClrHostingContractMock_Impl {
    fn GetHostManager(&self, riid: *const windows_core::GUID, ppobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAppDomainManager(&self, dwappdomainid: u32, punkappdomainmanager: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostCrst_Impl for ClrHostingContractMock_Impl {
    fn Enter(&self, option: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Leave(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TryEnter(&self, option: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetSpinCount(&self, dwspincount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostGCManager_Impl for ClrHostingContractMock_Impl {
    fn ThreadIsBlockingForSuspension(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SuspensionStarting(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SuspensionEnding(&self, generation: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostIoCompletionManager_Impl for ClrHostingContractMock_Impl {
    fn CreateIoCompletionPort(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
    fn CloseIoCompletionPort(&self, hport: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMaxThreads(&self, dwmaxiocompletionthreads: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxThreads(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAvailableThreads(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetHostOverlappedSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCLRIoCompletionManager(&self, pmanager: windows_core::Ref<'_, ICLRIoCompletionManager>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeHostOverlapped(&self, pvoverlapped: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Bind(&self, hport: windows::Win32::Foundation::HANDLE, hhandle: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMinThreads(&self, dwminiocompletionthreads: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMinThreads(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IHostMalloc_Impl for ClrHostingContractMock_Impl {
    fn Alloc(&self, cbsize: usize, ecriticallevel: EMemoryCriticalLevel, ppmem: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DebugAlloc(&self, cbsize: usize, ecriticallevel: EMemoryCriticalLevel, pszfilename: *const u8, ilineno: i32, ppmem: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Free(&self, pmem: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostManualEvent_Impl for ClrHostingContractMock_Impl {
    fn Wait(&self, dwmilliseconds: u32, option: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Set(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostMemoryManager_Impl for ClrHostingContractMock_Impl {
    fn CreateMalloc(&self, dwmalloctype: u32) -> windows_core::Result<IHostMalloc> {
        self.not_implemented()
    }
    fn VirtualAlloc(&self, paddress: *const core::ffi::c_void, dwsize: usize, flallocationtype: u32, flprotect: u32, ecriticallevel: EMemoryCriticalLevel, ppmem: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VirtualFree(&self, lpaddress: *const core::ffi::c_void, dwsize: usize, dwfreetype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VirtualQuery(&self, lpaddress: *const core::ffi::c_void, lpbuffer: *mut core::ffi::c_void, dwlength: usize, presult: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VirtualProtect(&self, lpaddress: *const core::ffi::c_void, dwsize: usize, flnewprotect: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMemoryLoad(&self, pmemoryload: *mut u32, pavailablebytes: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterMemoryNotificationCallback(&self, pcallback: windows_core::Ref<'_, ICLRMemoryNotificationCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NeedsVirtualAddressSpace(&self, startaddress: *const core::ffi::c_void, size: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AcquiredVirtualAddressSpace(&self, startaddress: *const core::ffi::c_void, size: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleasedVirtualAddressSpace(&self, startaddress: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostPolicyManager_Impl for ClrHostingContractMock_Impl {
    fn OnDefaultAction(&self, operation: EClrOperation, action: EPolicyAction) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTimeout(&self, operation: EClrOperation, action: EPolicyAction) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnFailure(&self, failure: EClrFailure, action: EPolicyAction) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostSecurityContext_Impl for ClrHostingContractMock_Impl {
    fn Capture(&self) -> windows_core::Result<IHostSecurityContext> {
        self.not_implemented()
    }
}

impl IHostSecurityManager_Impl for ClrHostingContractMock_Impl {
    fn ImpersonateLoggedOnUser(&self, htoken: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RevertToSelf(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenThreadToken(&self, dwdesiredaccess: u32, bopenasself: windows_core::BOOL) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
    fn SetThreadToken(&self, htoken: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSecurityContext(&self, econtexttype: EContextType) -> windows_core::Result<IHostSecurityContext> {
        self.not_implemented()
    }
    fn SetSecurityContext(&self, econtexttype: EContextType, psecuritycontext: windows_core::Ref<'_, IHostSecurityContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostSemaphore_Impl for ClrHostingContractMock_Impl {
    fn Wait(&self, dwmilliseconds: u32, option: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseSemaphore(&self, lreleasecount: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IHostSyncManager_Impl for ClrHostingContractMock_Impl {
    fn SetCLRSyncManager(&self, pmanager: windows_core::Ref<'_, ICLRSyncManager>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateCrst(&self) -> windows_core::Result<IHostCrst> {
        self.not_implemented()
    }
    fn CreateCrstWithSpinCount(&self, dwspincount: u32) -> windows_core::Result<IHostCrst> {
        self.not_implemented()
    }
    fn CreateAutoEvent(&self) -> windows_core::Result<IHostAutoEvent> {
        self.not_implemented()
    }
    fn CreateManualEvent(&self, binitialstate: windows_core::BOOL) -> windows_core::Result<IHostManualEvent> {
        self.not_implemented()
    }
    fn CreateMonitorEvent(&self, cookie: usize) -> windows_core::Result<IHostAutoEvent> {
        self.not_implemented()
    }
    fn CreateRWLockWriterEvent(&self, cookie: usize) -> windows_core::Result<IHostAutoEvent> {
        self.not_implemented()
    }
    fn CreateRWLockReaderEvent(&self, binitialstate: windows_core::BOOL, cookie: usize) -> windows_core::Result<IHostManualEvent> {
        self.not_implemented()
    }
    fn CreateSemaphoreA(&self, dwinitial: u32, dwmax: u32) -> windows_core::Result<IHostSemaphore> {
        self.not_implemented()
    }
}

impl IHostTask_Impl for ClrHostingContractMock_Impl {
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Alert(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Join(&self, dwmilliseconds: u32, option: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPriority(&self, newpriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPriority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCLRTask(&self, pclrtask: windows_core::Ref<'_, ICLRTask>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostTaskManager_Impl for ClrHostingContractMock_Impl {
    fn GetCurrentTask(&self) -> windows_core::Result<IHostTask> {
        self.not_implemented()
    }
    fn CreateTask(&self, dwstacksize: u32, pstartaddress: windows::Win32::System::Threading::LPTHREAD_START_ROUTINE, pparameter: *const core::ffi::c_void) -> windows_core::Result<IHostTask> {
        self.not_implemented()
    }
    fn Sleep(&self, dwmilliseconds: u32, option: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SwitchToTask(&self, option: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUILocale(&self, lcid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLocale(&self, lcid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CallNeedsHostHook(&self, target: usize) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn LeaveRuntime(&self, target: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnterRuntime(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReverseLeaveRuntime(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReverseEnterRuntime(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginDelayAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndDelayAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginThreadAffinity(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndThreadAffinity(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStackGuarantee(&self, guarantee: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStackGuarantee(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCLRTaskManager(&self, ppmanager: windows_core::Ref<'_, ICLRTaskManager>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHostThreadpoolManager_Impl for ClrHostingContractMock_Impl {
    fn QueueUserWorkItem(&self, function: windows::Win32::System::Threading::LPTHREAD_START_ROUTINE, context: *const core::ffi::c_void, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMaxThreads(&self, dwmaxworkerthreads: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxThreads(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAvailableThreads(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMinThreads(&self, dwminiocompletionthreads: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMinThreads(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IManagedObject_Impl for ClrHostingContractMock_Impl {
    fn GetSerializedBuffer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetObjectIdentity(&self, pbstrguid: *mut windows_core::BSTR, appdomainid: *mut i32, pccw: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectHandle_Impl for ClrHostingContractMock_Impl {
    fn Unwrap(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITypeName_Impl for ClrHostingContractMock_Impl {
    fn GetNameCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNames(&self, count: u32, rgbsznames: *mut windows_core::BSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTypeArgumentCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTypeArguments(&self, count: u32, rgparguments: windows_core::OutRef<'_, ITypeName>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetModifierLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetModifiers(&self, count: u32, rgmodifiers: *mut u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAssemblyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITypeNameBuilder_Impl for ClrHostingContractMock_Impl {
    fn OpenGenericArguments(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseGenericArguments(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenGenericArgument(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseGenericArgument(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddName(&self, szname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPointer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddByRef(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSzArray(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddArray(&self, rank: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAssemblySpec(&self, szassemblyspec: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ToString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITypeNameFactory_Impl for ClrHostingContractMock_Impl {
    fn ParseTypeName(&self, szname: &windows_core::PCWSTR, perror: *mut u32) -> windows_core::Result<ITypeName> {
        self.not_implemented()
    }
    fn GetTypeNameBuilder(&self) -> windows_core::Result<ITypeNameBuilder> {
        self.not_implemented()
    }
}

#[test]
fn clrhosting_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(ClrHostingContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IActionOnCLREvent>();
            let _ = (interface.vtable().OnEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IApartmentCallback>();
            let _ = (interface.vtable().DoCallback)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAppDomainBinding>();
            let _ = (interface.vtable().OnAppDomain)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRAppDomainResourceMonitor>();
            let _ = (interface.vtable().GetCurrentAllocated)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentSurvived)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentCpuTime)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRAssemblyIdentityManager>();
            let _ = (interface.vtable().GetCLRAssemblyReferenceList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBindingIdentityFromFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBindingIdentityFromStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReferencedAssembliesFromFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReferencedAssembliesFromStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProbingAssembliesFromReference)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsStronglyNamed)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRAssemblyReferenceList>();
            let _ = (interface.vtable().IsStringAssemblyReferenceInList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsAssemblyReferenceInList)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRControl>();
            let _ = (interface.vtable().GetCLRManager)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAppDomainManagerType)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRDebugManager>();
            let _ = (interface.vtable().BeginConnection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetConnectionTasks)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndConnection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDacl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDacl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDebuggerAttached)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSymbolReadingPolicy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRDebugging>();
            let _ = (interface.vtable().OpenVirtualProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CanUnloadNow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRDebuggingLibraryProvider>();
            let _ = (interface.vtable().ProvideLibrary)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRDomainManager>();
            let _ = (interface.vtable().SetAppDomainManagerType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPropertiesForDefaultAppDomain)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRErrorReportingManager>();
            let _ = (interface.vtable().GetBucketParametersForCurrentException)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginCustomDump)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndCustomDump)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICLRGCManager>();
            let _ = (interface.vtable().Collect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGCStartupLimits)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRGCManager2>();
            let _ = (interface.vtable().SetGCStartupLimitsEx)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRHostBindingPolicyManager>();
            let _ = (interface.vtable().ModifyApplicationPolicy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EvaluatePolicy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRHostProtectionManager>();
            let _ = (interface.vtable().SetProtectedCategories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEagerSerializeGrantSets)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICLRIoCompletionManager>();
            let _ = (interface.vtable().OnComplete)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRMemoryNotificationCallback>();
            let _ = (interface.vtable().OnMemoryNotification)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRMetaHost>();
            let _ = (interface.vtable().GetRuntime)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionFromFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateInstalledRuntimes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateLoadedRuntimes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestRuntimeLoadedNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryLegacyV2RuntimeBinding)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ExitProcess)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRMetaHostPolicy>();
            let _ = (interface.vtable().GetRequestedRuntime)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLROnEventManager>();
            let _ = (interface.vtable().RegisterActionOnEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterActionOnEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRPolicyManager>();
            let _ = (interface.vtable().SetDefaultAction)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTimeout)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetActionOnTimeout)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTimeoutAndAction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetActionOnFailure)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUnhandledExceptionPolicy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRProbingAssemblyEnum>();
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRProfiling>();
            let _ = (interface.vtable().AttachProfiler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRReferenceAssemblyEnum>();
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRRuntimeHost>();
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().SetHostControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCLRControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnloadAppDomain)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteInAppDomain)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentAppDomainId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExecuteApplication)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteInDefaultAppDomain)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRRuntimeInfo>();
            let _ = (interface.vtable().GetVersionString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRuntimeDirectory)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsLoaded)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadErrorString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadLibraryA)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcAddress)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInterface)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsLoadable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultStartupFlags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultStartupFlags)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BindAsLegacyV2Runtime)(interface.as_raw());
            let _ = (interface.vtable().IsStarted)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRStrongName>();
            let _ = (interface.vtable().GetHashFromAssemblyFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHashFromAssemblyFileW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHashFromBlob)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHashFromFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHashFromFileW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHashFromHandle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameCompareAssemblies)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameFreeBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StrongNameGetBlob)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameGetBlobFromImage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameGetPublicKey)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameHashSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameKeyDelete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StrongNameKeyGen)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameKeyGenEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameKeyInstall)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameSignatureGeneration)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameSignatureGenerationEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameSignatureSize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameSignatureVerification)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameSignatureVerificationEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameSignatureVerificationFromImage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameTokenFromAssembly)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameTokenFromAssemblyEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameTokenFromPublicKey)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRStrongName2>();
            let _ = (interface.vtable().StrongNameGetPublicKeyEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameSignatureVerificationEx2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRStrongName3>();
            let _ = (interface.vtable().StrongNameDigestGenerate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameDigestSign)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StrongNameDigestEmbed)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRSyncManager>();
            let _ = (interface.vtable().GetMonitorOwner)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateRWLockOwnerIterator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRWLockOwnerNext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteRWLockOwnerIterator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRTask>();
            let _ = (interface.vtable().SwitchIn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SwitchOut)(interface.as_raw());
            let _ = (interface.vtable().GetMemStats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExitTask)(interface.as_raw());
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().RudeAbort)(interface.as_raw());
            let _ = (interface.vtable().NeedsPriorityScheduling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().YieldTask)(interface.as_raw());
            let _ = (interface.vtable().LocksHeld)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTaskIdentifier)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICLRTask2>();
            let _ = (interface.vtable().BeginPreventAsyncAbort)(interface.as_raw());
            let _ = (interface.vtable().EndPreventAsyncAbort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICLRTaskManager>();
            let _ = (interface.vtable().CreateTask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentTask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUILocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentTaskType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICatalogServices>();
            let _ = (interface.vtable().Autodone)(interface.as_raw());
            let _ = (interface.vtable().NotAutodone)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICorConfiguration>();
            let _ = (interface.vtable().SetGCThreadControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGCHostControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDebuggerThreadControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDebuggerSpecialThread)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorRuntimeHost>();
            let _ = (interface.vtable().CreateLogicalThreadState)(interface.as_raw());
            let _ = (interface.vtable().DeleteLogicalThreadState)(interface.as_raw());
            let _ = (interface.vtable().SwitchInLogicalThreadState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SwitchOutLogicalThreadState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocksHeldByLogicalThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MapFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConfiguration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().CreateDomain)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultDomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumDomains)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NextDomain)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateDomainEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateDomainSetup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateEvidence)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnloadDomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentDomain)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorThreadpool>();
            let _ = (interface.vtable().CorRegisterWaitForSingleObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CorUnregisterWait)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CorQueueUserWorkItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CorCreateTimer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CorChangeTimer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CorDeleteTimer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CorBindIoCompletionCallback)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CorCallOrQueueUserWorkItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CorSetMaxThreads)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CorGetMaxThreads)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CorGetAvailableThreads)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebuggerInfo>();
            let _ = (interface.vtable().IsDebuggerAttached)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebuggerThreadControl>();
            let _ = (interface.vtable().ThreadIsBlockingForDebugger)(interface.as_raw());
            let _ = (interface.vtable().ReleaseAllRuntimeThreads)(interface.as_raw());
            let _ = (interface.vtable().StartBlockingForDebugger)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGCHost>();
            let _ = (interface.vtable().SetGCStartupLimits)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Collect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadStats)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVirtualMemLimit)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGCHost2>();
            let _ = (interface.vtable().SetGCStartupLimitsEx)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGCHostControl>();
            let _ = (interface.vtable().RequestVirtualMemLimit)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGCThreadControl>();
            let _ = (interface.vtable().ThreadIsBlockingForSuspension)(interface.as_raw());
            let _ = (interface.vtable().SuspensionStarting)(interface.as_raw());
            let _ = (interface.vtable().SuspensionEnding)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostAssemblyManager>();
            let _ = (interface.vtable().GetNonHostStoreAssemblies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAssemblyStore)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostAssemblyStore>();
            let _ = (interface.vtable().ProvideAssembly)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProvideModule)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostAutoEvent>();
            let _ = (interface.vtable().Wait)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Set)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHostControl>();
            let _ = (interface.vtable().GetHostManager)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAppDomainManager)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostCrst>();
            let _ = (interface.vtable().Enter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Leave)(interface.as_raw());
            let _ = (interface.vtable().TryEnter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpinCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostGCManager>();
            let _ = (interface.vtable().ThreadIsBlockingForSuspension)(interface.as_raw());
            let _ = (interface.vtable().SuspensionStarting)(interface.as_raw());
            let _ = (interface.vtable().SuspensionEnding)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostIoCompletionManager>();
            let _ = (interface.vtable().CreateIoCompletionPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloseIoCompletionPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAvailableThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHostOverlappedSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCLRIoCompletionManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeHostOverlapped)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Bind)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMinThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMinThreads)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostMalloc>();
            let _ = (interface.vtable().Alloc)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DebugAlloc)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Free)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostManualEvent>();
            let _ = (interface.vtable().Wait)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Set)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHostMemoryManager>();
            let _ = (interface.vtable().CreateMalloc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().VirtualAlloc)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().VirtualFree)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().VirtualQuery)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().VirtualProtect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMemoryLoad)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterMemoryNotificationCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NeedsVirtualAddressSpace)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AcquiredVirtualAddressSpace)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleasedVirtualAddressSpace)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostPolicyManager>();
            let _ = (interface.vtable().OnDefaultAction)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnTimeout)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnFailure)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostSecurityContext>();
            let _ = (interface.vtable().Capture)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostSecurityManager>();
            let _ = (interface.vtable().ImpersonateLoggedOnUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RevertToSelf)(interface.as_raw());
            let _ = (interface.vtable().OpenThreadToken)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetThreadToken)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSecurityContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSecurityContext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostSemaphore>();
            let _ = (interface.vtable().Wait)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseSemaphore)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostSyncManager>();
            let _ = (interface.vtable().SetCLRSyncManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateCrst)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateCrstWithSpinCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateAutoEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateManualEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateMonitorEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateRWLockWriterEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateRWLockReaderEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSemaphoreA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostTask>();
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Alert)(interface.as_raw());
            let _ = (interface.vtable().Join)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCLRTask)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostTaskManager>();
            let _ = (interface.vtable().GetCurrentTask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTask)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Sleep)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SwitchToTask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUILocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CallNeedsHostHook)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LeaveRuntime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnterRuntime)(interface.as_raw());
            let _ = (interface.vtable().ReverseLeaveRuntime)(interface.as_raw());
            let _ = (interface.vtable().ReverseEnterRuntime)(interface.as_raw());
            let _ = (interface.vtable().BeginDelayAbort)(interface.as_raw());
            let _ = (interface.vtable().EndDelayAbort)(interface.as_raw());
            let _ = (interface.vtable().BeginThreadAffinity)(interface.as_raw());
            let _ = (interface.vtable().EndThreadAffinity)(interface.as_raw());
            let _ = (interface.vtable().SetStackGuarantee)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStackGuarantee)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCLRTaskManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostThreadpoolManager>();
            let _ = (interface.vtable().QueueUserWorkItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMaxThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAvailableThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMinThreads)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IManagedObject>();
            let _ = (interface.vtable().GetSerializedBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObjectIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectHandle>();
            let _ = (interface.vtable().Unwrap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITypeName>();
            let _ = (interface.vtable().GetNameCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNames)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeArgumentCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeArguments)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModifierLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetModifiers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAssemblyName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITypeNameBuilder>();
            let _ = (interface.vtable().OpenGenericArguments)(interface.as_raw());
            let _ = (interface.vtable().CloseGenericArguments)(interface.as_raw());
            let _ = (interface.vtable().OpenGenericArgument)(interface.as_raw());
            let _ = (interface.vtable().CloseGenericArgument)(interface.as_raw());
            let _ = (interface.vtable().AddName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPointer)(interface.as_raw());
            let _ = (interface.vtable().AddByRef)(interface.as_raw());
            let _ = (interface.vtable().AddSzArray)(interface.as_raw());
            let _ = (interface.vtable().AddArray)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAssemblySpec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ToString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITypeNameFactory>();
            let _ = (interface.vtable().ParseTypeName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeNameBuilder)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        301,
        "every cataloged Windows.Win32.System.ClrHosting COM method and required base vtable slot was dispatched"
    );
}
