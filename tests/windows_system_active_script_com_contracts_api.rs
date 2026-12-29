#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Diagnostics::Debug::ActiveScript::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    AsyncIDebugApplicationNodeEvents,
    IActiveScript,
    IActiveScriptAuthor,
    IActiveScriptAuthorProcedure,
    IActiveScriptDebug32,
    IActiveScriptDebug64,
    IActiveScriptEncode,
    IActiveScriptError,
    IActiveScriptError64,
    IActiveScriptErrorDebug,
    IActiveScriptErrorDebug110,
    IActiveScriptGarbageCollector,
    IActiveScriptHostEncode,
    IActiveScriptParse32,
    IActiveScriptParse64,
    IActiveScriptParseProcedure32,
    IActiveScriptParseProcedure64,
    IActiveScriptParseProcedureOld32,
    IActiveScriptParseProcedureOld64,
    IActiveScriptProfilerCallback,
    IActiveScriptProfilerCallback2,
    IActiveScriptProfilerCallback3,
    IActiveScriptProfilerControl,
    IActiveScriptProfilerControl2,
    IActiveScriptProfilerControl3,
    IActiveScriptProfilerControl4,
    IActiveScriptProfilerControl5,
    IActiveScriptProfilerHeapEnum,
    IActiveScriptProperty,
    IActiveScriptSIPInfo,
    IActiveScriptSite,
    IActiveScriptSiteDebug32,
    IActiveScriptSiteDebug64,
    IActiveScriptSiteDebugEx,
    IActiveScriptSiteInterruptPoll,
    IActiveScriptSiteTraceInfo,
    IActiveScriptSiteUIControl,
    IActiveScriptSiteWindow,
    IActiveScriptStats,
    IActiveScriptStringCompare,
    IActiveScriptTraceInfo,
    IActiveScriptWinRTErrorDebug,
    IApplicationDebugger,
    IApplicationDebuggerUI,
    IBindEventHandler,
    IDebugApplication11032,
    IRemoteDebugApplication110,
    IDebugApplication11064,
    IDebugApplication32,
    IRemoteDebugApplication,
    IDebugApplication64,
    IDebugApplicationNode,
    IDebugDocumentProvider,
    IDebugDocumentInfo,
    IDebugApplicationNode100,
    IDebugApplicationNodeEvents,
    IDebugApplicationThread,
    IRemoteDebugApplicationThread,
    IDebugApplicationThread11032,
    IDebugApplicationThread11064,
    IDebugApplicationThread64,
    IDebugApplicationThreadEvents110,
    IDebugAsyncOperation,
    IDebugAsyncOperationCallBack,
    IDebugCodeContext,
    IDebugCookie,
    IDebugDocumentContext,
    IDebugDocumentHelper32,
    IDebugDocumentHelper64,
    IDebugDocumentHost,
    IDebugDocumentText,
    IDebugDocument,
    IDebugDocumentTextAuthor,
    IDebugDocumentTextEvents,
    IDebugDocumentTextExternalAuthor,
    IDebugExpression,
    IDebugExpressionCallBack,
    IDebugExpressionContext,
    IDebugFormatter,
    IDebugHelper,
    IDebugSessionProvider,
    IDebugStackFrame,
    IDebugStackFrame110,
    IDebugStackFrameSniffer,
    IDebugStackFrameSnifferEx32,
    IDebugStackFrameSnifferEx64,
    IDebugSyncOperation,
    IDebugThreadCall32,
    IDebugThreadCall64,
    IEnumDebugApplicationNodes,
    IEnumDebugCodeContexts,
    IEnumDebugExpressionContexts,
    IEnumDebugStackFrames,
    IEnumDebugStackFrames64,
    IEnumJsStackFrames,
    IEnumRemoteDebugApplicationThreads,
    IEnumRemoteDebugApplications,
    IJsDebug,
    IJsDebugBreakPoint,
    IJsDebugDataTarget,
    IJsDebugFrame,
    IJsDebugProcess,
    IJsDebugProperty,
    IJsDebugStackWalker,
    IJsEnumDebugProperty,
    IMachineDebugManager,
    IMachineDebugManagerCookie,
    IMachineDebugManagerEvents,
    IProcessDebugManager32,
    IProcessDebugManager64,
    IProvideExpressionContexts,
    IRemoteDebugApplicationEvents,
    IRemoteDebugCriticalErrorEvent110,
    IRemoteDebugInfoEvent110,
    IScriptEntry,
    IScriptNode,
    IScriptInvocationContext,
    IScriptScriptlet,
    ISimpleConnectionPoint,
    ITridentEventSink,
    IWebAppDiagnosticsObjectInitialization,
    IWebAppDiagnosticsSetup
)]
#[derive(Default)]
struct ActiveScriptContractMock {
    invocations: AtomicUsize,
}

