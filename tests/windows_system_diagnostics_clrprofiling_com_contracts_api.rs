#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Diagnostics::ClrProfiling::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    ICorProfilerAssemblyReferenceProvider,
    ICorProfilerCallback,
    ICorProfilerCallback10,
    ICorProfilerCallback9,
    ICorProfilerCallback8,
    ICorProfilerCallback7,
    ICorProfilerCallback6,
    ICorProfilerCallback5,
    ICorProfilerCallback4,
    ICorProfilerCallback3,
    ICorProfilerCallback2,
    ICorProfilerCallback11,
    ICorProfilerFunctionControl,
    ICorProfilerFunctionEnum,
    ICorProfilerInfo,
    ICorProfilerInfo10,
    ICorProfilerInfo9,
    ICorProfilerInfo8,
    ICorProfilerInfo7,
    ICorProfilerInfo6,
    ICorProfilerInfo5,
    ICorProfilerInfo4,
    ICorProfilerInfo3,
    ICorProfilerInfo2,
    ICorProfilerInfo11,
    ICorProfilerInfo12,
    ICorProfilerInfo13,
    ICorProfilerInfo14,
    ICorProfilerMethodEnum,
    ICorProfilerModuleEnum,
    ICorProfilerObjectEnum,
    ICorProfilerThreadEnum,
    IMethodMalloc
)]
#[derive(Default)]
struct ClrProfilingContractMock {
    invocations: AtomicUsize,
}

