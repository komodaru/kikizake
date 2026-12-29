#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    AsyncIAdviseSink,
    AsyncIAdviseSink2,
    AsyncIMultiQI,
    AsyncIPipeByte,
    AsyncIPipeDouble,
    AsyncIPipeLong,
    AsyncIUnknown,
    IActivationFilter,
    IAddrExclusionControl,
    IAddrTrackingControl,
    IAdviseSink,
    IAdviseSink2,
    IAsyncManager,
    IAsyncRpcChannelBuffer,
    IRpcChannelBuffer2,
    IRpcChannelBuffer,
    IAuthenticate,
    IAuthenticateEx,
    IBindCtx,
    IBindHost,
    IBindStatusCallback,
    IBindStatusCallbackEx,
    IBinding,
    IBlockingLock,
    ICallFactory,
    ICancelMethodCalls,
    ICatInformation,
    ICatRegister,
    IChannelHook,
    IClassActivator,
    IClassFactory,
    IClientSecurity,
    IComThreadingInfo,
    IConnectionPoint,
    IConnectionPointContainer,
    IContext,
    IContextCallback,
    IDataAdviseHolder,
    IDataObject,
    IDispatch,
    IEnumCATEGORYINFO,
    IEnumConnectionPoints,
    IEnumConnections,
    IEnumContextProps,
    IEnumFORMATETC,
    IEnumGUID,
    IEnumMoniker,
    IEnumSTATDATA,
    IEnumString,
    IEnumUnknown,
    IErrorInfo,
    IErrorLog,
    IExternalConnection,
    IForegroundTransfer,
    IGlobalInterfaceTable,
    IGlobalOptions,
    IInitializeSpy,
    IInternalUnknown,
    IMachineGlobalObjectTable,
    IMalloc,
    IMallocSpy,
    IMoniker,
    IPersistStream,
    IPersist,
    IMultiQI,
    IOplockStorage,
    IPSFactoryBuffer,
    IPersistFile,
    IPersistMemory,
    IPersistStreamInit,
    IPipeByte,
    IPipeDouble,
    IPipeLong,
    IProcessInitControl,
    IProcessLock,
    IProgressNotify,
    IROTData,
    IReleaseMarshalBuffers,
    IRpcChannelBuffer3,
    IRpcHelper,
    IRpcOptions,
    IRpcProxyBuffer,
    IRpcStubBuffer,
    IRpcSyntaxNegotiate,
    IRunnableObject,
    IRunningObjectTable,
    ISequentialStream,
    IServerSecurity,
    IServiceProvider,
    IStdMarshalInfo,
    IStream,
    ISupportErrorInfo,
    ISurrogate,
    ISurrogateService,
    ISynchronize,
    ISynchronizeContainer,
    ISynchronizeEvent,
    ISynchronizeHandle,
    ISynchronizeMutex,
    ITimeAndNoticeControl,
    ITypeComp,
    ITypeInfo,
    ITypeInfo2,
    ITypeLib,
    ITypeLib2,
    ITypeLibRegistration,
    ITypeLibRegistrationReader,
    IUri,
    IUriBuilder,
    IUrlMon,
    IWaitMultiple
)]
#[derive(Default)]
struct SystemComContractMock {
    invocations: AtomicUsize,
}

impl SystemComContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(SystemComContractMock_Impl);
impl_com_contract_isequentialstream!(SystemComContractMock_Impl);
impl_com_contract_istream!(SystemComContractMock_Impl);