impl ActiveScriptContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl AsyncIDebugApplicationNodeEvents_Impl for ActiveScriptContractMock_Impl {
    fn Begin_onAddChild(
        &self,
        prddpchild: windows_core::Ref<'_, IDebugApplicationNode>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_onAddChild(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Begin_onRemoveChild(
        &self,
        prddpchild: windows_core::Ref<'_, IDebugApplicationNode>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_onRemoveChild(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Begin_onDetach(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_onDetach(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Begin_onAttach(
        &self,
        prddpparent: windows_core::Ref<'_, IDebugApplicationNode>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_onAttach(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScript_Impl for ActiveScriptContractMock_Impl {
    fn SetScriptSite(
        &self,
        pass: windows_core::Ref<'_, IActiveScriptSite>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScriptSite(
        &self,
        riid: *const windows_core::GUID,
        ppvobject: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScriptState(&self, ss: SCRIPTSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScriptState(&self) -> windows_core::Result<SCRIPTSTATE> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddNamedItem(
        &self,
        pstrname: &windows_core::PCWSTR,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTypeLib(
        &self,
        rguidtypelib: *const windows_core::GUID,
        dwmajor: u32,
        dwminor: u32,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScriptDispatch(
        &self,
        pstritemname: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn GetCurrentScriptThreadID(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetScriptThreadID(&self, dwwin32threadid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetScriptThreadState(&self, stidthread: u32) -> windows_core::Result<SCRIPTTHREADSTATE> {
        self.not_implemented()
    }
    fn InterruptScriptThread(
        &self,
        stidthread: u32,
        pexcepinfo: *const windows::Win32::System::Com::EXCEPINFO,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IActiveScript> {
        self.not_implemented()
    }
}

impl IActiveScriptAuthor_Impl for ActiveScriptContractMock_Impl {
    fn AddNamedItem(
        &self,
        pszname: &windows_core::PCWSTR,
        dwflags: u32,
        pdisp: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddScriptlet(
        &self,
        pszdefaultname: &windows_core::PCWSTR,
        pszcode: &windows_core::PCWSTR,
        pszitemname: &windows_core::PCWSTR,
        pszsubitemname: &windows_core::PCWSTR,
        pszeventname: &windows_core::PCWSTR,
        pszdelimiter: &windows_core::PCWSTR,
        dwcookie: u32,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParseScriptText(
        &self,
        pszcode: &windows_core::PCWSTR,
        pszitemname: &windows_core::PCWSTR,
        pszdelimiter: &windows_core::PCWSTR,
        dwcookie: u32,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScriptTextAttributes(
        &self,
        pszcode: &windows_core::PCWSTR,
        cch: u32,
        pszdelimiter: &windows_core::PCWSTR,
        dwflags: u32,
        pattr: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScriptletTextAttributes(
        &self,
        pszcode: &windows_core::PCWSTR,
        cch: u32,
        pszdelimiter: &windows_core::PCWSTR,
        dwflags: u32,
        pattr: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRoot(&self) -> windows_core::Result<IScriptNode> {
        self.not_implemented()
    }
    fn GetLanguageFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEventHandler(
        &self,
        pdisp: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        pszitem: &windows_core::PCWSTR,
        pszsubitem: &windows_core::PCWSTR,
        pszevent: &windows_core::PCWSTR,
    ) -> windows_core::Result<IScriptEntry> {
        self.not_implemented()
    }
    fn RemoveNamedItem(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTypeLib(
        &self,
        rguidtypelib: *const windows_core::GUID,
        dwmajor: u32,
        dwminor: u32,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTypeLib(
        &self,
        rguidtypelib: *const windows_core::GUID,
        dwmajor: u32,
        dwminor: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChars(&self, frequestedlist: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetInfoFromContext(
        &self,
        pszcode: &windows_core::PCWSTR,
        cchcode: u32,
        ichcurrentposition: u32,
        dwlisttypesrequested: u32,
        pdwlisttypesprovided: *mut u32,
        pichlistanchorposition: *mut u32,
        pichfuncanchorposition: *mut u32,
        pmemid: *mut i32,
        picurrentparameter: *mut i32,
        ppunk: windows_core::OutRef<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsCommitChar(&self, ch: u16) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IActiveScriptAuthorProcedure_Impl for ActiveScriptContractMock_Impl {
    fn ParseProcedureText(
        &self,
        pszcode: &windows_core::PCWSTR,
        pszformalparams: &windows_core::PCWSTR,
        pszprocedurename: &windows_core::PCWSTR,
        pszitemname: &windows_core::PCWSTR,
        pszdelimiter: &windows_core::PCWSTR,
        dwcookie: u32,
        dwflags: u32,
        pdispfor: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptDebug32_Impl for ActiveScriptContractMock_Impl {
    fn GetScriptTextAttributes(
        &self,
        pstrcode: &windows_core::PCWSTR,
        unumcodechars: u32,
        pstrdelimiter: &windows_core::PCWSTR,
        dwflags: u32,
        pattr: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScriptletTextAttributes(
        &self,
        pstrcode: &windows_core::PCWSTR,
        unumcodechars: u32,
        pstrdelimiter: &windows_core::PCWSTR,
        dwflags: u32,
        pattr: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumCodeContextsOfPosition(
        &self,
        dwsourcecontext: u32,
        ucharacteroffset: u32,
        unumchars: u32,
    ) -> windows_core::Result<IEnumDebugCodeContexts> {
        self.not_implemented()
    }
}

impl IActiveScriptDebug64_Impl for ActiveScriptContractMock_Impl {
    fn GetScriptTextAttributes(
        &self,
        pstrcode: &windows_core::PCWSTR,
        unumcodechars: u32,
        pstrdelimiter: &windows_core::PCWSTR,
        dwflags: u32,
        pattr: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScriptletTextAttributes(
        &self,
        pstrcode: &windows_core::PCWSTR,
        unumcodechars: u32,
        pstrdelimiter: &windows_core::PCWSTR,
        dwflags: u32,
        pattr: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumCodeContextsOfPosition(
        &self,
        dwsourcecontext: u64,
        ucharacteroffset: u32,
        unumchars: u32,
    ) -> windows_core::Result<IEnumDebugCodeContexts> {
        self.not_implemented()
    }
}

impl IActiveScriptEncode_Impl for ActiveScriptContractMock_Impl {
    fn EncodeSection(
        &self,
        pchin: &windows_core::PCWSTR,
        cchin: u32,
        pchout: windows_core::PWSTR,
        cchout: u32,
        pcchret: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DecodeScript(
        &self,
        pchin: &windows_core::PCWSTR,
        cchin: u32,
        pchout: windows_core::PWSTR,
        cchout: u32,
        pcchret: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEncodeProgId(&self, pbstrout: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptError_Impl for ActiveScriptContractMock_Impl {
    fn GetExceptionInfo(
        &self,
        pexcepinfo: *mut windows::Win32::System::Com::EXCEPINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePosition(
        &self,
        pdwsourcecontext: *mut u32,
        pullinenumber: *mut u32,
        plcharacterposition: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceLineText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IActiveScriptError64_Impl for ActiveScriptContractMock_Impl {
    fn GetSourcePosition64(
        &self,
        pdwsourcecontext: *mut u64,
        pullinenumber: *mut u32,
        plcharacterposition: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptErrorDebug_Impl for ActiveScriptContractMock_Impl {
    fn GetDocumentContext(&self) -> windows_core::Result<IDebugDocumentContext> {
        self.not_implemented()
    }
    fn GetStackFrame(&self) -> windows_core::Result<IDebugStackFrame> {
        self.not_implemented()
    }
}

impl IActiveScriptErrorDebug110_Impl for ActiveScriptContractMock_Impl {
    fn GetExceptionThrownKind(
        &self,
    ) -> windows_core::Result<SCRIPT_ERROR_DEBUG_EXCEPTION_THROWN_KIND> {
        self.not_implemented()
    }
}

impl IActiveScriptGarbageCollector_Impl for ActiveScriptContractMock_Impl {
    fn CollectGarbage(&self, scriptgctype: SCRIPTGCTYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptHostEncode_Impl for ActiveScriptContractMock_Impl {
    fn EncodeScriptHostFile(
        &self,
        bstrinfile: &windows_core::BSTR,
        pbstroutfile: *mut windows_core::BSTR,
        cflags: u32,
        bstrdefaultlang: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptParse32_Impl for ActiveScriptContractMock_Impl {
    fn InitNew(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddScriptlet(
        &self,
        pstrdefaultname: &windows_core::PCWSTR,
        pstrcode: &windows_core::PCWSTR,
        pstritemname: &windows_core::PCWSTR,
        pstrsubitemname: &windows_core::PCWSTR,
        pstreventname: &windows_core::PCWSTR,
        pstrdelimiter: &windows_core::PCWSTR,
        dwsourcecontextcookie: u32,
        ulstartinglinenumber: u32,
        dwflags: u32,
        pbstrname: *mut windows_core::BSTR,
        pexcepinfo: *mut windows::Win32::System::Com::EXCEPINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParseScriptText(
        &self,
        pstrcode: &windows_core::PCWSTR,
        pstritemname: &windows_core::PCWSTR,
        punkcontext: windows_core::Ref<'_, windows_core::IUnknown>,
        pstrdelimiter: &windows_core::PCWSTR,
        dwsourcecontextcookie: u32,
        ulstartinglinenumber: u32,
        dwflags: u32,
        pvarresult: *mut windows::Win32::System::Variant::VARIANT,
        pexcepinfo: *mut windows::Win32::System::Com::EXCEPINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptParse64_Impl for ActiveScriptContractMock_Impl {
    fn InitNew(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddScriptlet(
        &self,
        pstrdefaultname: &windows_core::PCWSTR,
        pstrcode: &windows_core::PCWSTR,
        pstritemname: &windows_core::PCWSTR,
        pstrsubitemname: &windows_core::PCWSTR,
        pstreventname: &windows_core::PCWSTR,
        pstrdelimiter: &windows_core::PCWSTR,
        dwsourcecontextcookie: u64,
        ulstartinglinenumber: u32,
        dwflags: u32,
        pbstrname: *mut windows_core::BSTR,
        pexcepinfo: *mut windows::Win32::System::Com::EXCEPINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParseScriptText(
        &self,
        pstrcode: &windows_core::PCWSTR,
        pstritemname: &windows_core::PCWSTR,
        punkcontext: windows_core::Ref<'_, windows_core::IUnknown>,
        pstrdelimiter: &windows_core::PCWSTR,
        dwsourcecontextcookie: u64,
        ulstartinglinenumber: u32,
        dwflags: u32,
        pvarresult: *mut windows::Win32::System::Variant::VARIANT,
        pexcepinfo: *mut windows::Win32::System::Com::EXCEPINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptParseProcedure32_Impl for ActiveScriptContractMock_Impl {
    fn ParseProcedureText(
        &self,
        pstrcode: &windows_core::PCWSTR,
        pstrformalparams: &windows_core::PCWSTR,
        pstrprocedurename: &windows_core::PCWSTR,
        pstritemname: &windows_core::PCWSTR,
        punkcontext: windows_core::Ref<'_, windows_core::IUnknown>,
        pstrdelimiter: &windows_core::PCWSTR,
        dwsourcecontextcookie: u32,
        ulstartinglinenumber: u32,
        dwflags: u32,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IActiveScriptParseProcedure64_Impl for ActiveScriptContractMock_Impl {
    fn ParseProcedureText(
        &self,
        pstrcode: &windows_core::PCWSTR,
        pstrformalparams: &windows_core::PCWSTR,
        pstrprocedurename: &windows_core::PCWSTR,
        pstritemname: &windows_core::PCWSTR,
        punkcontext: windows_core::Ref<'_, windows_core::IUnknown>,
        pstrdelimiter: &windows_core::PCWSTR,
        dwsourcecontextcookie: u64,
        ulstartinglinenumber: u32,
        dwflags: u32,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IActiveScriptParseProcedureOld32_Impl for ActiveScriptContractMock_Impl {
    fn ParseProcedureText(
        &self,
        pstrcode: &windows_core::PCWSTR,
        pstrformalparams: &windows_core::PCWSTR,
        pstritemname: &windows_core::PCWSTR,
        punkcontext: windows_core::Ref<'_, windows_core::IUnknown>,
        pstrdelimiter: &windows_core::PCWSTR,
        dwsourcecontextcookie: u32,
        ulstartinglinenumber: u32,
        dwflags: u32,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IActiveScriptParseProcedureOld64_Impl for ActiveScriptContractMock_Impl {
    fn ParseProcedureText(
        &self,
        pstrcode: &windows_core::PCWSTR,
        pstrformalparams: &windows_core::PCWSTR,
        pstritemname: &windows_core::PCWSTR,
        punkcontext: windows_core::Ref<'_, windows_core::IUnknown>,
        pstrdelimiter: &windows_core::PCWSTR,
        dwsourcecontextcookie: u64,
        ulstartinglinenumber: u32,
        dwflags: u32,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IActiveScriptProfilerCallback_Impl for ActiveScriptContractMock_Impl {
    fn Initialize(&self, dwcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self, hrreason: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScriptCompiled(
        &self,
        scriptid: i32,
        r#type: PROFILER_SCRIPT_TYPE,
        pidebugdocumentcontext: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FunctionCompiled(
        &self,
        functionid: i32,
        scriptid: i32,
        pwszfunctionname: &windows_core::PCWSTR,
        pwszfunctionnamehint: &windows_core::PCWSTR,
        pidebugdocumentcontext: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnFunctionEnter(&self, scriptid: i32, functionid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnFunctionExit(&self, scriptid: i32, functionid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptProfilerCallback2_Impl for ActiveScriptContractMock_Impl {
    fn OnFunctionEnterByName(
        &self,
        pwszfunctionname: &windows_core::PCWSTR,
        r#type: PROFILER_SCRIPT_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnFunctionExitByName(
        &self,
        pwszfunctionname: &windows_core::PCWSTR,
        r#type: PROFILER_SCRIPT_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptProfilerCallback3_Impl for ActiveScriptContractMock_Impl {
    fn SetWebWorkerId(&self, webworkerid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptProfilerControl_Impl for ActiveScriptContractMock_Impl {
    fn StartProfiling(
        &self,
        clsidprofilerobject: *const windows_core::GUID,
        dweventmask: u32,
        dwcontext: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProfilerEventMask(&self, dweventmask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopProfiling(&self, hrshutdownreason: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptProfilerControl2_Impl for ActiveScriptContractMock_Impl {
    fn CompleteProfilerStart(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrepareProfilerStop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptProfilerControl3_Impl for ActiveScriptContractMock_Impl {
    fn EnumHeap(&self) -> windows_core::Result<IActiveScriptProfilerHeapEnum> {
        self.not_implemented()
    }
}

impl IActiveScriptProfilerControl4_Impl for ActiveScriptContractMock_Impl {
    fn SummarizeHeap(&self, heapsummary: *mut PROFILER_HEAP_SUMMARY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptProfilerControl5_Impl for ActiveScriptContractMock_Impl {
    fn EnumHeap2(
        &self,
        enumflags: PROFILER_HEAP_ENUM_FLAGS,
    ) -> windows_core::Result<IActiveScriptProfilerHeapEnum> {
        self.not_implemented()
    }
}

impl IActiveScriptProfilerHeapEnum_Impl for ActiveScriptContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        heapobjects: *mut *mut PROFILER_HEAP_OBJECT,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOptionalInfo(
        &self,
        heapobject: *const PROFILER_HEAP_OBJECT,
        celt: u32,
        optionalinfo: *mut PROFILER_HEAP_OBJECT_OPTIONAL_INFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeObjectAndOptionalInfo(
        &self,
        celt: u32,
        heapobjects: *const *const PROFILER_HEAP_OBJECT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameIdMap(
        &self,
        pnamelist: *mut *mut *mut windows_core::PCWSTR,
        pcelt: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptProperty_Impl for ActiveScriptContractMock_Impl {
    fn GetProperty(
        &self,
        dwproperty: u32,
        pvarindex: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetProperty(
        &self,
        dwproperty: u32,
        pvarindex: *const windows::Win32::System::Variant::VARIANT,
        pvarvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptSIPInfo_Impl for ActiveScriptContractMock_Impl {
    fn GetSIPOID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IActiveScriptSite_Impl for ActiveScriptContractMock_Impl {
    fn GetLCID(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetItemInfo(
        &self,
        pstrname: &windows_core::PCWSTR,
        dwreturnmask: u32,
        ppiunkitem: windows_core::OutRef<'_, windows_core::IUnknown>,
        ppti: windows_core::OutRef<'_, windows::Win32::System::Com::ITypeInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDocVersionString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn OnScriptTerminate(
        &self,
        pvarresult: *const windows::Win32::System::Variant::VARIANT,
        pexcepinfo: *const windows::Win32::System::Com::EXCEPINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStateChange(&self, ssscriptstate: SCRIPTSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnScriptError(
        &self,
        pscripterror: windows_core::Ref<'_, IActiveScriptError>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEnterScript(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLeaveScript(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptSiteDebug32_Impl for ActiveScriptContractMock_Impl {
    fn GetDocumentContextFromPosition(
        &self,
        dwsourcecontext: u32,
        ucharacteroffset: u32,
        unumchars: u32,
    ) -> windows_core::Result<IDebugDocumentContext> {
        self.not_implemented()
    }
    fn GetApplication(&self) -> windows_core::Result<IDebugApplication32> {
        self.not_implemented()
    }
    fn GetRootApplicationNode(&self) -> windows_core::Result<IDebugApplicationNode> {
        self.not_implemented()
    }
    fn OnScriptErrorDebug(
        &self,
        perrordebug: windows_core::Ref<'_, IActiveScriptErrorDebug>,
        pfenterdebugger: *mut windows_core::BOOL,
        pfcallonscripterrorwhencontinuing: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptSiteDebug64_Impl for ActiveScriptContractMock_Impl {
    fn GetDocumentContextFromPosition(
        &self,
        dwsourcecontext: u64,
        ucharacteroffset: u32,
        unumchars: u32,
    ) -> windows_core::Result<IDebugDocumentContext> {
        self.not_implemented()
    }
    fn GetApplication(&self) -> windows_core::Result<IDebugApplication64> {
        self.not_implemented()
    }
    fn GetRootApplicationNode(&self) -> windows_core::Result<IDebugApplicationNode> {
        self.not_implemented()
    }
    fn OnScriptErrorDebug(
        &self,
        perrordebug: windows_core::Ref<'_, IActiveScriptErrorDebug>,
        pfenterdebugger: *mut windows_core::BOOL,
        pfcallonscripterrorwhencontinuing: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptSiteDebugEx_Impl for ActiveScriptContractMock_Impl {
    fn OnCanNotJITScriptErrorDebug(
        &self,
        perrordebug: windows_core::Ref<'_, IActiveScriptErrorDebug>,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IActiveScriptSiteInterruptPoll_Impl for ActiveScriptContractMock_Impl {
    fn QueryContinue(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptSiteTraceInfo_Impl for ActiveScriptContractMock_Impl {
    fn SendScriptTraceInfo(
        &self,
        stieventtype: SCRIPTTRACEINFO,
        guidcontextid: &windows_core::GUID,
        dwscriptcontextcookie: u32,
        lscriptstatementstart: i32,
        lscriptstatementend: i32,
        dwreserved: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptSiteUIControl_Impl for ActiveScriptContractMock_Impl {
    fn GetUIBehavior(&self, uicitem: SCRIPTUICITEM) -> windows_core::Result<SCRIPTUICHANDLING> {
        self.not_implemented()
    }
}

impl IActiveScriptSiteWindow_Impl for ActiveScriptContractMock_Impl {
    fn GetWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn EnableModeless(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptStats_Impl for ActiveScriptContractMock_Impl {
    fn GetStat(&self, stid: u32, pluhi: *mut u32, plulo: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatEx(
        &self,
        guid: *const windows_core::GUID,
        pluhi: *mut u32,
        plulo: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetStats(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptStringCompare_Impl for ActiveScriptContractMock_Impl {
    fn StrComp(
        &self,
        bszstr1: &windows_core::BSTR,
        bszstr2: &windows_core::BSTR,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IActiveScriptTraceInfo_Impl for ActiveScriptContractMock_Impl {
    fn StartScriptTracing(
        &self,
        psitetraceinfo: windows_core::Ref<'_, IActiveScriptSiteTraceInfo>,
        guidcontextid: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopScriptTracing(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveScriptWinRTErrorDebug_Impl for ActiveScriptContractMock_Impl {
    fn GetRestrictedErrorString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRestrictedErrorReference(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCapabilitySid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IApplicationDebugger_Impl for ActiveScriptContractMock_Impl {
    fn QueryAlive(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateInstanceAtDebugger(
        &self,
        rclsid: *const windows_core::GUID,
        punkouter: windows_core::Ref<'_, windows_core::IUnknown>,
        dwclscontext: u32,
        riid: *const windows_core::GUID,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn onDebugOutput(&self, pstr: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn onHandleBreakPoint(
        &self,
        prpt: windows_core::Ref<'_, IRemoteDebugApplicationThread>,
        br: BREAKREASON,
        perror: windows_core::Ref<'_, IActiveScriptErrorDebug>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn onClose(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn onDebuggerEvent(
        &self,
        riid: *const windows_core::GUID,
        punk: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IApplicationDebuggerUI_Impl for ActiveScriptContractMock_Impl {
    fn BringDocumentToTop(
        &self,
        pddt: windows_core::Ref<'_, IDebugDocumentText>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BringDocumentContextToTop(
        &self,
        pddc: windows_core::Ref<'_, IDebugDocumentContext>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBindEventHandler_Impl for ActiveScriptContractMock_Impl {
    fn BindHandler(
        &self,
        pstrevent: &windows_core::PCWSTR,
        pdisp: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugApplication11032_Impl for ActiveScriptContractMock_Impl {
    fn SynchronousCallInMainThread(
        &self,
        pptc: windows_core::Ref<'_, IDebugThreadCall32>,
        dwparam1: usize,
        dwparam2: usize,
        dwparam3: usize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AsynchronousCallInMainThread(
        &self,
        pptc: windows_core::Ref<'_, IDebugThreadCall32>,
        dwparam1: usize,
        dwparam2: usize,
        dwparam3: usize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CallableWaitForHandles(
        &self,
        handlecount: u32,
        phandles: *const windows::Win32::Foundation::HANDLE,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IRemoteDebugApplication110_Impl for ActiveScriptContractMock_Impl {
    fn SetDebuggerOptions(
        &self,
        mask: SCRIPT_DEBUGGER_OPTIONS,
        value: SCRIPT_DEBUGGER_OPTIONS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentDebuggerOptions(&self) -> windows_core::Result<SCRIPT_DEBUGGER_OPTIONS> {
        self.not_implemented()
    }
    fn GetMainThread(&self) -> windows_core::Result<IRemoteDebugApplicationThread> {
        self.not_implemented()
    }
}

impl IDebugApplication11064_Impl for ActiveScriptContractMock_Impl {
    fn SynchronousCallInMainThread(
        &self,
        pptc: windows_core::Ref<'_, IDebugThreadCall64>,
        dwparam1: usize,
        dwparam2: usize,
        dwparam3: usize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AsynchronousCallInMainThread(
        &self,
        pptc: windows_core::Ref<'_, IDebugThreadCall64>,
        dwparam1: usize,
        dwparam2: usize,
        dwparam3: usize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CallableWaitForHandles(
        &self,
        handlecount: u32,
        phandles: *const windows::Win32::Foundation::HANDLE,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IDebugApplication32_Impl for ActiveScriptContractMock_Impl {
    fn SetName(&self, pstrname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StepOutComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DebugOutput(&self, pstr: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartDebugSession(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleBreakPoint(&self, br: BREAKREASON) -> windows_core::Result<BREAKRESUMEACTION> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBreakFlags(
        &self,
        pabf: *mut u32,
        pprdatsteppingthread: windows_core::OutRef<'_, IRemoteDebugApplicationThread>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentThread(&self) -> windows_core::Result<IDebugApplicationThread> {
        self.not_implemented()
    }
    fn CreateAsyncDebugOperation(
        &self,
        psdo: windows_core::Ref<'_, IDebugSyncOperation>,
    ) -> windows_core::Result<IDebugAsyncOperation> {
        self.not_implemented()
    }
    fn AddStackFrameSniffer(
        &self,
        pdsfs: windows_core::Ref<'_, IDebugStackFrameSniffer>,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RemoveStackFrameSniffer(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryCurrentThreadIsDebuggerThread(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SynchronousCallInDebuggerThread(
        &self,
        pptc: windows_core::Ref<'_, IDebugThreadCall32>,
        dwparam1: u32,
        dwparam2: u32,
        dwparam3: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateApplicationNode(&self) -> windows_core::Result<IDebugApplicationNode> {
        self.not_implemented()
    }
    fn FireDebuggerEvent(
        &self,
        riid: *const windows_core::GUID,
        punk: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleRuntimeError(
        &self,
        perrordebug: windows_core::Ref<'_, IActiveScriptErrorDebug>,
        pscriptsite: windows_core::Ref<'_, IActiveScriptSite>,
        pbra: *mut BREAKRESUMEACTION,
        perra: *mut ERRORRESUMEACTION,
        pfcallonscripterror: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FCanJitDebug(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn FIsAutoJitDebugEnabled(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddGlobalExpressionContextProvider(
        &self,
        pdsfs: windows_core::Ref<'_, IProvideExpressionContexts>,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RemoveGlobalExpressionContextProvider(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRemoteDebugApplication_Impl for ActiveScriptContractMock_Impl {
    fn ResumeFromBreakPoint(
        &self,
        prptfocus: windows_core::Ref<'_, IRemoteDebugApplicationThread>,
        bra: BREAKRESUMEACTION,
        era: ERRORRESUMEACTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CauseBreak(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectDebugger(
        &self,
        pad: windows_core::Ref<'_, IApplicationDebugger>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisconnectDebugger(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDebugger(&self) -> windows_core::Result<IApplicationDebugger> {
        self.not_implemented()
    }
    fn CreateInstanceAtApplication(
        &self,
        rclsid: *const windows_core::GUID,
        punkouter: windows_core::Ref<'_, windows_core::IUnknown>,
        dwclscontext: u32,
        riid: *const windows_core::GUID,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn QueryAlive(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumThreads(&self) -> windows_core::Result<IEnumRemoteDebugApplicationThreads> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRootNode(&self) -> windows_core::Result<IDebugApplicationNode> {
        self.not_implemented()
    }
    fn EnumGlobalExpressionContexts(&self) -> windows_core::Result<IEnumDebugExpressionContexts> {
        self.not_implemented()
    }
}

impl IDebugApplication64_Impl for ActiveScriptContractMock_Impl {
    fn SetName(&self, pstrname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StepOutComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DebugOutput(&self, pstr: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartDebugSession(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleBreakPoint(&self, br: BREAKREASON) -> windows_core::Result<BREAKRESUMEACTION> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBreakFlags(
        &self,
        pabf: *mut u32,
        pprdatsteppingthread: windows_core::OutRef<'_, IRemoteDebugApplicationThread>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentThread(&self) -> windows_core::Result<IDebugApplicationThread> {
        self.not_implemented()
    }
    fn CreateAsyncDebugOperation(
        &self,
        psdo: windows_core::Ref<'_, IDebugSyncOperation>,
    ) -> windows_core::Result<IDebugAsyncOperation> {
        self.not_implemented()
    }
    fn AddStackFrameSniffer(
        &self,
        pdsfs: windows_core::Ref<'_, IDebugStackFrameSniffer>,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RemoveStackFrameSniffer(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryCurrentThreadIsDebuggerThread(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SynchronousCallInDebuggerThread(
        &self,
        pptc: windows_core::Ref<'_, IDebugThreadCall64>,
        dwparam1: u64,
        dwparam2: u64,
        dwparam3: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateApplicationNode(&self) -> windows_core::Result<IDebugApplicationNode> {
        self.not_implemented()
    }
    fn FireDebuggerEvent(
        &self,
        riid: *const windows_core::GUID,
        punk: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleRuntimeError(
        &self,
        perrordebug: windows_core::Ref<'_, IActiveScriptErrorDebug>,
        pscriptsite: windows_core::Ref<'_, IActiveScriptSite>,
        pbra: *mut BREAKRESUMEACTION,
        perra: *mut ERRORRESUMEACTION,
        pfcallonscripterror: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FCanJitDebug(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn FIsAutoJitDebugEnabled(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddGlobalExpressionContextProvider(
        &self,
        pdsfs: windows_core::Ref<'_, IProvideExpressionContexts>,
    ) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn RemoveGlobalExpressionContextProvider(&self, dwcookie: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugApplicationNode_Impl for ActiveScriptContractMock_Impl {
    fn EnumChildren(&self) -> windows_core::Result<IEnumDebugApplicationNodes> {
        self.not_implemented()
    }
    fn GetParent(&self) -> windows_core::Result<IDebugApplicationNode> {
        self.not_implemented()
    }
    fn SetDocumentProvider(
        &self,
        pddp: windows_core::Ref<'_, IDebugDocumentProvider>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Attach(
        &self,
        pdanparent: windows_core::Ref<'_, IDebugApplicationNode>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Detach(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugDocumentProvider_Impl for ActiveScriptContractMock_Impl {
    fn GetDocument(&self) -> windows_core::Result<IDebugDocument> {
        self.not_implemented()
    }
}

impl IDebugDocumentInfo_Impl for ActiveScriptContractMock_Impl {
    fn GetName(&self, dnt: DOCUMENTNAMETYPE) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDocumentClassId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IDebugApplicationNode100_Impl for ActiveScriptContractMock_Impl {
    fn SetFilterForEventSink(
        &self,
        dwcookie: u32,
        filter: APPLICATION_NODE_EVENT_FILTER,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExcludedDocuments(
        &self,
        filter: APPLICATION_NODE_EVENT_FILTER,
    ) -> windows_core::Result<TEXT_DOCUMENT_ARRAY> {
        self.not_implemented()
    }
    fn QueryIsChildNode(
        &self,
        psearchkey: windows_core::Ref<'_, IDebugDocument>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugApplicationNodeEvents_Impl for ActiveScriptContractMock_Impl {
    fn onAddChild(
        &self,
        prddpchild: windows_core::Ref<'_, IDebugApplicationNode>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn onRemoveChild(
        &self,
        prddpchild: windows_core::Ref<'_, IDebugApplicationNode>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn onDetach(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn onAttach(
        &self,
        prddpparent: windows_core::Ref<'_, IDebugApplicationNode>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugApplicationThread_Impl for ActiveScriptContractMock_Impl {
    fn SynchronousCallIntoThread32(
        &self,
        pstcb: windows_core::Ref<'_, IDebugThreadCall32>,
        dwparam1: u32,
        dwparam2: u32,
        dwparam3: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryIsCurrentThread(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryIsDebuggerThread(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDescription(&self, pstrdescription: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStateString(&self, pstrstate: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRemoteDebugApplicationThread_Impl for ActiveScriptContractMock_Impl {
    fn GetSystemThreadId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetApplication(&self) -> windows_core::Result<IRemoteDebugApplication> {
        self.not_implemented()
    }
    fn EnumStackFrames(&self) -> windows_core::Result<IEnumDebugStackFrames> {
        self.not_implemented()
    }
    fn GetDescription(
        &self,
        pbstrdescription: *mut windows_core::BSTR,
        pbstrstate: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNextStatement(
        &self,
        pstackframe: windows_core::Ref<'_, IDebugStackFrame>,
        pcodecontext: windows_core::Ref<'_, IDebugCodeContext>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetState(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Suspend(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSuspendCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IDebugApplicationThread11032_Impl for ActiveScriptContractMock_Impl {
    fn GetActiveThreadRequestCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsSuspendedForBreakPoint(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsThreadCallable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn AsynchronousCallIntoThread(
        &self,
        pptc: windows_core::Ref<'_, IDebugThreadCall32>,
        dwparam1: usize,
        dwparam2: usize,
        dwparam3: usize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugApplicationThread11064_Impl for ActiveScriptContractMock_Impl {
    fn GetActiveThreadRequestCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsSuspendedForBreakPoint(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsThreadCallable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn AsynchronousCallIntoThread(
        &self,
        pptc: windows_core::Ref<'_, IDebugThreadCall64>,
        dwparam1: usize,
        dwparam2: usize,
        dwparam3: usize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugApplicationThread64_Impl for ActiveScriptContractMock_Impl {
    fn SynchronousCallIntoThread64(
        &self,
        pstcb: windows_core::Ref<'_, IDebugThreadCall64>,
        dwparam1: u64,
        dwparam2: u64,
        dwparam3: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugApplicationThreadEvents110_Impl for ActiveScriptContractMock_Impl {
    fn OnSuspendForBreakPoint(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnResumeFromBreakPoint(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadRequestComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnBeginThreadRequest(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugAsyncOperation_Impl for ActiveScriptContractMock_Impl {
    fn GetSyncDebugOperation(&self) -> windows_core::Result<IDebugSyncOperation> {
        self.not_implemented()
    }
    fn Start(
        &self,
        padocb: windows_core::Ref<'_, IDebugAsyncOperationCallBack>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryIsComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResult(
        &self,
        phrresult: *mut windows_core::HRESULT,
        ppunkresult: windows_core::OutRef<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugAsyncOperationCallBack_Impl for ActiveScriptContractMock_Impl {
    fn onComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugCodeContext_Impl for ActiveScriptContractMock_Impl {
    fn GetDocumentContext(&self) -> windows_core::Result<IDebugDocumentContext> {
        self.not_implemented()
    }
    fn SetBreakPoint(&self, bps: BREAKPOINT_STATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugCookie_Impl for ActiveScriptContractMock_Impl {
    fn SetDebugCookie(&self, dwdebugappcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugDocumentContext_Impl for ActiveScriptContractMock_Impl {
    fn GetDocument(&self) -> windows_core::Result<IDebugDocument> {
        self.not_implemented()
    }
    fn EnumCodeContexts(&self) -> windows_core::Result<IEnumDebugCodeContexts> {
        self.not_implemented()
    }
}

impl IDebugDocumentHelper32_Impl for ActiveScriptContractMock_Impl {
    fn Init(
        &self,
        pda: windows_core::Ref<'_, IDebugApplication32>,
        pszshortname: &windows_core::PCWSTR,
        pszlongname: &windows_core::PCWSTR,
        docattr: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Attach(
        &self,
        pddhparent: windows_core::Ref<'_, IDebugDocumentHelper32>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Detach(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddUnicodeText(&self, psztext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDBCSText(&self, psztext: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDebugDocumentHost(
        &self,
        pddh: windows_core::Ref<'_, IDebugDocumentHost>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDeferredText(&self, cchars: u32, dwtextstartcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefineScriptBlock(
        &self,
        ulcharoffset: u32,
        cchars: u32,
        pas: windows_core::Ref<'_, IActiveScript>,
        fscriptlet: windows_core::BOOL,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetDefaultTextAttr(&self, statextattr: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextAttributes(
        &self,
        ulcharoffset: u32,
        cchars: u32,
        pstatextattr: *const u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLongName(&self, pszlongname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetShortName(&self, pszshortname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDocumentAttr(&self, pszattributes: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDebugApplicationNode(&self) -> windows_core::Result<IDebugApplicationNode> {
        self.not_implemented()
    }
    fn GetScriptBlockInfo(
        &self,
        dwsourcecontext: u32,
        ppasd: windows_core::OutRef<'_, IActiveScript>,
        picharpos: *mut u32,
        pcchars: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDebugDocumentContext(
        &self,
        icharpos: u32,
        cchars: u32,
    ) -> windows_core::Result<IDebugDocumentContext> {
        self.not_implemented()
    }
    fn BringDocumentToTop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BringDocumentContextToTop(
        &self,
        pddc: windows_core::Ref<'_, IDebugDocumentContext>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugDocumentHelper64_Impl for ActiveScriptContractMock_Impl {
    fn Init(
        &self,
        pda: windows_core::Ref<'_, IDebugApplication64>,
        pszshortname: &windows_core::PCWSTR,
        pszlongname: &windows_core::PCWSTR,
        docattr: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Attach(
        &self,
        pddhparent: windows_core::Ref<'_, IDebugDocumentHelper64>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Detach(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddUnicodeText(&self, psztext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDBCSText(&self, psztext: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDebugDocumentHost(
        &self,
        pddh: windows_core::Ref<'_, IDebugDocumentHost>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDeferredText(&self, cchars: u32, dwtextstartcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefineScriptBlock(
        &self,
        ulcharoffset: u32,
        cchars: u32,
        pas: windows_core::Ref<'_, IActiveScript>,
        fscriptlet: windows_core::BOOL,
    ) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetDefaultTextAttr(&self, statextattr: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextAttributes(
        &self,
        ulcharoffset: u32,
        cchars: u32,
        pstatextattr: *const u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLongName(&self, pszlongname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetShortName(&self, pszshortname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDocumentAttr(&self, pszattributes: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDebugApplicationNode(&self) -> windows_core::Result<IDebugApplicationNode> {
        self.not_implemented()
    }
    fn GetScriptBlockInfo(
        &self,
        dwsourcecontext: u64,
        ppasd: windows_core::OutRef<'_, IActiveScript>,
        picharpos: *mut u32,
        pcchars: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDebugDocumentContext(
        &self,
        icharpos: u32,
        cchars: u32,
    ) -> windows_core::Result<IDebugDocumentContext> {
        self.not_implemented()
    }
    fn BringDocumentToTop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BringDocumentContextToTop(
        &self,
        pddc: windows_core::Ref<'_, IDebugDocumentContext>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugDocumentHost_Impl for ActiveScriptContractMock_Impl {
    fn GetDeferredText(
        &self,
        dwtextstartcookie: u32,
        pchartext: windows_core::PWSTR,
        pstatextattr: *mut u16,
        pcnumchars: *mut u32,
        cmaxchars: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScriptTextAttributes(
        &self,
        pstrcode: &windows_core::PCWSTR,
        unumcodechars: u32,
        pstrdelimiter: &windows_core::PCWSTR,
        dwflags: u32,
        pattr: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCreateDocumentContext(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetPathName(
        &self,
        pbstrlongname: *mut windows_core::BSTR,
        pfisoriginalfile: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn NotifyChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugDocumentText_Impl for ActiveScriptContractMock_Impl {
    fn GetDocumentAttributes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSize(&self, pcnumlines: *mut u32, pcnumchars: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPositionOfLine(&self, clinenumber: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLineOfPosition(
        &self,
        ccharacterposition: u32,
        pclinenumber: *mut u32,
        pccharacteroffsetinline: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetText(
        &self,
        ccharacterposition: u32,
        pchartext: windows_core::PWSTR,
        pstatextattr: *mut u16,
        pcnumchars: *mut u32,
        cmaxchars: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPositionOfContext(
        &self,
        psc: windows_core::Ref<'_, IDebugDocumentContext>,
        pccharacterposition: *mut u32,
        cnumchars: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextOfPosition(
        &self,
        ccharacterposition: u32,
        cnumchars: u32,
    ) -> windows_core::Result<IDebugDocumentContext> {
        self.not_implemented()
    }
}

impl IDebugDocument_Impl for ActiveScriptContractMock_Impl {}

impl IDebugDocumentTextAuthor_Impl for ActiveScriptContractMock_Impl {
    fn InsertText(
        &self,
        ccharacterposition: u32,
        cnumtoinsert: u32,
        pchartext: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveText(&self, ccharacterposition: u32, cnumtoremove: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReplaceText(
        &self,
        ccharacterposition: u32,
        cnumtoreplace: u32,
        pchartext: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugDocumentTextEvents_Impl for ActiveScriptContractMock_Impl {
    fn onDestroy(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn onInsertText(&self, ccharacterposition: u32, cnumtoinsert: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn onRemoveText(&self, ccharacterposition: u32, cnumtoremove: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn onReplaceText(
        &self,
        ccharacterposition: u32,
        cnumtoreplace: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn onUpdateTextAttributes(
        &self,
        ccharacterposition: u32,
        cnumtoupdate: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn onUpdateDocumentAttributes(&self, textdocattr: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugDocumentTextExternalAuthor_Impl for ActiveScriptContractMock_Impl {
    fn GetPathName(
        &self,
        pbstrlongname: *mut windows_core::BSTR,
        pfisoriginalfile: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn NotifyChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugExpression_Impl for ActiveScriptContractMock_Impl {
    fn Start(
        &self,
        pdecb: windows_core::Ref<'_, IDebugExpressionCallBack>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryIsComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResultAsString(
        &self,
        phrresult: *mut windows_core::HRESULT,
        pbstrresult: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResultAsDebugProperty(
        &self,
        phrresult: *mut windows_core::HRESULT,
        ppdp: windows_core::OutRef<'_, windows::Win32::System::Diagnostics::Debug::IDebugProperty>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugExpressionCallBack_Impl for ActiveScriptContractMock_Impl {
    fn onComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugExpressionContext_Impl for ActiveScriptContractMock_Impl {
    fn ParseLanguageText(
        &self,
        pstrcode: &windows_core::PCWSTR,
        nradix: u32,
        pstrdelimiter: &windows_core::PCWSTR,
        dwflags: u32,
    ) -> windows_core::Result<IDebugExpression> {
        self.not_implemented()
    }
    fn GetLanguageInfo(
        &self,
        pbstrlanguagename: *mut windows_core::BSTR,
        planguageid: *mut windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugFormatter_Impl for ActiveScriptContractMock_Impl {
    fn GetStringForVariant(
        &self,
        pvar: *const windows::Win32::System::Variant::VARIANT,
        nradix: u32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetVariantForString(
        &self,
        pwstrvalue: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetStringForVarType(
        &self,
        vt: windows::Win32::System::Variant::VARENUM,
        ptdescarraytype: *const windows::Win32::System::Com::TYPEDESC,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IDebugHelper_Impl for ActiveScriptContractMock_Impl {
    fn CreatePropertyBrowser(
        &self,
        pvar: *const windows::Win32::System::Variant::VARIANT,
        bstrname: &windows_core::PCWSTR,
        pdat: windows_core::Ref<'_, IDebugApplicationThread>,
    ) -> windows_core::Result<windows::Win32::System::Diagnostics::Debug::IDebugProperty> {
        self.not_implemented()
    }
    fn CreatePropertyBrowserEx(
        &self,
        pvar: *const windows::Win32::System::Variant::VARIANT,
        bstrname: &windows_core::PCWSTR,
        pdat: windows_core::Ref<'_, IDebugApplicationThread>,
        pdf: windows_core::Ref<'_, IDebugFormatter>,
    ) -> windows_core::Result<windows::Win32::System::Diagnostics::Debug::IDebugProperty> {
        self.not_implemented()
    }
    fn CreateSimpleConnectionPoint(
        &self,
        pdisp: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISimpleConnectionPoint> {
        self.not_implemented()
    }
}

impl IDebugSessionProvider_Impl for ActiveScriptContractMock_Impl {
    fn StartDebugSession(
        &self,
        pda: windows_core::Ref<'_, IRemoteDebugApplication>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugStackFrame_Impl for ActiveScriptContractMock_Impl {
    fn GetCodeContext(&self) -> windows_core::Result<IDebugCodeContext> {
        self.not_implemented()
    }
    fn GetDescriptionString(
        &self,
        flong: windows_core::BOOL,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetLanguageString(
        &self,
        flong: windows_core::BOOL,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetThread(&self) -> windows_core::Result<IDebugApplicationThread> {
        self.not_implemented()
    }
    fn GetDebugProperty(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Diagnostics::Debug::IDebugProperty> {
        self.not_implemented()
    }
}

impl IDebugStackFrame110_Impl for ActiveScriptContractMock_Impl {
    fn GetStackFrameType(&self) -> windows_core::Result<DEBUG_STACKFRAME_TYPE> {
        self.not_implemented()
    }
    fn GetScriptInvocationContext(&self) -> windows_core::Result<IScriptInvocationContext> {
        self.not_implemented()
    }
}

impl IDebugStackFrameSniffer_Impl for ActiveScriptContractMock_Impl {
    fn EnumStackFrames(&self) -> windows_core::Result<IEnumDebugStackFrames> {
        self.not_implemented()
    }
}

impl IDebugStackFrameSnifferEx32_Impl for ActiveScriptContractMock_Impl {
    fn EnumStackFramesEx32(&self, dwspmin: u32) -> windows_core::Result<IEnumDebugStackFrames> {
        self.not_implemented()
    }
}

impl IDebugStackFrameSnifferEx64_Impl for ActiveScriptContractMock_Impl {
    fn EnumStackFramesEx64(&self, dwspmin: u64) -> windows_core::Result<IEnumDebugStackFrames64> {
        self.not_implemented()
    }
}

impl IDebugSyncOperation_Impl for ActiveScriptContractMock_Impl {
    fn GetTargetThread(&self) -> windows_core::Result<IDebugApplicationThread> {
        self.not_implemented()
    }
    fn Execute(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn InProgressAbort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugThreadCall32_Impl for ActiveScriptContractMock_Impl {
    fn ThreadCallHandler(
        &self,
        dwparam1: u32,
        dwparam2: u32,
        dwparam3: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugThreadCall64_Impl for ActiveScriptContractMock_Impl {
    fn ThreadCallHandler(
        &self,
        dwparam1: u64,
        dwparam2: u64,
        dwparam3: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumDebugApplicationNodes_Impl for ActiveScriptContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        pprddp: windows_core::OutRef<'_, IDebugApplicationNode>,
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
    fn Clone(&self) -> windows_core::Result<IEnumDebugApplicationNodes> {
        self.not_implemented()
    }
}

impl IEnumDebugCodeContexts_Impl for ActiveScriptContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        pscc: windows_core::OutRef<'_, IDebugCodeContext>,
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
    fn Clone(&self) -> windows_core::Result<IEnumDebugCodeContexts> {
        self.not_implemented()
    }
}

impl IEnumDebugExpressionContexts_Impl for ActiveScriptContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        ppdec: windows_core::OutRef<'_, IDebugExpressionContext>,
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
    fn Clone(&self) -> windows_core::Result<IEnumDebugExpressionContexts> {
        self.not_implemented()
    }
}

impl IEnumDebugStackFrames_Impl for ActiveScriptContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        prgdsfd: *mut DebugStackFrameDescriptor,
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
    fn Clone(&self) -> windows_core::Result<IEnumDebugStackFrames> {
        self.not_implemented()
    }
}

impl IEnumDebugStackFrames64_Impl for ActiveScriptContractMock_Impl {
    fn Next64(
        &self,
        celt: u32,
        prgdsfd: *mut DebugStackFrameDescriptor64,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumJsStackFrames_Impl for ActiveScriptContractMock_Impl {
    fn Next(
        &self,
        cframecount: u32,
        pframes: *mut JS_NATIVE_FRAME,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumRemoteDebugApplicationThreads_Impl for ActiveScriptContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        pprdat: windows_core::OutRef<'_, IRemoteDebugApplicationThread>,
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
    fn Clone(&self) -> windows_core::Result<IEnumRemoteDebugApplicationThreads> {
        self.not_implemented()
    }
}

impl IEnumRemoteDebugApplications_Impl for ActiveScriptContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        ppda: windows_core::OutRef<'_, IRemoteDebugApplication>,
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
    fn Clone(&self) -> windows_core::Result<IEnumRemoteDebugApplications> {
        self.not_implemented()
    }
}

impl IJsDebug_Impl for ActiveScriptContractMock_Impl {
    fn OpenVirtualProcess(
        &self,
        processid: u32,
        runtimejsbaseaddress: u64,
        pdatatarget: windows_core::Ref<'_, IJsDebugDataTarget>,
    ) -> windows_core::Result<IJsDebugProcess> {
        self.not_implemented()
    }
}

impl IJsDebugBreakPoint_Impl for ActiveScriptContractMock_Impl {
    fn IsEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Enable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDocumentPosition(
        &self,
        pdocumentid: *mut u64,
        pcharacteroffset: *mut u32,
        pstatementcharcount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IJsDebugDataTarget_Impl for ActiveScriptContractMock_Impl {
    fn ReadMemory(
        &self,
        address: u64,
        flags: JsDebugReadMemoryFlags,
        pbuffer: *mut u8,
        size: u32,
        pbytesread: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteMemory(&self, address: u64, pmemory: *const u8, size: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllocateVirtualMemory(
        &self,
        address: u64,
        size: u32,
        allocationtype: u32,
        pageprotection: u32,
    ) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn FreeVirtualMemory(
        &self,
        address: u64,
        size: u32,
        freetype: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTlsValue(&self, threadid: u32, tlsindex: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn ReadBSTR(&self, address: u64) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ReadNullTerminatedString(
        &self,
        address: u64,
        charactersize: u16,
        maxcharacters: u32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreateStackFrameEnumerator(
        &self,
        threadid: u32,
    ) -> windows_core::Result<IEnumJsStackFrames> {
        self.not_implemented()
    }
    fn GetThreadContext(
        &self,
        threadid: u32,
        contextflags: u32,
        contextsize: u32,
        pcontext: *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IJsDebugFrame_Impl for ActiveScriptContractMock_Impl {
    fn GetStackRange(&self, pstart: *mut u64, pend: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDocumentPositionWithId(
        &self,
        pdocumentid: *mut u64,
        pcharacteroffset: *mut u32,
        pstatementcharcount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDocumentPositionWithName(
        &self,
        pdocumentname: *mut windows_core::BSTR,
        pline: *mut u32,
        pcolumn: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDebugProperty(&self) -> windows_core::Result<IJsDebugProperty> {
        self.not_implemented()
    }
    fn GetReturnAddress(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn Evaluate(
        &self,
        pexpressiontext: &windows_core::PCWSTR,
        ppdebugproperty: windows_core::OutRef<'_, IJsDebugProperty>,
        perror: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IJsDebugProcess_Impl for ActiveScriptContractMock_Impl {
    fn CreateStackWalker(&self, threadid: u32) -> windows_core::Result<IJsDebugStackWalker> {
        self.not_implemented()
    }
    fn CreateBreakPoint(
        &self,
        documentid: u64,
        characteroffset: u32,
        charactercount: u32,
        isenabled: windows_core::BOOL,
    ) -> windows_core::Result<IJsDebugBreakPoint> {
        self.not_implemented()
    }
    fn PerformAsyncBreak(&self, threadid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExternalStepAddress(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IJsDebugProperty_Impl for ActiveScriptContractMock_Impl {
    fn GetPropertyInfo(
        &self,
        nradix: u32,
        ppropertyinfo: *mut JsDebugPropertyInfo,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMembers(
        &self,
        members: JS_PROPERTY_MEMBERS,
    ) -> windows_core::Result<IJsEnumDebugProperty> {
        self.not_implemented()
    }
}

impl IJsDebugStackWalker_Impl for ActiveScriptContractMock_Impl {
    fn GetNext(&self) -> windows_core::Result<IJsDebugFrame> {
        self.not_implemented()
    }
}

impl IJsEnumDebugProperty_Impl for ActiveScriptContractMock_Impl {
    fn Next(
        &self,
        count: u32,
        ppdebugproperty: *mut Option<IJsDebugProperty>,
        pactualcount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMachineDebugManager_Impl for ActiveScriptContractMock_Impl {
    fn AddApplication(
        &self,
        pda: windows_core::Ref<'_, IRemoteDebugApplication>,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RemoveApplication(&self, dwappcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumApplications(&self) -> windows_core::Result<IEnumRemoteDebugApplications> {
        self.not_implemented()
    }
}

impl IMachineDebugManagerCookie_Impl for ActiveScriptContractMock_Impl {
    fn AddApplication(
        &self,
        pda: windows_core::Ref<'_, IRemoteDebugApplication>,
        dwdebugappcookie: u32,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RemoveApplication(
        &self,
        dwdebugappcookie: u32,
        dwappcookie: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumApplications(&self) -> windows_core::Result<IEnumRemoteDebugApplications> {
        self.not_implemented()
    }
}

impl IMachineDebugManagerEvents_Impl for ActiveScriptContractMock_Impl {
    fn onAddApplication(
        &self,
        pda: windows_core::Ref<'_, IRemoteDebugApplication>,
        dwappcookie: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn onRemoveApplication(
        &self,
        pda: windows_core::Ref<'_, IRemoteDebugApplication>,
        dwappcookie: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IProcessDebugManager32_Impl for ActiveScriptContractMock_Impl {
    fn CreateApplication(&self) -> windows_core::Result<IDebugApplication32> {
        self.not_implemented()
    }
    fn GetDefaultApplication(&self) -> windows_core::Result<IDebugApplication32> {
        self.not_implemented()
    }
    fn AddApplication(
        &self,
        pda: windows_core::Ref<'_, IDebugApplication32>,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RemoveApplication(&self, dwappcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDebugDocumentHelper(
        &self,
        punkouter: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<IDebugDocumentHelper32> {
        self.not_implemented()
    }
}

impl IProcessDebugManager64_Impl for ActiveScriptContractMock_Impl {
    fn CreateApplication(&self) -> windows_core::Result<IDebugApplication64> {
        self.not_implemented()
    }
    fn GetDefaultApplication(&self) -> windows_core::Result<IDebugApplication64> {
        self.not_implemented()
    }
    fn AddApplication(
        &self,
        pda: windows_core::Ref<'_, IDebugApplication64>,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RemoveApplication(&self, dwappcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDebugDocumentHelper(
        &self,
        punkouter: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<IDebugDocumentHelper64> {
        self.not_implemented()
    }
}

impl IProvideExpressionContexts_Impl for ActiveScriptContractMock_Impl {
    fn EnumExpressionContexts(&self) -> windows_core::Result<IEnumDebugExpressionContexts> {
        self.not_implemented()
    }
}

impl IRemoteDebugApplicationEvents_Impl for ActiveScriptContractMock_Impl {
    fn OnConnectDebugger(
        &self,
        pad: windows_core::Ref<'_, IApplicationDebugger>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDisconnectDebugger(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSetName(&self, pstrname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDebugOutput(&self, pstr: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnClose(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEnterBreakPoint(
        &self,
        prdat: windows_core::Ref<'_, IRemoteDebugApplicationThread>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLeaveBreakPoint(
        &self,
        prdat: windows_core::Ref<'_, IRemoteDebugApplicationThread>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCreateThread(
        &self,
        prdat: windows_core::Ref<'_, IRemoteDebugApplicationThread>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDestroyThread(
        &self,
        prdat: windows_core::Ref<'_, IRemoteDebugApplicationThread>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnBreakFlagChange(
        &self,
        abf: u32,
        prdatsteppingthread: windows_core::Ref<'_, IRemoteDebugApplicationThread>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRemoteDebugCriticalErrorEvent110_Impl for ActiveScriptContractMock_Impl {
    fn GetErrorInfo(
        &self,
        pbstrsource: *mut windows_core::BSTR,
        pmessageid: *mut i32,
        pbstrmessage: *mut windows_core::BSTR,
        pplocation: windows_core::OutRef<'_, IDebugDocumentContext>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRemoteDebugInfoEvent110_Impl for ActiveScriptContractMock_Impl {
    fn GetEventInfo(
        &self,
        pmessagetype: *mut DEBUG_EVENT_INFO_TYPE,
        pbstrmessage: *mut windows_core::BSTR,
        pbstrurl: *mut windows_core::BSTR,
        pplocation: windows_core::OutRef<'_, IDebugDocumentContext>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IScriptEntry_Impl for ActiveScriptContractMock_Impl {
    fn GetText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetText(&self, psz: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBody(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetBody(&self, psz: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, psz: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetItemName(&self, psz: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSignature(
        &self,
        ppti: windows_core::OutRef<'_, windows::Win32::System::Com::ITypeInfo>,
        pimethod: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSignature(
        &self,
        pti: windows_core::Ref<'_, windows::Win32::System::Com::ITypeInfo>,
        imethod: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRange(&self, pichmin: *mut u32, pcch: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IScriptNode_Impl for ActiveScriptContractMock_Impl {
    fn Alive(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParent(&self) -> windows_core::Result<IScriptNode> {
        self.not_implemented()
    }
    fn GetIndexInParent(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCookie(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberOfChildren(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetChild(&self, isn: u32) -> windows_core::Result<IScriptNode> {
        self.not_implemented()
    }
    fn GetLanguage(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreateChildEntry(
        &self,
        isn: u32,
        dwcookie: u32,
        pszdelimiter: &windows_core::PCWSTR,
    ) -> windows_core::Result<IScriptEntry> {
        self.not_implemented()
    }
    fn CreateChildHandler(
        &self,
        pszdefaultname: &windows_core::PCWSTR,
        prgpsznames: *const windows_core::PCWSTR,
        cpsznames: u32,
        pszevent: &windows_core::PCWSTR,
        pszdelimiter: &windows_core::PCWSTR,
        ptisignature: windows_core::Ref<'_, windows::Win32::System::Com::ITypeInfo>,
        imethodsignature: u32,
        isn: u32,
        dwcookie: u32,
    ) -> windows_core::Result<IScriptEntry> {
        self.not_implemented()
    }
}

impl IScriptInvocationContext_Impl for ActiveScriptContractMock_Impl {
    fn GetContextType(&self) -> windows_core::Result<SCRIPT_INVOCATION_CONTEXT_TYPE> {
        self.not_implemented()
    }
    fn GetContextDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetContextObject(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IScriptScriptlet_Impl for ActiveScriptContractMock_Impl {
    fn GetSubItemName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSubItemName(&self, psz: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetEventName(&self, psz: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSimpleEventName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSimpleEventName(&self, psz: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISimpleConnectionPoint_Impl for ActiveScriptContractMock_Impl {
    fn GetEventCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DescribeEvents(
        &self,
        ievent: u32,
        cevents: u32,
        prgid: *mut i32,
        prgbstr: *mut windows_core::BSTR,
        pceventsfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Advise(
        &self,
        pdisp: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITridentEventSink_Impl for ActiveScriptContractMock_Impl {
    fn FireEvent(
        &self,
        pstrevent: &windows_core::PCWSTR,
        pdp: *const windows::Win32::System::Com::DISPPARAMS,
        pvarres: *mut windows::Win32::System::Variant::VARIANT,
        pei: *mut windows::Win32::System::Com::EXCEPINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWebAppDiagnosticsObjectInitialization_Impl for ActiveScriptContractMock_Impl {
    fn Initialize(
        &self,
        hpassedhandle: windows::Win32::Foundation::HANDLE_PTR,
        pdebugapplication: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWebAppDiagnosticsSetup_Impl for ActiveScriptContractMock_Impl {
    fn DiagnosticsSupported(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CreateObjectWithSiteAtWebApp(
        &self,
        rclsid: *const windows_core::GUID,
        dwclscontext: u32,
        riid: *const windows_core::GUID,
        hpasstoobject: usize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn active_script_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(ActiveScriptContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<AsyncIDebugApplicationNodeEvents>();
            let _ = (interface.vtable().Begin_onAddChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_onAddChild)(interface.as_raw());
            let _ =
                (interface.vtable().Begin_onRemoveChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_onRemoveChild)(interface.as_raw());
            let _ = (interface.vtable().Begin_onDetach)(interface.as_raw());
            let _ = (interface.vtable().Finish_onDetach)(interface.as_raw());
            let _ = (interface.vtable().Begin_onAttach)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_onAttach)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IActiveScript>();
            let _ = (interface.vtable().SetScriptSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScriptSite)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetScriptState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScriptState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().AddNamedItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddTypeLib)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScriptDispatch)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCurrentScriptThreadID)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScriptThreadID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScriptThreadState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InterruptScriptThread)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveScriptAuthor>();
            let _ = (interface.vtable().AddNamedItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddScriptlet)(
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
            let _ = (interface.vtable().ParseScriptText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScriptTextAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScriptletTextAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguageFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventHandler)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveNamedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddTypeLib)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveTypeLib)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetChars)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInfoFromContext)(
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
            let _ = (interface.vtable().IsCommitChar)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptAuthorProcedure>();
            let _ = (interface.vtable().ParseProcedureText)(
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
            let interface = object.as_interface::<IActiveScriptDebug32>();
            let _ = (interface.vtable().GetScriptTextAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScriptletTextAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumCodeContextsOfPosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptDebug64>();
            let _ = (interface.vtable().GetScriptTextAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScriptletTextAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumCodeContextsOfPosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptEncode>();
            let _ = (interface.vtable().EncodeSection)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DecodeScript)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEncodeProgId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveScriptError>();
            let _ = (interface.vtable().GetExceptionInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourcePosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSourceLineText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveScriptError64>();
            let _ = (interface.vtable().GetSourcePosition64)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptErrorDebug>();
            let _ = (interface.vtable().GetDocumentContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStackFrame)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveScriptErrorDebug110>();
            let _ =
                (interface.vtable().GetExceptionThrownKind)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveScriptGarbageCollector>();
            let _ = (interface.vtable().CollectGarbage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveScriptHostEncode>();
            let _ = (interface.vtable().EncodeScriptHostFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptParse32>();
            let _ = (interface.vtable().InitNew)(interface.as_raw());
            let _ = (interface.vtable().AddScriptlet)(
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
            let _ = (interface.vtable().ParseScriptText)(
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
            let interface = object.as_interface::<IActiveScriptParse64>();
            let _ = (interface.vtable().InitNew)(interface.as_raw());
            let _ = (interface.vtable().AddScriptlet)(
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
            let _ = (interface.vtable().ParseScriptText)(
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
            let interface = object.as_interface::<IActiveScriptParseProcedure32>();
            let _ = (interface.vtable().ParseProcedureText)(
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
            let interface = object.as_interface::<IActiveScriptParseProcedure64>();
            let _ = (interface.vtable().ParseProcedureText)(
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
            let interface = object.as_interface::<IActiveScriptParseProcedureOld32>();
            let _ = (interface.vtable().ParseProcedureText)(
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
            let interface = object.as_interface::<IActiveScriptParseProcedureOld64>();
            let _ = (interface.vtable().ParseProcedureText)(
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
            let interface = object.as_interface::<IActiveScriptProfilerCallback>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScriptCompiled)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FunctionCompiled)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnFunctionEnter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnFunctionExit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptProfilerCallback2>();
            let _ = (interface.vtable().OnFunctionEnterByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnFunctionExitByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptProfilerCallback3>();
            let _ = (interface.vtable().SetWebWorkerId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveScriptProfilerControl>();
            let _ = (interface.vtable().StartProfiling)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetProfilerEventMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopProfiling)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveScriptProfilerControl2>();
            let _ = (interface.vtable().CompleteProfilerStart)(interface.as_raw());
            let _ = (interface.vtable().PrepareProfilerStop)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IActiveScriptProfilerControl3>();
            let _ = (interface.vtable().EnumHeap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveScriptProfilerControl4>();
            let _ = (interface.vtable().SummarizeHeap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveScriptProfilerControl5>();
            let _ = (interface.vtable().EnumHeap2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptProfilerHeapEnum>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOptionalInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FreeObjectAndOptionalInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNameIdMap)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptProperty>();
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptSIPInfo>();
            let _ = (interface.vtable().GetSIPOID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveScriptSite>();
            let _ = (interface.vtable().GetLCID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetDocVersionString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnScriptTerminate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnStateChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnScriptError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnEnterScript)(interface.as_raw());
            let _ = (interface.vtable().OnLeaveScript)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IActiveScriptSiteDebug32>();
            let _ = (interface.vtable().GetDocumentContextFromPosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetApplication)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetRootApplicationNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnScriptErrorDebug)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptSiteDebug64>();
            let _ = (interface.vtable().GetDocumentContextFromPosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetApplication)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetRootApplicationNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnScriptErrorDebug)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptSiteDebugEx>();
            let _ = (interface.vtable().OnCanNotJITScriptErrorDebug)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptSiteInterruptPoll>();
            let _ = (interface.vtable().QueryContinue)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IActiveScriptSiteTraceInfo>();
            let _ = (interface.vtable().SendScriptTraceInfo)(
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
            let interface = object.as_interface::<IActiveScriptSiteUIControl>();
            let _ = (interface.vtable().GetUIBehavior)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptSiteWindow>();
            let _ = (interface.vtable().GetWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableModeless)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveScriptStats>();
            let _ = (interface.vtable().GetStat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ResetStats)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IActiveScriptStringCompare>();
            let _ = (interface.vtable().StrComp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IActiveScriptTraceInfo>();
            let _ = (interface.vtable().StartScriptTracing)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().StopScriptTracing)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IActiveScriptWinRTErrorDebug>();
            let _ = (interface.vtable().GetRestrictedErrorString)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRestrictedErrorReference)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCapabilitySid)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IApplicationDebugger>();
            let _ = (interface.vtable().QueryAlive)(interface.as_raw());
            let _ = (interface.vtable().CreateInstanceAtDebugger)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().onDebugOutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onHandleBreakPoint)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().onClose)(interface.as_raw());
            let _ = (interface.vtable().onDebuggerEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IApplicationDebuggerUI>();
            let _ = (interface.vtable().BringDocumentToTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BringDocumentContextToTop)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBindEventHandler>();
            let _ = (interface.vtable().BindHandler)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugApplication11032>();
            let _ = (interface.vtable().SynchronousCallInMainThread)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AsynchronousCallInMainThread)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CallableWaitForHandles)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRemoteDebugApplication110>();
            let _ = (interface.vtable().SetDebuggerOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCurrentDebuggerOptions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMainThread)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugApplication11064>();
            let _ = (interface.vtable().SynchronousCallInMainThread)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AsynchronousCallInMainThread)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CallableWaitForHandles)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugApplication32>();
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StepOutComplete)(interface.as_raw());
            let _ = (interface.vtable().DebugOutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartDebugSession)(interface.as_raw());
            let _ = (interface.vtable().HandleBreakPoint)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().GetBreakFlags)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCurrentThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateAsyncDebugOperation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddStackFrameSniffer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveStackFrameSniffer)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryCurrentThreadIsDebuggerThread)(interface.as_raw());
            let _ = (interface.vtable().SynchronousCallInDebuggerThread)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().CreateApplicationNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FireDebuggerEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HandleRuntimeError)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FCanJitDebug)(interface.as_raw());
            let _ = (interface.vtable().FIsAutoJitDebugEnabled)(interface.as_raw());
            let _ = (interface.vtable().AddGlobalExpressionContextProvider)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveGlobalExpressionContextProvider)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRemoteDebugApplication>();
            let _ = (interface.vtable().ResumeFromBreakPoint)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CauseBreak)(interface.as_raw());
            let _ = (interface.vtable().ConnectDebugger)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisconnectDebugger)(interface.as_raw());
            let _ = (interface.vtable().GetDebugger)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateInstanceAtApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryAlive)(interface.as_raw());
            let _ = (interface.vtable().EnumThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRootNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumGlobalExpressionContexts)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugApplication64>();
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StepOutComplete)(interface.as_raw());
            let _ = (interface.vtable().DebugOutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartDebugSession)(interface.as_raw());
            let _ = (interface.vtable().HandleBreakPoint)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().GetBreakFlags)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCurrentThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateAsyncDebugOperation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddStackFrameSniffer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveStackFrameSniffer)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryCurrentThreadIsDebuggerThread)(interface.as_raw());
            let _ = (interface.vtable().SynchronousCallInDebuggerThread)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().CreateApplicationNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FireDebuggerEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HandleRuntimeError)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FCanJitDebug)(interface.as_raw());
            let _ = (interface.vtable().FIsAutoJitDebugEnabled)(interface.as_raw());
            let _ = (interface.vtable().AddGlobalExpressionContextProvider)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveGlobalExpressionContextProvider)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugApplicationNode>();
            let _ = (interface.vtable().EnumChildren)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParent)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDocumentProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Attach)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Detach)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDebugDocumentProvider>();
            let _ = (interface.vtable().GetDocument)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugDocumentInfo>();
            let _ = (interface.vtable().GetName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDocumentClassId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugApplicationNode100>();
            let _ = (interface.vtable().SetFilterForEventSink)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetExcludedDocuments)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryIsChildNode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugApplicationNodeEvents>();
            let _ = (interface.vtable().onAddChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onRemoveChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onDetach)(interface.as_raw());
            let _ = (interface.vtable().onAttach)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugApplicationThread>();
            let _ = (interface.vtable().SynchronousCallIntoThread32)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryIsCurrentThread)(interface.as_raw());
            let _ = (interface.vtable().QueryIsDebuggerThread)(interface.as_raw());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStateString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRemoteDebugApplicationThread>();
            let _ = (interface.vtable().GetSystemThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetApplication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumStackFrames)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNextStatement)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Suspend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSuspendCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugApplicationThread11032>();
            let _ = (interface.vtable().GetActiveThreadRequestCount)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().IsSuspendedForBreakPoint)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().IsThreadCallable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AsynchronousCallIntoThread)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugApplicationThread11064>();
            let _ = (interface.vtable().GetActiveThreadRequestCount)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().IsSuspendedForBreakPoint)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().IsThreadCallable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AsynchronousCallIntoThread)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugApplicationThread64>();
            let _ = (interface.vtable().SynchronousCallIntoThread64)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugApplicationThreadEvents110>();
            let _ = (interface.vtable().OnSuspendForBreakPoint)(interface.as_raw());
            let _ = (interface.vtable().OnResumeFromBreakPoint)(interface.as_raw());
            let _ = (interface.vtable().OnThreadRequestComplete)(interface.as_raw());
            let _ = (interface.vtable().OnBeginThreadRequest)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDebugAsyncOperation>();
            let _ =
                (interface.vtable().GetSyncDebugOperation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().QueryIsComplete)(interface.as_raw());
            let _ = (interface.vtable().GetResult)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugAsyncOperationCallBack>();
            let _ = (interface.vtable().onComplete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDebugCodeContext>();
            let _ = (interface.vtable().GetDocumentContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBreakPoint)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugCookie>();
            let _ = (interface.vtable().SetDebugCookie)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugDocumentContext>();
            let _ = (interface.vtable().GetDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumCodeContexts)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugDocumentHelper32>();
            let _ = (interface.vtable().Init)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Attach)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Detach)(interface.as_raw());
            let _ = (interface.vtable().AddUnicodeText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDBCSText)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDebugDocumentHost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDeferredText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DefineScriptBlock)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDefaultTextAttr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTextAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLongName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShortName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDocumentAttr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDebugApplicationNode)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScriptBlockInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDebugDocumentContext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BringDocumentToTop)(interface.as_raw());
            let _ = (interface.vtable().BringDocumentContextToTop)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugDocumentHelper64>();
            let _ = (interface.vtable().Init)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Attach)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Detach)(interface.as_raw());
            let _ = (interface.vtable().AddUnicodeText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDBCSText)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDebugDocumentHost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDeferredText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DefineScriptBlock)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDefaultTextAttr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTextAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLongName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShortName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDocumentAttr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDebugApplicationNode)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScriptBlockInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDebugDocumentContext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BringDocumentToTop)(interface.as_raw());
            let _ = (interface.vtable().BringDocumentContextToTop)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugDocumentHost>();
            let _ = (interface.vtable().GetDeferredText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScriptTextAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCreateDocumentContext)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPathName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyChanged)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDebugDocumentText>();
            let _ =
                (interface.vtable().GetDocumentAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPositionOfLine)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLineOfPosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPositionOfContext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetContextOfPosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugDocument>();
        }
        {
            let interface = object.as_interface::<IDebugDocumentTextAuthor>();
            let _ = (interface.vtable().InsertText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReplaceText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugDocumentTextEvents>();
            let _ = (interface.vtable().onDestroy)(interface.as_raw());
            let _ = (interface.vtable().onInsertText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().onRemoveText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().onReplaceText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().onUpdateTextAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().onUpdateDocumentAttributes)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugDocumentTextExternalAuthor>();
            let _ = (interface.vtable().GetPathName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyChanged)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDebugExpression>();
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().QueryIsComplete)(interface.as_raw());
            let _ = (interface.vtable().GetResultAsString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetResultAsDebugProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugExpressionCallBack>();
            let _ = (interface.vtable().onComplete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDebugExpressionContext>();
            let _ = (interface.vtable().ParseLanguageText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLanguageInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugFormatter>();
            let _ = (interface.vtable().GetStringForVariant)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetVariantForString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStringForVarType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugHelper>();
            let _ = (interface.vtable().CreatePropertyBrowser)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePropertyBrowserEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateSimpleConnectionPoint)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugSessionProvider>();
            let _ = (interface.vtable().StartDebugSession)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugStackFrame>();
            let _ = (interface.vtable().GetCodeContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescriptionString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLanguageString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDebugProperty)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugStackFrame110>();
            let _ = (interface.vtable().GetStackFrameType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScriptInvocationContext)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugStackFrameSniffer>();
            let _ = (interface.vtable().EnumStackFrames)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugStackFrameSnifferEx32>();
            let _ = (interface.vtable().EnumStackFramesEx32)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugStackFrameSnifferEx64>();
            let _ = (interface.vtable().EnumStackFramesEx64)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugSyncOperation>();
            let _ = (interface.vtable().GetTargetThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InProgressAbort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDebugThreadCall32>();
            let _ = (interface.vtable().ThreadCallHandler)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDebugThreadCall64>();
            let _ = (interface.vtable().ThreadCallHandler)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IEnumDebugApplicationNodes>();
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
            let interface = object.as_interface::<IEnumDebugCodeContexts>();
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
            let interface = object.as_interface::<IEnumDebugExpressionContexts>();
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
            let interface = object.as_interface::<IEnumDebugStackFrames>();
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
            let interface = object.as_interface::<IEnumDebugStackFrames64>();
            let _ = (interface.vtable().Next64)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IEnumJsStackFrames>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IEnumRemoteDebugApplicationThreads>();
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
            let interface = object.as_interface::<IEnumRemoteDebugApplications>();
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
            let interface = object.as_interface::<IJsDebug>();
            let _ = (interface.vtable().OpenVirtualProcess)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IJsDebugBreakPoint>();
            let _ = (interface.vtable().IsEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw());
            let _ = (interface.vtable().Disable)(interface.as_raw());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().GetDocumentPosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IJsDebugDataTarget>();
            let _ = (interface.vtable().ReadMemory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteMemory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AllocateVirtualMemory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FreeVirtualMemory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTlsValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReadBSTR)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReadNullTerminatedString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateStackFrameEnumerator)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetThreadContext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IJsDebugFrame>();
            let _ = (interface.vtable().GetStackRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocumentPositionWithId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDocumentPositionWithName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDebugProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReturnAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Evaluate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IJsDebugProcess>();
            let _ = (interface.vtable().CreateStackWalker)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateBreakPoint)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PerformAsyncBreak)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetExternalStepAddress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IJsDebugProperty>();
            let _ = (interface.vtable().GetPropertyInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMembers)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IJsDebugStackWalker>();
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IJsEnumDebugProperty>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMachineDebugManager>();
            let _ = (interface.vtable().AddApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveApplication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumApplications)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMachineDebugManagerCookie>();
            let _ = (interface.vtable().AddApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumApplications)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMachineDebugManagerEvents>();
            let _ = (interface.vtable().onAddApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().onRemoveApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IProcessDebugManager32>();
            let _ = (interface.vtable().CreateApplication)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetDefaultApplication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveApplication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateDebugDocumentHelper)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IProcessDebugManager64>();
            let _ = (interface.vtable().CreateApplication)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetDefaultApplication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveApplication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateDebugDocumentHelper)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IProvideExpressionContexts>();
            let _ =
                (interface.vtable().EnumExpressionContexts)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRemoteDebugApplicationEvents>();
            let _ = (interface.vtable().OnConnectDebugger)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDisconnectDebugger)(interface.as_raw());
            let _ = (interface.vtable().OnSetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDebugOutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnClose)(interface.as_raw());
            let _ = (interface.vtable().OnEnterBreakPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnLeaveBreakPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnCreateThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDestroyThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnBreakFlagChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRemoteDebugCriticalErrorEvent110>();
            let _ = (interface.vtable().GetErrorInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRemoteDebugInfoEvent110>();
            let _ = (interface.vtable().GetEventInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IScriptEntry>();
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBody)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBody)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetItemName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignature)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSignature)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IScriptNode>();
            let _ = (interface.vtable().Alive)(interface.as_raw());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().GetParent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIndexInParent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCookie)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetNumberOfChildren)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChild)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateChildEntry)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateChildHandler)(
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
            let interface = object.as_interface::<IScriptInvocationContext>();
            let _ = (interface.vtable().GetContextType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetContextDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContextObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IScriptScriptlet>();
            let _ = (interface.vtable().GetSubItemName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubItemName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSimpleEventName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSimpleEventName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISimpleConnectionPoint>();
            let _ = (interface.vtable().GetEventCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DescribeEvents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Advise)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITridentEventSink>();
            let _ = (interface.vtable().FireEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWebAppDiagnosticsObjectInitialization>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWebAppDiagnosticsSetup>();
            let _ =
                (interface.vtable().DiagnosticsSupported)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateObjectWithSiteAtWebApp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        460,
        "every cataloged Windows.Win32.System.Diagnostics.Debug.ActiveScript COM method and required base vtable slot was dispatched"
    );
}