impl ClrProfilingContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl ICorProfilerAssemblyReferenceProvider_Impl for ClrProfilingContractMock_Impl {
    fn AddAssemblyReference(&self, passemblyrefinfo: *const COR_PRF_ASSEMBLY_REFERENCE_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerCallback_Impl for ClrProfilingContractMock_Impl {
    fn Initialize(&self, picorprofilerinfounk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppDomainCreationStarted(&self, appdomainid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppDomainCreationFinished(&self, appdomainid: usize, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppDomainShutdownStarted(&self, appdomainid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppDomainShutdownFinished(&self, appdomainid: usize, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssemblyLoadStarted(&self, assemblyid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssemblyLoadFinished(&self, assemblyid: usize, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssemblyUnloadStarted(&self, assemblyid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssemblyUnloadFinished(&self, assemblyid: usize, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModuleLoadStarted(&self, moduleid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModuleLoadFinished(&self, moduleid: usize, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModuleUnloadStarted(&self, moduleid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModuleUnloadFinished(&self, moduleid: usize, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModuleAttachedToAssembly(&self, moduleid: usize, assemblyid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClassLoadStarted(&self, classid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClassLoadFinished(&self, classid: usize, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClassUnloadStarted(&self, classid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClassUnloadFinished(&self, classid: usize, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FunctionUnloadStarted(&self, functionid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JITCompilationStarted(&self, functionid: usize, fissafetoblock: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JITCompilationFinished(&self, functionid: usize, hrstatus: windows_core::HRESULT, fissafetoblock: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JITCachedFunctionSearchStarted(&self, functionid: usize) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn JITCachedFunctionSearchFinished(&self, functionid: usize, result: COR_PRF_JIT_CACHE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JITFunctionPitched(&self, functionid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JITInlining(&self, callerid: usize, calleeid: usize) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn ThreadCreated(&self, threadid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ThreadDestroyed(&self, threadid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ThreadAssignedToOSThread(&self, managedthreadid: usize, osthreadid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemotingClientInvocationStarted(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemotingClientSendingMessage(&self, pcookie: *const windows_core::GUID, fisasync: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemotingClientReceivingReply(&self, pcookie: *const windows_core::GUID, fisasync: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemotingClientInvocationFinished(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemotingServerReceivingMessage(&self, pcookie: *const windows_core::GUID, fisasync: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemotingServerInvocationStarted(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemotingServerInvocationReturned(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemotingServerSendingReply(&self, pcookie: *const windows_core::GUID, fisasync: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnmanagedToManagedTransition(&self, functionid: usize, reason: COR_PRF_TRANSITION_REASON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ManagedToUnmanagedTransition(&self, functionid: usize, reason: COR_PRF_TRANSITION_REASON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RuntimeSuspendStarted(&self, suspendreason: COR_PRF_SUSPEND_REASON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RuntimeSuspendFinished(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RuntimeSuspendAborted(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RuntimeResumeStarted(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RuntimeResumeFinished(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RuntimeThreadSuspended(&self, threadid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RuntimeThreadResumed(&self, threadid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MovedReferences(&self, cmovedobjectidranges: u32, oldobjectidrangestart: *const usize, newobjectidrangestart: *const usize, cobjectidrangelength: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectAllocated(&self, objectid: usize, classid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectsAllocatedByClass(&self, cclasscount: u32, classids: *const usize, cobjects: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectReferences(&self, objectid: usize, classid: usize, cobjectrefs: u32, objectrefids: *const usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RootReferences(&self, crootrefs: u32, rootrefids: *const usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionThrown(&self, thrownobjectid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionSearchFunctionEnter(&self, functionid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionSearchFunctionLeave(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionSearchFilterEnter(&self, functionid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionSearchFilterLeave(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionSearchCatcherFound(&self, functionid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionOSHandlerEnter(&self, __unused: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionOSHandlerLeave(&self, __unused: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionUnwindFunctionEnter(&self, functionid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionUnwindFunctionLeave(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionUnwindFinallyEnter(&self, functionid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionUnwindFinallyLeave(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionCatcherEnter(&self, functionid: usize, objectid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionCatcherLeave(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn COMClassicVTableCreated(&self, wrappedclassid: usize, implementediid: *const windows_core::GUID, pvtable: *const core::ffi::c_void, cslots: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn COMClassicVTableDestroyed(&self, wrappedclassid: usize, implementediid: *const windows_core::GUID, pvtable: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionCLRCatcherFound(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExceptionCLRCatcherExecute(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerCallback10_Impl for ClrProfilingContractMock_Impl {
    fn EventPipeEventDelivered(&self, provider: usize, eventid: u32, eventversion: u32, cbmetadatablob: u32, metadatablob: *const u8, cbeventdata: u32, eventdata: *const u8, pactivityid: *const windows_core::GUID, prelatedactivityid: *const windows_core::GUID, eventthread: usize, numstackframes: u32, stackframes: *const usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventPipeProviderCreated(&self, provider: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerCallback9_Impl for ClrProfilingContractMock_Impl {
    fn DynamicMethodUnloaded(&self, functionid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerCallback8_Impl for ClrProfilingContractMock_Impl {
    fn DynamicMethodJITCompilationStarted(&self, functionid: usize, fissafetoblock: windows_core::BOOL, pilheader: *const u8, cbilheader: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DynamicMethodJITCompilationFinished(&self, functionid: usize, hrstatus: windows_core::HRESULT, fissafetoblock: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerCallback7_Impl for ClrProfilingContractMock_Impl {
    fn ModuleInMemorySymbolsUpdated(&self, moduleid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerCallback6_Impl for ClrProfilingContractMock_Impl {
    fn GetAssemblyReferences(&self, wszassemblypath: &windows_core::PCWSTR, pasmrefprovider: windows_core::Ref<'_, ICorProfilerAssemblyReferenceProvider>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerCallback5_Impl for ClrProfilingContractMock_Impl {
    fn ConditionalWeakTableElementReferences(&self, crootrefs: u32, keyrefids: *const usize, valuerefids: *const usize, rootids: *const usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerCallback4_Impl for ClrProfilingContractMock_Impl {
    fn ReJITCompilationStarted(&self, functionid: usize, rejitid: usize, fissafetoblock: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReJITParameters(&self, moduleid: usize, methodid: u32, pfunctioncontrol: windows_core::Ref<'_, ICorProfilerFunctionControl>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReJITCompilationFinished(&self, functionid: usize, rejitid: usize, hrstatus: windows_core::HRESULT, fissafetoblock: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReJITError(&self, moduleid: usize, methodid: u32, functionid: usize, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MovedReferences2(&self, cmovedobjectidranges: u32, oldobjectidrangestart: *const usize, newobjectidrangestart: *const usize, cobjectidrangelength: *const usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SurvivingReferences2(&self, csurvivingobjectidranges: u32, objectidrangestart: *const usize, cobjectidrangelength: *const usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerCallback3_Impl for ClrProfilingContractMock_Impl {
    fn InitializeForAttach(&self, pcorprofilerinfounk: windows_core::Ref<'_, windows_core::IUnknown>, pvclientdata: *const core::ffi::c_void, cbclientdata: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProfilerAttachComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProfilerDetachSucceeded(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerCallback2_Impl for ClrProfilingContractMock_Impl {
    fn ThreadNameChanged(&self, threadid: usize, cchname: u32, name: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GarbageCollectionStarted(&self, cgenerations: i32, generationcollected: *const windows_core::BOOL, reason: COR_PRF_GC_REASON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SurvivingReferences(&self, csurvivingobjectidranges: u32, objectidrangestart: *const usize, cobjectidrangelength: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GarbageCollectionFinished(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FinalizeableObjectQueued(&self, finalizerflags: u32, objectid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RootReferences2(&self, crootrefs: u32, rootrefids: *const usize, rootkinds: *const COR_PRF_GC_ROOT_KIND, rootflags: *const COR_PRF_GC_ROOT_FLAGS, rootids: *const usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleCreated(&self, handleid: usize, initialobjectid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleDestroyed(&self, handleid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerCallback11_Impl for ClrProfilingContractMock_Impl {
    fn LoadAsNotificationOnly(&self, pbnotificationonly: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerFunctionControl_Impl for ClrProfilingContractMock_Impl {
    fn SetCodegenFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetILFunctionBody(&self, cbnewilmethodheader: u32, pbnewilmethodheader: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetILInstrumentedCodeMap(&self, cilmapentries: u32, rgilmapentries: *const COR_IL_MAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerFunctionEnum_Impl for ClrProfilingContractMock_Impl {
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ICorProfilerFunctionEnum> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Next(&self, celt: u32, ids: *mut COR_PRF_FUNCTION, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo_Impl for ClrProfilingContractMock_Impl {
    fn GetClassFromObject(&self, objectid: usize) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn GetClassFromToken(&self, moduleid: usize, typedef: u32) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn GetCodeInfo(&self, functionid: usize, pstart: *mut *mut u8, pcsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFunctionFromIP(&self, ip: *const u8) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn GetFunctionFromToken(&self, moduleid: usize, token: u32) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn GetHandleFromThread(&self, threadid: usize) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
    fn GetObjectSize(&self, objectid: usize) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsArrayClass(&self, classid: usize, pbaseelemtype: *mut windows::Win32::System::WinRT::Metadata::CorElementType, pbaseclassid: *mut usize, pcrank: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadInfo(&self, threadid: usize) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadID(&self) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn GetClassIDInfo(&self, classid: usize, pmoduleid: *mut usize, ptypedeftoken: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFunctionInfo(&self, functionid: usize, pclassid: *mut usize, pmoduleid: *mut usize, ptoken: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventMask(&self, dwevents: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnterLeaveFunctionHooks(&self, pfuncenter: *const FunctionEnter, pfuncleave: *const FunctionLeave, pfunctailcall: *const FunctionTailcall) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFunctionIDMapper(&self, pfunc: *const FunctionIDMapper) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTokenAndMetaDataFromFunction(&self, functionid: usize, riid: *const windows_core::GUID, ppimport: windows_core::OutRef<'_, windows_core::IUnknown>, ptoken: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleInfo(&self, moduleid: usize, ppbaseloadaddress: *mut *mut u8, cchname: u32, pcchname: *mut u32, szname: windows_core::PWSTR, passemblyid: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleMetaData(&self, moduleid: usize, dwopenflags: u32, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetILFunctionBody(&self, moduleid: usize, methodid: u32, ppmethodheader: *mut *mut u8, pcbmethodsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetILFunctionBodyAllocator(&self, moduleid: usize) -> windows_core::Result<IMethodMalloc> {
        self.not_implemented()
    }
    fn SetILFunctionBody(&self, moduleid: usize, methodid: u32, pbnewilmethodheader: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAppDomainInfo(&self, appdomainid: usize, cchname: u32, pcchname: *mut u32, szname: windows_core::PWSTR, pprocessid: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAssemblyInfo(&self, assemblyid: usize, cchname: u32, pcchname: *mut u32, szname: windows_core::PWSTR, pappdomainid: *mut usize, pmoduleid: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFunctionReJIT(&self, functionid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ForceGC(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetILInstrumentedCodeMap(&self, functionid: usize, fstartjit: windows_core::BOOL, cilmapentries: u32, rgilmapentries: *const COR_IL_MAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInprocInspectionInterface(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetInprocInspectionIThisThread(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetThreadContext(&self, threadid: usize) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn BeginInprocDebugging(&self, fthisthreadonly: windows_core::BOOL) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn EndInprocDebugging(&self, dwprofilercontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetILToNativeMapping(&self, functionid: usize, cmap: u32, pcmap: *mut u32, map: *mut COR_DEBUG_IL_TO_NATIVE_MAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo10_Impl for ClrProfilingContractMock_Impl {
    fn EnumerateObjectReferences(&self, objectid: usize, callback: ObjectReferenceCallback, clientdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsFrozenObject(&self, objectid: usize, pbfrozen: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLOHObjectSizeThreshold(&self, pthreshold: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestReJITWithInliners(&self, dwrejitflags: u32, cfunctions: u32, moduleids: *const usize, methodids: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SuspendRuntime(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResumeRuntime(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo9_Impl for ClrProfilingContractMock_Impl {
    fn GetNativeCodeStartAddresses(&self, functionid: usize, rejitid: usize, ccodestartaddresses: u32, pccodestartaddresses: *mut u32, codestartaddresses: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetILToNativeMapping3(&self, pnativecodestartaddress: usize, cmap: u32, pcmap: *mut u32, map: *mut COR_DEBUG_IL_TO_NATIVE_MAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodeInfo4(&self, pnativecodestartaddress: usize, ccodeinfos: u32, pccodeinfos: *mut u32, codeinfos: *mut COR_PRF_CODE_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo8_Impl for ClrProfilingContractMock_Impl {
    fn IsFunctionDynamic(&self, functionid: usize) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetFunctionFromIP3(&self, ip: *const u8, functionid: *mut usize, prejitid: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDynamicFunctionInfo(&self, functionid: usize, moduleid: *mut usize, ppvsig: *mut *mut u8, pbsig: *mut u32, cchname: u32, pcchname: *mut u32, wszname: windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo7_Impl for ClrProfilingContractMock_Impl {
    fn ApplyMetaData(&self, moduleid: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInMemorySymbolsLength(&self, moduleid: usize) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ReadInMemorySymbols(&self, moduleid: usize, symbolsreadoffset: u32, psymbolbytes: *mut u8, countsymbolbytes: u32, pcountsymbolbytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo6_Impl for ClrProfilingContractMock_Impl {
    fn EnumNgenModuleMethodsInliningThisMethod(&self, inlinersmoduleid: usize, inlineemoduleid: usize, inlineemethodid: u32, incompletedata: *mut windows_core::BOOL, ppenum: windows_core::OutRef<'_, ICorProfilerMethodEnum>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo5_Impl for ClrProfilingContractMock_Impl {
    fn GetEventMask2(&self, pdweventslow: *mut u32, pdweventshigh: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventMask2(&self, dweventslow: u32, dweventshigh: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo4_Impl for ClrProfilingContractMock_Impl {
    fn EnumThreads(&self) -> windows_core::Result<ICorProfilerThreadEnum> {
        self.not_implemented()
    }
    fn InitializeCurrentThread(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestReJIT(&self, cfunctions: u32, moduleids: *const usize, methodids: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestRevert(&self, cfunctions: u32, moduleids: *const usize, methodids: *const u32, status: *mut windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodeInfo3(&self, functionid: usize, rejitid: usize, ccodeinfos: u32, pccodeinfos: *mut u32, codeinfos: *mut COR_PRF_CODE_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFunctionFromIP2(&self, ip: *const u8, pfunctionid: *mut usize, prejitid: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReJITIDs(&self, functionid: usize, crejitids: u32, pcrejitids: *mut u32, rejitids: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetILToNativeMapping2(&self, functionid: usize, rejitid: usize, cmap: u32, pcmap: *mut u32, map: *mut COR_DEBUG_IL_TO_NATIVE_MAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumJITedFunctions2(&self) -> windows_core::Result<ICorProfilerFunctionEnum> {
        self.not_implemented()
    }
    fn GetObjectSize2(&self, objectid: usize) -> windows_core::Result<usize> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo3_Impl for ClrProfilingContractMock_Impl {
    fn EnumJITedFunctions(&self) -> windows_core::Result<ICorProfilerFunctionEnum> {
        self.not_implemented()
    }
    fn RequestProfilerDetach(&self, dwexpectedcompletionmilliseconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFunctionIDMapper2(&self, pfunc: *const FunctionIDMapper2, clientdata: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStringLayout2(&self, pstringlengthoffset: *mut u32, pbufferoffset: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnterLeaveFunctionHooks3(&self, pfuncenter3: *const FunctionEnter3, pfuncleave3: *const FunctionLeave3, pfunctailcall3: *const FunctionTailcall3) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnterLeaveFunctionHooks3WithInfo(&self, pfuncenter3withinfo: *const FunctionEnter3WithInfo, pfuncleave3withinfo: *const FunctionLeave3WithInfo, pfunctailcall3withinfo: *const FunctionTailcall3WithInfo) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFunctionEnter3Info(&self, functionid: usize, eltinfo: usize, pframeinfo: *mut usize, pcbargumentinfo: *mut u32, pargumentinfo: *mut COR_PRF_FUNCTION_ARGUMENT_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFunctionLeave3Info(&self, functionid: usize, eltinfo: usize, pframeinfo: *mut usize, pretvalrange: *mut COR_PRF_FUNCTION_ARGUMENT_RANGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFunctionTailcall3Info(&self, functionid: usize, eltinfo: usize) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn EnumModules(&self) -> windows_core::Result<ICorProfilerModuleEnum> {
        self.not_implemented()
    }
    fn GetRuntimeInformation(&self, pclrinstanceid: *mut u16, pruntimetype: *mut COR_PRF_RUNTIME_TYPE, pmajorversion: *mut u16, pminorversion: *mut u16, pbuildnumber: *mut u16, pqfeversion: *mut u16, cchversionstring: u32, pcchversionstring: *mut u32, szversionstring: windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadStaticAddress2(&self, classid: usize, fieldtoken: u32, appdomainid: usize, threadid: usize, ppaddress: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAppDomainsContainingModule(&self, moduleid: usize, cappdomainids: u32, pcappdomainids: *mut u32, appdomainids: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleInfo2(&self, moduleid: usize, ppbaseloadaddress: *mut *mut u8, cchname: u32, pcchname: *mut u32, szname: windows_core::PWSTR, passemblyid: *mut usize, pdwmoduleflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo2_Impl for ClrProfilingContractMock_Impl {
    fn DoStackSnapshot(&self, thread: usize, callback: *const StackSnapshotCallback, infoflags: u32, clientdata: *const core::ffi::c_void, context: *const u8, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnterLeaveFunctionHooks2(&self, pfuncenter: *const FunctionEnter2, pfuncleave: *const FunctionLeave2, pfunctailcall: *const FunctionTailcall2) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFunctionInfo2(&self, funcid: usize, frameinfo: usize, pclassid: *mut usize, pmoduleid: *mut usize, ptoken: *mut u32, ctypeargs: u32, pctypeargs: *mut u32, typeargs: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStringLayout(&self, pbufferlengthoffset: *mut u32, pstringlengthoffset: *mut u32, pbufferoffset: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClassLayout(&self, classid: usize, rfieldoffset: *mut windows::Win32::System::WinRT::Metadata::COR_FIELD_OFFSET, cfieldoffset: u32, pcfieldoffset: *mut u32, pulclasssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClassIDInfo2(&self, classid: usize, pmoduleid: *mut usize, ptypedeftoken: *mut u32, pparentclassid: *mut usize, cnumtypeargs: u32, pcnumtypeargs: *mut u32, typeargs: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodeInfo2(&self, functionid: usize, ccodeinfos: u32, pccodeinfos: *mut u32, codeinfos: *mut COR_PRF_CODE_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClassFromTokenAndTypeArgs(&self, moduleid: usize, typedef: u32, ctypeargs: u32, typeargs: *const usize) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn GetFunctionFromTokenAndTypeArgs(&self, moduleid: usize, funcdef: u32, classid: usize, ctypeargs: u32, typeargs: *const usize) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn EnumModuleFrozenObjects(&self, moduleid: usize) -> windows_core::Result<ICorProfilerObjectEnum> {
        self.not_implemented()
    }
    fn GetArrayObjectInfo(&self, objectid: usize, cdimensions: u32, pdimensionsizes: *mut u32, pdimensionlowerbounds: *mut i32, ppdata: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBoxClassLayout(&self, classid: usize) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetThreadAppDomain(&self, threadid: usize) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn GetRVAStaticAddress(&self, classid: usize, fieldtoken: u32, ppaddress: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAppDomainStaticAddress(&self, classid: usize, fieldtoken: u32, appdomainid: usize, ppaddress: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadStaticAddress(&self, classid: usize, fieldtoken: u32, threadid: usize, ppaddress: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextStaticAddress(&self, classid: usize, fieldtoken: u32, contextid: usize, ppaddress: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStaticFieldInfo(&self, classid: usize, fieldtoken: u32) -> windows_core::Result<COR_PRF_STATIC_TYPE> {
        self.not_implemented()
    }
    fn GetGenerationBounds(&self, cobjectranges: u32, pcobjectranges: *mut u32, ranges: *mut COR_PRF_GC_GENERATION_RANGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectGeneration(&self, objectid: usize) -> windows_core::Result<COR_PRF_GC_GENERATION_RANGE> {
        self.not_implemented()
    }
    fn GetNotifiedExceptionClauseInfo(&self) -> windows_core::Result<COR_PRF_EX_CLAUSE_INFO> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo11_Impl for ClrProfilingContractMock_Impl {
    fn GetEnvironmentVariableA(&self, szname: &windows_core::PCWSTR, cchvalue: u32, pcchvalue: *mut u32, szvalue: windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnvironmentVariable(&self, szname: &windows_core::PCWSTR, szvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo12_Impl for ClrProfilingContractMock_Impl {
    fn EventPipeStartSession(&self, cproviderconfigs: u32, pproviderconfigs: *const COR_PRF_EVENTPIPE_PROVIDER_CONFIG, requestrundown: windows_core::BOOL) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn EventPipeAddProviderToSession(&self, session: u64, providerconfig: &COR_PRF_EVENTPIPE_PROVIDER_CONFIG) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventPipeStopSession(&self, session: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventPipeCreateProvider(&self, providername: &windows_core::PCWSTR) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn EventPipeGetProviderInfo(&self, provider: usize, cchname: u32, pcchname: *mut u32, providername: windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventPipeDefineEvent(&self, provider: usize, eventname: &windows_core::PCWSTR, eventid: u32, keywords: u64, eventversion: u32, level: u32, opcode: u8, needstack: windows_core::BOOL, cparamdescs: u32, pparamdescs: *const COR_PRF_EVENTPIPE_PARAM_DESC) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn EventPipeWriteEvent(&self, event: usize, cdata: u32, data: *const COR_PRF_EVENT_DATA, pactivityid: *const windows_core::GUID, prelatedactivityid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo13_Impl for ClrProfilingContractMock_Impl {
    fn CreateHandle(&self, object: usize, r#type: COR_PRF_HANDLE_TYPE, phandle: *mut *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestroyHandle(&self, handle: *const *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectIDFromHandle(&self, handle: *const *const core::ffi::c_void) -> windows_core::Result<usize> {
        self.not_implemented()
    }
}

impl ICorProfilerInfo14_Impl for ClrProfilingContractMock_Impl {
    fn EnumerateNonGCObjects(&self) -> windows_core::Result<ICorProfilerObjectEnum> {
        self.not_implemented()
    }
    fn GetNonGCHeapBounds(&self, cobjectranges: u32, pcobjectranges: *mut u32, ranges: *mut COR_PRF_NONGC_HEAP_RANGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventPipeCreateProvider2(&self, providername: &windows_core::PCWSTR, pcallback: *const EventPipeProviderCallback) -> windows_core::Result<usize> {
        self.not_implemented()
    }
}

impl ICorProfilerMethodEnum_Impl for ClrProfilingContractMock_Impl {
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ICorProfilerMethodEnum> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Next(&self, celt: u32, elements: *mut COR_PRF_METHOD, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerModuleEnum_Impl for ClrProfilingContractMock_Impl {
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ICorProfilerModuleEnum> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Next(&self, celt: u32, ids: *mut usize, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerObjectEnum_Impl for ClrProfilingContractMock_Impl {
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ICorProfilerObjectEnum> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Next(&self, celt: u32, objects: *mut usize, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICorProfilerThreadEnum_Impl for ClrProfilingContractMock_Impl {
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ICorProfilerThreadEnum> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Next(&self, celt: u32, ids: *mut usize, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMethodMalloc_Impl for ClrProfilingContractMock_Impl {
    fn Alloc(&self, cb: u32) -> *mut core::ffi::c_void {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

#[test]
fn clrprofiling_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(ClrProfilingContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<ICorProfilerAssemblyReferenceProvider>();
            let _ = (interface.vtable().AddAssemblyReference)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerCallback>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
            let _ = (interface.vtable().AppDomainCreationStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppDomainCreationFinished)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AppDomainShutdownStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppDomainShutdownFinished)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AssemblyLoadStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AssemblyLoadFinished)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AssemblyUnloadStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AssemblyUnloadFinished)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ModuleLoadStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModuleLoadFinished)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ModuleUnloadStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModuleUnloadFinished)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ModuleAttachedToAssembly)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ClassLoadStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClassLoadFinished)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ClassUnloadStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClassUnloadFinished)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FunctionUnloadStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JITCompilationStarted)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().JITCompilationFinished)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().JITCachedFunctionSearchStarted)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().JITCachedFunctionSearchFinished)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().JITFunctionPitched)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JITInlining)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ThreadCreated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ThreadDestroyed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ThreadAssignedToOSThread)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemotingClientInvocationStarted)(interface.as_raw());
            let _ = (interface.vtable().RemotingClientSendingMessage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemotingClientReceivingReply)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemotingClientInvocationFinished)(interface.as_raw());
            let _ = (interface.vtable().RemotingServerReceivingMessage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemotingServerInvocationStarted)(interface.as_raw());
            let _ = (interface.vtable().RemotingServerInvocationReturned)(interface.as_raw());
            let _ = (interface.vtable().RemotingServerSendingReply)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnmanagedToManagedTransition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ManagedToUnmanagedTransition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RuntimeSuspendStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RuntimeSuspendFinished)(interface.as_raw());
            let _ = (interface.vtable().RuntimeSuspendAborted)(interface.as_raw());
            let _ = (interface.vtable().RuntimeResumeStarted)(interface.as_raw());
            let _ = (interface.vtable().RuntimeResumeFinished)(interface.as_raw());
            let _ = (interface.vtable().RuntimeThreadSuspended)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RuntimeThreadResumed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MovedReferences)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ObjectAllocated)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ObjectsAllocatedByClass)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ObjectReferences)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RootReferences)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ExceptionThrown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExceptionSearchFunctionEnter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExceptionSearchFunctionLeave)(interface.as_raw());
            let _ = (interface.vtable().ExceptionSearchFilterEnter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExceptionSearchFilterLeave)(interface.as_raw());
            let _ = (interface.vtable().ExceptionSearchCatcherFound)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExceptionOSHandlerEnter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExceptionOSHandlerLeave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExceptionUnwindFunctionEnter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExceptionUnwindFunctionLeave)(interface.as_raw());
            let _ = (interface.vtable().ExceptionUnwindFinallyEnter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExceptionUnwindFinallyLeave)(interface.as_raw());
            let _ = (interface.vtable().ExceptionCatcherEnter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ExceptionCatcherLeave)(interface.as_raw());
            let _ = (interface.vtable().COMClassicVTableCreated)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().COMClassicVTableDestroyed)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExceptionCLRCatcherFound)(interface.as_raw());
            let _ = (interface.vtable().ExceptionCLRCatcherExecute)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICorProfilerCallback10>();
            let _ = (interface.vtable().EventPipeEventDelivered)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EventPipeProviderCreated)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerCallback9>();
            let _ = (interface.vtable().DynamicMethodUnloaded)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerCallback8>();
            let _ = (interface.vtable().DynamicMethodJITCompilationStarted)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DynamicMethodJITCompilationFinished)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerCallback7>();
            let _ = (interface.vtable().ModuleInMemorySymbolsUpdated)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerCallback6>();
            let _ = (interface.vtable().GetAssemblyReferences)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerCallback5>();
            let _ = (interface.vtable().ConditionalWeakTableElementReferences)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerCallback4>();
            let _ = (interface.vtable().ReJITCompilationStarted)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReJITParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReJITCompilationFinished)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReJITError)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MovedReferences2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SurvivingReferences2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerCallback3>();
            let _ = (interface.vtable().InitializeForAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProfilerAttachComplete)(interface.as_raw());
            let _ = (interface.vtable().ProfilerDetachSucceeded)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICorProfilerCallback2>();
            let _ = (interface.vtable().ThreadNameChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GarbageCollectionStarted)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SurvivingReferences)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GarbageCollectionFinished)(interface.as_raw());
            let _ = (interface.vtable().FinalizeableObjectQueued)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RootReferences2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HandleCreated)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HandleDestroyed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerCallback11>();
            let _ = (interface.vtable().LoadAsNotificationOnly)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerFunctionControl>();
            let _ = (interface.vtable().SetCodegenFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetILFunctionBody)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetILInstrumentedCodeMap)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerFunctionEnum>();
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo>();
            let _ = (interface.vtable().GetClassFromObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetClassFromToken)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCodeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionFromIP)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionFromToken)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHandleFromThread)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsArrayClass)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClassIDInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnterLeaveFunctionHooks)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFunctionIDMapper)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTokenAndMetaDataFromFunction)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleMetaData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetILFunctionBody)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetILFunctionBodyAllocator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetILFunctionBody)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAppDomainInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAssemblyInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFunctionReJIT)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ForceGC)(interface.as_raw());
            let _ = (interface.vtable().SetILInstrumentedCodeMap)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInprocInspectionInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInprocInspectionIThisThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginInprocDebugging)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndInprocDebugging)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetILToNativeMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo10>();
            let _ = (interface.vtable().EnumerateObjectReferences)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsFrozenObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLOHObjectSizeThreshold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestReJITWithInliners)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SuspendRuntime)(interface.as_raw());
            let _ = (interface.vtable().ResumeRuntime)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo9>();
            let _ = (interface.vtable().GetNativeCodeStartAddresses)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetILToNativeMapping3)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCodeInfo4)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo8>();
            let _ = (interface.vtable().IsFunctionDynamic)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionFromIP3)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDynamicFunctionInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo7>();
            let _ = (interface.vtable().ApplyMetaData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInMemorySymbolsLength)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadInMemorySymbols)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo6>();
            let _ = (interface.vtable().EnumNgenModuleMethodsInliningThisMethod)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo5>();
            let _ = (interface.vtable().GetEventMask2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventMask2)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo4>();
            let _ = (interface.vtable().EnumThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeCurrentThread)(interface.as_raw());
            let _ = (interface.vtable().RequestReJIT)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestRevert)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCodeInfo3)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionFromIP2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReJITIDs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetILToNativeMapping2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumJITedFunctions2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObjectSize2)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo3>();
            let _ = (interface.vtable().EnumJITedFunctions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestProfilerDetach)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFunctionIDMapper2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStringLayout2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEnterLeaveFunctionHooks3)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEnterLeaveFunctionHooks3WithInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionEnter3Info)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionLeave3Info)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionTailcall3Info)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumModules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRuntimeInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadStaticAddress2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAppDomainsContainingModule)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleInfo2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo2>();
            let _ = (interface.vtable().DoStackSnapshot)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEnterLeaveFunctionHooks2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionInfo2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStringLayout)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetClassLayout)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetClassIDInfo2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCodeInfo2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetClassFromTokenAndTypeArgs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionFromTokenAndTypeArgs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumModuleFrozenObjects)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetArrayObjectInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBoxClassLayout)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadAppDomain)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRVAStaticAddress)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAppDomainStaticAddress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadStaticAddress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContextStaticAddress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStaticFieldInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGenerationBounds)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectGeneration)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNotifiedExceptionClauseInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo11>();
            let _ = (interface.vtable().GetEnvironmentVariableA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEnvironmentVariable)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo12>();
            let _ = (interface.vtable().EventPipeStartSession)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EventPipeAddProviderToSession)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EventPipeStopSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventPipeCreateProvider)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EventPipeGetProviderInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EventPipeDefineEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EventPipeWriteEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo13>();
            let _ = (interface.vtable().CreateHandle)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DestroyHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObjectIDFromHandle)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerInfo14>();
            let _ = (interface.vtable().EnumerateNonGCObjects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNonGCHeapBounds)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EventPipeCreateProvider2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerMethodEnum>();
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerModuleEnum>();
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerObjectEnum>();
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICorProfilerThreadEnum>();
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMethodMalloc>();
            let _ = (interface.vtable().Alloc)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        236,
        "every cataloged Windows.Win32.System.Diagnostics.ClrProfiling COM method and required base vtable slot was dispatched"
    );
}