impl AsyncIAdviseSink_Impl for SystemComContractMock_Impl {
    fn Begin_OnDataChange(&self, pformatetc: *const FORMATETC, pstgmed: *const STGMEDIUM) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Finish_OnDataChange(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Begin_OnViewChange(&self, dwaspect: u32, lindex: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Finish_OnViewChange(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Begin_OnRename(&self, pmk: windows_core::Ref<'_, IMoniker>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Finish_OnRename(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Begin_OnSave(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Finish_OnSave(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Begin_OnClose(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Finish_OnClose(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl AsyncIAdviseSink2_Impl for SystemComContractMock_Impl {
    fn Begin_OnLinkSrcChange(&self, pmk: windows_core::Ref<'_, IMoniker>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Finish_OnLinkSrcChange(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl AsyncIMultiQI_Impl for SystemComContractMock_Impl {
    fn Begin_QueryMultipleInterfaces(&self, cmqis: u32, pmqis: *mut MULTI_QI) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_QueryMultipleInterfaces(&self, pmqis: *mut MULTI_QI) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl AsyncIPipeByte_Impl for SystemComContractMock_Impl {
    fn Begin_Pull(&self, crequest: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_Pull(&self, buf: *mut u8, pcreturned: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Begin_Push(&self, buf: *const u8, csent: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_Push(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl AsyncIPipeDouble_Impl for SystemComContractMock_Impl {
    fn Begin_Pull(&self, crequest: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_Pull(&self, buf: *mut f64, pcreturned: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Begin_Push(&self, buf: *const f64, csent: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_Push(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl AsyncIPipeLong_Impl for SystemComContractMock_Impl {
    fn Begin_Pull(&self, crequest: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_Pull(&self, buf: *mut i32, pcreturned: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Begin_Push(&self, buf: *const i32, csent: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_Push(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl AsyncIUnknown_Impl for SystemComContractMock_Impl {
    fn Begin_QueryInterface(&self, riid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_QueryInterface(&self, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Begin_AddRef(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_AddRef(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Begin_Release(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_Release(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IActivationFilter_Impl for SystemComContractMock_Impl {
    fn HandleActivation(&self, dwactivationtype: u32, rclsid: *const windows_core::GUID) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IAddrExclusionControl_Impl for SystemComContractMock_Impl {
    fn GetCurrentAddrExclusionList(&self, riid: *const windows_core::GUID, ppenumerator: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateAddrExclusionList(&self, penumerator: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAddrTrackingControl_Impl for SystemComContractMock_Impl {
    fn EnableCOMDynamicAddrTracking(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableCOMDynamicAddrTracking(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAdviseSink_Impl for SystemComContractMock_Impl {
    fn OnDataChange(&self, pformatetc: *const FORMATETC, pstgmed: *const STGMEDIUM) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnViewChange(&self, dwaspect: u32, lindex: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnRename(&self, pmk: windows_core::Ref<'_, IMoniker>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnSave(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnClose(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IAdviseSink2_Impl for SystemComContractMock_Impl {
    fn OnLinkSrcChange(&self, pmk: windows_core::Ref<'_, IMoniker>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IAsyncManager_Impl for SystemComContractMock_Impl {
    fn CompleteCall(&self, result: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCallContext(&self, riid: *const windows_core::GUID, pinterface: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetState(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAsyncRpcChannelBuffer_Impl for SystemComContractMock_Impl {
    fn Send(&self, pmsg: *mut RPCOLEMESSAGE, psync: windows_core::Ref<'_, ISynchronize>, pulstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Receive(&self, pmsg: *mut RPCOLEMESSAGE, pulstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDestCtxEx(&self, pmsg: *const RPCOLEMESSAGE, pdwdestcontext: *mut u32, ppvdestcontext: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRpcChannelBuffer2_Impl for SystemComContractMock_Impl {
    fn GetProtocolVersion(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IRpcChannelBuffer_Impl for SystemComContractMock_Impl {
    fn GetBuffer(&self, pmessage: *mut RPCOLEMESSAGE, riid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendReceive(&self, pmessage: *mut RPCOLEMESSAGE, pstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeBuffer(&self, pmessage: *mut RPCOLEMESSAGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDestCtx(&self, pdwdestcontext: *mut u32, ppvdestcontext: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsConnected(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAuthenticate_Impl for SystemComContractMock_Impl {
    fn Authenticate(&self, phwnd: *mut windows::Win32::Foundation::HWND, pszusername: *mut windows_core::PWSTR, pszpassword: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAuthenticateEx_Impl for SystemComContractMock_Impl {
    fn AuthenticateEx(&self, phwnd: *mut windows::Win32::Foundation::HWND, pszusername: *mut windows_core::PWSTR, pszpassword: *mut windows_core::PWSTR, pauthinfo: *const AUTHENTICATEINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBindCtx_Impl for SystemComContractMock_Impl {
    fn RegisterObjectBound(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RevokeObjectBound(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseBoundObjects(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBindOptions(&self, pbindopts: *const BIND_OPTS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBindOptions(&self, pbindopts: *mut BIND_OPTS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningObjectTable(&self) -> windows_core::Result<IRunningObjectTable> {
        self.not_implemented()
    }
    fn RegisterObjectParam(&self, pszkey: &windows_core::PCWSTR, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectParam(&self, pszkey: &windows_core::PCWSTR) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn EnumObjectParam(&self) -> windows_core::Result<IEnumString> {
        self.not_implemented()
    }
    fn RevokeObjectParam(&self, pszkey: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBindHost_Impl for SystemComContractMock_Impl {
    fn CreateMoniker(&self, szname: &windows_core::PCWSTR, pbc: windows_core::Ref<'_, IBindCtx>, ppmk: windows_core::OutRef<'_, IMoniker>, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MonikerBindToStorage(&self, pmk: windows_core::Ref<'_, IMoniker>, pbc: windows_core::Ref<'_, IBindCtx>, pbsc: windows_core::Ref<'_, IBindStatusCallback>, riid: *const windows_core::GUID, ppvobj: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MonikerBindToObject(&self, pmk: windows_core::Ref<'_, IMoniker>, pbc: windows_core::Ref<'_, IBindCtx>, pbsc: windows_core::Ref<'_, IBindStatusCallback>, riid: *const windows_core::GUID, ppvobj: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBindStatusCallback_Impl for SystemComContractMock_Impl {
    fn OnStartBinding(&self, dwreserved: u32, pib: windows_core::Ref<'_, IBinding>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPriority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn OnLowResource(&self, reserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnProgress(&self, ulprogress: u32, ulprogressmax: u32, ulstatuscode: u32, szstatustext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStopBinding(&self, hresult: windows_core::HRESULT, szerror: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBindInfo(&self, grfbindf: *mut u32, pbindinfo: *mut BINDINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDataAvailable(&self, grfbscf: u32, dwsize: u32, pformatetc: *const FORMATETC, pstgmed: *const STGMEDIUM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnObjectAvailable(&self, riid: *const windows_core::GUID, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBindStatusCallbackEx_Impl for SystemComContractMock_Impl {
    fn GetBindInfoEx(&self, grfbindf: *mut u32, pbindinfo: *mut BINDINFO, grfbindf2: *mut u32, pdwreserved: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBinding_Impl for SystemComContractMock_Impl {
    fn Abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Suspend(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPriority(&self, npriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPriority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetBindResult(&self, pclsidprotocol: *mut windows_core::GUID, pdwresult: *mut u32, pszresult: *mut windows_core::PWSTR, pdwreserved: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBlockingLock_Impl for SystemComContractMock_Impl {
    fn Lock(&self, dwtimeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unlock(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICallFactory_Impl for SystemComContractMock_Impl {
    fn CreateCall(&self, riid: *const windows_core::GUID, pctrlunk: windows_core::Ref<'_, windows_core::IUnknown>, riid2: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ICancelMethodCalls_Impl for SystemComContractMock_Impl {
    fn Cancel(&self, ulseconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TestCancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICatInformation_Impl for SystemComContractMock_Impl {
    fn EnumCategories(&self, lcid: u32) -> windows_core::Result<IEnumCATEGORYINFO> {
        self.not_implemented()
    }
    fn GetCategoryDesc(&self, rcatid: *const windows_core::GUID, lcid: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn EnumClassesOfCategories(&self, cimplemented: u32, rgcatidimpl: *const windows_core::GUID, crequired: u32, rgcatidreq: *const windows_core::GUID) -> windows_core::Result<IEnumGUID> {
        self.not_implemented()
    }
    fn IsClassOfCategories(&self, rclsid: *const windows_core::GUID, cimplemented: u32, rgcatidimpl: *const windows_core::GUID, crequired: u32, rgcatidreq: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumImplCategoriesOfClass(&self, rclsid: *const windows_core::GUID) -> windows_core::Result<IEnumGUID> {
        self.not_implemented()
    }
    fn EnumReqCategoriesOfClass(&self, rclsid: *const windows_core::GUID) -> windows_core::Result<IEnumGUID> {
        self.not_implemented()
    }
}

impl ICatRegister_Impl for SystemComContractMock_Impl {
    fn RegisterCategories(&self, ccategories: u32, rgcategoryinfo: *const CATEGORYINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnRegisterCategories(&self, ccategories: u32, rgcatid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterClassImplCategories(&self, rclsid: *const windows_core::GUID, ccategories: u32, rgcatid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnRegisterClassImplCategories(&self, rclsid: *const windows_core::GUID, ccategories: u32, rgcatid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterClassReqCategories(&self, rclsid: *const windows_core::GUID, ccategories: u32, rgcatid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnRegisterClassReqCategories(&self, rclsid: *const windows_core::GUID, ccategories: u32, rgcatid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IChannelHook_Impl for SystemComContractMock_Impl {
    fn ClientGetSize(&self, uextent: *const windows_core::GUID, riid: *const windows_core::GUID, pdatasize: *mut u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ClientFillBuffer(&self, uextent: *const windows_core::GUID, riid: *const windows_core::GUID, pdatasize: *mut u32, pdatabuffer: *const core::ffi::c_void) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ClientNotify(&self, uextent: *const windows_core::GUID, riid: *const windows_core::GUID, cbdatasize: u32, pdatabuffer: *const core::ffi::c_void, ldatarep: u32, hrfault: windows_core::HRESULT) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ServerNotify(&self, uextent: *const windows_core::GUID, riid: *const windows_core::GUID, cbdatasize: u32, pdatabuffer: *const core::ffi::c_void, ldatarep: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ServerGetSize(&self, uextent: *const windows_core::GUID, riid: *const windows_core::GUID, hrfault: windows_core::HRESULT, pdatasize: *mut u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ServerFillBuffer(&self, uextent: *const windows_core::GUID, riid: *const windows_core::GUID, pdatasize: *mut u32, pdatabuffer: *const core::ffi::c_void, hrfault: windows_core::HRESULT) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IClassActivator_Impl for SystemComContractMock_Impl {
    fn GetClassObject(&self, rclsid: *const windows_core::GUID, dwclasscontext: u32, locale: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IClassFactory_Impl for SystemComContractMock_Impl {
    fn CreateInstance(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LockServer(&self, flock: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IClientSecurity_Impl for SystemComContractMock_Impl {
    fn QueryBlanket(&self, pproxy: windows_core::Ref<'_, windows_core::IUnknown>, pauthnsvc: *mut u32, pauthzsvc: *mut u32, pserverprincname: *mut *mut u16, pauthnlevel: *mut RPC_C_AUTHN_LEVEL, pimplevel: *mut RPC_C_IMP_LEVEL, pauthinfo: *mut *mut core::ffi::c_void, pcapabilites: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBlanket(&self, pproxy: windows_core::Ref<'_, windows_core::IUnknown>, dwauthnsvc: u32, dwauthzsvc: u32, pserverprincname: &windows_core::PCWSTR, dwauthnlevel: RPC_C_AUTHN_LEVEL, dwimplevel: RPC_C_IMP_LEVEL, pauthinfo: *const core::ffi::c_void, dwcapabilities: &EOLE_AUTHENTICATION_CAPABILITIES) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyProxy(&self, pproxy: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IComThreadingInfo_Impl for SystemComContractMock_Impl {
    fn GetCurrentApartmentType(&self) -> windows_core::Result<APTTYPE> {
        self.not_implemented()
    }
    fn GetCurrentThreadType(&self) -> windows_core::Result<THDTYPE> {
        self.not_implemented()
    }
    fn GetCurrentLogicalThreadId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetCurrentLogicalThreadId(&self, rguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConnectionPoint_Impl for SystemComContractMock_Impl {
    fn GetConnectionInterface(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetConnectionPointContainer(&self) -> windows_core::Result<IConnectionPointContainer> {
        self.not_implemented()
    }
    fn Advise(&self, punksink: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumConnections(&self) -> windows_core::Result<IEnumConnections> {
        self.not_implemented()
    }
}

impl IConnectionPointContainer_Impl for SystemComContractMock_Impl {
    fn EnumConnectionPoints(&self) -> windows_core::Result<IEnumConnectionPoints> {
        self.not_implemented()
    }
    fn FindConnectionPoint(&self, riid: *const windows_core::GUID) -> windows_core::Result<IConnectionPoint> {
        self.not_implemented()
    }
}

impl IContext_Impl for SystemComContractMock_Impl {
    fn SetProperty(&self, rpolicyid: *const windows_core::GUID, flags: u32, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProperty(&self, rpolicyid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(&self, rguid: *const windows_core::GUID, pflags: *mut u32, ppunk: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumContextProps(&self) -> windows_core::Result<IEnumContextProps> {
        self.not_implemented()
    }
}

impl IContextCallback_Impl for SystemComContractMock_Impl {
    fn ContextCallback(&self, pfncallback: PFNCONTEXTCALL, pparam: *const ComCallData, riid: *const windows_core::GUID, imethod: i32, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataAdviseHolder_Impl for SystemComContractMock_Impl {
    fn Advise(&self, pdataobject: windows_core::Ref<'_, IDataObject>, pfetc: *const FORMATETC, advf: u32, padvise: windows_core::Ref<'_, IAdviseSink>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwconnection: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumAdvise(&self) -> windows_core::Result<IEnumSTATDATA> {
        self.not_implemented()
    }
    fn SendOnDataChange(&self, pdataobject: windows_core::Ref<'_, IDataObject>, dwreserved: u32, advf: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataObject_Impl for SystemComContractMock_Impl {
    fn GetData(&self, pformatetcin: *const FORMATETC) -> windows_core::Result<STGMEDIUM> {
        self.not_implemented()
    }
    fn GetDataHere(&self, pformatetc: *const FORMATETC, pmedium: *mut STGMEDIUM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryGetData(&self, pformatetc: *const FORMATETC) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetCanonicalFormatEtc(&self, pformatectin: *const FORMATETC, pformatetcout: *mut FORMATETC) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetData(&self, pformatetc: *const FORMATETC, pmedium: *const STGMEDIUM, frelease: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumFormatEtc(&self, dwdirection: u32) -> windows_core::Result<IEnumFORMATETC> {
        self.not_implemented()
    }
    fn DAdvise(&self, pformatetc: *const FORMATETC, advf: u32, padvsink: windows_core::Ref<'_, IAdviseSink>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DUnadvise(&self, dwconnection: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumDAdvise(&self) -> windows_core::Result<IEnumSTATDATA> {
        self.not_implemented()
    }
}

impl IEnumCATEGORYINFO_Impl for SystemComContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut CATEGORYINFO, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumCATEGORYINFO> {
        self.not_implemented()
    }
}

impl IEnumConnectionPoints_Impl for SystemComContractMock_Impl {
    fn Next(&self, cconnections: u32, ppcp: *mut Option<IConnectionPoint>, pcfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, cconnections: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumConnectionPoints> {
        self.not_implemented()
    }
}

impl IEnumConnections_Impl for SystemComContractMock_Impl {
    fn Next(&self, cconnections: u32, rgcd: *mut CONNECTDATA, pcfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, cconnections: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumConnections> {
        self.not_implemented()
    }
}

impl IEnumContextProps_Impl for SystemComContractMock_Impl {
    fn Next(&self, celt: u32, pcontextproperties: *mut ContextProperty, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumContextProps> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumFORMATETC_Impl for SystemComContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut FORMATETC, pceltfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumFORMATETC> {
        self.not_implemented()
    }
}

impl IEnumGUID_Impl for SystemComContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut windows_core::GUID, pceltfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celt: u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumGUID> {
        self.not_implemented()
    }
}

impl IEnumMoniker_Impl for SystemComContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<IMoniker>, pceltfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celt: u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumMoniker> {
        self.not_implemented()
    }
}

impl IEnumSTATDATA_Impl for SystemComContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut STATDATA, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSTATDATA> {
        self.not_implemented()
    }
}

impl IEnumString_Impl for SystemComContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut windows_core::PWSTR, pceltfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celt: u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumString> {
        self.not_implemented()
    }
}

impl IEnumUnknown_Impl for SystemComContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<windows_core::IUnknown>, pceltfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumUnknown> {
        self.not_implemented()
    }
}

impl IErrorInfo_Impl for SystemComContractMock_Impl {
    fn GetGUID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetSource(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetHelpFile(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetHelpContext(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IErrorLog_Impl for SystemComContractMock_Impl {
    fn AddError(&self, pszpropname: &windows_core::PCWSTR, pexcepinfo: *const EXCEPINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExternalConnection_Impl for SystemComContractMock_Impl {
    fn AddConnection(&self, extconn: u32, reserved: u32) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn ReleaseConnection(&self, extconn: u32, reserved: u32, flastreleasecloses: windows_core::BOOL) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IForegroundTransfer_Impl for SystemComContractMock_Impl {
    fn AllowForegroundTransfer(&self, lpvreserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGlobalInterfaceTable_Impl for SystemComContractMock_Impl {
    fn RegisterInterfaceInGlobal(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RevokeInterfaceFromGlobal(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInterfaceFromGlobal(&self, dwcookie: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGlobalOptions_Impl for SystemComContractMock_Impl {
    fn Set(&self, dwproperty: GLOBALOPT_PROPERTIES, dwvalue: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Query(&self, dwproperty: GLOBALOPT_PROPERTIES) -> windows_core::Result<usize> {
        self.not_implemented()
    }
}

impl IInitializeSpy_Impl for SystemComContractMock_Impl {
    fn PreInitialize(&self, dwcoinit: u32, dwcurthreadaptrefs: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostInitialize(&self, hrcoinit: windows_core::HRESULT, dwcoinit: u32, dwnewthreadaptrefs: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreUninitialize(&self, dwcurthreadaptrefs: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostUninitialize(&self, dwnewthreadaptrefs: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInternalUnknown_Impl for SystemComContractMock_Impl {
    fn QueryInternalInterface(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMachineGlobalObjectTable_Impl for SystemComContractMock_Impl {
    fn RegisterObject(&self, clsid: *const windows_core::GUID, identifier: &windows_core::PCWSTR, object: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<MachineGlobalObjectTableRegistrationToken> {
        self.not_implemented()
    }
    fn GetObject(&self, clsid: *const windows_core::GUID, identifier: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RevokeObject(&self, token: MachineGlobalObjectTableRegistrationToken) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMalloc_Impl for SystemComContractMock_Impl {
    fn Alloc(&self, cb: usize) -> *mut core::ffi::c_void {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Realloc(&self, pv: *const core::ffi::c_void, cb: usize) -> *mut core::ffi::c_void {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Free(&self, pv: *const core::ffi::c_void) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn GetSize(&self, pv: *const core::ffi::c_void) -> usize {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn DidAlloc(&self, pv: *const core::ffi::c_void) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn HeapMinimize(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMallocSpy_Impl for SystemComContractMock_Impl {
    fn PreAlloc(&self, cbrequest: usize) -> usize {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn PostAlloc(&self, pactual: *const core::ffi::c_void) -> *mut core::ffi::c_void {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn PreFree(&self, prequest: *const core::ffi::c_void, fspyed: windows_core::BOOL) -> *mut core::ffi::c_void {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn PostFree(&self, fspyed: windows_core::BOOL) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PreRealloc(&self, prequest: *const core::ffi::c_void, cbrequest: usize, ppnewrequest: *mut *mut core::ffi::c_void, fspyed: windows_core::BOOL) -> usize {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn PostRealloc(&self, pactual: *const core::ffi::c_void, fspyed: windows_core::BOOL) -> *mut core::ffi::c_void {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn PreGetSize(&self, prequest: *const core::ffi::c_void, fspyed: windows_core::BOOL) -> *mut core::ffi::c_void {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn PostGetSize(&self, cbactual: usize, fspyed: windows_core::BOOL) -> usize {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn PreDidAlloc(&self, prequest: *const core::ffi::c_void, fspyed: windows_core::BOOL) -> *mut core::ffi::c_void {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn PostDidAlloc(&self, prequest: *const core::ffi::c_void, fspyed: windows_core::BOOL, factual: i32) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn PreHeapMinimize(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn PostHeapMinimize(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IMoniker_Impl for SystemComContractMock_Impl {
    fn BindToObject(&self, pbc: windows_core::Ref<'_, IBindCtx>, pmktoleft: windows_core::Ref<'_, IMoniker>, riidresult: *const windows_core::GUID, ppvresult: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BindToStorage(&self, pbc: windows_core::Ref<'_, IBindCtx>, pmktoleft: windows_core::Ref<'_, IMoniker>, riid: *const windows_core::GUID, ppvobj: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reduce(&self, pbc: windows_core::Ref<'_, IBindCtx>, dwreducehowfar: u32, ppmktoleft: windows_core::OutRef<'_, IMoniker>, ppmkreduced: windows_core::OutRef<'_, IMoniker>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ComposeWith(&self, pmkright: windows_core::Ref<'_, IMoniker>, fonlyifnotgeneric: windows_core::BOOL) -> windows_core::Result<IMoniker> {
        self.not_implemented()
    }
    fn Enum(&self, fforward: windows_core::BOOL) -> windows_core::Result<IEnumMoniker> {
        self.not_implemented()
    }
    fn IsEqual(&self, pmkothermoniker: windows_core::Ref<'_, IMoniker>) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Hash(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsRunning(&self, pbc: windows_core::Ref<'_, IBindCtx>, pmktoleft: windows_core::Ref<'_, IMoniker>, pmknewlyrunning: windows_core::Ref<'_, IMoniker>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTimeOfLastChange(&self, pbc: windows_core::Ref<'_, IBindCtx>, pmktoleft: windows_core::Ref<'_, IMoniker>) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn Inverse(&self) -> windows_core::Result<IMoniker> {
        self.not_implemented()
    }
    fn CommonPrefixWith(&self, pmkother: windows_core::Ref<'_, IMoniker>) -> windows_core::Result<IMoniker> {
        self.not_implemented()
    }
    fn RelativePathTo(&self, pmkother: windows_core::Ref<'_, IMoniker>) -> windows_core::Result<IMoniker> {
        self.not_implemented()
    }
    fn GetDisplayName(&self, pbc: windows_core::Ref<'_, IBindCtx>, pmktoleft: windows_core::Ref<'_, IMoniker>) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn ParseDisplayName(&self, pbc: windows_core::Ref<'_, IBindCtx>, pmktoleft: windows_core::Ref<'_, IMoniker>, pszdisplayname: &windows_core::PCWSTR, pcheaten: *mut u32, ppmkout: windows_core::OutRef<'_, IMoniker>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSystemMoniker(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IPersistStream_Impl for SystemComContractMock_Impl {
    fn IsDirty(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Load(&self, pstm: windows_core::Ref<'_, IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self, pstm: windows_core::Ref<'_, IStream>, fcleardirty: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSizeMax(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IPersist_Impl for SystemComContractMock_Impl {
    fn GetClassID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IMultiQI_Impl for SystemComContractMock_Impl {
    fn QueryMultipleInterfaces(&self, cmqis: u32, pmqis: *mut MULTI_QI) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOplockStorage_Impl for SystemComContractMock_Impl {
    fn CreateStorageEx(&self, pwcsname: &windows_core::PCWSTR, grfmode: u32, stgfmt: u32, grfattrs: u32, riid: *const windows_core::GUID, ppstgopen: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenStorageEx(&self, pwcsname: &windows_core::PCWSTR, grfmode: u32, stgfmt: u32, grfattrs: u32, riid: *const windows_core::GUID, ppstgopen: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPSFactoryBuffer_Impl for SystemComContractMock_Impl {
    fn CreateProxy(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, ppproxy: windows_core::OutRef<'_, IRpcProxyBuffer>, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateStub(&self, riid: *const windows_core::GUID, punkserver: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<IRpcStubBuffer> {
        self.not_implemented()
    }
}

impl IPersistFile_Impl for SystemComContractMock_Impl {
    fn IsDirty(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Load(&self, pszfilename: &windows_core::PCWSTR, dwmode: STGM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self, pszfilename: &windows_core::PCWSTR, fremember: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveCompleted(&self, pszfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurFile(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IPersistMemory_Impl for SystemComContractMock_Impl {
    fn IsDirty(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Load(&self, pmem: *const core::ffi::c_void, cbsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self, pmem: *mut core::ffi::c_void, fcleardirty: windows_core::BOOL, cbsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSizeMax(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn InitNew(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPersistStreamInit_Impl for SystemComContractMock_Impl {
    fn IsDirty(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Load(&self, pstm: windows_core::Ref<'_, IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self, pstm: windows_core::Ref<'_, IStream>, fcleardirty: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSizeMax(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn InitNew(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPipeByte_Impl for SystemComContractMock_Impl {
    fn Pull(&self, buf: *mut u8, crequest: u32, pcreturned: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Push(&self, buf: *const u8, csent: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPipeDouble_Impl for SystemComContractMock_Impl {
    fn Pull(&self, buf: *mut f64, crequest: u32, pcreturned: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Push(&self, buf: *const f64, csent: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPipeLong_Impl for SystemComContractMock_Impl {
    fn Pull(&self, buf: *mut i32, crequest: u32, pcreturned: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Push(&self, buf: *const i32, csent: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IProcessInitControl_Impl for SystemComContractMock_Impl {
    fn ResetInitializerTimeout(&self, dwsecondsremaining: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IProcessLock_Impl for SystemComContractMock_Impl {
    fn AddRefOnProcess(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn ReleaseRefOnProcess(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IProgressNotify_Impl for SystemComContractMock_Impl {
    fn OnProgress(&self, dwprogresscurrent: u32, dwprogressmaximum: u32, faccurate: windows_core::BOOL, fowner: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IROTData_Impl for SystemComContractMock_Impl {
    fn GetComparisonData(&self, pbdata: *mut u8, cbmax: u32, pcbdata: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IReleaseMarshalBuffers_Impl for SystemComContractMock_Impl {
    fn ReleaseMarshalBuffer(&self, pmsg: *mut RPCOLEMESSAGE, dwflags: u32, pchnl: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRpcChannelBuffer3_Impl for SystemComContractMock_Impl {
    fn Send(&self, pmsg: *mut RPCOLEMESSAGE, pulstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Receive(&self, pmsg: *mut RPCOLEMESSAGE, ulsize: u32, pulstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cancel(&self, pmsg: *mut RPCOLEMESSAGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCallContext(&self, pmsg: *const RPCOLEMESSAGE, riid: *const windows_core::GUID, pinterface: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDestCtxEx(&self, pmsg: *const RPCOLEMESSAGE, pdwdestcontext: *mut u32, ppvdestcontext: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetState(&self, pmsg: *const RPCOLEMESSAGE) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RegisterAsync(&self, pmsg: *mut RPCOLEMESSAGE, pasyncmgr: windows_core::Ref<'_, IAsyncManager>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRpcHelper_Impl for SystemComContractMock_Impl {
    fn GetDCOMProtocolVersion(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetIIDFromOBJREF(&self, pobjref: *const core::ffi::c_void) -> windows_core::Result<*mut windows_core::GUID> {
        self.not_implemented()
    }
}

impl IRpcOptions_Impl for SystemComContractMock_Impl {
    fn Set(&self, pprx: windows_core::Ref<'_, windows_core::IUnknown>, dwproperty: RPCOPT_PROPERTIES, dwvalue: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Query(&self, pprx: windows_core::Ref<'_, windows_core::IUnknown>, dwproperty: RPCOPT_PROPERTIES) -> windows_core::Result<usize> {
        self.not_implemented()
    }
}

impl IRpcProxyBuffer_Impl for SystemComContractMock_Impl {
    fn Connect(&self, prpcchannelbuffer: windows_core::Ref<'_, IRpcChannelBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IRpcStubBuffer_Impl for SystemComContractMock_Impl {
    fn Connect(&self, punkserver: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Invoke(&self, _prpcmsg: *mut RPCOLEMESSAGE, _prpcchannelbuffer: windows_core::Ref<'_, IRpcChannelBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsIIDSupported(&self, riid: *const windows_core::GUID) -> Option<IRpcStubBuffer> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn CountRefs(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn DebugServerQueryInterface(&self, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DebugServerRelease(&self, pv: *const core::ffi::c_void) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IRpcSyntaxNegotiate_Impl for SystemComContractMock_Impl {
    fn NegotiateSyntax(&self, pmsg: *mut RPCOLEMESSAGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRunnableObject_Impl for SystemComContractMock_Impl {
    fn GetRunningClass(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Run(&self, pbc: windows_core::Ref<'_, IBindCtx>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRunning(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn LockRunning(&self, flock: windows_core::BOOL, flastunlockcloses: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetContainedObject(&self, fcontained: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRunningObjectTable_Impl for SystemComContractMock_Impl {
    fn Register(&self, grfflags: ROT_FLAGS, punkobject: windows_core::Ref<'_, windows_core::IUnknown>, pmkobjectname: windows_core::Ref<'_, IMoniker>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Revoke(&self, dwregister: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRunning(&self, pmkobjectname: windows_core::Ref<'_, IMoniker>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObject(&self, pmkobjectname: windows_core::Ref<'_, IMoniker>) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn NoteChangeTime(&self, dwregister: u32, pfiletime: *const windows::Win32::Foundation::FILETIME) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTimeOfLastChange(&self, pmkobjectname: windows_core::Ref<'_, IMoniker>) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn EnumRunning(&self) -> windows_core::Result<IEnumMoniker> {
        self.not_implemented()
    }
}

impl IServerSecurity_Impl for SystemComContractMock_Impl {
    fn QueryBlanket(&self, pauthnsvc: *mut u32, pauthzsvc: *mut u32, pserverprincname: *mut *mut u16, pauthnlevel: *mut u32, pimplevel: *mut u32, pprivs: *mut *mut core::ffi::c_void, pcapabilities: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImpersonateClient(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RevertToSelf(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsImpersonating(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IServiceProvider_Impl for SystemComContractMock_Impl {
    fn QueryService(&self, guidservice: *const windows_core::GUID, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStdMarshalInfo_Impl for SystemComContractMock_Impl {
    fn GetClassForHandler(&self, dwdestcontext: u32, pvdestcontext: *const core::ffi::c_void) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl ISupportErrorInfo_Impl for SystemComContractMock_Impl {
    fn InterfaceSupportsErrorInfo(&self, riid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISurrogate_Impl for SystemComContractMock_Impl {
    fn LoadDllServer(&self, clsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeSurrogate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISurrogateService_Impl for SystemComContractMock_Impl {
    fn Init(&self, rguidprocessid: *const windows_core::GUID, pprocesslock: windows_core::Ref<'_, IProcessLock>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn ApplicationLaunch(&self, rguidapplid: *const windows_core::GUID, apptype: ApplicationType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplicationFree(&self, rguidapplid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CatalogRefresh(&self, ulreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessShutdown(&self, shutdowntype: ShutdownType) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISynchronize_Impl for SystemComContractMock_Impl {
    fn Wait(&self, dwflags: u32, dwmilliseconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Signal(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISynchronizeContainer_Impl for SystemComContractMock_Impl {
    fn AddSynchronize(&self, psync: windows_core::Ref<'_, ISynchronize>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitMultiple(&self, dwflags: u32, dwtimeout: u32) -> windows_core::Result<ISynchronize> {
        self.not_implemented()
    }
}

impl ISynchronizeEvent_Impl for SystemComContractMock_Impl {
    fn SetEventHandle(&self, ph: *const windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISynchronizeHandle_Impl for SystemComContractMock_Impl {
    fn GetHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
}

impl ISynchronizeMutex_Impl for SystemComContractMock_Impl {
    fn ReleaseMutex(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITimeAndNoticeControl_Impl for SystemComContractMock_Impl {
    fn SuppressChanges(&self, res1: u32, res2: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITypeComp_Impl for SystemComContractMock_Impl {
    fn Bind(&self, szname: &windows_core::PCWSTR, lhashval: u32, wflags: u16, pptinfo: windows_core::OutRef<'_, ITypeInfo>, pdesckind: *mut DESCKIND, pbindptr: *mut BINDPTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BindType(&self, szname: &windows_core::PCWSTR, lhashval: u32, pptinfo: windows_core::OutRef<'_, ITypeInfo>, pptcomp: windows_core::OutRef<'_, ITypeComp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITypeInfo_Impl for SystemComContractMock_Impl {
    fn GetTypeAttr(&self) -> windows_core::Result<*mut TYPEATTR> {
        self.not_implemented()
    }
    fn GetTypeComp(&self) -> windows_core::Result<ITypeComp> {
        self.not_implemented()
    }
    fn GetFuncDesc(&self, index: u32) -> windows_core::Result<*mut FUNCDESC> {
        self.not_implemented()
    }
    fn GetVarDesc(&self, index: u32) -> windows_core::Result<*mut VARDESC> {
        self.not_implemented()
    }
    fn GetNames(&self, memid: i32, rgbstrnames: *mut windows_core::BSTR, cmaxnames: u32, pcnames: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRefTypeOfImplType(&self, index: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetImplTypeFlags(&self, index: u32) -> windows_core::Result<IMPLTYPEFLAGS> {
        self.not_implemented()
    }
    fn GetIDsOfNames(&self, rgsznames: *const windows_core::PCWSTR, cnames: u32, pmemid: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Invoke(&self, pvinstance: *const core::ffi::c_void, memid: i32, wflags: DISPATCH_FLAGS, pdispparams: *mut DISPPARAMS, pvarresult: *mut windows::Win32::System::Variant::VARIANT, pexcepinfo: *mut EXCEPINFO, puargerr: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDocumentation(&self, memid: i32, pbstrname: *mut windows_core::BSTR, pbstrdocstring: *mut windows_core::BSTR, pdwhelpcontext: *mut u32, pbstrhelpfile: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDllEntry(&self, memid: i32, invkind: INVOKEKIND, pbstrdllname: *mut windows_core::BSTR, pbstrname: *mut windows_core::BSTR, pwordinal: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRefTypeInfo(&self, hreftype: u32) -> windows_core::Result<ITypeInfo> {
        self.not_implemented()
    }
    fn AddressOfMember(&self, memid: i32, invkind: INVOKEKIND, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateInstance(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, ppvobj: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMops(&self, memid: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetContainingTypeLib(&self, pptlib: windows_core::OutRef<'_, ITypeLib>, pindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseTypeAttr(&self, ptypeattr: *const TYPEATTR) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ReleaseFuncDesc(&self, pfuncdesc: *const FUNCDESC) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn ReleaseVarDesc(&self, pvardesc: *const VARDESC) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ITypeInfo2_Impl for SystemComContractMock_Impl {
    fn GetTypeKind(&self) -> windows_core::Result<TYPEKIND> {
        self.not_implemented()
    }
    fn GetTypeFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFuncIndexOfMemId(&self, memid: i32, invkind: INVOKEKIND) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetVarIndexOfMemId(&self, memid: i32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCustData(&self, guid: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetFuncCustData(&self, index: u32, guid: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetParamCustData(&self, indexfunc: u32, indexparam: u32, guid: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetVarCustData(&self, index: u32, guid: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetImplTypeCustData(&self, index: u32, guid: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetDocumentation2(&self, memid: i32, lcid: u32, pbstrhelpstring: *mut windows_core::BSTR, pdwhelpstringcontext: *mut u32, pbstrhelpstringdll: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllCustData(&self) -> windows_core::Result<CUSTDATA> {
        self.not_implemented()
    }
    fn GetAllFuncCustData(&self, index: u32) -> windows_core::Result<CUSTDATA> {
        self.not_implemented()
    }
    fn GetAllParamCustData(&self, indexfunc: u32, indexparam: u32) -> windows_core::Result<CUSTDATA> {
        self.not_implemented()
    }
    fn GetAllVarCustData(&self, index: u32) -> windows_core::Result<CUSTDATA> {
        self.not_implemented()
    }
    fn GetAllImplTypeCustData(&self, index: u32) -> windows_core::Result<CUSTDATA> {
        self.not_implemented()
    }
}

impl ITypeLib_Impl for SystemComContractMock_Impl {
    fn GetTypeInfoCount(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetTypeInfo(&self, index: u32) -> windows_core::Result<ITypeInfo> {
        self.not_implemented()
    }
    fn GetTypeInfoType(&self, index: u32) -> windows_core::Result<TYPEKIND> {
        self.not_implemented()
    }
    fn GetTypeInfoOfGuid(&self, guid: *const windows_core::GUID) -> windows_core::Result<ITypeInfo> {
        self.not_implemented()
    }
    fn GetLibAttr(&self) -> windows_core::Result<*mut TLIBATTR> {
        self.not_implemented()
    }
    fn GetTypeComp(&self) -> windows_core::Result<ITypeComp> {
        self.not_implemented()
    }
    fn GetDocumentation(&self, index: i32, pbstrname: *mut windows_core::BSTR, pbstrdocstring: *mut windows_core::BSTR, pdwhelpcontext: *mut u32, pbstrhelpfile: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsName(&self, sznamebuf: windows_core::PWSTR, lhashval: u32, pfname: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindName(&self, sznamebuf: windows_core::PWSTR, lhashval: u32, pptinfo: windows_core::OutRef<'_, ITypeInfo>, rgmemid: *mut i32, pcfound: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseTLibAttr(&self, ptlibattr: *const TLIBATTR) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ITypeLib2_Impl for SystemComContractMock_Impl {
    fn GetCustData(&self, guid: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetLibStatistics(&self, pcuniquenames: *mut u32, pcchuniquenames: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDocumentation2(&self, index: i32, lcid: u32, pbstrhelpstring: *mut windows_core::BSTR, pdwhelpstringcontext: *mut u32, pbstrhelpstringdll: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllCustData(&self) -> windows_core::Result<CUSTDATA> {
        self.not_implemented()
    }
}

impl ITypeLibRegistration_Impl for SystemComContractMock_Impl {
    fn GetGuid(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetVersion(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetLcid(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetWin32Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetWin64Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetHelpDir(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITypeLibRegistrationReader_Impl for SystemComContractMock_Impl {
    fn EnumTypeLibRegistrations(&self) -> windows_core::Result<IEnumUnknown> {
        self.not_implemented()
    }
}

impl IUri_Impl for SystemComContractMock_Impl {
    fn GetPropertyBSTR(&self, uriprop: Uri_PROPERTY, pbstrproperty: *mut windows_core::BSTR, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyLength(&self, uriprop: Uri_PROPERTY, pcchproperty: *mut u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyDWORD(&self, uriprop: Uri_PROPERTY, pdwproperty: *mut u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HasProperty(&self, uriprop: Uri_PROPERTY) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetAbsoluteUri(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetAuthority(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDisplayUri(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDomain(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetExtension(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetFragment(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetHost(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPassword(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPathAndQuery(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetQuery(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRawUri(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSchemeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetUserInfo(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetUserName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetHostType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPort(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetScheme(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetZone(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProperties(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsEqual(&self, puri: windows_core::Ref<'_, IUri>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IUriBuilder_Impl for SystemComContractMock_Impl {
    fn CreateUriSimple(&self, dwallowencodingpropertymask: u32, dwreserved: usize) -> windows_core::Result<IUri> {
        self.not_implemented()
    }
    fn CreateUri(&self, dwcreateflags: u32, dwallowencodingpropertymask: u32, dwreserved: usize) -> windows_core::Result<IUri> {
        self.not_implemented()
    }
    fn CreateUriWithFlags(&self, dwcreateflags: u32, dwuribuilderflags: u32, dwallowencodingpropertymask: u32, dwreserved: usize) -> windows_core::Result<IUri> {
        self.not_implemented()
    }
    fn GetIUri(&self) -> windows_core::Result<IUri> {
        self.not_implemented()
    }
    fn SetIUri(&self, piuri: windows_core::Ref<'_, IUri>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFragment(&self, pcchfragment: *mut u32, ppwzfragment: *mut windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHost(&self, pcchhost: *mut u32, ppwzhost: *mut windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPassword(&self, pcchpassword: *mut u32, ppwzpassword: *mut windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPath(&self, pcchpath: *mut u32, ppwzpath: *mut windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPort(&self, pfhasport: *mut windows_core::BOOL, pdwport: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetQuery(&self, pcchquery: *mut u32, ppwzquery: *mut windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSchemeName(&self, pcchschemename: *mut u32, ppwzschemename: *mut windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUserName(&self, pcchusername: *mut u32, ppwzusername: *mut windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFragment(&self, pwznewvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHost(&self, pwznewvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPassword(&self, pwznewvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPath(&self, pwznewvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPort(&self, fhasport: windows_core::BOOL, dwnewvalue: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQuery(&self, pwznewvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSchemeName(&self, pwznewvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUserName(&self, pwznewvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProperties(&self, dwpropertymask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HasBeenModified(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IUrlMon_Impl for SystemComContractMock_Impl {
    fn AsyncGetClassBits(&self, rclsid: *const windows_core::GUID, psztype: &windows_core::PCWSTR, pszext: &windows_core::PCWSTR, dwfileversionms: u32, dwfileversionls: u32, pszcodebase: &windows_core::PCWSTR, pbc: windows_core::Ref<'_, IBindCtx>, dwclasscontext: u32, riid: *const windows_core::GUID, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWaitMultiple_Impl for SystemComContractMock_Impl {
    fn WaitMultiple(&self, timeout: u32) -> windows_core::Result<ISynchronize> {
        self.not_implemented()
    }
    fn AddSynchronize(&self, psync: windows_core::Ref<'_, ISynchronize>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn system_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(SystemComContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<AsyncIAdviseSink>();
            let _ = (interface.vtable().Begin_OnDataChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_OnDataChange)(interface.as_raw());
            let _ = (interface.vtable().Begin_OnViewChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_OnViewChange)(interface.as_raw());
            let _ = (interface.vtable().Begin_OnRename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_OnRename)(interface.as_raw());
            let _ = (interface.vtable().Begin_OnSave)(interface.as_raw());
            let _ = (interface.vtable().Finish_OnSave)(interface.as_raw());
            let _ = (interface.vtable().Begin_OnClose)(interface.as_raw());
            let _ = (interface.vtable().Finish_OnClose)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<AsyncIAdviseSink2>();
            let _ = (interface.vtable().Begin_OnLinkSrcChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_OnLinkSrcChange)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<AsyncIMultiQI>();
            let _ = (interface.vtable().Begin_QueryMultipleInterfaces)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_QueryMultipleInterfaces)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<AsyncIPipeByte>();
            let _ = (interface.vtable().Begin_Pull)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_Pull)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Begin_Push)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_Push)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<AsyncIPipeDouble>();
            let _ = (interface.vtable().Begin_Pull)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_Pull)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Begin_Push)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_Push)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<AsyncIPipeLong>();
            let _ = (interface.vtable().Begin_Pull)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_Pull)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Begin_Push)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Finish_Push)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<AsyncIUnknown>();
            let _ = (interface.vtable().Begin_QueryInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_QueryInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Begin_AddRef)(interface.as_raw());
            let _ = (interface.vtable().Finish_AddRef)(interface.as_raw());
            let _ = (interface.vtable().Begin_Release)(interface.as_raw());
            let _ = (interface.vtable().Finish_Release)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IActivationFilter>();
            let _ = (interface.vtable().HandleActivation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAddrExclusionControl>();
            let _ = (interface.vtable().GetCurrentAddrExclusionList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateAddrExclusionList)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAddrTrackingControl>();
            let _ = (interface.vtable().EnableCOMDynamicAddrTracking)(interface.as_raw());
            let _ = (interface.vtable().DisableCOMDynamicAddrTracking)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAdviseSink>();
            let _ = (interface.vtable().OnDataChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnViewChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnRename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnSave)(interface.as_raw());
            let _ = (interface.vtable().OnClose)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAdviseSink2>();
            let _ = (interface.vtable().OnLinkSrcChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAsyncManager>();
            let _ = (interface.vtable().CompleteCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCallContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAsyncRpcChannelBuffer>();
            let _ = (interface.vtable().Send)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Receive)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDestCtxEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRpcChannelBuffer2>();
            let _ = (interface.vtable().GetProtocolVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRpcChannelBuffer>();
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SendReceive)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FreeBuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDestCtx)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsConnected)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAuthenticate>();
            let _ = (interface.vtable().Authenticate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAuthenticateEx>();
            let _ = (interface.vtable().AuthenticateEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBindCtx>();
            let _ = (interface.vtable().RegisterObjectBound)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RevokeObjectBound)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseBoundObjects)(interface.as_raw());
            let _ = (interface.vtable().SetBindOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBindOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRunningObjectTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterObjectParam)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectParam)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumObjectParam)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RevokeObjectParam)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBindHost>();
            let _ = (interface.vtable().CreateMoniker)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MonikerBindToStorage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MonikerBindToObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBindStatusCallback>();
            let _ = (interface.vtable().OnStartBinding)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnLowResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnProgress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnStopBinding)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBindInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDataAvailable)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnObjectAvailable)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBindStatusCallbackEx>();
            let _ = (interface.vtable().GetBindInfoEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBinding>();
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().Suspend)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBindResult)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBlockingLock>();
            let _ = (interface.vtable().Lock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unlock)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICallFactory>();
            let _ = (interface.vtable().CreateCall)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICancelMethodCalls>();
            let _ = (interface.vtable().Cancel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TestCancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICatInformation>();
            let _ = (interface.vtable().EnumCategories)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCategoryDesc)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumClassesOfCategories)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsClassOfCategories)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumImplCategoriesOfClass)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumReqCategoriesOfClass)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICatRegister>();
            let _ = (interface.vtable().RegisterCategories)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnRegisterCategories)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterClassImplCategories)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnRegisterClassImplCategories)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterClassReqCategories)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnRegisterClassReqCategories)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IChannelHook>();
            let _ = (interface.vtable().ClientGetSize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClientFillBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClientNotify)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ServerNotify)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ServerGetSize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ServerFillBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IClassActivator>();
            let _ = (interface.vtable().GetClassObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IClassFactory>();
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LockServer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IClientSecurity>();
            let _ = (interface.vtable().QueryBlanket)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBlanket)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyProxy)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IComThreadingInfo>();
            let _ = (interface.vtable().GetCurrentApartmentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentLogicalThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentLogicalThreadId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IConnectionPoint>();
            let _ = (interface.vtable().GetConnectionInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnectionPointContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumConnections)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IConnectionPointContainer>();
            let _ = (interface.vtable().EnumConnectionPoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindConnectionPoint)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IContext>();
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumContextProps)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContextCallback>();
            let _ = (interface.vtable().ContextCallback)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataAdviseHolder>();
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumAdvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendOnDataChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataObject>();
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDataHere)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryGetData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCanonicalFormatEtc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumFormatEtc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DAdvise)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DUnadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumDAdvise)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumCATEGORYINFO>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumConnectionPoints>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumConnections>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumContextProps>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumFORMATETC>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumGUID>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumMoniker>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSTATDATA>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumString>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumUnknown>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IErrorInfo>();
            let _ = (interface.vtable().GetGUID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHelpFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHelpContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IErrorLog>();
            let _ = (interface.vtable().AddError)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IExternalConnection>();
            let _ = (interface.vtable().AddConnection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseConnection)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IForegroundTransfer>();
            let _ = (interface.vtable().AllowForegroundTransfer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGlobalInterfaceTable>();
            let _ = (interface.vtable().RegisterInterfaceInGlobal)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RevokeInterfaceFromGlobal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInterfaceFromGlobal)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGlobalOptions>();
            let _ = (interface.vtable().Set)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Query)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInitializeSpy>();
            let _ = (interface.vtable().PreInitialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PostInitialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreUninitialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostUninitialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternalUnknown>();
            let _ = (interface.vtable().QueryInternalInterface)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMachineGlobalObjectTable>();
            let _ = (interface.vtable().RegisterObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RevokeObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMalloc>();
            let _ = (interface.vtable().Alloc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Realloc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Free)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DidAlloc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HeapMinimize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMallocSpy>();
            let _ = (interface.vtable().PreAlloc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostAlloc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PreFree)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PostFree)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PreRealloc)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PostRealloc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PreGetSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PostGetSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PreDidAlloc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PostDidAlloc)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreHeapMinimize)(interface.as_raw());
            let _ = (interface.vtable().PostHeapMinimize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMoniker>();
            let _ = (interface.vtable().BindToObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BindToStorage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reduce)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ComposeWith)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Enum)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsEqual)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Hash)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRunning)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTimeOfLastChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Inverse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommonPrefixWith)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RelativePathTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisplayName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ParseDisplayName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsSystemMoniker)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistStream>();
            let _ = (interface.vtable().IsDirty)(interface.as_raw());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSizeMax)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersist>();
            let _ = (interface.vtable().GetClassID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultiQI>();
            let _ = (interface.vtable().QueryMultipleInterfaces)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOplockStorage>();
            let _ = (interface.vtable().CreateStorageEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenStorageEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPSFactoryBuffer>();
            let _ = (interface.vtable().CreateProxy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateStub)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistFile>();
            let _ = (interface.vtable().IsDirty)(interface.as_raw());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveCompleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurFile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistMemory>();
            let _ = (interface.vtable().IsDirty)(interface.as_raw());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSizeMax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitNew)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPersistStreamInit>();
            let _ = (interface.vtable().IsDirty)(interface.as_raw());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSizeMax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitNew)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPipeByte>();
            let _ = (interface.vtable().Pull)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Push)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPipeDouble>();
            let _ = (interface.vtable().Pull)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Push)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPipeLong>();
            let _ = (interface.vtable().Pull)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Push)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProcessInitControl>();
            let _ = (interface.vtable().ResetInitializerTimeout)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProcessLock>();
            let _ = (interface.vtable().AddRefOnProcess)(interface.as_raw());
            let _ = (interface.vtable().ReleaseRefOnProcess)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IProgressNotify>();
            let _ = (interface.vtable().OnProgress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IROTData>();
            let _ = (interface.vtable().GetComparisonData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IReleaseMarshalBuffers>();
            let _ = (interface.vtable().ReleaseMarshalBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRpcChannelBuffer3>();
            let _ = (interface.vtable().Send)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Receive)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCallContext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDestCtxEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterAsync)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRpcHelper>();
            let _ = (interface.vtable().GetDCOMProtocolVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIIDFromOBJREF)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRpcOptions>();
            let _ = (interface.vtable().Set)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Query)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRpcProxyBuffer>();
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRpcStubBuffer>();
            let _ = (interface.vtable().Connect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsIIDSupported)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CountRefs)(interface.as_raw());
            let _ = (interface.vtable().DebugServerQueryInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DebugServerRelease)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRpcSyntaxNegotiate>();
            let _ = (interface.vtable().NegotiateSyntax)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRunnableObject>();
            let _ = (interface.vtable().GetRunningClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Run)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRunning)(interface.as_raw());
            let _ = (interface.vtable().LockRunning)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetContainedObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRunningObjectTable>();
            let _ = (interface.vtable().Register)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Revoke)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRunning)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NoteChangeTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTimeOfLastChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumRunning)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISequentialStream>();
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IServerSecurity>();
            let _ = (interface.vtable().QueryBlanket)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ImpersonateClient)(interface.as_raw());
            let _ = (interface.vtable().RevertToSelf)(interface.as_raw());
            let _ = (interface.vtable().IsImpersonating)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IServiceProvider>();
            let _ = (interface.vtable().QueryService)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStdMarshalInfo>();
            let _ = (interface.vtable().GetClassForHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStream>();
            let _ = (interface.vtable().Seek)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyTo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Revert)(interface.as_raw());
            let _ = (interface.vtable().LockRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Stat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISupportErrorInfo>();
            let _ = (interface.vtable().InterfaceSupportsErrorInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISurrogate>();
            let _ = (interface.vtable().LoadDllServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeSurrogate)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISurrogateService>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ApplicationLaunch)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ApplicationFree)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CatalogRefresh)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProcessShutdown)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISynchronize>();
            let _ = (interface.vtable().Wait)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Signal)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISynchronizeContainer>();
            let _ = (interface.vtable().AddSynchronize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitMultiple)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISynchronizeEvent>();
            let _ = (interface.vtable().SetEventHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISynchronizeHandle>();
            let _ = (interface.vtable().GetHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISynchronizeMutex>();
            let _ = (interface.vtable().ReleaseMutex)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITimeAndNoticeControl>();
            let _ = (interface.vtable().SuppressChanges)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITypeComp>();
            let _ = (interface.vtable().Bind)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BindType)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITypeInfo>();
            let _ = (interface.vtable().GetTypeAttr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeComp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFuncDesc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVarDesc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRefTypeOfImplType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetImplTypeFlags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDocumentation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDllEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRefTypeInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddressOfMember)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMops)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContainingTypeLib)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseTypeAttr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseFuncDesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseVarDesc)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITypeInfo2>();
            let _ = (interface.vtable().GetTypeKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFuncIndexOfMemId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVarIndexOfMemId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCustData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFuncCustData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParamCustData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVarCustData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetImplTypeCustData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDocumentation2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllCustData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAllFuncCustData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllParamCustData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllVarCustData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllImplTypeCustData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITypeLib>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeInfoType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeInfoOfGuid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLibAttr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeComp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocumentation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseTLibAttr)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITypeLib2>();
            let _ = (interface.vtable().GetCustData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLibStatistics)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDocumentation2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllCustData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITypeLibRegistration>();
            let _ = (interface.vtable().GetGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLcid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWin32Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWin64Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHelpDir)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITypeLibRegistrationReader>();
            let _ = (interface.vtable().EnumTypeLibRegistrations)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUri>();
            let _ = (interface.vtable().GetPropertyBSTR)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyLength)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyDWORD)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HasProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAbsoluteUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAuthority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFragment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPathAndQuery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRawUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSchemeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHostType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScheme)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetZone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEqual)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUriBuilder>();
            let _ = (interface.vtable().CreateUriSimple)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateUri)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateUriWithFlags)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFragment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHost)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPassword)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPort)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetQuery)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSchemeName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUserName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFragment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPort)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSchemeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HasBeenModified)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUrlMon>();
            let _ = (interface.vtable().AsyncGetClassBits)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWaitMultiple>();
            let _ = (interface.vtable().WaitMultiple)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSynchronize)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        457,
        "every cataloged Windows.Win32.System.Com COM method and required base vtable slot was dispatched"
    );
}
