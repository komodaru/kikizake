#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Diagnostics::Debug::Extensions::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    ICodeAddressConcept,
    IComparableConcept,
    IDataModelConcept,
    IDataModelManager,
    IDataModelManager2,
    IDataModelNameBinder,
    IDataModelScript,
    IDataModelScriptClient,
    IDataModelScriptDebug,
    IDataModelScriptDebug2,
    IDataModelScriptDebugBreakpoint,
    IDataModelScriptDebugBreakpointEnumerator,
    IDataModelScriptDebugClient,
    IDataModelScriptDebugStack,
    IDataModelScriptDebugStackFrame,
    IDataModelScriptDebugVariableSetEnumerator,
    IDataModelScriptHostContext,
    IDataModelScriptManager,
    IDataModelScriptProvider,
    IDataModelScriptProviderEnumerator,
    IDataModelScriptTemplate,
    IDataModelScriptTemplateEnumerator,
    IDebugAdvanced,
    IDebugAdvanced2,
    IDebugAdvanced3,
    IDebugAdvanced4,
    IDebugBreakpoint,
    IDebugBreakpoint2,
    IDebugBreakpoint3,
    IDebugClient,
    IDebugClient2,
    IDebugClient3,
    IDebugClient4,
    IDebugClient5,
    IDebugClient6,
    IDebugClient7,
    IDebugClient8,
    IDebugControl,
    IDebugControl2,
    IDebugControl3,
    IDebugControl4,
    IDebugControl5,
    IDebugControl6,
    IDebugControl7,
    IDebugDataSpaces,
    IDebugDataSpaces2,
    IDebugDataSpaces3,
    IDebugDataSpaces4,
    IDebugEventCallbacks,
    IDebugEventCallbacksWide,
    IDebugEventContextCallbacks,
    IDebugFailureAnalysis,
    IDebugFailureAnalysis2,
    IDebugFailureAnalysis3,
    IDebugHost,
    IDebugHostBaseClass,
    IDebugHostSymbol,
    IDebugHostConstant,
    IDebugHostContext,
    IDebugHostData,
    IDebugHostErrorSink,
    IDebugHostEvaluator,
    IDebugHostEvaluator2,
    IDebugHostExtensibility,
    IDebugHostField,
    IDebugHostMemory,
    IDebugHostMemory2,
    IDebugHostModule,
    IDebugHostModule2,
    IDebugHostModuleSignature,
    IDebugHostPublic,
    IDebugHostScriptHost,
    IDebugHostStatus,
    IDebugHostSymbol2,
    IDebugHostSymbolEnumerator,
    IDebugHostSymbols,
    IDebugHostType,
    IDebugHostType2,
    IDebugHostTypeSignature,
    IDebugInputCallbacks,
    IDebugOutputCallbacks,
    IDebugOutputCallbacks2,
    IDebugOutputCallbacksWide,
    IDebugOutputStream,
    IDebugPlmClient,
    IDebugPlmClient2,
    IDebugPlmClient3,
    IDebugRegisters,
    IDebugRegisters2,
    IDebugSymbolGroup,
    IDebugSymbolGroup2,
    IDebugSymbols,
    IDebugSymbols2,
    IDebugSymbols3,
    IDebugSymbols4,
    IDebugSymbols5,
    IDebugSystemObjects,
    IDebugSystemObjects2,
    IDebugSystemObjects3,
    IDebugSystemObjects4,
    IDynamicConceptProviderConcept,
    IDynamicKeyProviderConcept,
    IEquatableConcept,
    IHostDataModelAccess,
    IIndexableConcept,
    IIterableConcept,
    IKeyEnumerator,
    IKeyStore,
    IModelIterator,
    IModelKeyReference,
    IModelKeyReference2,
    IModelMethod,
    IModelObject,
    IModelPropertyAccessor,
    IPreferredRuntimeTypeConcept,
    IRawEnumerator,
    IStringDisplayableConcept
)]
#[derive(Default)]
struct DebugExtensionsContractMock {
    invocations: AtomicUsize,
}

impl DebugExtensionsContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl ICodeAddressConcept_Impl for DebugExtensionsContractMock_Impl {
    fn GetContainingSymbol(&self, pcontextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<IDebugHostSymbol> {
        self.not_implemented()
    }
}

impl IComparableConcept_Impl for DebugExtensionsContractMock_Impl {
    fn CompareObjects(&self, contextobject: windows_core::Ref<'_, IModelObject>, otherobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IDataModelConcept_Impl for DebugExtensionsContractMock_Impl {
    fn InitializeObject(&self, modelobject: windows_core::Ref<'_, IModelObject>, matchingtypesignature: windows_core::Ref<'_, IDebugHostTypeSignature>, wildcardmatches: windows_core::Ref<'_, IDebugHostSymbolEnumerator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IDataModelManager_Impl for DebugExtensionsContractMock_Impl {
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateNoValue(&self) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn CreateErrorObject(&self, hrerror: windows_core::HRESULT, pwszmessage: &windows_core::PCWSTR) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn CreateTypedObject(&self, context: windows_core::Ref<'_, IDebugHostContext>, objectlocation: &Location, objecttype: windows_core::Ref<'_, IDebugHostType>) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn CreateTypedObjectReference(&self, context: windows_core::Ref<'_, IDebugHostContext>, objectlocation: &Location, objecttype: windows_core::Ref<'_, IDebugHostType>) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn CreateSyntheticObject(&self, context: windows_core::Ref<'_, IDebugHostContext>) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn CreateDataModelObject(&self, datamodel: windows_core::Ref<'_, IDataModelConcept>) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn CreateIntrinsicObject(&self, objectkind: ModelObjectKind, intrinsicdata: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn CreateTypedIntrinsicObject(&self, intrinsicdata: *const windows::Win32::System::Variant::VARIANT, r#type: windows_core::Ref<'_, IDebugHostType>) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn GetModelForTypeSignature(&self, typesignature: windows_core::Ref<'_, IDebugHostTypeSignature>) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn GetModelForType(&self, r#type: windows_core::Ref<'_, IDebugHostType>, datamodel: windows_core::OutRef<'_, IModelObject>, typesignature: windows_core::OutRef<'_, IDebugHostTypeSignature>, wildcardmatches: windows_core::OutRef<'_, IDebugHostSymbolEnumerator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterModelForTypeSignature(&self, typesignature: windows_core::Ref<'_, IDebugHostTypeSignature>, datamodel: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterModelForTypeSignature(&self, datamodel: windows_core::Ref<'_, IModelObject>, typesignature: windows_core::Ref<'_, IDebugHostTypeSignature>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterExtensionForTypeSignature(&self, typesignature: windows_core::Ref<'_, IDebugHostTypeSignature>, datamodel: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterExtensionForTypeSignature(&self, datamodel: windows_core::Ref<'_, IModelObject>, typesignature: windows_core::Ref<'_, IDebugHostTypeSignature>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateMetadataStore(&self, parentstore: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<IKeyStore> {
        self.not_implemented()
    }
    fn GetRootNamespace(&self) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn RegisterNamedModel(&self, modelname: &windows_core::PCWSTR, modeobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterNamedModel(&self, modelname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AcquireNamedModel(&self, modelname: &windows_core::PCWSTR) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
}

impl IDataModelManager2_Impl for DebugExtensionsContractMock_Impl {
    fn AcquireSubNamespace(&self, modelname: &windows_core::PCWSTR, subnamespacemodelname: &windows_core::PCWSTR, accessname: &windows_core::PCWSTR, metadata: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn CreateTypedIntrinsicObjectEx(&self, context: windows_core::Ref<'_, IDebugHostContext>, intrinsicdata: *const windows::Win32::System::Variant::VARIANT, r#type: windows_core::Ref<'_, IDebugHostType>) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
}

impl IDataModelNameBinder_Impl for DebugExtensionsContractMock_Impl {
    fn BindValue(&self, contextobject: windows_core::Ref<'_, IModelObject>, name: &windows_core::PCWSTR, value: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BindReference(&self, contextobject: windows_core::Ref<'_, IModelObject>, name: &windows_core::PCWSTR, reference: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateValues(&self, contextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<IKeyEnumerator> {
        self.not_implemented()
    }
    fn EnumerateReferences(&self, contextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<IKeyEnumerator> {
        self.not_implemented()
    }
}

impl IDataModelScript_Impl for DebugExtensionsContractMock_Impl {
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Rename(&self, scriptname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Populate(&self, contentstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self, client: windows_core::Ref<'_, IDataModelScriptClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unlink(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsInvocable(&self) -> windows_core::Result<bool> {
        self.not_implemented()
    }
    fn InvokeMain(&self, client: windows_core::Ref<'_, IDataModelScriptClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataModelScriptClient_Impl for DebugExtensionsContractMock_Impl {
    fn ReportError(&self, errclass: ErrorClass, hrfail: windows_core::HRESULT, message: &windows_core::PCWSTR, line: u32, position: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataModelScriptDebug_Impl for DebugExtensionsContractMock_Impl {
    fn GetDebugState(&self) -> ScriptDebugState {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetCurrentPosition(&self, currentposition: *mut ScriptDebugPosition, positionspanend: *mut ScriptDebugPosition, linetext: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStack(&self) -> windows_core::Result<IDataModelScriptDebugStack> {
        self.not_implemented()
    }
    fn SetBreakpoint(&self, lineposition: u32, columnposition: u32) -> windows_core::Result<IDataModelScriptDebugBreakpoint> {
        self.not_implemented()
    }
    fn FindBreakpointById(&self, breakpointid: u64) -> windows_core::Result<IDataModelScriptDebugBreakpoint> {
        self.not_implemented()
    }
    fn EnumerateBreakpoints(&self) -> windows_core::Result<IDataModelScriptDebugBreakpointEnumerator> {
        self.not_implemented()
    }
    fn GetEventFilter(&self, eventfilter: ScriptDebugEventFilter) -> windows_core::Result<bool> {
        self.not_implemented()
    }
    fn SetEventFilter(&self, eventfilter: ScriptDebugEventFilter, isbreakenabled: u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartDebugging(&self, debugclient: windows_core::Ref<'_, IDataModelScriptDebugClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopDebugging(&self, debugclient: windows_core::Ref<'_, IDataModelScriptDebugClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataModelScriptDebug2_Impl for DebugExtensionsContractMock_Impl {
    fn SetBreakpointAtFunction(&self, functionname: &windows_core::PCWSTR) -> windows_core::Result<IDataModelScriptDebugBreakpoint> {
        self.not_implemented()
    }
}

impl IDataModelScriptDebugBreakpoint_Impl for DebugExtensionsContractMock_Impl {
    fn GetId(&self) -> u64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn IsEnabled(&self) -> bool {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Enable(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Disable(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Remove(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn GetPosition(&self, position: *mut ScriptDebugPosition, positionspanend: *mut ScriptDebugPosition, linetext: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataModelScriptDebugBreakpointEnumerator_Impl for DebugExtensionsContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNext(&self) -> windows_core::Result<IDataModelScriptDebugBreakpoint> {
        self.not_implemented()
    }
}

impl IDataModelScriptDebugClient_Impl for DebugExtensionsContractMock_Impl {
    fn NotifyDebugEvent(&self, peventinfo: *const ScriptDebugEventInformation, pscript: windows_core::Ref<'_, IDataModelScript>, peventdataobject: windows_core::Ref<'_, IModelObject>, resumeeventkind: *mut ScriptExecutionKind) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataModelScriptDebugStack_Impl for DebugExtensionsContractMock_Impl {
    fn GetFrameCount(&self) -> u64 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetStackFrame(&self, framenumber: u64) -> windows_core::Result<IDataModelScriptDebugStackFrame> {
        self.not_implemented()
    }
}

impl IDataModelScriptDebugStackFrame_Impl for DebugExtensionsContractMock_Impl {
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPosition(&self, position: *mut ScriptDebugPosition, positionspanend: *mut ScriptDebugPosition, linetext: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTransitionPoint(&self) -> windows_core::Result<bool> {
        self.not_implemented()
    }
    fn GetTransition(&self, transitionscript: windows_core::OutRef<'_, IDataModelScript>, istransitioncontiguous: *mut bool) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Evaluate(&self, pwszexpression: &windows_core::PCWSTR) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn EnumerateLocals(&self) -> windows_core::Result<IDataModelScriptDebugVariableSetEnumerator> {
        self.not_implemented()
    }
    fn EnumerateArguments(&self) -> windows_core::Result<IDataModelScriptDebugVariableSetEnumerator> {
        self.not_implemented()
    }
}

impl IDataModelScriptDebugVariableSetEnumerator_Impl for DebugExtensionsContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNext(&self, variablename: *mut windows_core::BSTR, variablevalue: windows_core::OutRef<'_, IModelObject>, variablemetadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataModelScriptHostContext_Impl for DebugExtensionsContractMock_Impl {
    fn NotifyScriptChange(&self, script: windows_core::Ref<'_, IDataModelScript>, changekind: ScriptChangeKind) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNamespaceObject(&self) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
}

impl IDataModelScriptManager_Impl for DebugExtensionsContractMock_Impl {
    fn GetDefaultNameBinder(&self) -> windows_core::Result<IDataModelNameBinder> {
        self.not_implemented()
    }
    fn RegisterScriptProvider(&self, provider: windows_core::Ref<'_, IDataModelScriptProvider>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterScriptProvider(&self, provider: windows_core::Ref<'_, IDataModelScriptProvider>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindProviderForScriptType(&self, scripttype: &windows_core::PCWSTR) -> windows_core::Result<IDataModelScriptProvider> {
        self.not_implemented()
    }
    fn FindProviderForScriptExtension(&self, scriptextension: &windows_core::PCWSTR) -> windows_core::Result<IDataModelScriptProvider> {
        self.not_implemented()
    }
    fn EnumerateScriptProviders(&self) -> windows_core::Result<IDataModelScriptProviderEnumerator> {
        self.not_implemented()
    }
}

impl IDataModelScriptProvider_Impl for DebugExtensionsContractMock_Impl {
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetExtension(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreateScript(&self) -> windows_core::Result<IDataModelScript> {
        self.not_implemented()
    }
    fn GetDefaultTemplateContent(&self) -> windows_core::Result<IDataModelScriptTemplate> {
        self.not_implemented()
    }
    fn EnumerateTemplates(&self) -> windows_core::Result<IDataModelScriptTemplateEnumerator> {
        self.not_implemented()
    }
}

impl IDataModelScriptProviderEnumerator_Impl for DebugExtensionsContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNext(&self) -> windows_core::Result<IDataModelScriptProvider> {
        self.not_implemented()
    }
}

impl IDataModelScriptTemplate_Impl for DebugExtensionsContractMock_Impl {
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetContent(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
}

impl IDataModelScriptTemplateEnumerator_Impl for DebugExtensionsContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNext(&self) -> windows_core::Result<IDataModelScriptTemplate> {
        self.not_implemented()
    }
}

impl IDebugAdvanced_Impl for DebugExtensionsContractMock_Impl {
    fn GetThreadContext(&self, context: *mut core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetThreadContext(&self, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugAdvanced2_Impl for DebugExtensionsContractMock_Impl {
    fn GetThreadContext(&self, context: *mut core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetThreadContext(&self, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Request(&self, request: u32, inbuffer: *const core::ffi::c_void, inbuffersize: u32, outbuffer: *mut core::ffi::c_void, outbuffersize: u32, outsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileInformation(&self, which: u32, sourcefile: &windows_core::PCSTR, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFileAndToken(&self, startelement: u32, modaddr: u64, file: &windows_core::PCSTR, flags: u32, filetoken: *const core::ffi::c_void, filetokensize: u32, foundelement: *mut u32, buffer: windows_core::PSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolInformation(&self, which: u32, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32, stringbuffer: windows_core::PSTR, stringbuffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemObjectInformation(&self, which: u32, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugAdvanced3_Impl for DebugExtensionsContractMock_Impl {
    fn GetThreadContext(&self, context: *mut core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetThreadContext(&self, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Request(&self, request: u32, inbuffer: *const core::ffi::c_void, inbuffersize: u32, outbuffer: *mut core::ffi::c_void, outbuffersize: u32, outsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileInformation(&self, which: u32, sourcefile: &windows_core::PCSTR, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFileAndToken(&self, startelement: u32, modaddr: u64, file: &windows_core::PCSTR, flags: u32, filetoken: *const core::ffi::c_void, filetokensize: u32, foundelement: *mut u32, buffer: windows_core::PSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolInformation(&self, which: u32, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32, stringbuffer: windows_core::PSTR, stringbuffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemObjectInformation(&self, which: u32, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileInformationWide(&self, which: u32, sourcefile: &windows_core::PCWSTR, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFileAndTokenWide(&self, startelement: u32, modaddr: u64, file: &windows_core::PCWSTR, flags: u32, filetoken: *const core::ffi::c_void, filetokensize: u32, foundelement: *mut u32, buffer: windows_core::PWSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolInformationWide(&self, which: u32, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32, stringbuffer: windows_core::PWSTR, stringbuffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugAdvanced4_Impl for DebugExtensionsContractMock_Impl {
    fn GetThreadContext(&self, context: *mut core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetThreadContext(&self, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Request(&self, request: u32, inbuffer: *const core::ffi::c_void, inbuffersize: u32, outbuffer: *mut core::ffi::c_void, outbuffersize: u32, outsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileInformation(&self, which: u32, sourcefile: &windows_core::PCSTR, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFileAndToken(&self, startelement: u32, modaddr: u64, file: &windows_core::PCSTR, flags: u32, filetoken: *const core::ffi::c_void, filetokensize: u32, foundelement: *mut u32, buffer: windows_core::PSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolInformation(&self, which: u32, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32, stringbuffer: windows_core::PSTR, stringbuffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemObjectInformation(&self, which: u32, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileInformationWide(&self, which: u32, sourcefile: &windows_core::PCWSTR, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFileAndTokenWide(&self, startelement: u32, modaddr: u64, file: &windows_core::PCWSTR, flags: u32, filetoken: *const core::ffi::c_void, filetokensize: u32, foundelement: *mut u32, buffer: windows_core::PWSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolInformationWide(&self, which: u32, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32, stringbuffer: windows_core::PWSTR, stringbuffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolInformationWideEx(&self, which: u32, arg64: u64, arg32: u32, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32, stringbuffer: windows_core::PWSTR, stringbuffersize: u32, stringsize: *mut u32, pinfoex: *mut SYMBOL_INFO_EX) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugBreakpoint_Impl for DebugExtensionsContractMock_Impl {
    fn GetId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetType(&self, breaktype: *mut u32, proctype: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAdder(&self) -> windows_core::Result<IDebugClient> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetOffset(&self, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDataParameters(&self, size: *mut u32, accesstype: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDataParameters(&self, size: u32, accesstype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPassCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetPassCount(&self, count: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentPassCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMatchThreadId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMatchThreadId(&self, thread: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCommand(&self, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCommand(&self, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetExpression(&self, buffer: windows_core::PSTR, buffersize: u32, expressionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOffsetExpression(&self, expression: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParameters(&self, params: *mut DEBUG_BREAKPOINT_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugBreakpoint2_Impl for DebugExtensionsContractMock_Impl {
    fn GetId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetType(&self, breaktype: *mut u32, proctype: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAdder(&self) -> windows_core::Result<IDebugClient> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetOffset(&self, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDataParameters(&self, size: *mut u32, accesstype: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDataParameters(&self, size: u32, accesstype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPassCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetPassCount(&self, count: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentPassCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMatchThreadId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMatchThreadId(&self, thread: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCommand(&self, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCommand(&self, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetExpression(&self, buffer: windows_core::PSTR, buffersize: u32, expressionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOffsetExpression(&self, expression: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParameters(&self, params: *mut DEBUG_BREAKPOINT_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCommandWide(&self, buffer: windows_core::PWSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCommandWide(&self, command: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetExpressionWide(&self, buffer: windows_core::PWSTR, buffersize: u32, expressionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOffsetExpressionWide(&self, expression: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugBreakpoint3_Impl for DebugExtensionsContractMock_Impl {
    fn GetId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetType(&self, breaktype: *mut u32, proctype: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAdder(&self) -> windows_core::Result<IDebugClient> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetOffset(&self, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDataParameters(&self, size: *mut u32, accesstype: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDataParameters(&self, size: u32, accesstype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPassCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetPassCount(&self, count: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentPassCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetMatchThreadId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMatchThreadId(&self, thread: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCommand(&self, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCommand(&self, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetExpression(&self, buffer: windows_core::PSTR, buffersize: u32, expressionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOffsetExpression(&self, expression: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParameters(&self, params: *mut DEBUG_BREAKPOINT_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCommandWide(&self, buffer: windows_core::PWSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCommandWide(&self, command: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetExpressionWide(&self, buffer: windows_core::PWSTR, buffersize: u32, expressionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOffsetExpressionWide(&self, expression: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGuid(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IDebugClient_Impl for DebugExtensionsContractMock_Impl {
    fn AttachKernel(&self, flags: u32, connectoptions: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKernelConnectionOptions(&self, buffer: windows_core::PSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKernelConnectionOptions(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartProcessServer(&self, flags: u32, options: &windows_core::PCSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectProcessServer(&self, remoteoptions: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn DisconnectProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIds(&self, server: u64, ids: *mut u32, count: u32, actualcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableName(&self, server: u64, exename: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescription(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachProcess(&self, server: u64, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessA(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFile(&self, dumpfile: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile(&self, dumpfile: &windows_core::PCSTR, qualifier: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectSession(&self, flags: u32, historylimit: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartServer(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputServers(&self, outputcontrol: u32, machine: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSession(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExitCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DispatchCallbacks(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitDispatch(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateClient(&self) -> windows_core::Result<IDebugClient> {
        self.not_implemented()
    }
    fn GetInputCallbacks(&self) -> windows_core::Result<IDebugInputCallbacks> {
        self.not_implemented()
    }
    fn SetInputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugInputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCallbacks(&self) -> windows_core::Result<IDebugOutputCallbacks> {
        self.not_implemented()
    }
    fn SetOutputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputWidth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputWidth(&self, columns: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputLinePrefix(&self, buffer: windows_core::PSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputLinePrefix(&self, prefix: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentity(&self, buffer: windows_core::PSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputIdentity(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventCallbacks(&self) -> windows_core::Result<IDebugEventCallbacks> {
        self.not_implemented()
    }
    fn SetEventCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushCallbacks(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugClient2_Impl for DebugExtensionsContractMock_Impl {
    fn AttachKernel(&self, flags: u32, connectoptions: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKernelConnectionOptions(&self, buffer: windows_core::PSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKernelConnectionOptions(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartProcessServer(&self, flags: u32, options: &windows_core::PCSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectProcessServer(&self, remoteoptions: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn DisconnectProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIds(&self, server: u64, ids: *mut u32, count: u32, actualcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableName(&self, server: u64, exename: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescription(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachProcess(&self, server: u64, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessA(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFile(&self, dumpfile: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile(&self, dumpfile: &windows_core::PCSTR, qualifier: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectSession(&self, flags: u32, historylimit: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartServer(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputServers(&self, outputcontrol: u32, machine: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSession(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExitCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DispatchCallbacks(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitDispatch(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateClient(&self) -> windows_core::Result<IDebugClient> {
        self.not_implemented()
    }
    fn GetInputCallbacks(&self) -> windows_core::Result<IDebugInputCallbacks> {
        self.not_implemented()
    }
    fn SetInputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugInputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCallbacks(&self) -> windows_core::Result<IDebugOutputCallbacks> {
        self.not_implemented()
    }
    fn SetOutputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputWidth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputWidth(&self, columns: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputLinePrefix(&self, buffer: windows_core::PSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputLinePrefix(&self, prefix: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentity(&self, buffer: windows_core::PSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputIdentity(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventCallbacks(&self) -> windows_core::Result<IDebugEventCallbacks> {
        self.not_implemented()
    }
    fn SetEventCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushCallbacks(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile2(&self, dumpfile: &windows_core::PCSTR, qualifier: u32, formatflags: u32, comment: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDumpInformationFile(&self, infofile: &windows_core::PCSTR, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForProcessServerEnd(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsKernelDebuggerEnabled(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbandonCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugClient3_Impl for DebugExtensionsContractMock_Impl {
    fn AttachKernel(&self, flags: u32, connectoptions: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKernelConnectionOptions(&self, buffer: windows_core::PSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKernelConnectionOptions(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartProcessServer(&self, flags: u32, options: &windows_core::PCSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectProcessServer(&self, remoteoptions: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn DisconnectProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIds(&self, server: u64, ids: *mut u32, count: u32, actualcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableName(&self, server: u64, exename: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescription(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachProcess(&self, server: u64, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessA(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFile(&self, dumpfile: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile(&self, dumpfile: &windows_core::PCSTR, qualifier: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectSession(&self, flags: u32, historylimit: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartServer(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputServers(&self, outputcontrol: u32, machine: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSession(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExitCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DispatchCallbacks(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitDispatch(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateClient(&self) -> windows_core::Result<IDebugClient> {
        self.not_implemented()
    }
    fn GetInputCallbacks(&self) -> windows_core::Result<IDebugInputCallbacks> {
        self.not_implemented()
    }
    fn SetInputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugInputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCallbacks(&self) -> windows_core::Result<IDebugOutputCallbacks> {
        self.not_implemented()
    }
    fn SetOutputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputWidth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputWidth(&self, columns: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputLinePrefix(&self, buffer: windows_core::PSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputLinePrefix(&self, prefix: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentity(&self, buffer: windows_core::PSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputIdentity(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventCallbacks(&self) -> windows_core::Result<IDebugEventCallbacks> {
        self.not_implemented()
    }
    fn SetEventCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushCallbacks(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile2(&self, dumpfile: &windows_core::PCSTR, qualifier: u32, formatflags: u32, comment: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDumpInformationFile(&self, infofile: &windows_core::PCSTR, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForProcessServerEnd(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsKernelDebuggerEnabled(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbandonCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableNameWide(&self, server: u64, exename: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescriptionWide(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PWSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PWSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttachWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugClient4_Impl for DebugExtensionsContractMock_Impl {
    fn AttachKernel(&self, flags: u32, connectoptions: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKernelConnectionOptions(&self, buffer: windows_core::PSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKernelConnectionOptions(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartProcessServer(&self, flags: u32, options: &windows_core::PCSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectProcessServer(&self, remoteoptions: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn DisconnectProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIds(&self, server: u64, ids: *mut u32, count: u32, actualcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableName(&self, server: u64, exename: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescription(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachProcess(&self, server: u64, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessA(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFile(&self, dumpfile: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile(&self, dumpfile: &windows_core::PCSTR, qualifier: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectSession(&self, flags: u32, historylimit: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartServer(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputServers(&self, outputcontrol: u32, machine: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSession(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExitCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DispatchCallbacks(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitDispatch(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateClient(&self) -> windows_core::Result<IDebugClient> {
        self.not_implemented()
    }
    fn GetInputCallbacks(&self) -> windows_core::Result<IDebugInputCallbacks> {
        self.not_implemented()
    }
    fn SetInputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugInputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCallbacks(&self) -> windows_core::Result<IDebugOutputCallbacks> {
        self.not_implemented()
    }
    fn SetOutputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputWidth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputWidth(&self, columns: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputLinePrefix(&self, buffer: windows_core::PSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputLinePrefix(&self, prefix: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentity(&self, buffer: windows_core::PSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputIdentity(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventCallbacks(&self) -> windows_core::Result<IDebugEventCallbacks> {
        self.not_implemented()
    }
    fn SetEventCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushCallbacks(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile2(&self, dumpfile: &windows_core::PCSTR, qualifier: u32, formatflags: u32, comment: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDumpInformationFile(&self, infofile: &windows_core::PCSTR, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForProcessServerEnd(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsKernelDebuggerEnabled(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbandonCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableNameWide(&self, server: u64, exename: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescriptionWide(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PWSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PWSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttachWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64, qualifier: u32, formatflags: u32, comment: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDumpInformationFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberDumpFiles(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDumpFile(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32, handle: *mut u64, r#type: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDumpFileWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32, handle: *mut u64, r#type: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugClient5_Impl for DebugExtensionsContractMock_Impl {
    fn AttachKernel(&self, flags: u32, connectoptions: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKernelConnectionOptions(&self, buffer: windows_core::PSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKernelConnectionOptions(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartProcessServer(&self, flags: u32, options: &windows_core::PCSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectProcessServer(&self, remoteoptions: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn DisconnectProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIds(&self, server: u64, ids: *mut u32, count: u32, actualcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableName(&self, server: u64, exename: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescription(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachProcess(&self, server: u64, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessA(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFile(&self, dumpfile: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile(&self, dumpfile: &windows_core::PCSTR, qualifier: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectSession(&self, flags: u32, historylimit: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartServer(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputServers(&self, outputcontrol: u32, machine: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSession(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExitCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DispatchCallbacks(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitDispatch(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateClient(&self) -> windows_core::Result<IDebugClient> {
        self.not_implemented()
    }
    fn GetInputCallbacks(&self) -> windows_core::Result<IDebugInputCallbacks> {
        self.not_implemented()
    }
    fn SetInputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugInputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCallbacks(&self) -> windows_core::Result<IDebugOutputCallbacks> {
        self.not_implemented()
    }
    fn SetOutputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputWidth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputWidth(&self, columns: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputLinePrefix(&self, buffer: windows_core::PSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputLinePrefix(&self, prefix: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentity(&self, buffer: windows_core::PSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputIdentity(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventCallbacks(&self) -> windows_core::Result<IDebugEventCallbacks> {
        self.not_implemented()
    }
    fn SetEventCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushCallbacks(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile2(&self, dumpfile: &windows_core::PCSTR, qualifier: u32, formatflags: u32, comment: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDumpInformationFile(&self, infofile: &windows_core::PCSTR, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForProcessServerEnd(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsKernelDebuggerEnabled(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbandonCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableNameWide(&self, server: u64, exename: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescriptionWide(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PWSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PWSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttachWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64, qualifier: u32, formatflags: u32, comment: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDumpInformationFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberDumpFiles(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDumpFile(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32, handle: *mut u64, r#type: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDumpFileWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32, handle: *mut u64, r#type: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachKernelWide(&self, flags: u32, connectoptions: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKernelConnectionOptionsWide(&self, buffer: windows_core::PWSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKernelConnectionOptionsWide(&self, options: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartProcessServerWide(&self, flags: u32, options: &windows_core::PCWSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectProcessServerWide(&self, remoteoptions: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn StartServerWide(&self, options: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputServersWide(&self, outputcontrol: u32, machine: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCallbacksWide(&self) -> windows_core::Result<IDebugOutputCallbacksWide> {
        self.not_implemented()
    }
    fn SetOutputCallbacksWide(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacksWide>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputLinePrefixWide(&self, buffer: windows_core::PWSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputLinePrefixWide(&self, prefix: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentityWide(&self, buffer: windows_core::PWSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputIdentityWide(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventCallbacksWide(&self) -> windows_core::Result<IDebugEventCallbacksWide> {
        self.not_implemented()
    }
    fn SetEventCallbacksWide(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacksWide>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcess2(&self, server: u64, commandline: &windows_core::PCSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCSTR, environment: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcess2Wide(&self, server: u64, commandline: &windows_core::PCWSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCWSTR, environment: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach2(&self, server: u64, commandline: &windows_core::PCSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCSTR, environment: &windows_core::PCSTR, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach2Wide(&self, server: u64, commandline: &windows_core::PCWSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCWSTR, environment: &windows_core::PCWSTR, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PushOutputLinePrefix(&self, newprefix: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn PushOutputLinePrefixWide(&self, newprefix: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn PopOutputLinePrefix(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberInputCallbacks(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberOutputCallbacks(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberEventCallbacks(&self, eventflags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetQuitLockString(&self, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQuitLockString(&self, string: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetQuitLockStringWide(&self, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQuitLockStringWide(&self, string: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugClient6_Impl for DebugExtensionsContractMock_Impl {
    fn AttachKernel(&self, flags: u32, connectoptions: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKernelConnectionOptions(&self, buffer: windows_core::PSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKernelConnectionOptions(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartProcessServer(&self, flags: u32, options: &windows_core::PCSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectProcessServer(&self, remoteoptions: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn DisconnectProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIds(&self, server: u64, ids: *mut u32, count: u32, actualcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableName(&self, server: u64, exename: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescription(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachProcess(&self, server: u64, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessA(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFile(&self, dumpfile: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile(&self, dumpfile: &windows_core::PCSTR, qualifier: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectSession(&self, flags: u32, historylimit: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartServer(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputServers(&self, outputcontrol: u32, machine: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSession(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExitCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DispatchCallbacks(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitDispatch(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateClient(&self) -> windows_core::Result<IDebugClient> {
        self.not_implemented()
    }
    fn GetInputCallbacks(&self) -> windows_core::Result<IDebugInputCallbacks> {
        self.not_implemented()
    }
    fn SetInputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugInputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCallbacks(&self) -> windows_core::Result<IDebugOutputCallbacks> {
        self.not_implemented()
    }
    fn SetOutputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputWidth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputWidth(&self, columns: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputLinePrefix(&self, buffer: windows_core::PSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputLinePrefix(&self, prefix: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentity(&self, buffer: windows_core::PSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputIdentity(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventCallbacks(&self) -> windows_core::Result<IDebugEventCallbacks> {
        self.not_implemented()
    }
    fn SetEventCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushCallbacks(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile2(&self, dumpfile: &windows_core::PCSTR, qualifier: u32, formatflags: u32, comment: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDumpInformationFile(&self, infofile: &windows_core::PCSTR, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForProcessServerEnd(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsKernelDebuggerEnabled(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbandonCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableNameWide(&self, server: u64, exename: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescriptionWide(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PWSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PWSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttachWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64, qualifier: u32, formatflags: u32, comment: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDumpInformationFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberDumpFiles(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDumpFile(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32, handle: *mut u64, r#type: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDumpFileWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32, handle: *mut u64, r#type: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachKernelWide(&self, flags: u32, connectoptions: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKernelConnectionOptionsWide(&self, buffer: windows_core::PWSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKernelConnectionOptionsWide(&self, options: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartProcessServerWide(&self, flags: u32, options: &windows_core::PCWSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectProcessServerWide(&self, remoteoptions: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn StartServerWide(&self, options: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputServersWide(&self, outputcontrol: u32, machine: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCallbacksWide(&self) -> windows_core::Result<IDebugOutputCallbacksWide> {
        self.not_implemented()
    }
    fn SetOutputCallbacksWide(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacksWide>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputLinePrefixWide(&self, buffer: windows_core::PWSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputLinePrefixWide(&self, prefix: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentityWide(&self, buffer: windows_core::PWSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputIdentityWide(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventCallbacksWide(&self) -> windows_core::Result<IDebugEventCallbacksWide> {
        self.not_implemented()
    }
    fn SetEventCallbacksWide(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacksWide>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcess2(&self, server: u64, commandline: &windows_core::PCSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCSTR, environment: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcess2Wide(&self, server: u64, commandline: &windows_core::PCWSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCWSTR, environment: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach2(&self, server: u64, commandline: &windows_core::PCSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCSTR, environment: &windows_core::PCSTR, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach2Wide(&self, server: u64, commandline: &windows_core::PCWSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCWSTR, environment: &windows_core::PCWSTR, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PushOutputLinePrefix(&self, newprefix: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn PushOutputLinePrefixWide(&self, newprefix: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn PopOutputLinePrefix(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberInputCallbacks(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberOutputCallbacks(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberEventCallbacks(&self, eventflags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetQuitLockString(&self, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQuitLockString(&self, string: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetQuitLockStringWide(&self, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQuitLockStringWide(&self, string: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventContextCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventContextCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugClient7_Impl for DebugExtensionsContractMock_Impl {
    fn AttachKernel(&self, flags: u32, connectoptions: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKernelConnectionOptions(&self, buffer: windows_core::PSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKernelConnectionOptions(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartProcessServer(&self, flags: u32, options: &windows_core::PCSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectProcessServer(&self, remoteoptions: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn DisconnectProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIds(&self, server: u64, ids: *mut u32, count: u32, actualcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableName(&self, server: u64, exename: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescription(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachProcess(&self, server: u64, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessA(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFile(&self, dumpfile: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile(&self, dumpfile: &windows_core::PCSTR, qualifier: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectSession(&self, flags: u32, historylimit: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartServer(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputServers(&self, outputcontrol: u32, machine: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSession(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExitCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DispatchCallbacks(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitDispatch(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateClient(&self) -> windows_core::Result<IDebugClient> {
        self.not_implemented()
    }
    fn GetInputCallbacks(&self) -> windows_core::Result<IDebugInputCallbacks> {
        self.not_implemented()
    }
    fn SetInputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugInputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCallbacks(&self) -> windows_core::Result<IDebugOutputCallbacks> {
        self.not_implemented()
    }
    fn SetOutputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputWidth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputWidth(&self, columns: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputLinePrefix(&self, buffer: windows_core::PSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputLinePrefix(&self, prefix: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentity(&self, buffer: windows_core::PSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputIdentity(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventCallbacks(&self) -> windows_core::Result<IDebugEventCallbacks> {
        self.not_implemented()
    }
    fn SetEventCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushCallbacks(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile2(&self, dumpfile: &windows_core::PCSTR, qualifier: u32, formatflags: u32, comment: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDumpInformationFile(&self, infofile: &windows_core::PCSTR, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForProcessServerEnd(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsKernelDebuggerEnabled(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbandonCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableNameWide(&self, server: u64, exename: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescriptionWide(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PWSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PWSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttachWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64, qualifier: u32, formatflags: u32, comment: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDumpInformationFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberDumpFiles(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDumpFile(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32, handle: *mut u64, r#type: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDumpFileWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32, handle: *mut u64, r#type: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachKernelWide(&self, flags: u32, connectoptions: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKernelConnectionOptionsWide(&self, buffer: windows_core::PWSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKernelConnectionOptionsWide(&self, options: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartProcessServerWide(&self, flags: u32, options: &windows_core::PCWSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectProcessServerWide(&self, remoteoptions: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn StartServerWide(&self, options: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputServersWide(&self, outputcontrol: u32, machine: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCallbacksWide(&self) -> windows_core::Result<IDebugOutputCallbacksWide> {
        self.not_implemented()
    }
    fn SetOutputCallbacksWide(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacksWide>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputLinePrefixWide(&self, buffer: windows_core::PWSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputLinePrefixWide(&self, prefix: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentityWide(&self, buffer: windows_core::PWSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputIdentityWide(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventCallbacksWide(&self) -> windows_core::Result<IDebugEventCallbacksWide> {
        self.not_implemented()
    }
    fn SetEventCallbacksWide(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacksWide>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcess2(&self, server: u64, commandline: &windows_core::PCSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCSTR, environment: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcess2Wide(&self, server: u64, commandline: &windows_core::PCWSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCWSTR, environment: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach2(&self, server: u64, commandline: &windows_core::PCSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCSTR, environment: &windows_core::PCSTR, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach2Wide(&self, server: u64, commandline: &windows_core::PCWSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCWSTR, environment: &windows_core::PCWSTR, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PushOutputLinePrefix(&self, newprefix: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn PushOutputLinePrefixWide(&self, newprefix: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn PopOutputLinePrefix(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberInputCallbacks(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberOutputCallbacks(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberEventCallbacks(&self, eventflags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetQuitLockString(&self, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQuitLockString(&self, string: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetQuitLockStringWide(&self, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQuitLockStringWide(&self, string: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventContextCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventContextCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClientContext(&self, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugClient8_Impl for DebugExtensionsContractMock_Impl {
    fn AttachKernel(&self, flags: u32, connectoptions: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKernelConnectionOptions(&self, buffer: windows_core::PSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKernelConnectionOptions(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartProcessServer(&self, flags: u32, options: &windows_core::PCSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectProcessServer(&self, remoteoptions: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn DisconnectProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIds(&self, server: u64, ids: *mut u32, count: u32, actualcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableName(&self, server: u64, exename: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescription(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachProcess(&self, server: u64, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessA(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach(&self, server: u64, commandline: &windows_core::PCSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProcessOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFile(&self, dumpfile: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile(&self, dumpfile: &windows_core::PCSTR, qualifier: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectSession(&self, flags: u32, historylimit: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartServer(&self, options: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputServers(&self, outputcontrol: u32, machine: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachProcesses(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSession(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExitCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DispatchCallbacks(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitDispatch(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateClient(&self) -> windows_core::Result<IDebugClient> {
        self.not_implemented()
    }
    fn GetInputCallbacks(&self) -> windows_core::Result<IDebugInputCallbacks> {
        self.not_implemented()
    }
    fn SetInputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugInputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCallbacks(&self) -> windows_core::Result<IDebugOutputCallbacks> {
        self.not_implemented()
    }
    fn SetOutputCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOtherOutputMask(&self, client: windows_core::Ref<'_, IDebugClient>, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputWidth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetOutputWidth(&self, columns: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputLinePrefix(&self, buffer: windows_core::PSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputLinePrefix(&self, prefix: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentity(&self, buffer: windows_core::PSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputIdentity(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventCallbacks(&self) -> windows_core::Result<IDebugEventCallbacks> {
        self.not_implemented()
    }
    fn SetEventCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushCallbacks(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFile2(&self, dumpfile: &windows_core::PCSTR, qualifier: u32, formatflags: u32, comment: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDumpInformationFile(&self, infofile: &windows_core::PCSTR, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndProcessServer(&self, server: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForProcessServerEnd(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsKernelDebuggerEnabled(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbandonCurrentProcess(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunningProcessSystemIdByExecutableNameWide(&self, server: u64, exename: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRunningProcessDescriptionWide(&self, server: u64, systemid: u32, flags: u32, exename: windows_core::PWSTR, exenamesize: u32, actualexenamesize: *mut u32, description: windows_core::PWSTR, descriptionsize: u32, actualdescriptionsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttachWide(&self, server: u64, commandline: &windows_core::PCWSTR, createflags: u32, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteDumpFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64, qualifier: u32, formatflags: u32, comment: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddDumpInformationFileWide(&self, filename: &windows_core::PCWSTR, filehandle: u64, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberDumpFiles(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDumpFile(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32, handle: *mut u64, r#type: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDumpFileWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32, handle: *mut u64, r#type: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachKernelWide(&self, flags: u32, connectoptions: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKernelConnectionOptionsWide(&self, buffer: windows_core::PWSTR, buffersize: u32, optionssize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKernelConnectionOptionsWide(&self, options: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartProcessServerWide(&self, flags: u32, options: &windows_core::PCWSTR, reserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectProcessServerWide(&self, remoteoptions: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn StartServerWide(&self, options: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputServersWide(&self, outputcontrol: u32, machine: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputCallbacksWide(&self) -> windows_core::Result<IDebugOutputCallbacksWide> {
        self.not_implemented()
    }
    fn SetOutputCallbacksWide(&self, callbacks: windows_core::Ref<'_, IDebugOutputCallbacksWide>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputLinePrefixWide(&self, buffer: windows_core::PWSTR, buffersize: u32, prefixsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOutputLinePrefixWide(&self, prefix: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentityWide(&self, buffer: windows_core::PWSTR, buffersize: u32, identitysize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputIdentityWide(&self, outputcontrol: u32, flags: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventCallbacksWide(&self) -> windows_core::Result<IDebugEventCallbacksWide> {
        self.not_implemented()
    }
    fn SetEventCallbacksWide(&self, callbacks: windows_core::Ref<'_, IDebugEventCallbacksWide>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcess2(&self, server: u64, commandline: &windows_core::PCSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCSTR, environment: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcess2Wide(&self, server: u64, commandline: &windows_core::PCWSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCWSTR, environment: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach2(&self, server: u64, commandline: &windows_core::PCSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCSTR, environment: &windows_core::PCSTR, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessAndAttach2Wide(&self, server: u64, commandline: &windows_core::PCWSTR, optionsbuffer: *const core::ffi::c_void, optionsbuffersize: u32, initialdirectory: &windows_core::PCWSTR, environment: &windows_core::PCWSTR, processid: u32, attachflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PushOutputLinePrefix(&self, newprefix: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn PushOutputLinePrefixWide(&self, newprefix: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn PopOutputLinePrefix(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberInputCallbacks(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberOutputCallbacks(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberEventCallbacks(&self, eventflags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetQuitLockString(&self, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQuitLockString(&self, string: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetQuitLockStringWide(&self, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQuitLockStringWide(&self, string: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventContextCallbacks(&self, callbacks: windows_core::Ref<'_, IDebugEventContextCallbacks>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClientContext(&self, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenDumpFileWide2(&self, filename: &windows_core::PCWSTR, filehandle: u64, alternatearch: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugControl_Impl for DebugExtensionsContractMock_Impl {
    fn GetInterrupt(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInterrupt(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInterruptTimeout(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetInterruptTimeout(&self, seconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile(&self, buffer: windows_core::PSTR, buffersize: u32, filesize: *mut u32, append: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile(&self, file: &windows_core::PCSTR, append: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseLogFile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetLogMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Input(&self, buffer: windows_core::PSTR, buffersize: u32, inputsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnInput(&self, buffer: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Output(&self, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVaList(&self, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutput(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputVaList(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPrompt(&self, outputcontrol: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptVaList(&self, outputcontrol: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPromptText(&self, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputCurrentState(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVersionInformation(&self, outputcontrol: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotifyEventHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetNotifyEventHandle(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Assemble(&self, offset: u64, instr: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn Disassemble(&self, offset: u64, flags: u32, buffer: windows_core::PSTR, buffersize: u32, disassemblysize: *mut u32, endoffset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisassembleEffectiveOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassembly(&self, outputcontrol: u32, offset: u64, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassemblyLines(&self, outputcontrol: u32, previouslines: u32, totallines: u32, offset: u64, flags: u32, offsetline: *mut u32, startoffset: *mut u64, endoffset: *mut u64, lineoffsets: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNearInstruction(&self, offset: u64, delta: i32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetStackTrace(&self, frameoffset: u64, stackoffset: u64, instructionoffset: u64, frames: *mut DEBUG_STACK_FRAME, framessize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReturnOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputStackTrace(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME, framessize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDebuggeeType(&self, class: *mut u32, qualifier: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActualProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExecutingProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberPossibleExecutingProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPossibleExecutingProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberProcessors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSystemVersion(&self, platformid: *mut u32, major: *mut u32, minor: *mut u32, servicepackstring: windows_core::PSTR, servicepackstringsize: u32, servicepackstringused: *mut u32, servicepacknumber: *mut u32, buildstring: windows_core::PSTR, buildstringsize: u32, buildstringused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPageSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsPointer64Bit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBugCheckData(&self, code: *mut u32, arg1: *mut u64, arg2: *mut u64, arg3: *mut u64, arg4: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberSupportedProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSupportedProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessorTypeNames(&self, r#type: u32, fullnamebuffer: windows_core::PSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEffectiveProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetEffectiveProcessorType(&self, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExecutionStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExecutionStatus(&self, status: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodeLevel(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCodeLevel(&self, level: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEngineOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemErrorControl(&self, outputlevel: *mut u32, breaklevel: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSystemErrorControl(&self, outputlevel: u32, breaklevel: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextMacro(&self, slot: u32, buffer: windows_core::PSTR, buffersize: u32, macrosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextMacro(&self, slot: u32, r#macro: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRadix(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRadix(&self, radix: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Evaluate(&self, expression: &windows_core::PCSTR, desiredtype: u32, value: *mut DEBUG_VALUE, remainderindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValue(&self, r#in: *const DEBUG_VALUE, outtype: u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValues(&self, count: u32, r#in: *const DEBUG_VALUE, outtypes: *const u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self, outputcontrol: u32, command: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteCommandFile(&self, outputcontrol: u32, commandfile: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberBreakpoints(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBreakpointByIndex(&self, index: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointById(&self, id: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointParameters(&self, count: u32, ids: *const u32, start: u32, params: *mut DEBUG_BREAKPOINT_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddBreakpoint(&self, r#type: u32, desiredid: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn RemoveBreakpoint(&self, bp: windows_core::Ref<'_, IDebugBreakpoint>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtension(&self, path: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn RemoveExtension(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionByPath(&self, path: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn CallExtension(&self, handle: u64, function: &windows_core::PCSTR, arguments: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionFunction(&self, handle: u64, funcname: &windows_core::PCSTR) -> windows_core::Result<windows::Win32::Foundation::FARPROC> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis32(&self, api: *mut WINDBG_EXTENSION_APIS32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis64(&self, api: *mut WINDBG_EXTENSION_APIS64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberEventFilters(&self, specificevents: *mut u32, specificexceptions: *mut u32, arbitraryexceptions: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterText(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilterCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterParameters(&self, start: u32, count: u32, params: *mut DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterParameters(&self, start: u32, count: u32, params: *const DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterArgument(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, argumentsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterArgument(&self, index: u32, argument: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterParameters(&self, count: u32, codes: *const u32, start: u32, params: *mut DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterParameters(&self, count: u32, params: *const DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterSecondCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterSecondCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForEvent(&self, flags: u32, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastEventInformation(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32, description: windows_core::PSTR, descriptionsize: u32, descriptionused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugControl2_Impl for DebugExtensionsContractMock_Impl {
    fn GetInterrupt(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInterrupt(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInterruptTimeout(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetInterruptTimeout(&self, seconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile(&self, buffer: windows_core::PSTR, buffersize: u32, filesize: *mut u32, append: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile(&self, file: &windows_core::PCSTR, append: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseLogFile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetLogMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Input(&self, buffer: windows_core::PSTR, buffersize: u32, inputsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnInput(&self, buffer: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Output(&self, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVaList(&self, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutput(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputVaList(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPrompt(&self, outputcontrol: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptVaList(&self, outputcontrol: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPromptText(&self, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputCurrentState(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVersionInformation(&self, outputcontrol: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotifyEventHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetNotifyEventHandle(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Assemble(&self, offset: u64, instr: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn Disassemble(&self, offset: u64, flags: u32, buffer: windows_core::PSTR, buffersize: u32, disassemblysize: *mut u32, endoffset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisassembleEffectiveOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassembly(&self, outputcontrol: u32, offset: u64, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassemblyLines(&self, outputcontrol: u32, previouslines: u32, totallines: u32, offset: u64, flags: u32, offsetline: *mut u32, startoffset: *mut u64, endoffset: *mut u64, lineoffsets: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNearInstruction(&self, offset: u64, delta: i32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetStackTrace(&self, frameoffset: u64, stackoffset: u64, instructionoffset: u64, frames: *mut DEBUG_STACK_FRAME, framessize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReturnOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputStackTrace(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME, framessize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDebuggeeType(&self, class: *mut u32, qualifier: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActualProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExecutingProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberPossibleExecutingProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPossibleExecutingProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberProcessors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSystemVersion(&self, platformid: *mut u32, major: *mut u32, minor: *mut u32, servicepackstring: windows_core::PSTR, servicepackstringsize: u32, servicepackstringused: *mut u32, servicepacknumber: *mut u32, buildstring: windows_core::PSTR, buildstringsize: u32, buildstringused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPageSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsPointer64Bit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBugCheckData(&self, code: *mut u32, arg1: *mut u64, arg2: *mut u64, arg3: *mut u64, arg4: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberSupportedProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSupportedProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessorTypeNames(&self, r#type: u32, fullnamebuffer: windows_core::PSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEffectiveProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetEffectiveProcessorType(&self, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExecutionStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExecutionStatus(&self, status: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodeLevel(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCodeLevel(&self, level: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEngineOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemErrorControl(&self, outputlevel: *mut u32, breaklevel: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSystemErrorControl(&self, outputlevel: u32, breaklevel: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextMacro(&self, slot: u32, buffer: windows_core::PSTR, buffersize: u32, macrosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextMacro(&self, slot: u32, r#macro: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRadix(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRadix(&self, radix: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Evaluate(&self, expression: &windows_core::PCSTR, desiredtype: u32, value: *mut DEBUG_VALUE, remainderindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValue(&self, r#in: *const DEBUG_VALUE, outtype: u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValues(&self, count: u32, r#in: *const DEBUG_VALUE, outtypes: *const u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self, outputcontrol: u32, command: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteCommandFile(&self, outputcontrol: u32, commandfile: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberBreakpoints(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBreakpointByIndex(&self, index: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointById(&self, id: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointParameters(&self, count: u32, ids: *const u32, start: u32, params: *mut DEBUG_BREAKPOINT_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddBreakpoint(&self, r#type: u32, desiredid: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn RemoveBreakpoint(&self, bp: windows_core::Ref<'_, IDebugBreakpoint>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtension(&self, path: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn RemoveExtension(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionByPath(&self, path: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn CallExtension(&self, handle: u64, function: &windows_core::PCSTR, arguments: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionFunction(&self, handle: u64, funcname: &windows_core::PCSTR) -> windows_core::Result<windows::Win32::Foundation::FARPROC> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis32(&self, api: *mut WINDBG_EXTENSION_APIS32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis64(&self, api: *mut WINDBG_EXTENSION_APIS64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberEventFilters(&self, specificevents: *mut u32, specificexceptions: *mut u32, arbitraryexceptions: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterText(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilterCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterParameters(&self, start: u32, count: u32, params: *mut DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterParameters(&self, start: u32, count: u32, params: *const DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterArgument(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, argumentsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterArgument(&self, index: u32, argument: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterParameters(&self, count: u32, codes: *const u32, start: u32, params: *mut DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterParameters(&self, count: u32, params: *const DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterSecondCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterSecondCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForEvent(&self, flags: u32, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastEventInformation(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32, description: windows_core::PSTR, descriptionsize: u32, descriptionused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentTimeDate(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentSystemUpTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDumpFormatFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberTextReplacements(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTextReplacement(&self, srctext: &windows_core::PCSTR, index: u32, srcbuffer: windows_core::PSTR, srcbuffersize: u32, srcsize: *mut u32, dstbuffer: windows_core::PSTR, dstbuffersize: u32, dstsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextReplacement(&self, srctext: &windows_core::PCSTR, dsttext: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTextReplacements(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTextReplacements(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugControl3_Impl for DebugExtensionsContractMock_Impl {
    fn GetInterrupt(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInterrupt(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInterruptTimeout(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetInterruptTimeout(&self, seconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile(&self, buffer: windows_core::PSTR, buffersize: u32, filesize: *mut u32, append: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile(&self, file: &windows_core::PCSTR, append: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseLogFile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetLogMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Input(&self, buffer: windows_core::PSTR, buffersize: u32, inputsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnInput(&self, buffer: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Output(&self, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVaList(&self, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutput(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputVaList(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPrompt(&self, outputcontrol: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptVaList(&self, outputcontrol: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPromptText(&self, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputCurrentState(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVersionInformation(&self, outputcontrol: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotifyEventHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetNotifyEventHandle(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Assemble(&self, offset: u64, instr: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn Disassemble(&self, offset: u64, flags: u32, buffer: windows_core::PSTR, buffersize: u32, disassemblysize: *mut u32, endoffset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisassembleEffectiveOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassembly(&self, outputcontrol: u32, offset: u64, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassemblyLines(&self, outputcontrol: u32, previouslines: u32, totallines: u32, offset: u64, flags: u32, offsetline: *mut u32, startoffset: *mut u64, endoffset: *mut u64, lineoffsets: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNearInstruction(&self, offset: u64, delta: i32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetStackTrace(&self, frameoffset: u64, stackoffset: u64, instructionoffset: u64, frames: *mut DEBUG_STACK_FRAME, framessize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReturnOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputStackTrace(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME, framessize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDebuggeeType(&self, class: *mut u32, qualifier: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActualProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExecutingProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberPossibleExecutingProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPossibleExecutingProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberProcessors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSystemVersion(&self, platformid: *mut u32, major: *mut u32, minor: *mut u32, servicepackstring: windows_core::PSTR, servicepackstringsize: u32, servicepackstringused: *mut u32, servicepacknumber: *mut u32, buildstring: windows_core::PSTR, buildstringsize: u32, buildstringused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPageSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsPointer64Bit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBugCheckData(&self, code: *mut u32, arg1: *mut u64, arg2: *mut u64, arg3: *mut u64, arg4: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberSupportedProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSupportedProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessorTypeNames(&self, r#type: u32, fullnamebuffer: windows_core::PSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEffectiveProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetEffectiveProcessorType(&self, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExecutionStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExecutionStatus(&self, status: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodeLevel(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCodeLevel(&self, level: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEngineOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemErrorControl(&self, outputlevel: *mut u32, breaklevel: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSystemErrorControl(&self, outputlevel: u32, breaklevel: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextMacro(&self, slot: u32, buffer: windows_core::PSTR, buffersize: u32, macrosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextMacro(&self, slot: u32, r#macro: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRadix(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRadix(&self, radix: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Evaluate(&self, expression: &windows_core::PCSTR, desiredtype: u32, value: *mut DEBUG_VALUE, remainderindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValue(&self, r#in: *const DEBUG_VALUE, outtype: u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValues(&self, count: u32, r#in: *const DEBUG_VALUE, outtypes: *const u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self, outputcontrol: u32, command: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteCommandFile(&self, outputcontrol: u32, commandfile: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberBreakpoints(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBreakpointByIndex(&self, index: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointById(&self, id: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointParameters(&self, count: u32, ids: *const u32, start: u32, params: *mut DEBUG_BREAKPOINT_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddBreakpoint(&self, r#type: u32, desiredid: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn RemoveBreakpoint(&self, bp: windows_core::Ref<'_, IDebugBreakpoint>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtension(&self, path: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn RemoveExtension(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionByPath(&self, path: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn CallExtension(&self, handle: u64, function: &windows_core::PCSTR, arguments: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionFunction(&self, handle: u64, funcname: &windows_core::PCSTR) -> windows_core::Result<windows::Win32::Foundation::FARPROC> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis32(&self, api: *mut WINDBG_EXTENSION_APIS32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis64(&self, api: *mut WINDBG_EXTENSION_APIS64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberEventFilters(&self, specificevents: *mut u32, specificexceptions: *mut u32, arbitraryexceptions: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterText(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilterCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterParameters(&self, start: u32, count: u32, params: *mut DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterParameters(&self, start: u32, count: u32, params: *const DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterArgument(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, argumentsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterArgument(&self, index: u32, argument: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterParameters(&self, count: u32, codes: *const u32, start: u32, params: *mut DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterParameters(&self, count: u32, params: *const DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterSecondCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterSecondCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForEvent(&self, flags: u32, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastEventInformation(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32, description: windows_core::PSTR, descriptionsize: u32, descriptionused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentTimeDate(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentSystemUpTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDumpFormatFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberTextReplacements(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTextReplacement(&self, srctext: &windows_core::PCSTR, index: u32, srcbuffer: windows_core::PSTR, srcbuffersize: u32, srcsize: *mut u32, dstbuffer: windows_core::PSTR, dstbuffersize: u32, dstsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextReplacement(&self, srctext: &windows_core::PCSTR, dsttext: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTextReplacements(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTextReplacements(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAssemblyOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExpressionSyntax(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExpressionSyntax(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExpressionSyntaxByName(&self, abbrevname: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberExpressionSyntaxes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExpressionSyntaxNames(&self, index: u32, fullnamebuffer: windows_core::PSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberEvents(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEventIndexDescription(&self, index: u32, which: u32, buffer: &windows_core::PCSTR, buffersize: u32, descsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentEventIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetNextEventIndex(&self, relation: u32, value: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IDebugControl4_Impl for DebugExtensionsContractMock_Impl {
    fn GetInterrupt(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInterrupt(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInterruptTimeout(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetInterruptTimeout(&self, seconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile(&self, buffer: windows_core::PSTR, buffersize: u32, filesize: *mut u32, append: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile(&self, file: &windows_core::PCSTR, append: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseLogFile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetLogMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Input(&self, buffer: windows_core::PSTR, buffersize: u32, inputsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnInput(&self, buffer: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Output(&self, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVaList(&self, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutput(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputVaList(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPrompt(&self, outputcontrol: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptVaList(&self, outputcontrol: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPromptText(&self, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputCurrentState(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVersionInformation(&self, outputcontrol: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotifyEventHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetNotifyEventHandle(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Assemble(&self, offset: u64, instr: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn Disassemble(&self, offset: u64, flags: u32, buffer: windows_core::PSTR, buffersize: u32, disassemblysize: *mut u32, endoffset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisassembleEffectiveOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassembly(&self, outputcontrol: u32, offset: u64, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassemblyLines(&self, outputcontrol: u32, previouslines: u32, totallines: u32, offset: u64, flags: u32, offsetline: *mut u32, startoffset: *mut u64, endoffset: *mut u64, lineoffsets: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNearInstruction(&self, offset: u64, delta: i32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetStackTrace(&self, frameoffset: u64, stackoffset: u64, instructionoffset: u64, frames: *mut DEBUG_STACK_FRAME, framessize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReturnOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputStackTrace(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME, framessize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDebuggeeType(&self, class: *mut u32, qualifier: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActualProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExecutingProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberPossibleExecutingProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPossibleExecutingProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberProcessors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSystemVersion(&self, platformid: *mut u32, major: *mut u32, minor: *mut u32, servicepackstring: windows_core::PSTR, servicepackstringsize: u32, servicepackstringused: *mut u32, servicepacknumber: *mut u32, buildstring: windows_core::PSTR, buildstringsize: u32, buildstringused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPageSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsPointer64Bit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBugCheckData(&self, code: *mut u32, arg1: *mut u64, arg2: *mut u64, arg3: *mut u64, arg4: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberSupportedProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSupportedProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessorTypeNames(&self, r#type: u32, fullnamebuffer: windows_core::PSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEffectiveProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetEffectiveProcessorType(&self, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExecutionStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExecutionStatus(&self, status: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodeLevel(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCodeLevel(&self, level: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEngineOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemErrorControl(&self, outputlevel: *mut u32, breaklevel: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSystemErrorControl(&self, outputlevel: u32, breaklevel: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextMacro(&self, slot: u32, buffer: windows_core::PSTR, buffersize: u32, macrosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextMacro(&self, slot: u32, r#macro: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRadix(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRadix(&self, radix: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Evaluate(&self, expression: &windows_core::PCSTR, desiredtype: u32, value: *mut DEBUG_VALUE, remainderindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValue(&self, r#in: *const DEBUG_VALUE, outtype: u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValues(&self, count: u32, r#in: *const DEBUG_VALUE, outtypes: *const u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self, outputcontrol: u32, command: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteCommandFile(&self, outputcontrol: u32, commandfile: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberBreakpoints(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBreakpointByIndex(&self, index: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointById(&self, id: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointParameters(&self, count: u32, ids: *const u32, start: u32, params: *mut DEBUG_BREAKPOINT_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddBreakpoint(&self, r#type: u32, desiredid: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn RemoveBreakpoint(&self, bp: windows_core::Ref<'_, IDebugBreakpoint>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtension(&self, path: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn RemoveExtension(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionByPath(&self, path: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn CallExtension(&self, handle: u64, function: &windows_core::PCSTR, arguments: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionFunction(&self, handle: u64, funcname: &windows_core::PCSTR) -> windows_core::Result<windows::Win32::Foundation::FARPROC> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis32(&self, api: *mut WINDBG_EXTENSION_APIS32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis64(&self, api: *mut WINDBG_EXTENSION_APIS64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberEventFilters(&self, specificevents: *mut u32, specificexceptions: *mut u32, arbitraryexceptions: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterText(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilterCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterParameters(&self, start: u32, count: u32, params: *mut DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterParameters(&self, start: u32, count: u32, params: *const DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterArgument(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, argumentsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterArgument(&self, index: u32, argument: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterParameters(&self, count: u32, codes: *const u32, start: u32, params: *mut DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterParameters(&self, count: u32, params: *const DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterSecondCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterSecondCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForEvent(&self, flags: u32, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastEventInformation(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32, description: windows_core::PSTR, descriptionsize: u32, descriptionused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentTimeDate(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentSystemUpTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDumpFormatFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberTextReplacements(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTextReplacement(&self, srctext: &windows_core::PCSTR, index: u32, srcbuffer: windows_core::PSTR, srcbuffersize: u32, srcsize: *mut u32, dstbuffer: windows_core::PSTR, dstbuffersize: u32, dstsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextReplacement(&self, srctext: &windows_core::PCSTR, dsttext: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTextReplacements(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTextReplacements(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAssemblyOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExpressionSyntax(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExpressionSyntax(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExpressionSyntaxByName(&self, abbrevname: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberExpressionSyntaxes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExpressionSyntaxNames(&self, index: u32, fullnamebuffer: windows_core::PSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberEvents(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEventIndexDescription(&self, index: u32, which: u32, buffer: &windows_core::PCSTR, buffersize: u32, descsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentEventIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetNextEventIndex(&self, relation: u32, value: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLogFileWide(&self, buffer: windows_core::PWSTR, buffersize: u32, filesize: *mut u32, append: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFileWide(&self, file: &windows_core::PCWSTR, append: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InputWide(&self, buffer: windows_core::PWSTR, buffersize: u32, inputsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnInputWide(&self, buffer: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputWide(&self, mask: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVaListWide(&self, mask: u32, format: &windows_core::PCWSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputWide(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputVaListWide(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCWSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptWide(&self, outputcontrol: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptVaListWide(&self, outputcontrol: u32, format: &windows_core::PCWSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPromptTextWide(&self, buffer: windows_core::PWSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssembleWide(&self, offset: u64, instr: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn DisassembleWide(&self, offset: u64, flags: u32, buffer: windows_core::PWSTR, buffersize: u32, disassemblysize: *mut u32, endoffset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessorTypeNamesWide(&self, r#type: u32, fullnamebuffer: windows_core::PWSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PWSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextMacroWide(&self, slot: u32, buffer: windows_core::PWSTR, buffersize: u32, macrosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextMacroWide(&self, slot: u32, r#macro: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EvaluateWide(&self, expression: &windows_core::PCWSTR, desiredtype: u32, value: *mut DEBUG_VALUE, remainderindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteWide(&self, outputcontrol: u32, command: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteCommandFileWide(&self, outputcontrol: u32, commandfile: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBreakpointByIndex2(&self, index: u32) -> windows_core::Result<IDebugBreakpoint2> {
        self.not_implemented()
    }
    fn GetBreakpointById2(&self, id: u32) -> windows_core::Result<IDebugBreakpoint2> {
        self.not_implemented()
    }
    fn AddBreakpoint2(&self, r#type: u32, desiredid: u32) -> windows_core::Result<IDebugBreakpoint2> {
        self.not_implemented()
    }
    fn RemoveBreakpoint2(&self, bp: windows_core::Ref<'_, IDebugBreakpoint2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtensionWide(&self, path: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetExtensionByPathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn CallExtensionWide(&self, handle: u64, function: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionFunctionWide(&self, handle: u64, funcname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Foundation::FARPROC> {
        self.not_implemented()
    }
    fn GetEventFilterTextWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterCommandWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilterCommandWide(&self, index: u32, command: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterArgumentWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, argumentsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterArgumentWide(&self, index: u32, argument: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterSecondCommandWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterSecondCommandWide(&self, index: u32, command: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastEventInformationWide(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32, description: windows_core::PWSTR, descriptionsize: u32, descriptionused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextReplacementWide(&self, srctext: &windows_core::PCWSTR, index: u32, srcbuffer: windows_core::PWSTR, srcbuffersize: u32, srcsize: *mut u32, dstbuffer: windows_core::PWSTR, dstbuffersize: u32, dstsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextReplacementWide(&self, srctext: &windows_core::PCWSTR, dsttext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExpressionSyntaxByNameWide(&self, abbrevname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExpressionSyntaxNamesWide(&self, index: u32, fullnamebuffer: windows_core::PWSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PWSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventIndexDescriptionWide(&self, index: u32, which: u32, buffer: &windows_core::PCWSTR, buffersize: u32, descsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile2(&self, buffer: windows_core::PSTR, buffersize: u32, filesize: *mut u32, flags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile2(&self, file: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile2Wide(&self, buffer: windows_core::PWSTR, buffersize: u32, filesize: *mut u32, flags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile2Wide(&self, file: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemVersionValues(&self, platformid: *mut u32, win32major: *mut u32, win32minor: *mut u32, kdmajor: *mut u32, kdminor: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemVersionString(&self, which: u32, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemVersionStringWide(&self, which: u32, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextStackTrace(&self, startcontext: *const core::ffi::c_void, startcontextsize: u32, frames: *mut DEBUG_STACK_FRAME, framessize: u32, framecontexts: *mut core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputContextStackTrace(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME, framessize: u32, framecontexts: *const core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStoredEventInformation(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, context: *mut core::ffi::c_void, contextsize: u32, contextused: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetManagedStatus(&self, flags: *mut u32, whichstring: u32, string: windows_core::PSTR, stringsize: u32, stringneeded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetManagedStatusWide(&self, flags: *mut u32, whichstring: u32, string: windows_core::PWSTR, stringsize: u32, stringneeded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetManagedStatus(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugControl5_Impl for DebugExtensionsContractMock_Impl {
    fn GetInterrupt(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInterrupt(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInterruptTimeout(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetInterruptTimeout(&self, seconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile(&self, buffer: windows_core::PSTR, buffersize: u32, filesize: *mut u32, append: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile(&self, file: &windows_core::PCSTR, append: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseLogFile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetLogMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Input(&self, buffer: windows_core::PSTR, buffersize: u32, inputsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnInput(&self, buffer: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Output(&self, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVaList(&self, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutput(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputVaList(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPrompt(&self, outputcontrol: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptVaList(&self, outputcontrol: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPromptText(&self, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputCurrentState(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVersionInformation(&self, outputcontrol: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotifyEventHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetNotifyEventHandle(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Assemble(&self, offset: u64, instr: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn Disassemble(&self, offset: u64, flags: u32, buffer: windows_core::PSTR, buffersize: u32, disassemblysize: *mut u32, endoffset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisassembleEffectiveOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassembly(&self, outputcontrol: u32, offset: u64, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassemblyLines(&self, outputcontrol: u32, previouslines: u32, totallines: u32, offset: u64, flags: u32, offsetline: *mut u32, startoffset: *mut u64, endoffset: *mut u64, lineoffsets: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNearInstruction(&self, offset: u64, delta: i32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetStackTrace(&self, frameoffset: u64, stackoffset: u64, instructionoffset: u64, frames: *mut DEBUG_STACK_FRAME, framessize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReturnOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputStackTrace(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME, framessize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDebuggeeType(&self, class: *mut u32, qualifier: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActualProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExecutingProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberPossibleExecutingProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPossibleExecutingProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberProcessors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSystemVersion(&self, platformid: *mut u32, major: *mut u32, minor: *mut u32, servicepackstring: windows_core::PSTR, servicepackstringsize: u32, servicepackstringused: *mut u32, servicepacknumber: *mut u32, buildstring: windows_core::PSTR, buildstringsize: u32, buildstringused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPageSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsPointer64Bit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBugCheckData(&self, code: *mut u32, arg1: *mut u64, arg2: *mut u64, arg3: *mut u64, arg4: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberSupportedProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSupportedProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessorTypeNames(&self, r#type: u32, fullnamebuffer: windows_core::PSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEffectiveProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetEffectiveProcessorType(&self, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExecutionStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExecutionStatus(&self, status: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodeLevel(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCodeLevel(&self, level: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEngineOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemErrorControl(&self, outputlevel: *mut u32, breaklevel: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSystemErrorControl(&self, outputlevel: u32, breaklevel: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextMacro(&self, slot: u32, buffer: windows_core::PSTR, buffersize: u32, macrosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextMacro(&self, slot: u32, r#macro: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRadix(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRadix(&self, radix: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Evaluate(&self, expression: &windows_core::PCSTR, desiredtype: u32, value: *mut DEBUG_VALUE, remainderindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValue(&self, r#in: *const DEBUG_VALUE, outtype: u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValues(&self, count: u32, r#in: *const DEBUG_VALUE, outtypes: *const u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self, outputcontrol: u32, command: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteCommandFile(&self, outputcontrol: u32, commandfile: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberBreakpoints(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBreakpointByIndex(&self, index: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointById(&self, id: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointParameters(&self, count: u32, ids: *const u32, start: u32, params: *mut DEBUG_BREAKPOINT_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddBreakpoint(&self, r#type: u32, desiredid: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn RemoveBreakpoint(&self, bp: windows_core::Ref<'_, IDebugBreakpoint>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtension(&self, path: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn RemoveExtension(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionByPath(&self, path: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn CallExtension(&self, handle: u64, function: &windows_core::PCSTR, arguments: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionFunction(&self, handle: u64, funcname: &windows_core::PCSTR) -> windows_core::Result<windows::Win32::Foundation::FARPROC> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis32(&self, api: *mut WINDBG_EXTENSION_APIS32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis64(&self, api: *mut WINDBG_EXTENSION_APIS64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberEventFilters(&self, specificevents: *mut u32, specificexceptions: *mut u32, arbitraryexceptions: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterText(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilterCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterParameters(&self, start: u32, count: u32, params: *mut DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterParameters(&self, start: u32, count: u32, params: *const DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterArgument(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, argumentsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterArgument(&self, index: u32, argument: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterParameters(&self, count: u32, codes: *const u32, start: u32, params: *mut DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterParameters(&self, count: u32, params: *const DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterSecondCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterSecondCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForEvent(&self, flags: u32, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastEventInformation(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32, description: windows_core::PSTR, descriptionsize: u32, descriptionused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentTimeDate(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentSystemUpTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDumpFormatFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberTextReplacements(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTextReplacement(&self, srctext: &windows_core::PCSTR, index: u32, srcbuffer: windows_core::PSTR, srcbuffersize: u32, srcsize: *mut u32, dstbuffer: windows_core::PSTR, dstbuffersize: u32, dstsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextReplacement(&self, srctext: &windows_core::PCSTR, dsttext: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTextReplacements(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTextReplacements(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAssemblyOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExpressionSyntax(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExpressionSyntax(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExpressionSyntaxByName(&self, abbrevname: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberExpressionSyntaxes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExpressionSyntaxNames(&self, index: u32, fullnamebuffer: windows_core::PSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberEvents(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEventIndexDescription(&self, index: u32, which: u32, buffer: &windows_core::PCSTR, buffersize: u32, descsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentEventIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetNextEventIndex(&self, relation: u32, value: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLogFileWide(&self, buffer: windows_core::PWSTR, buffersize: u32, filesize: *mut u32, append: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFileWide(&self, file: &windows_core::PCWSTR, append: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InputWide(&self, buffer: windows_core::PWSTR, buffersize: u32, inputsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnInputWide(&self, buffer: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputWide(&self, mask: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVaListWide(&self, mask: u32, format: &windows_core::PCWSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputWide(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputVaListWide(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCWSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptWide(&self, outputcontrol: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptVaListWide(&self, outputcontrol: u32, format: &windows_core::PCWSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPromptTextWide(&self, buffer: windows_core::PWSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssembleWide(&self, offset: u64, instr: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn DisassembleWide(&self, offset: u64, flags: u32, buffer: windows_core::PWSTR, buffersize: u32, disassemblysize: *mut u32, endoffset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessorTypeNamesWide(&self, r#type: u32, fullnamebuffer: windows_core::PWSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PWSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextMacroWide(&self, slot: u32, buffer: windows_core::PWSTR, buffersize: u32, macrosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextMacroWide(&self, slot: u32, r#macro: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EvaluateWide(&self, expression: &windows_core::PCWSTR, desiredtype: u32, value: *mut DEBUG_VALUE, remainderindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteWide(&self, outputcontrol: u32, command: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteCommandFileWide(&self, outputcontrol: u32, commandfile: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBreakpointByIndex2(&self, index: u32) -> windows_core::Result<IDebugBreakpoint2> {
        self.not_implemented()
    }
    fn GetBreakpointById2(&self, id: u32) -> windows_core::Result<IDebugBreakpoint2> {
        self.not_implemented()
    }
    fn AddBreakpoint2(&self, r#type: u32, desiredid: u32) -> windows_core::Result<IDebugBreakpoint2> {
        self.not_implemented()
    }
    fn RemoveBreakpoint2(&self, bp: windows_core::Ref<'_, IDebugBreakpoint2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtensionWide(&self, path: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetExtensionByPathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn CallExtensionWide(&self, handle: u64, function: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionFunctionWide(&self, handle: u64, funcname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Foundation::FARPROC> {
        self.not_implemented()
    }
    fn GetEventFilterTextWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterCommandWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilterCommandWide(&self, index: u32, command: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterArgumentWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, argumentsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterArgumentWide(&self, index: u32, argument: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterSecondCommandWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterSecondCommandWide(&self, index: u32, command: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastEventInformationWide(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32, description: windows_core::PWSTR, descriptionsize: u32, descriptionused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextReplacementWide(&self, srctext: &windows_core::PCWSTR, index: u32, srcbuffer: windows_core::PWSTR, srcbuffersize: u32, srcsize: *mut u32, dstbuffer: windows_core::PWSTR, dstbuffersize: u32, dstsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextReplacementWide(&self, srctext: &windows_core::PCWSTR, dsttext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExpressionSyntaxByNameWide(&self, abbrevname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExpressionSyntaxNamesWide(&self, index: u32, fullnamebuffer: windows_core::PWSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PWSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventIndexDescriptionWide(&self, index: u32, which: u32, buffer: &windows_core::PCWSTR, buffersize: u32, descsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile2(&self, buffer: windows_core::PSTR, buffersize: u32, filesize: *mut u32, flags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile2(&self, file: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile2Wide(&self, buffer: windows_core::PWSTR, buffersize: u32, filesize: *mut u32, flags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile2Wide(&self, file: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemVersionValues(&self, platformid: *mut u32, win32major: *mut u32, win32minor: *mut u32, kdmajor: *mut u32, kdminor: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemVersionString(&self, which: u32, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemVersionStringWide(&self, which: u32, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextStackTrace(&self, startcontext: *const core::ffi::c_void, startcontextsize: u32, frames: *mut DEBUG_STACK_FRAME, framessize: u32, framecontexts: *mut core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputContextStackTrace(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME, framessize: u32, framecontexts: *const core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStoredEventInformation(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, context: *mut core::ffi::c_void, contextsize: u32, contextused: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetManagedStatus(&self, flags: *mut u32, whichstring: u32, string: windows_core::PSTR, stringsize: u32, stringneeded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetManagedStatusWide(&self, flags: *mut u32, whichstring: u32, string: windows_core::PWSTR, stringsize: u32, stringneeded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetManagedStatus(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStackTraceEx(&self, frameoffset: u64, stackoffset: u64, instructionoffset: u64, frames: *mut DEBUG_STACK_FRAME_EX, framessize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputStackTraceEx(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME_EX, framessize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextStackTraceEx(&self, startcontext: *const core::ffi::c_void, startcontextsize: u32, frames: *mut DEBUG_STACK_FRAME_EX, framessize: u32, framecontexts: *mut core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputContextStackTraceEx(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME_EX, framessize: u32, framecontexts: *const core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBreakpointByGuid(&self, guid: *const windows_core::GUID) -> windows_core::Result<IDebugBreakpoint3> {
        self.not_implemented()
    }
}

impl IDebugControl6_Impl for DebugExtensionsContractMock_Impl {
    fn GetInterrupt(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInterrupt(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInterruptTimeout(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetInterruptTimeout(&self, seconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile(&self, buffer: windows_core::PSTR, buffersize: u32, filesize: *mut u32, append: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile(&self, file: &windows_core::PCSTR, append: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseLogFile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetLogMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Input(&self, buffer: windows_core::PSTR, buffersize: u32, inputsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnInput(&self, buffer: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Output(&self, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVaList(&self, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutput(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputVaList(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPrompt(&self, outputcontrol: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptVaList(&self, outputcontrol: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPromptText(&self, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputCurrentState(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVersionInformation(&self, outputcontrol: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotifyEventHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetNotifyEventHandle(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Assemble(&self, offset: u64, instr: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn Disassemble(&self, offset: u64, flags: u32, buffer: windows_core::PSTR, buffersize: u32, disassemblysize: *mut u32, endoffset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisassembleEffectiveOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassembly(&self, outputcontrol: u32, offset: u64, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassemblyLines(&self, outputcontrol: u32, previouslines: u32, totallines: u32, offset: u64, flags: u32, offsetline: *mut u32, startoffset: *mut u64, endoffset: *mut u64, lineoffsets: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNearInstruction(&self, offset: u64, delta: i32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetStackTrace(&self, frameoffset: u64, stackoffset: u64, instructionoffset: u64, frames: *mut DEBUG_STACK_FRAME, framessize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReturnOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputStackTrace(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME, framessize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDebuggeeType(&self, class: *mut u32, qualifier: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActualProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExecutingProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberPossibleExecutingProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPossibleExecutingProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberProcessors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSystemVersion(&self, platformid: *mut u32, major: *mut u32, minor: *mut u32, servicepackstring: windows_core::PSTR, servicepackstringsize: u32, servicepackstringused: *mut u32, servicepacknumber: *mut u32, buildstring: windows_core::PSTR, buildstringsize: u32, buildstringused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPageSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsPointer64Bit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBugCheckData(&self, code: *mut u32, arg1: *mut u64, arg2: *mut u64, arg3: *mut u64, arg4: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberSupportedProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSupportedProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessorTypeNames(&self, r#type: u32, fullnamebuffer: windows_core::PSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEffectiveProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetEffectiveProcessorType(&self, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExecutionStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExecutionStatus(&self, status: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodeLevel(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCodeLevel(&self, level: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEngineOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemErrorControl(&self, outputlevel: *mut u32, breaklevel: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSystemErrorControl(&self, outputlevel: u32, breaklevel: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextMacro(&self, slot: u32, buffer: windows_core::PSTR, buffersize: u32, macrosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextMacro(&self, slot: u32, r#macro: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRadix(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRadix(&self, radix: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Evaluate(&self, expression: &windows_core::PCSTR, desiredtype: u32, value: *mut DEBUG_VALUE, remainderindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValue(&self, r#in: *const DEBUG_VALUE, outtype: u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValues(&self, count: u32, r#in: *const DEBUG_VALUE, outtypes: *const u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self, outputcontrol: u32, command: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteCommandFile(&self, outputcontrol: u32, commandfile: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberBreakpoints(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBreakpointByIndex(&self, index: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointById(&self, id: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointParameters(&self, count: u32, ids: *const u32, start: u32, params: *mut DEBUG_BREAKPOINT_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddBreakpoint(&self, r#type: u32, desiredid: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn RemoveBreakpoint(&self, bp: windows_core::Ref<'_, IDebugBreakpoint>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtension(&self, path: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn RemoveExtension(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionByPath(&self, path: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn CallExtension(&self, handle: u64, function: &windows_core::PCSTR, arguments: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionFunction(&self, handle: u64, funcname: &windows_core::PCSTR) -> windows_core::Result<windows::Win32::Foundation::FARPROC> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis32(&self, api: *mut WINDBG_EXTENSION_APIS32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis64(&self, api: *mut WINDBG_EXTENSION_APIS64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberEventFilters(&self, specificevents: *mut u32, specificexceptions: *mut u32, arbitraryexceptions: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterText(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilterCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterParameters(&self, start: u32, count: u32, params: *mut DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterParameters(&self, start: u32, count: u32, params: *const DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterArgument(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, argumentsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterArgument(&self, index: u32, argument: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterParameters(&self, count: u32, codes: *const u32, start: u32, params: *mut DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterParameters(&self, count: u32, params: *const DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterSecondCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterSecondCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForEvent(&self, flags: u32, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastEventInformation(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32, description: windows_core::PSTR, descriptionsize: u32, descriptionused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentTimeDate(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentSystemUpTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDumpFormatFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberTextReplacements(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTextReplacement(&self, srctext: &windows_core::PCSTR, index: u32, srcbuffer: windows_core::PSTR, srcbuffersize: u32, srcsize: *mut u32, dstbuffer: windows_core::PSTR, dstbuffersize: u32, dstsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextReplacement(&self, srctext: &windows_core::PCSTR, dsttext: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTextReplacements(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTextReplacements(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAssemblyOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExpressionSyntax(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExpressionSyntax(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExpressionSyntaxByName(&self, abbrevname: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberExpressionSyntaxes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExpressionSyntaxNames(&self, index: u32, fullnamebuffer: windows_core::PSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberEvents(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEventIndexDescription(&self, index: u32, which: u32, buffer: &windows_core::PCSTR, buffersize: u32, descsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentEventIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetNextEventIndex(&self, relation: u32, value: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLogFileWide(&self, buffer: windows_core::PWSTR, buffersize: u32, filesize: *mut u32, append: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFileWide(&self, file: &windows_core::PCWSTR, append: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InputWide(&self, buffer: windows_core::PWSTR, buffersize: u32, inputsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnInputWide(&self, buffer: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputWide(&self, mask: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVaListWide(&self, mask: u32, format: &windows_core::PCWSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputWide(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputVaListWide(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCWSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptWide(&self, outputcontrol: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptVaListWide(&self, outputcontrol: u32, format: &windows_core::PCWSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPromptTextWide(&self, buffer: windows_core::PWSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssembleWide(&self, offset: u64, instr: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn DisassembleWide(&self, offset: u64, flags: u32, buffer: windows_core::PWSTR, buffersize: u32, disassemblysize: *mut u32, endoffset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessorTypeNamesWide(&self, r#type: u32, fullnamebuffer: windows_core::PWSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PWSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextMacroWide(&self, slot: u32, buffer: windows_core::PWSTR, buffersize: u32, macrosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextMacroWide(&self, slot: u32, r#macro: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EvaluateWide(&self, expression: &windows_core::PCWSTR, desiredtype: u32, value: *mut DEBUG_VALUE, remainderindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteWide(&self, outputcontrol: u32, command: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteCommandFileWide(&self, outputcontrol: u32, commandfile: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBreakpointByIndex2(&self, index: u32) -> windows_core::Result<IDebugBreakpoint2> {
        self.not_implemented()
    }
    fn GetBreakpointById2(&self, id: u32) -> windows_core::Result<IDebugBreakpoint2> {
        self.not_implemented()
    }
    fn AddBreakpoint2(&self, r#type: u32, desiredid: u32) -> windows_core::Result<IDebugBreakpoint2> {
        self.not_implemented()
    }
    fn RemoveBreakpoint2(&self, bp: windows_core::Ref<'_, IDebugBreakpoint2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtensionWide(&self, path: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetExtensionByPathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn CallExtensionWide(&self, handle: u64, function: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionFunctionWide(&self, handle: u64, funcname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Foundation::FARPROC> {
        self.not_implemented()
    }
    fn GetEventFilterTextWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterCommandWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilterCommandWide(&self, index: u32, command: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterArgumentWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, argumentsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterArgumentWide(&self, index: u32, argument: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterSecondCommandWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterSecondCommandWide(&self, index: u32, command: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastEventInformationWide(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32, description: windows_core::PWSTR, descriptionsize: u32, descriptionused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextReplacementWide(&self, srctext: &windows_core::PCWSTR, index: u32, srcbuffer: windows_core::PWSTR, srcbuffersize: u32, srcsize: *mut u32, dstbuffer: windows_core::PWSTR, dstbuffersize: u32, dstsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextReplacementWide(&self, srctext: &windows_core::PCWSTR, dsttext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExpressionSyntaxByNameWide(&self, abbrevname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExpressionSyntaxNamesWide(&self, index: u32, fullnamebuffer: windows_core::PWSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PWSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventIndexDescriptionWide(&self, index: u32, which: u32, buffer: &windows_core::PCWSTR, buffersize: u32, descsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile2(&self, buffer: windows_core::PSTR, buffersize: u32, filesize: *mut u32, flags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile2(&self, file: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile2Wide(&self, buffer: windows_core::PWSTR, buffersize: u32, filesize: *mut u32, flags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile2Wide(&self, file: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemVersionValues(&self, platformid: *mut u32, win32major: *mut u32, win32minor: *mut u32, kdmajor: *mut u32, kdminor: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemVersionString(&self, which: u32, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemVersionStringWide(&self, which: u32, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextStackTrace(&self, startcontext: *const core::ffi::c_void, startcontextsize: u32, frames: *mut DEBUG_STACK_FRAME, framessize: u32, framecontexts: *mut core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputContextStackTrace(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME, framessize: u32, framecontexts: *const core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStoredEventInformation(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, context: *mut core::ffi::c_void, contextsize: u32, contextused: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetManagedStatus(&self, flags: *mut u32, whichstring: u32, string: windows_core::PSTR, stringsize: u32, stringneeded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetManagedStatusWide(&self, flags: *mut u32, whichstring: u32, string: windows_core::PWSTR, stringsize: u32, stringneeded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetManagedStatus(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStackTraceEx(&self, frameoffset: u64, stackoffset: u64, instructionoffset: u64, frames: *mut DEBUG_STACK_FRAME_EX, framessize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputStackTraceEx(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME_EX, framessize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextStackTraceEx(&self, startcontext: *const core::ffi::c_void, startcontextsize: u32, frames: *mut DEBUG_STACK_FRAME_EX, framessize: u32, framecontexts: *mut core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputContextStackTraceEx(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME_EX, framessize: u32, framecontexts: *const core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBreakpointByGuid(&self, guid: *const windows_core::GUID) -> windows_core::Result<IDebugBreakpoint3> {
        self.not_implemented()
    }
    fn GetExecutionStatusEx(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSynchronizationStatus(&self, sendsattempted: *mut u32, secondssincelastresponse: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugControl7_Impl for DebugExtensionsContractMock_Impl {
    fn GetInterrupt(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInterrupt(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInterruptTimeout(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetInterruptTimeout(&self, seconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile(&self, buffer: windows_core::PSTR, buffersize: u32, filesize: *mut u32, append: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile(&self, file: &windows_core::PCSTR, append: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseLogFile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetLogMask(&self, mask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Input(&self, buffer: windows_core::PSTR, buffersize: u32, inputsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnInput(&self, buffer: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Output(&self, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVaList(&self, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutput(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputVaList(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPrompt(&self, outputcontrol: u32, format: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptVaList(&self, outputcontrol: u32, format: &windows_core::PCSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPromptText(&self, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputCurrentState(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVersionInformation(&self, outputcontrol: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotifyEventHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetNotifyEventHandle(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Assemble(&self, offset: u64, instr: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn Disassemble(&self, offset: u64, flags: u32, buffer: windows_core::PSTR, buffersize: u32, disassemblysize: *mut u32, endoffset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisassembleEffectiveOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassembly(&self, outputcontrol: u32, offset: u64, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputDisassemblyLines(&self, outputcontrol: u32, previouslines: u32, totallines: u32, offset: u64, flags: u32, offsetline: *mut u32, startoffset: *mut u64, endoffset: *mut u64, lineoffsets: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNearInstruction(&self, offset: u64, delta: i32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetStackTrace(&self, frameoffset: u64, stackoffset: u64, instructionoffset: u64, frames: *mut DEBUG_STACK_FRAME, framessize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReturnOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn OutputStackTrace(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME, framessize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDebuggeeType(&self, class: *mut u32, qualifier: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActualProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExecutingProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberPossibleExecutingProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPossibleExecutingProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberProcessors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSystemVersion(&self, platformid: *mut u32, major: *mut u32, minor: *mut u32, servicepackstring: windows_core::PSTR, servicepackstringsize: u32, servicepackstringused: *mut u32, servicepacknumber: *mut u32, buildstring: windows_core::PSTR, buildstringsize: u32, buildstringused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPageSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsPointer64Bit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBugCheckData(&self, code: *mut u32, arg1: *mut u64, arg2: *mut u64, arg3: *mut u64, arg4: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberSupportedProcessorTypes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSupportedProcessorTypes(&self, start: u32, count: u32, types: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessorTypeNames(&self, r#type: u32, fullnamebuffer: windows_core::PSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEffectiveProcessorType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetEffectiveProcessorType(&self, r#type: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExecutionStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExecutionStatus(&self, status: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodeLevel(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCodeLevel(&self, level: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEngineOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEngineOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemErrorControl(&self, outputlevel: *mut u32, breaklevel: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSystemErrorControl(&self, outputlevel: u32, breaklevel: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextMacro(&self, slot: u32, buffer: windows_core::PSTR, buffersize: u32, macrosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextMacro(&self, slot: u32, r#macro: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRadix(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRadix(&self, radix: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Evaluate(&self, expression: &windows_core::PCSTR, desiredtype: u32, value: *mut DEBUG_VALUE, remainderindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValue(&self, r#in: *const DEBUG_VALUE, outtype: u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoerceValues(&self, count: u32, r#in: *const DEBUG_VALUE, outtypes: *const u32, out: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self, outputcontrol: u32, command: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteCommandFile(&self, outputcontrol: u32, commandfile: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberBreakpoints(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetBreakpointByIndex(&self, index: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointById(&self, id: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn GetBreakpointParameters(&self, count: u32, ids: *const u32, start: u32, params: *mut DEBUG_BREAKPOINT_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddBreakpoint(&self, r#type: u32, desiredid: u32) -> windows_core::Result<IDebugBreakpoint> {
        self.not_implemented()
    }
    fn RemoveBreakpoint(&self, bp: windows_core::Ref<'_, IDebugBreakpoint>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtension(&self, path: &windows_core::PCSTR, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn RemoveExtension(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionByPath(&self, path: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn CallExtension(&self, handle: u64, function: &windows_core::PCSTR, arguments: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionFunction(&self, handle: u64, funcname: &windows_core::PCSTR) -> windows_core::Result<windows::Win32::Foundation::FARPROC> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis32(&self, api: *mut WINDBG_EXTENSION_APIS32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWindbgExtensionApis64(&self, api: *mut WINDBG_EXTENSION_APIS64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberEventFilters(&self, specificevents: *mut u32, specificexceptions: *mut u32, arbitraryexceptions: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterText(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilterCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterParameters(&self, start: u32, count: u32, params: *mut DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterParameters(&self, start: u32, count: u32, params: *const DEBUG_SPECIFIC_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterArgument(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, argumentsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterArgument(&self, index: u32, argument: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterParameters(&self, count: u32, codes: *const u32, start: u32, params: *mut DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterParameters(&self, count: u32, params: *const DEBUG_EXCEPTION_FILTER_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterSecondCommand(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterSecondCommand(&self, index: u32, command: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForEvent(&self, flags: u32, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastEventInformation(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32, description: windows_core::PSTR, descriptionsize: u32, descriptionused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentTimeDate(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentSystemUpTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDumpFormatFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberTextReplacements(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTextReplacement(&self, srctext: &windows_core::PCSTR, index: u32, srcbuffer: windows_core::PSTR, srcbuffersize: u32, srcsize: *mut u32, dstbuffer: windows_core::PSTR, dstbuffersize: u32, dstsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextReplacement(&self, srctext: &windows_core::PCSTR, dsttext: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTextReplacements(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTextReplacements(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAssemblyOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAssemblyOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExpressionSyntax(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExpressionSyntax(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExpressionSyntaxByName(&self, abbrevname: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberExpressionSyntaxes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetExpressionSyntaxNames(&self, index: u32, fullnamebuffer: windows_core::PSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberEvents(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEventIndexDescription(&self, index: u32, which: u32, buffer: &windows_core::PCSTR, buffersize: u32, descsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentEventIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetNextEventIndex(&self, relation: u32, value: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetLogFileWide(&self, buffer: windows_core::PWSTR, buffersize: u32, filesize: *mut u32, append: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFileWide(&self, file: &windows_core::PCWSTR, append: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InputWide(&self, buffer: windows_core::PWSTR, buffersize: u32, inputsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReturnInputWide(&self, buffer: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputWide(&self, mask: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputVaListWide(&self, mask: u32, format: &windows_core::PCWSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputWide(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlledOutputVaListWide(&self, outputcontrol: u32, mask: u32, format: &windows_core::PCWSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptWide(&self, outputcontrol: u32, format: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputPromptVaListWide(&self, outputcontrol: u32, format: &windows_core::PCWSTR, args: *const i8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPromptTextWide(&self, buffer: windows_core::PWSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssembleWide(&self, offset: u64, instr: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn DisassembleWide(&self, offset: u64, flags: u32, buffer: windows_core::PWSTR, buffersize: u32, disassemblysize: *mut u32, endoffset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProcessorTypeNamesWide(&self, r#type: u32, fullnamebuffer: windows_core::PWSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PWSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextMacroWide(&self, slot: u32, buffer: windows_core::PWSTR, buffersize: u32, macrosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextMacroWide(&self, slot: u32, r#macro: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EvaluateWide(&self, expression: &windows_core::PCWSTR, desiredtype: u32, value: *mut DEBUG_VALUE, remainderindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteWide(&self, outputcontrol: u32, command: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteCommandFileWide(&self, outputcontrol: u32, commandfile: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBreakpointByIndex2(&self, index: u32) -> windows_core::Result<IDebugBreakpoint2> {
        self.not_implemented()
    }
    fn GetBreakpointById2(&self, id: u32) -> windows_core::Result<IDebugBreakpoint2> {
        self.not_implemented()
    }
    fn AddBreakpoint2(&self, r#type: u32, desiredid: u32) -> windows_core::Result<IDebugBreakpoint2> {
        self.not_implemented()
    }
    fn RemoveBreakpoint2(&self, bp: windows_core::Ref<'_, IDebugBreakpoint2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtensionWide(&self, path: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetExtensionByPathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn CallExtensionWide(&self, handle: u64, function: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtensionFunctionWide(&self, handle: u64, funcname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Foundation::FARPROC> {
        self.not_implemented()
    }
    fn GetEventFilterTextWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, textsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventFilterCommandWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventFilterCommandWide(&self, index: u32, command: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecificFilterArgumentWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, argumentsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpecificFilterArgumentWide(&self, index: u32, argument: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExceptionFilterSecondCommandWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, commandsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExceptionFilterSecondCommandWide(&self, index: u32, command: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastEventInformationWide(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32, description: windows_core::PWSTR, descriptionsize: u32, descriptionused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextReplacementWide(&self, srctext: &windows_core::PCWSTR, index: u32, srcbuffer: windows_core::PWSTR, srcbuffersize: u32, srcsize: *mut u32, dstbuffer: windows_core::PWSTR, dstbuffersize: u32, dstsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextReplacementWide(&self, srctext: &windows_core::PCWSTR, dsttext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExpressionSyntaxByNameWide(&self, abbrevname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExpressionSyntaxNamesWide(&self, index: u32, fullnamebuffer: windows_core::PWSTR, fullnamebuffersize: u32, fullnamesize: *mut u32, abbrevnamebuffer: windows_core::PWSTR, abbrevnamebuffersize: u32, abbrevnamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventIndexDescriptionWide(&self, index: u32, which: u32, buffer: &windows_core::PCWSTR, buffersize: u32, descsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile2(&self, buffer: windows_core::PSTR, buffersize: u32, filesize: *mut u32, flags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile2(&self, file: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogFile2Wide(&self, buffer: windows_core::PWSTR, buffersize: u32, filesize: *mut u32, flags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLogFile2Wide(&self, file: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemVersionValues(&self, platformid: *mut u32, win32major: *mut u32, win32minor: *mut u32, kdmajor: *mut u32, kdminor: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemVersionString(&self, which: u32, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSystemVersionStringWide(&self, which: u32, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextStackTrace(&self, startcontext: *const core::ffi::c_void, startcontextsize: u32, frames: *mut DEBUG_STACK_FRAME, framessize: u32, framecontexts: *mut core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputContextStackTrace(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME, framessize: u32, framecontexts: *const core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStoredEventInformation(&self, r#type: *mut u32, processid: *mut u32, threadid: *mut u32, context: *mut core::ffi::c_void, contextsize: u32, contextused: *mut u32, extrainformation: *mut core::ffi::c_void, extrainformationsize: u32, extrainformationused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetManagedStatus(&self, flags: *mut u32, whichstring: u32, string: windows_core::PSTR, stringsize: u32, stringneeded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetManagedStatusWide(&self, flags: *mut u32, whichstring: u32, string: windows_core::PWSTR, stringsize: u32, stringneeded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetManagedStatus(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStackTraceEx(&self, frameoffset: u64, stackoffset: u64, instructionoffset: u64, frames: *mut DEBUG_STACK_FRAME_EX, framessize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputStackTraceEx(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME_EX, framessize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextStackTraceEx(&self, startcontext: *const core::ffi::c_void, startcontextsize: u32, frames: *mut DEBUG_STACK_FRAME_EX, framessize: u32, framecontexts: *mut core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, framesfilled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputContextStackTraceEx(&self, outputcontrol: u32, frames: *const DEBUG_STACK_FRAME_EX, framessize: u32, framecontexts: *const core::ffi::c_void, framecontextssize: u32, framecontextsentrysize: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBreakpointByGuid(&self, guid: *const windows_core::GUID) -> windows_core::Result<IDebugBreakpoint3> {
        self.not_implemented()
    }
    fn GetExecutionStatusEx(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSynchronizationStatus(&self, sendsattempted: *mut u32, secondssincelastresponse: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDebuggeeType2(&self, flags: u32, class: *mut u32, qualifier: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugDataSpaces_Impl for DebugExtensionsContractMock_Impl {
    fn ReadVirtual(&self, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteVirtual(&self, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SearchVirtual(&self, offset: u64, length: u64, pattern: *const core::ffi::c_void, patternsize: u32, patterngranularity: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn ReadVirtualUncached(&self, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteVirtualUncached(&self, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadPointersVirtual(&self, count: u32, offset: u64, ptrs: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePointersVirtual(&self, count: u32, offset: u64, ptrs: *const u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadPhysical(&self, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePhysical(&self, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadControl(&self, processor: u32, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteControl(&self, processor: u32, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadIo(&self, interfacetype: u32, busnumber: u32, addressspace: u32, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteIo(&self, interfacetype: u32, busnumber: u32, addressspace: u32, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadMsr(&self, msr: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn WriteMsr(&self, msr: u32, value: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBusData(&self, busdatatype: u32, busnumber: u32, slotnumber: u32, offset: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteBusData(&self, busdatatype: u32, busnumber: u32, slotnumber: u32, offset: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckLowMemory(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadDebuggerData(&self, index: u32, buffer: *mut core::ffi::c_void, buffersize: u32, datasize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadProcessorSystemData(&self, processor: u32, index: u32, buffer: *mut core::ffi::c_void, buffersize: u32, datasize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugDataSpaces2_Impl for DebugExtensionsContractMock_Impl {
    fn ReadVirtual(&self, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteVirtual(&self, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SearchVirtual(&self, offset: u64, length: u64, pattern: *const core::ffi::c_void, patternsize: u32, patterngranularity: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn ReadVirtualUncached(&self, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteVirtualUncached(&self, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadPointersVirtual(&self, count: u32, offset: u64, ptrs: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePointersVirtual(&self, count: u32, offset: u64, ptrs: *const u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadPhysical(&self, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePhysical(&self, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadControl(&self, processor: u32, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteControl(&self, processor: u32, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadIo(&self, interfacetype: u32, busnumber: u32, addressspace: u32, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteIo(&self, interfacetype: u32, busnumber: u32, addressspace: u32, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadMsr(&self, msr: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn WriteMsr(&self, msr: u32, value: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBusData(&self, busdatatype: u32, busnumber: u32, slotnumber: u32, offset: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteBusData(&self, busdatatype: u32, busnumber: u32, slotnumber: u32, offset: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckLowMemory(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadDebuggerData(&self, index: u32, buffer: *mut core::ffi::c_void, buffersize: u32, datasize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadProcessorSystemData(&self, processor: u32, index: u32, buffer: *mut core::ffi::c_void, buffersize: u32, datasize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VirtualToPhysical(&self, r#virtual: u64) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetVirtualTranslationPhysicalOffsets(&self, r#virtual: u64, offsets: *mut u64, offsetssize: u32, levels: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadHandleData(&self, handle: u64, datatype: u32, buffer: *mut core::ffi::c_void, buffersize: u32, datasize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FillVirtual(&self, start: u64, size: u32, pattern: *const core::ffi::c_void, patternsize: u32, filled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FillPhysical(&self, start: u64, size: u32, pattern: *const core::ffi::c_void, patternsize: u32, filled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryVirtual(&self, offset: u64, info: *mut windows::Win32::System::Memory::MEMORY_BASIC_INFORMATION64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugDataSpaces3_Impl for DebugExtensionsContractMock_Impl {
    fn ReadVirtual(&self, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteVirtual(&self, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SearchVirtual(&self, offset: u64, length: u64, pattern: *const core::ffi::c_void, patternsize: u32, patterngranularity: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn ReadVirtualUncached(&self, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteVirtualUncached(&self, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadPointersVirtual(&self, count: u32, offset: u64, ptrs: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePointersVirtual(&self, count: u32, offset: u64, ptrs: *const u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadPhysical(&self, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePhysical(&self, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadControl(&self, processor: u32, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteControl(&self, processor: u32, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadIo(&self, interfacetype: u32, busnumber: u32, addressspace: u32, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteIo(&self, interfacetype: u32, busnumber: u32, addressspace: u32, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadMsr(&self, msr: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn WriteMsr(&self, msr: u32, value: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBusData(&self, busdatatype: u32, busnumber: u32, slotnumber: u32, offset: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteBusData(&self, busdatatype: u32, busnumber: u32, slotnumber: u32, offset: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckLowMemory(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadDebuggerData(&self, index: u32, buffer: *mut core::ffi::c_void, buffersize: u32, datasize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadProcessorSystemData(&self, processor: u32, index: u32, buffer: *mut core::ffi::c_void, buffersize: u32, datasize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VirtualToPhysical(&self, r#virtual: u64) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetVirtualTranslationPhysicalOffsets(&self, r#virtual: u64, offsets: *mut u64, offsetssize: u32, levels: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadHandleData(&self, handle: u64, datatype: u32, buffer: *mut core::ffi::c_void, buffersize: u32, datasize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FillVirtual(&self, start: u64, size: u32, pattern: *const core::ffi::c_void, patternsize: u32, filled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FillPhysical(&self, start: u64, size: u32, pattern: *const core::ffi::c_void, patternsize: u32, filled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryVirtual(&self, offset: u64, info: *mut windows::Win32::System::Memory::MEMORY_BASIC_INFORMATION64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadImageNtHeaders(&self, imagebase: u64, headers: *mut windows::Win32::System::Diagnostics::Debug::IMAGE_NT_HEADERS64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadTagged(&self, tag: *const windows_core::GUID, offset: u32, buffer: *mut core::ffi::c_void, buffersize: u32, totalsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartEnumTagged(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNextTagged(&self, handle: u64, tag: *mut windows_core::GUID, size: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndEnumTagged(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugDataSpaces4_Impl for DebugExtensionsContractMock_Impl {
    fn ReadVirtual(&self, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteVirtual(&self, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SearchVirtual(&self, offset: u64, length: u64, pattern: *const core::ffi::c_void, patternsize: u32, patterngranularity: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn ReadVirtualUncached(&self, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteVirtualUncached(&self, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadPointersVirtual(&self, count: u32, offset: u64, ptrs: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePointersVirtual(&self, count: u32, offset: u64, ptrs: *const u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadPhysical(&self, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePhysical(&self, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadControl(&self, processor: u32, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteControl(&self, processor: u32, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadIo(&self, interfacetype: u32, busnumber: u32, addressspace: u32, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteIo(&self, interfacetype: u32, busnumber: u32, addressspace: u32, offset: u64, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadMsr(&self, msr: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn WriteMsr(&self, msr: u32, value: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBusData(&self, busdatatype: u32, busnumber: u32, slotnumber: u32, offset: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteBusData(&self, busdatatype: u32, busnumber: u32, slotnumber: u32, offset: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckLowMemory(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadDebuggerData(&self, index: u32, buffer: *mut core::ffi::c_void, buffersize: u32, datasize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadProcessorSystemData(&self, processor: u32, index: u32, buffer: *mut core::ffi::c_void, buffersize: u32, datasize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VirtualToPhysical(&self, r#virtual: u64) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetVirtualTranslationPhysicalOffsets(&self, r#virtual: u64, offsets: *mut u64, offsetssize: u32, levels: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadHandleData(&self, handle: u64, datatype: u32, buffer: *mut core::ffi::c_void, buffersize: u32, datasize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FillVirtual(&self, start: u64, size: u32, pattern: *const core::ffi::c_void, patternsize: u32, filled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FillPhysical(&self, start: u64, size: u32, pattern: *const core::ffi::c_void, patternsize: u32, filled: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryVirtual(&self, offset: u64, info: *mut windows::Win32::System::Memory::MEMORY_BASIC_INFORMATION64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadImageNtHeaders(&self, imagebase: u64, headers: *mut windows::Win32::System::Diagnostics::Debug::IMAGE_NT_HEADERS64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadTagged(&self, tag: *const windows_core::GUID, offset: u32, buffer: *mut core::ffi::c_void, buffersize: u32, totalsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartEnumTagged(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNextTagged(&self, handle: u64, tag: *mut windows_core::GUID, size: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndEnumTagged(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetInformation(&self, space: u32, which: u32, offset: u64, buffer: *mut core::ffi::c_void, buffersize: u32, infosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextDifferentlyValidOffsetVirtual(&self, offset: u64) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetValidRegionVirtual(&self, base: u64, size: u32, validbase: *mut u64, validsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SearchVirtual2(&self, offset: u64, length: u64, flags: u32, pattern: *const core::ffi::c_void, patternsize: u32, patterngranularity: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn ReadMultiByteStringVirtual(&self, offset: u64, maxbytes: u32, buffer: windows_core::PSTR, buffersize: u32, stringbytes: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadMultiByteStringVirtualWide(&self, offset: u64, maxbytes: u32, codepage: u32, buffer: windows_core::PWSTR, buffersize: u32, stringbytes: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadUnicodeStringVirtual(&self, offset: u64, maxbytes: u32, codepage: u32, buffer: windows_core::PSTR, buffersize: u32, stringbytes: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadUnicodeStringVirtualWide(&self, offset: u64, maxbytes: u32, buffer: windows_core::PWSTR, buffersize: u32, stringbytes: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadPhysical2(&self, offset: u64, flags: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePhysical2(&self, offset: u64, flags: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugEventCallbacks_Impl for DebugExtensionsContractMock_Impl {
    fn GetInterestMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Breakpoint(&self, bp: windows_core::Ref<'_, IDebugBreakpoint>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Exception(&self, exception: *const windows::Win32::System::Diagnostics::Debug::EXCEPTION_RECORD64, firstchance: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateThread(&self, handle: u64, dataoffset: u64, startoffset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitThread(&self, exitcode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessA(&self, imagefilehandle: u64, handle: u64, baseoffset: u64, modulesize: u32, modulename: &windows_core::PCSTR, imagename: &windows_core::PCSTR, checksum: u32, timedatestamp: u32, initialthreadhandle: u64, threaddataoffset: u64, startoffset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitProcess(&self, exitcode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadModule(&self, imagefilehandle: u64, baseoffset: u64, modulesize: u32, modulename: &windows_core::PCSTR, imagename: &windows_core::PCSTR, checksum: u32, timedatestamp: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnloadModule(&self, imagebasename: &windows_core::PCSTR, baseoffset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SystemError(&self, error: u32, level: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionStatus(&self, status: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeDebuggeeState(&self, flags: u32, argument: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeEngineState(&self, flags: u32, argument: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeSymbolState(&self, flags: u32, argument: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugEventCallbacksWide_Impl for DebugExtensionsContractMock_Impl {
    fn GetInterestMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Breakpoint(&self, bp: windows_core::Ref<'_, IDebugBreakpoint2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Exception(&self, exception: *const windows::Win32::System::Diagnostics::Debug::EXCEPTION_RECORD64, firstchance: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateThread(&self, handle: u64, dataoffset: u64, startoffset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitThread(&self, exitcode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessA(&self, imagefilehandle: u64, handle: u64, baseoffset: u64, modulesize: u32, modulename: &windows_core::PCWSTR, imagename: &windows_core::PCWSTR, checksum: u32, timedatestamp: u32, initialthreadhandle: u64, threaddataoffset: u64, startoffset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitProcess(&self, exitcode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadModule(&self, imagefilehandle: u64, baseoffset: u64, modulesize: u32, modulename: &windows_core::PCWSTR, imagename: &windows_core::PCWSTR, checksum: u32, timedatestamp: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnloadModule(&self, imagebasename: &windows_core::PCWSTR, baseoffset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SystemError(&self, error: u32, level: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionStatus(&self, status: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeDebuggeeState(&self, flags: u32, argument: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeEngineState(&self, flags: u32, argument: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeSymbolState(&self, flags: u32, argument: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugEventContextCallbacks_Impl for DebugExtensionsContractMock_Impl {
    fn GetInterestMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Breakpoint(&self, bp: windows_core::Ref<'_, IDebugBreakpoint2>, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Exception(&self, exception: *const windows::Win32::System::Diagnostics::Debug::EXCEPTION_RECORD64, firstchance: u32, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateThread(&self, handle: u64, dataoffset: u64, startoffset: u64, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitThread(&self, exitcode: u32, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateProcessA(&self, imagefilehandle: u64, handle: u64, baseoffset: u64, modulesize: u32, modulename: &windows_core::PCWSTR, imagename: &windows_core::PCWSTR, checksum: u32, timedatestamp: u32, initialthreadhandle: u64, threaddataoffset: u64, startoffset: u64, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExitProcess(&self, exitcode: u32, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadModule(&self, imagefilehandle: u64, baseoffset: u64, modulesize: u32, modulename: &windows_core::PCWSTR, imagename: &windows_core::PCWSTR, checksum: u32, timedatestamp: u32, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnloadModule(&self, imagebasename: &windows_core::PCWSTR, baseoffset: u64, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SystemError(&self, error: u32, level: u32, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionStatus(&self, status: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeDebuggeeState(&self, flags: u32, argument: u64, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeEngineState(&self, flags: u32, argument: u64, context: *const core::ffi::c_void, contextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangeSymbolState(&self, flags: u32, argument: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugFailureAnalysis_Impl for DebugExtensionsContractMock_Impl {
    fn GetFailureClass(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetFailureType(&self) -> DEBUG_FAILURE_TYPE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetFailureCode(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Get(&self, tag: DEBUG_FLR_PARAM_TYPE) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetNext(&self, entry: *mut FA_ENTRY, tag: DEBUG_FLR_PARAM_TYPE, tagmask: DEBUG_FLR_PARAM_TYPE) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetString(&self, tag: DEBUG_FLR_PARAM_TYPE, str: windows_core::PSTR, maxsize: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetBuffer(&self, tag: DEBUG_FLR_PARAM_TYPE, buf: *mut core::ffi::c_void, size: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetUlong(&self, tag: DEBUG_FLR_PARAM_TYPE, value: *mut u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetUlong64(&self, tag: DEBUG_FLR_PARAM_TYPE, value: *mut u64) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn NextEntry(&self, entry: *const FA_ENTRY) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IDebugFailureAnalysis2_Impl for DebugExtensionsContractMock_Impl {
    fn GetFailureClass(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetFailureType(&self) -> DEBUG_FAILURE_TYPE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetFailureCode(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Get(&self, tag: DEBUG_FLR_PARAM_TYPE) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetNext(&self, entry: *const FA_ENTRY, tag: DEBUG_FLR_PARAM_TYPE, tagmask: DEBUG_FLR_PARAM_TYPE) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetString(&self, tag: DEBUG_FLR_PARAM_TYPE, str: windows_core::PSTR, maxsize: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetBuffer(&self, tag: DEBUG_FLR_PARAM_TYPE, buf: *mut core::ffi::c_void, size: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetUlong(&self, tag: DEBUG_FLR_PARAM_TYPE, value: *mut u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetUlong64(&self, tag: DEBUG_FLR_PARAM_TYPE, value: *mut u64) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn NextEntry(&self, entry: *const FA_ENTRY) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetString(&self, tag: DEBUG_FLR_PARAM_TYPE, str: &windows_core::PCSTR) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetExtensionCommand(&self, tag: DEBUG_FLR_PARAM_TYPE, extension: &windows_core::PCSTR) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetUlong(&self, tag: DEBUG_FLR_PARAM_TYPE, value: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetUlong64(&self, tag: DEBUG_FLR_PARAM_TYPE, value: u64) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetBuffer(&self, tag: DEBUG_FLR_PARAM_TYPE, entrytype: FA_ENTRY_TYPE, buf: *const core::ffi::c_void, size: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddString(&self, tag: DEBUG_FLR_PARAM_TYPE, str: &windows_core::PCSTR) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddExtensionCommand(&self, tag: DEBUG_FLR_PARAM_TYPE, extension: &windows_core::PCSTR) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddUlong(&self, tag: DEBUG_FLR_PARAM_TYPE, value: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddUlong64(&self, tag: DEBUG_FLR_PARAM_TYPE, value: u64) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddBuffer(&self, tag: DEBUG_FLR_PARAM_TYPE, entrytype: FA_ENTRY_TYPE, buf: *const core::ffi::c_void, size: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetDebugFATagControl(&self) -> windows_core::Result<IDebugFAEntryTags> {
        self.not_implemented()
    }
    fn GetAnalysisXml(&self) -> windows_core::Result<windows::Win32::Data::Xml::MsXml::IXMLDOMElement> {
        self.not_implemented()
    }
    fn AddStructuredAnalysisData(&self, tag: DEBUG_FLR_PARAM_TYPE, analysis: windows_core::Ref<'_, IDebugFailureAnalysis2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugFailureAnalysis3_Impl for DebugExtensionsContractMock_Impl {
    fn GetFailureClass(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetFailureType(&self) -> DEBUG_FAILURE_TYPE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetFailureCode(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Get(&self, tag: DEBUG_FLR_PARAM_TYPE) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetNext(&self, entry: *const FA_ENTRY, tag: DEBUG_FLR_PARAM_TYPE, tagmask: DEBUG_FLR_PARAM_TYPE) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetString(&self, tag: DEBUG_FLR_PARAM_TYPE, str: windows_core::PSTR, maxsize: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetBuffer(&self, tag: DEBUG_FLR_PARAM_TYPE, buf: *mut core::ffi::c_void, size: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetUlong(&self, tag: DEBUG_FLR_PARAM_TYPE, value: *mut u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetUlong64(&self, tag: DEBUG_FLR_PARAM_TYPE, value: *mut u64) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn NextEntry(&self, entry: *const FA_ENTRY) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetString(&self, tag: DEBUG_FLR_PARAM_TYPE, str: &windows_core::PCSTR) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetExtensionCommand(&self, tag: DEBUG_FLR_PARAM_TYPE, extension: &windows_core::PCSTR) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetUlong(&self, tag: DEBUG_FLR_PARAM_TYPE, value: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetUlong64(&self, tag: DEBUG_FLR_PARAM_TYPE, value: u64) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetBuffer(&self, tag: DEBUG_FLR_PARAM_TYPE, entrytype: FA_ENTRY_TYPE, buf: *const core::ffi::c_void, size: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddString(&self, tag: DEBUG_FLR_PARAM_TYPE, str: &windows_core::PCSTR) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddExtensionCommand(&self, tag: DEBUG_FLR_PARAM_TYPE, extension: &windows_core::PCSTR) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddUlong(&self, tag: DEBUG_FLR_PARAM_TYPE, value: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddUlong64(&self, tag: DEBUG_FLR_PARAM_TYPE, value: u64) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn AddBuffer(&self, tag: DEBUG_FLR_PARAM_TYPE, entrytype: FA_ENTRY_TYPE, buf: *const core::ffi::c_void, size: u32) -> *mut FA_ENTRY {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetDebugFATagControl(&self) -> windows_core::Result<IDebugFAEntryTags> {
        self.not_implemented()
    }
    fn GetAnalysisXml(&self) -> windows_core::Result<windows::Win32::Data::Xml::MsXml::IXMLDOMElement> {
        self.not_implemented()
    }
    fn AddStructuredAnalysisData(&self, tag: DEBUG_FLR_PARAM_TYPE, analysis: windows_core::Ref<'_, IDebugFailureAnalysis2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddThreads(&self, pdebugfailurethreadenum: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttributeGet(&self, nindex: u32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AttributeGetName(&self, nindex: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AttributeSet(&self, nindex: u32, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BlameApplication(&self, postfix: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BlameProcess(&self, postfix: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BlameThread(&self, pthread: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BlameStitch(&self, pthread: windows_core::Ref<'_, windows_core::IUnknown>, stitch: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BlameTEB(&self, address: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BlameETHREAD(&self, address: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProblemClassIsSet(&self, nindex: u32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ProblemClassDelete(&self, nindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProblemClassSet(&self, nindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProblemClassSetBSTR(&self, nindex: u32, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAdditionalXML(&self, key: &windows_core::BSTR, pxmldomelement: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAdditionalXML(&self, key: &windows_core::BSTR) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn DeleteAdditionalXML(&self, key: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugHost_Impl for DebugExtensionsContractMock_Impl {
    fn GetHostDefinedInterface(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetCurrentContext(&self) -> windows_core::Result<IDebugHostContext> {
        self.not_implemented()
    }
    fn GetDefaultMetadata(&self) -> windows_core::Result<IKeyStore> {
        self.not_implemented()
    }
}

impl IDebugHostBaseClass_Impl for DebugExtensionsContractMock_Impl {
    fn GetOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IDebugHostSymbol_Impl for DebugExtensionsContractMock_Impl {
    fn GetContext(&self) -> windows_core::Result<IDebugHostContext> {
        self.not_implemented()
    }
    fn EnumerateChildren(&self, kind: SymbolKind, name: &windows_core::PCWSTR) -> windows_core::Result<IDebugHostSymbolEnumerator> {
        self.not_implemented()
    }
    fn GetSymbolKind(&self) -> windows_core::Result<SymbolKind> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetType(&self) -> windows_core::Result<IDebugHostType> {
        self.not_implemented()
    }
    fn GetContainingModule(&self) -> windows_core::Result<IDebugHostModule> {
        self.not_implemented()
    }
    fn CompareAgainst(&self, pcomparisonsymbol: windows_core::Ref<'_, IDebugHostSymbol>, comparisonflags: u32) -> windows_core::Result<bool> {
        self.not_implemented()
    }
}

impl IDebugHostConstant_Impl for DebugExtensionsContractMock_Impl {
    fn GetValue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IDebugHostContext_Impl for DebugExtensionsContractMock_Impl {
    fn IsEqualTo(&self, pcontext: windows_core::Ref<'_, IDebugHostContext>) -> windows_core::Result<bool> {
        self.not_implemented()
    }
}

impl IDebugHostData_Impl for DebugExtensionsContractMock_Impl {
    fn GetLocationKind(&self) -> windows_core::Result<LocationKind> {
        self.not_implemented()
    }
    fn GetLocation(&self) -> windows_core::Result<Location> {
        self.not_implemented()
    }
    fn GetValue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IDebugHostErrorSink_Impl for DebugExtensionsContractMock_Impl {
    fn ReportError(&self, errclass: ErrorClass, hrerror: windows_core::HRESULT, message: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugHostEvaluator_Impl for DebugExtensionsContractMock_Impl {
    fn EvaluateExpression(&self, context: windows_core::Ref<'_, IDebugHostContext>, expression: &windows_core::PCWSTR, bindingcontext: windows_core::Ref<'_, IModelObject>, result: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EvaluateExtendedExpression(&self, context: windows_core::Ref<'_, IDebugHostContext>, expression: &windows_core::PCWSTR, bindingcontext: windows_core::Ref<'_, IModelObject>, result: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugHostEvaluator2_Impl for DebugExtensionsContractMock_Impl {
    fn AssignTo(&self, assignmentreference: windows_core::Ref<'_, IModelObject>, assignmentvalue: windows_core::Ref<'_, IModelObject>, assignmentresult: windows_core::OutRef<'_, IModelObject>, assignmentmetadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugHostExtensibility_Impl for DebugExtensionsContractMock_Impl {
    fn CreateFunctionAlias(&self, aliasname: &windows_core::PCWSTR, functionobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestroyFunctionAlias(&self, aliasname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugHostField_Impl for DebugExtensionsContractMock_Impl {
    fn GetLocationKind(&self) -> windows_core::Result<LocationKind> {
        self.not_implemented()
    }
    fn GetOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetLocation(&self) -> windows_core::Result<Location> {
        self.not_implemented()
    }
    fn GetValue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IDebugHostMemory_Impl for DebugExtensionsContractMock_Impl {
    fn ReadBytes(&self, context: windows_core::Ref<'_, IDebugHostContext>, location: &Location, buffer: *mut core::ffi::c_void, buffersize: u64, bytesread: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteBytes(&self, context: windows_core::Ref<'_, IDebugHostContext>, location: &Location, buffer: *const core::ffi::c_void, buffersize: u64, byteswritten: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadPointers(&self, context: windows_core::Ref<'_, IDebugHostContext>, location: &Location, count: u64, pointers: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePointers(&self, context: windows_core::Ref<'_, IDebugHostContext>, location: &Location, count: u64, pointers: *const u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisplayStringForLocation(&self, context: windows_core::Ref<'_, IDebugHostContext>, location: &Location, verbose: u8) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IDebugHostMemory2_Impl for DebugExtensionsContractMock_Impl {
    fn LinearizeLocation(&self, context: windows_core::Ref<'_, IDebugHostContext>, location: &Location) -> windows_core::Result<Location> {
        self.not_implemented()
    }
}

impl IDebugHostModule_Impl for DebugExtensionsContractMock_Impl {
    fn GetImageName(&self, allowpath: u8) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetBaseLocation(&self) -> windows_core::Result<Location> {
        self.not_implemented()
    }
    fn GetVersion(&self, fileversion: *mut u64, productversion: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindTypeByName(&self, typename: &windows_core::PCWSTR) -> windows_core::Result<IDebugHostType> {
        self.not_implemented()
    }
    fn FindSymbolByRVA(&self, rva: u64) -> windows_core::Result<IDebugHostSymbol> {
        self.not_implemented()
    }
    fn FindSymbolByName(&self, symbolname: &windows_core::PCWSTR) -> windows_core::Result<IDebugHostSymbol> {
        self.not_implemented()
    }
}

impl IDebugHostModule2_Impl for DebugExtensionsContractMock_Impl {
    fn FindContainingSymbolByRVA(&self, rva: u64, symbol: windows_core::OutRef<'_, IDebugHostSymbol>, offset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugHostModuleSignature_Impl for DebugExtensionsContractMock_Impl {
    fn IsMatch(&self, pmodule: windows_core::Ref<'_, IDebugHostModule>) -> windows_core::Result<bool> {
        self.not_implemented()
    }
}

impl IDebugHostPublic_Impl for DebugExtensionsContractMock_Impl {
    fn GetLocationKind(&self) -> windows_core::Result<LocationKind> {
        self.not_implemented()
    }
    fn GetLocation(&self) -> windows_core::Result<Location> {
        self.not_implemented()
    }
}

impl IDebugHostScriptHost_Impl for DebugExtensionsContractMock_Impl {
    fn CreateContext(&self, script: windows_core::Ref<'_, IDataModelScript>) -> windows_core::Result<IDataModelScriptHostContext> {
        self.not_implemented()
    }
}

impl IDebugHostStatus_Impl for DebugExtensionsContractMock_Impl {
    fn PollUserInterrupt(&self) -> windows_core::Result<bool> {
        self.not_implemented()
    }
}

impl IDebugHostSymbol2_Impl for DebugExtensionsContractMock_Impl {
    fn GetLanguage(&self) -> windows_core::Result<LanguageKind> {
        self.not_implemented()
    }
}

impl IDebugHostSymbolEnumerator_Impl for DebugExtensionsContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNext(&self) -> windows_core::Result<IDebugHostSymbol> {
        self.not_implemented()
    }
}

impl IDebugHostSymbols_Impl for DebugExtensionsContractMock_Impl {
    fn CreateModuleSignature(&self, pwszmodulename: &windows_core::PCWSTR, pwszminversion: &windows_core::PCWSTR, pwszmaxversion: &windows_core::PCWSTR) -> windows_core::Result<IDebugHostModuleSignature> {
        self.not_implemented()
    }
    fn CreateTypeSignature(&self, signaturespecification: &windows_core::PCWSTR, module: windows_core::Ref<'_, IDebugHostModule>) -> windows_core::Result<IDebugHostTypeSignature> {
        self.not_implemented()
    }
    fn CreateTypeSignatureForModuleRange(&self, signaturespecification: &windows_core::PCWSTR, modulename: &windows_core::PCWSTR, minversion: &windows_core::PCWSTR, maxversion: &windows_core::PCWSTR) -> windows_core::Result<IDebugHostTypeSignature> {
        self.not_implemented()
    }
    fn EnumerateModules(&self, context: windows_core::Ref<'_, IDebugHostContext>) -> windows_core::Result<IDebugHostSymbolEnumerator> {
        self.not_implemented()
    }
    fn FindModuleByName(&self, context: windows_core::Ref<'_, IDebugHostContext>, modulename: &windows_core::PCWSTR) -> windows_core::Result<IDebugHostModule> {
        self.not_implemented()
    }
    fn FindModuleByLocation(&self, context: windows_core::Ref<'_, IDebugHostContext>, modulelocation: &Location) -> windows_core::Result<IDebugHostModule> {
        self.not_implemented()
    }
    fn GetMostDerivedObject(&self, pcontext: windows_core::Ref<'_, IDebugHostContext>, location: &Location, objecttype: windows_core::Ref<'_, IDebugHostType>, derivedlocation: *mut Location, derivedtype: windows_core::OutRef<'_, IDebugHostType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugHostType_Impl for DebugExtensionsContractMock_Impl {
    fn GetTypeKind(&self) -> windows_core::Result<TypeKind> {
        self.not_implemented()
    }
    fn GetSize(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetBaseType(&self) -> windows_core::Result<IDebugHostType> {
        self.not_implemented()
    }
    fn GetHashCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetIntrinsicType(&self, intrinsickind: *mut IntrinsicKind, carriertype: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBitField(&self, lsboffield: *mut u32, lengthoffield: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPointerKind(&self) -> windows_core::Result<PointerKind> {
        self.not_implemented()
    }
    fn GetMemberType(&self) -> windows_core::Result<IDebugHostType> {
        self.not_implemented()
    }
    fn CreatePointerTo(&self, kind: PointerKind) -> windows_core::Result<IDebugHostType> {
        self.not_implemented()
    }
    fn GetArrayDimensionality(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetArrayDimensions(&self, dimensions: u64, pdimensions: *mut ArrayDimension) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateArrayOf(&self, dimensions: u64, pdimensions: *const ArrayDimension) -> windows_core::Result<IDebugHostType> {
        self.not_implemented()
    }
    fn GetFunctionCallingConvention(&self) -> windows_core::Result<CallingConventionKind> {
        self.not_implemented()
    }
    fn GetFunctionReturnType(&self) -> windows_core::Result<IDebugHostType> {
        self.not_implemented()
    }
    fn GetFunctionParameterTypeCount(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetFunctionParameterTypeAt(&self, i: u64) -> windows_core::Result<IDebugHostType> {
        self.not_implemented()
    }
    fn IsGeneric(&self) -> windows_core::Result<bool> {
        self.not_implemented()
    }
    fn GetGenericArgumentCount(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetGenericArgumentAt(&self, i: u64) -> windows_core::Result<IDebugHostSymbol> {
        self.not_implemented()
    }
}

impl IDebugHostType2_Impl for DebugExtensionsContractMock_Impl {
    fn IsTypedef(&self) -> windows_core::Result<bool> {
        self.not_implemented()
    }
    fn GetTypedefBaseType(&self) -> windows_core::Result<IDebugHostType2> {
        self.not_implemented()
    }
    fn GetTypedefFinalBaseType(&self) -> windows_core::Result<IDebugHostType2> {
        self.not_implemented()
    }
    fn GetFunctionVarArgsKind(&self) -> windows_core::Result<VarArgsKind> {
        self.not_implemented()
    }
    fn GetFunctionInstancePointerType(&self) -> windows_core::Result<IDebugHostType2> {
        self.not_implemented()
    }
}

impl IDebugHostTypeSignature_Impl for DebugExtensionsContractMock_Impl {
    fn GetHashCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsMatch(&self, r#type: windows_core::Ref<'_, IDebugHostType>, ismatch: *mut bool, wildcardmatches: windows_core::OutRef<'_, IDebugHostSymbolEnumerator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CompareAgainst(&self, typesignature: windows_core::Ref<'_, IDebugHostTypeSignature>) -> windows_core::Result<SignatureComparison> {
        self.not_implemented()
    }
}

impl IDebugInputCallbacks_Impl for DebugExtensionsContractMock_Impl {
    fn StartInput(&self, buffersize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndInput(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugOutputCallbacks_Impl for DebugExtensionsContractMock_Impl {
    fn Output(&self, mask: u32, text: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugOutputCallbacks2_Impl for DebugExtensionsContractMock_Impl {
    fn Output(&self, mask: u32, text: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInterestMask(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Output2(&self, which: u32, flags: u32, arg: u64, text: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugOutputCallbacksWide_Impl for DebugExtensionsContractMock_Impl {
    fn Output(&self, mask: u32, text: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugOutputStream_Impl for DebugExtensionsContractMock_Impl {
    fn Write(&self, psz: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugPlmClient_Impl for DebugExtensionsContractMock_Impl {
    fn LaunchPlmPackageForDebugWide(&self, server: u64, timeout: u32, packagefullname: &windows_core::PCWSTR, appname: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR, processid: *mut u32, threadid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugPlmClient2_Impl for DebugExtensionsContractMock_Impl {
    fn LaunchPlmPackageForDebugWide(&self, server: u64, timeout: u32, packagefullname: &windows_core::PCWSTR, appname: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR, processid: *mut u32, threadid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LaunchPlmBgTaskForDebugWide(&self, server: u64, timeout: u32, packagefullname: &windows_core::PCWSTR, backgroundtaskid: &windows_core::PCWSTR, processid: *mut u32, threadid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugPlmClient3_Impl for DebugExtensionsContractMock_Impl {
    fn LaunchPlmPackageForDebugWide(&self, server: u64, timeout: u32, packagefullname: &windows_core::PCWSTR, appname: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR, processid: *mut u32, threadid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LaunchPlmBgTaskForDebugWide(&self, server: u64, timeout: u32, packagefullname: &windows_core::PCWSTR, backgroundtaskid: &windows_core::PCWSTR, processid: *mut u32, threadid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryPlmPackageWide(&self, server: u64, packagefullname: &windows_core::PCWSTR, stream: windows_core::Ref<'_, IDebugOutputStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryPlmPackageList(&self, server: u64, stream: windows_core::Ref<'_, IDebugOutputStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnablePlmPackageDebugWide(&self, server: u64, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisablePlmPackageDebugWide(&self, server: u64, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SuspendPlmPackageWide(&self, server: u64, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResumePlmPackageWide(&self, server: u64, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminatePlmPackageWide(&self, server: u64, packagefullname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LaunchAndDebugPlmAppWide(&self, server: u64, packagefullname: &windows_core::PCWSTR, appname: &windows_core::PCWSTR, arguments: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivateAndDebugPlmBgTaskWide(&self, server: u64, packagefullname: &windows_core::PCWSTR, backgroundtaskid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugRegisters_Impl for DebugExtensionsContractMock_Impl {
    fn GetNumberRegisters(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDescription(&self, register: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, desc: *mut DEBUG_REGISTER_DESCRIPTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIndexByName(&self, name: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetValue(&self, register: u32, value: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValue(&self, register: u32, value: *const DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValues(&self, count: u32, indices: *const u32, start: u32, values: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValues(&self, count: u32, indices: *const u32, start: u32, values: *const DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputRegisters(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInstructionOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetStackOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetFrameOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IDebugRegisters2_Impl for DebugExtensionsContractMock_Impl {
    fn GetNumberRegisters(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDescription(&self, register: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, desc: *mut DEBUG_REGISTER_DESCRIPTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIndexByName(&self, name: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetValue(&self, register: u32, value: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValue(&self, register: u32, value: *const DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValues(&self, count: u32, indices: *const u32, start: u32, values: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValues(&self, count: u32, indices: *const u32, start: u32, values: *const DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputRegisters(&self, outputcontrol: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInstructionOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetStackOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetFrameOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetDescriptionWide(&self, register: u32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32, desc: *mut DEBUG_REGISTER_DESCRIPTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIndexByNameWide(&self, name: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberPseudoRegisters(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPseudoDescription(&self, register: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, typemodule: *mut u64, typeid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPseudoDescriptionWide(&self, register: u32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32, typemodule: *mut u64, typeid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPseudoIndexByName(&self, name: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPseudoIndexByNameWide(&self, name: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPseudoValues(&self, source: u32, count: u32, indices: *const u32, start: u32, values: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPseudoValues(&self, source: u32, count: u32, indices: *const u32, start: u32, values: *const DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValues2(&self, source: u32, count: u32, indices: *const u32, start: u32, values: *mut DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValues2(&self, source: u32, count: u32, indices: *const u32, start: u32, values: *const DEBUG_VALUE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputRegisters2(&self, outputcontrol: u32, source: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInstructionOffset2(&self, source: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetStackOffset2(&self, source: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetFrameOffset2(&self, source: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IDebugSymbolGroup_Impl for DebugExtensionsContractMock_Impl {
    fn GetNumberSymbols(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddSymbol(&self, name: &windows_core::PCSTR, index: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSymbolByName(&self, name: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSymbolByIndex(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolName(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolParameters(&self, start: u32, count: u32, params: *mut DEBUG_SYMBOL_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExpandSymbol(&self, index: u32, expand: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputSymbols(&self, outputcontrol: u32, flags: u32, start: u32, count: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteSymbol(&self, index: u32, value: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputAsType(&self, index: u32, r#type: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugSymbolGroup2_Impl for DebugExtensionsContractMock_Impl {
    fn GetNumberSymbols(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddSymbol(&self, name: &windows_core::PCSTR, index: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSymbolByName(&self, name: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSymbolByIndex(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolName(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolParameters(&self, start: u32, count: u32, params: *mut DEBUG_SYMBOL_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExpandSymbol(&self, index: u32, expand: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputSymbols(&self, outputcontrol: u32, flags: u32, start: u32, count: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteSymbol(&self, index: u32, value: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputAsType(&self, index: u32, r#type: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSymbolWide(&self, name: &windows_core::PCWSTR, index: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSymbolByNameWide(&self, name: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolNameWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteSymbolWide(&self, index: u32, value: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputAsTypeWide(&self, index: u32, r#type: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolTypeName(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolTypeNameWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolSize(&self, index: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSymbolOffset(&self, index: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetSymbolRegister(&self, index: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSymbolValueText(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolValueTextWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryInformation(&self, index: u32, entry: *mut DEBUG_SYMBOL_ENTRY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugSymbols_Impl for DebugExtensionsContractMock_Impl {
    fn GetSymbolOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameByOffset(&self, offset: u64, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByName(&self, symbol: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNearNameByOffset(&self, offset: u64, delta: i32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineByOffset(&self, offset: u64, line: *mut u32, filebuffer: windows_core::PSTR, filebuffersize: u32, filesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByLine(&self, line: u32, file: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNumberModules(&self, loaded: *mut u32, unloaded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByIndex(&self, index: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetModuleByModuleName(&self, name: &windows_core::PCSTR, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByOffset(&self, offset: u64, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleNames(&self, index: u32, base: u64, imagenamebuffer: windows_core::PSTR, imagenamebuffersize: u32, imagenamesize: *mut u32, modulenamebuffer: windows_core::PSTR, modulenamebuffersize: u32, modulenamesize: *mut u32, loadedimagenamebuffer: windows_core::PSTR, loadedimagenamebuffersize: u32, loadedimagenamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleParameters(&self, count: u32, bases: *const u64, start: u32, params: *mut DEBUG_MODULE_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolModule(&self, symbol: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetTypeName(&self, module: u64, typeid: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTypeId(&self, module: u64, name: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTypeSize(&self, module: u64, typeid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFieldOffset(&self, module: u64, typeid: u32, field: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSymbolTypeId(&self, symbol: &windows_core::PCSTR, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetTypeId(&self, offset: u64, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadTypedDataVirtual(&self, offset: u64, module: u64, typeid: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteTypedDataVirtual(&self, offset: u64, module: u64, typeid: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTypedDataVirtual(&self, outputcontrol: u32, offset: u64, module: u64, typeid: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadTypedDataPhysical(&self, offset: u64, module: u64, typeid: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteTypedDataPhysical(&self, offset: u64, module: u64, typeid: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTypedDataPhysical(&self, outputcontrol: u32, offset: u64, module: u64, typeid: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScope(&self, instructionoffset: *mut u64, scopeframe: *mut DEBUG_STACK_FRAME, scopecontext: *mut core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScope(&self, instructionoffset: u64, scopeframe: *const DEBUG_STACK_FRAME, scopecontext: *const core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetScope(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeSymbolGroup(&self, flags: u32, update: windows_core::Ref<'_, IDebugSymbolGroup>) -> windows_core::Result<IDebugSymbolGroup> {
        self.not_implemented()
    }
    fn CreateSymbolGroup(&self) -> windows_core::Result<IDebugSymbolGroup> {
        self.not_implemented()
    }
    fn StartSymbolMatch(&self, pattern: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNextSymbolMatch(&self, handle: u64, buffer: windows_core::PSTR, buffersize: u32, matchsize: *mut u32, offset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSymbolMatch(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reload(&self, module: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolPath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolPath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSymbolPath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImagePath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetImagePath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendImagePath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePathElement(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, elementsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSourcePath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSourcePath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFile(&self, startelement: u32, file: &windows_core::PCSTR, flags: u32, foundelement: *mut u32, buffer: windows_core::PSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileLineOffsets(&self, file: &windows_core::PCSTR, buffer: *mut u64, bufferlines: u32, filelines: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugSymbols2_Impl for DebugExtensionsContractMock_Impl {
    fn GetSymbolOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameByOffset(&self, offset: u64, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByName(&self, symbol: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNearNameByOffset(&self, offset: u64, delta: i32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineByOffset(&self, offset: u64, line: *mut u32, filebuffer: windows_core::PSTR, filebuffersize: u32, filesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByLine(&self, line: u32, file: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNumberModules(&self, loaded: *mut u32, unloaded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByIndex(&self, index: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetModuleByModuleName(&self, name: &windows_core::PCSTR, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByOffset(&self, offset: u64, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleNames(&self, index: u32, base: u64, imagenamebuffer: windows_core::PSTR, imagenamebuffersize: u32, imagenamesize: *mut u32, modulenamebuffer: windows_core::PSTR, modulenamebuffersize: u32, modulenamesize: *mut u32, loadedimagenamebuffer: windows_core::PSTR, loadedimagenamebuffersize: u32, loadedimagenamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleParameters(&self, count: u32, bases: *const u64, start: u32, params: *mut DEBUG_MODULE_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolModule(&self, symbol: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetTypeName(&self, module: u64, typeid: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTypeId(&self, module: u64, name: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTypeSize(&self, module: u64, typeid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFieldOffset(&self, module: u64, typeid: u32, field: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSymbolTypeId(&self, symbol: &windows_core::PCSTR, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetTypeId(&self, offset: u64, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadTypedDataVirtual(&self, offset: u64, module: u64, typeid: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteTypedDataVirtual(&self, offset: u64, module: u64, typeid: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTypedDataVirtual(&self, outputcontrol: u32, offset: u64, module: u64, typeid: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadTypedDataPhysical(&self, offset: u64, module: u64, typeid: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteTypedDataPhysical(&self, offset: u64, module: u64, typeid: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTypedDataPhysical(&self, outputcontrol: u32, offset: u64, module: u64, typeid: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScope(&self, instructionoffset: *mut u64, scopeframe: *mut DEBUG_STACK_FRAME, scopecontext: *mut core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScope(&self, instructionoffset: u64, scopeframe: *const DEBUG_STACK_FRAME, scopecontext: *const core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetScope(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeSymbolGroup(&self, flags: u32, update: windows_core::Ref<'_, IDebugSymbolGroup>) -> windows_core::Result<IDebugSymbolGroup> {
        self.not_implemented()
    }
    fn CreateSymbolGroup(&self) -> windows_core::Result<IDebugSymbolGroup> {
        self.not_implemented()
    }
    fn StartSymbolMatch(&self, pattern: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNextSymbolMatch(&self, handle: u64, buffer: windows_core::PSTR, buffersize: u32, matchsize: *mut u32, offset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSymbolMatch(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reload(&self, module: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolPath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolPath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSymbolPath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImagePath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetImagePath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendImagePath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePathElement(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, elementsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSourcePath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSourcePath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFile(&self, startelement: u32, file: &windows_core::PCSTR, flags: u32, foundelement: *mut u32, buffer: windows_core::PSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileLineOffsets(&self, file: &windows_core::PCSTR, buffer: *mut u64, bufferlines: u32, filelines: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleVersionInformation(&self, index: u32, base: u64, item: &windows_core::PCSTR, buffer: *mut core::ffi::c_void, buffersize: u32, verinfosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleNameString(&self, which: u32, index: u32, base: u64, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConstantName(&self, module: u64, typeid: u32, value: u64, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldName(&self, module: u64, typeid: u32, fieldindex: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTypeOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddTypeOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTypeOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTypeOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugSymbols3_Impl for DebugExtensionsContractMock_Impl {
    fn GetSymbolOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameByOffset(&self, offset: u64, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByName(&self, symbol: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNearNameByOffset(&self, offset: u64, delta: i32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineByOffset(&self, offset: u64, line: *mut u32, filebuffer: windows_core::PSTR, filebuffersize: u32, filesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByLine(&self, line: u32, file: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNumberModules(&self, loaded: *mut u32, unloaded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByIndex(&self, index: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetModuleByModuleName(&self, name: &windows_core::PCSTR, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByOffset(&self, offset: u64, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleNames(&self, index: u32, base: u64, imagenamebuffer: windows_core::PSTR, imagenamebuffersize: u32, imagenamesize: *mut u32, modulenamebuffer: windows_core::PSTR, modulenamebuffersize: u32, modulenamesize: *mut u32, loadedimagenamebuffer: windows_core::PSTR, loadedimagenamebuffersize: u32, loadedimagenamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleParameters(&self, count: u32, bases: *const u64, start: u32, params: *mut DEBUG_MODULE_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolModule(&self, symbol: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetTypeName(&self, module: u64, typeid: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTypeId(&self, module: u64, name: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTypeSize(&self, module: u64, typeid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFieldOffset(&self, module: u64, typeid: u32, field: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSymbolTypeId(&self, symbol: &windows_core::PCSTR, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetTypeId(&self, offset: u64, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadTypedDataVirtual(&self, offset: u64, module: u64, typeid: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteTypedDataVirtual(&self, offset: u64, module: u64, typeid: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTypedDataVirtual(&self, outputcontrol: u32, offset: u64, module: u64, typeid: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadTypedDataPhysical(&self, offset: u64, module: u64, typeid: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteTypedDataPhysical(&self, offset: u64, module: u64, typeid: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTypedDataPhysical(&self, outputcontrol: u32, offset: u64, module: u64, typeid: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScope(&self, instructionoffset: *mut u64, scopeframe: *mut DEBUG_STACK_FRAME, scopecontext: *mut core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScope(&self, instructionoffset: u64, scopeframe: *const DEBUG_STACK_FRAME, scopecontext: *const core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetScope(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeSymbolGroup(&self, flags: u32, update: windows_core::Ref<'_, IDebugSymbolGroup>) -> windows_core::Result<IDebugSymbolGroup> {
        self.not_implemented()
    }
    fn CreateSymbolGroup(&self) -> windows_core::Result<IDebugSymbolGroup> {
        self.not_implemented()
    }
    fn StartSymbolMatch(&self, pattern: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNextSymbolMatch(&self, handle: u64, buffer: windows_core::PSTR, buffersize: u32, matchsize: *mut u32, offset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSymbolMatch(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reload(&self, module: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolPath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolPath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSymbolPath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImagePath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetImagePath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendImagePath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePathElement(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, elementsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSourcePath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSourcePath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFile(&self, startelement: u32, file: &windows_core::PCSTR, flags: u32, foundelement: *mut u32, buffer: windows_core::PSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileLineOffsets(&self, file: &windows_core::PCSTR, buffer: *mut u64, bufferlines: u32, filelines: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleVersionInformation(&self, index: u32, base: u64, item: &windows_core::PCSTR, buffer: *mut core::ffi::c_void, buffersize: u32, verinfosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleNameString(&self, which: u32, index: u32, base: u64, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConstantName(&self, module: u64, typeid: u32, value: u64, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldName(&self, module: u64, typeid: u32, fieldindex: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTypeOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddTypeOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTypeOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTypeOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameByOffsetWide(&self, offset: u64, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByNameWide(&self, symbol: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNearNameByOffsetWide(&self, offset: u64, delta: i32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineByOffsetWide(&self, offset: u64, line: *mut u32, filebuffer: windows_core::PWSTR, filebuffersize: u32, filesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByLineWide(&self, line: u32, file: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetModuleByModuleNameWide(&self, name: &windows_core::PCWSTR, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolModuleWide(&self, symbol: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetTypeNameWide(&self, module: u64, typeid: u32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTypeIdWide(&self, module: u64, name: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFieldOffsetWide(&self, module: u64, typeid: u32, field: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSymbolTypeIdWide(&self, symbol: &windows_core::PCWSTR, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeSymbolGroup2(&self, flags: u32, update: windows_core::Ref<'_, IDebugSymbolGroup2>) -> windows_core::Result<IDebugSymbolGroup2> {
        self.not_implemented()
    }
    fn CreateSymbolGroup2(&self) -> windows_core::Result<IDebugSymbolGroup2> {
        self.not_implemented()
    }
    fn StartSymbolMatchWide(&self, pattern: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNextSymbolMatchWide(&self, handle: u64, buffer: windows_core::PWSTR, buffersize: u32, matchsize: *mut u32, offset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReloadWide(&self, module: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolPathWide(&self, buffer: windows_core::PWSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolPathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSymbolPathWide(&self, addition: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImagePathWide(&self, buffer: windows_core::PWSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetImagePathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendImagePathWide(&self, addition: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePathWide(&self, buffer: windows_core::PWSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePathElementWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, elementsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSourcePathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSourcePathWide(&self, addition: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFileWide(&self, startelement: u32, file: &windows_core::PCWSTR, flags: u32, foundelement: *mut u32, buffer: windows_core::PWSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileLineOffsetsWide(&self, file: &windows_core::PCWSTR, buffer: *mut u64, bufferlines: u32, filelines: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleVersionInformationWide(&self, index: u32, base: u64, item: &windows_core::PCWSTR, buffer: *mut core::ffi::c_void, buffersize: u32, verinfosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleNameStringWide(&self, which: u32, index: u32, base: u64, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConstantNameWide(&self, module: u64, typeid: u32, value: u64, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldNameWide(&self, module: u64, typeid: u32, fieldindex: u32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsManagedModule(&self, index: u32, base: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByModuleName2(&self, name: &windows_core::PCSTR, startindex: u32, flags: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByModuleName2Wide(&self, name: &windows_core::PCWSTR, startindex: u32, flags: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByOffset2(&self, offset: u64, startindex: u32, flags: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSyntheticModule(&self, base: u64, size: u32, imagepath: &windows_core::PCSTR, modulename: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSyntheticModuleWide(&self, base: u64, size: u32, imagepath: &windows_core::PCWSTR, modulename: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSyntheticModule(&self, base: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentScopeFrameIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetScopeFrameByIndex(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScopeFromJitDebugInfo(&self, outputcontrol: u32, infooffset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScopeFromStoredEvent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputSymbolByOffset(&self, outputcontrol: u32, flags: u32, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFunctionEntryByOffset(&self, offset: u64, flags: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bufferneeded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldTypeAndOffset(&self, module: u64, containertypeid: u32, field: &windows_core::PCSTR, fieldtypeid: *mut u32, offset: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldTypeAndOffsetWide(&self, module: u64, containertypeid: u32, field: &windows_core::PCWSTR, fieldtypeid: *mut u32, offset: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSyntheticSymbol(&self, offset: u64, size: u32, name: &windows_core::PCSTR, flags: u32, id: *mut DEBUG_MODULE_AND_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSyntheticSymbolWide(&self, offset: u64, size: u32, name: &windows_core::PCWSTR, flags: u32, id: *mut DEBUG_MODULE_AND_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSyntheticSymbol(&self, id: *const DEBUG_MODULE_AND_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntriesByOffset(&self, offset: u64, flags: u32, ids: *mut DEBUG_MODULE_AND_ID, displacements: *mut u64, idscount: u32, entries: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntriesByName(&self, symbol: &windows_core::PCSTR, flags: u32, ids: *mut DEBUG_MODULE_AND_ID, idscount: u32, entries: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntriesByNameWide(&self, symbol: &windows_core::PCWSTR, flags: u32, ids: *mut DEBUG_MODULE_AND_ID, idscount: u32, entries: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryByToken(&self, modulebase: u64, token: u32) -> windows_core::Result<DEBUG_MODULE_AND_ID> {
        self.not_implemented()
    }
    fn GetSymbolEntryInformation(&self, id: *const DEBUG_MODULE_AND_ID, info: *mut DEBUG_SYMBOL_ENTRY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryString(&self, id: *const DEBUG_MODULE_AND_ID, which: u32, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryStringWide(&self, id: *const DEBUG_MODULE_AND_ID, which: u32, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryOffsetRegions(&self, id: *const DEBUG_MODULE_AND_ID, flags: u32, regions: *mut DEBUG_OFFSET_REGION, regionscount: u32, regionsavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryBySymbolEntry(&self, fromid: *const DEBUG_MODULE_AND_ID, flags: u32) -> windows_core::Result<DEBUG_MODULE_AND_ID> {
        self.not_implemented()
    }
    fn GetSourceEntriesByOffset(&self, offset: u64, flags: u32, entries: *mut DEBUG_SYMBOL_SOURCE_ENTRY, entriescount: u32, entriesavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntriesByLine(&self, line: u32, file: &windows_core::PCSTR, flags: u32, entries: *mut DEBUG_SYMBOL_SOURCE_ENTRY, entriescount: u32, entriesavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntriesByLineWide(&self, line: u32, file: &windows_core::PCWSTR, flags: u32, entries: *mut DEBUG_SYMBOL_SOURCE_ENTRY, entriescount: u32, entriesavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntryString(&self, entry: *const DEBUG_SYMBOL_SOURCE_ENTRY, which: u32, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntryStringWide(&self, entry: *const DEBUG_SYMBOL_SOURCE_ENTRY, which: u32, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntryOffsetRegions(&self, entry: *const DEBUG_SYMBOL_SOURCE_ENTRY, flags: u32, regions: *mut DEBUG_OFFSET_REGION, regionscount: u32, regionsavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntryBySourceEntry(&self, fromentry: *const DEBUG_SYMBOL_SOURCE_ENTRY, flags: u32, toentry: *mut DEBUG_SYMBOL_SOURCE_ENTRY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugSymbols4_Impl for DebugExtensionsContractMock_Impl {
    fn GetSymbolOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameByOffset(&self, offset: u64, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByName(&self, symbol: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNearNameByOffset(&self, offset: u64, delta: i32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineByOffset(&self, offset: u64, line: *mut u32, filebuffer: windows_core::PSTR, filebuffersize: u32, filesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByLine(&self, line: u32, file: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNumberModules(&self, loaded: *mut u32, unloaded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByIndex(&self, index: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetModuleByModuleName(&self, name: &windows_core::PCSTR, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByOffset(&self, offset: u64, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleNames(&self, index: u32, base: u64, imagenamebuffer: windows_core::PSTR, imagenamebuffersize: u32, imagenamesize: *mut u32, modulenamebuffer: windows_core::PSTR, modulenamebuffersize: u32, modulenamesize: *mut u32, loadedimagenamebuffer: windows_core::PSTR, loadedimagenamebuffersize: u32, loadedimagenamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleParameters(&self, count: u32, bases: *const u64, start: u32, params: *mut DEBUG_MODULE_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolModule(&self, symbol: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetTypeName(&self, module: u64, typeid: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTypeId(&self, module: u64, name: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTypeSize(&self, module: u64, typeid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFieldOffset(&self, module: u64, typeid: u32, field: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSymbolTypeId(&self, symbol: &windows_core::PCSTR, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetTypeId(&self, offset: u64, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadTypedDataVirtual(&self, offset: u64, module: u64, typeid: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteTypedDataVirtual(&self, offset: u64, module: u64, typeid: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTypedDataVirtual(&self, outputcontrol: u32, offset: u64, module: u64, typeid: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadTypedDataPhysical(&self, offset: u64, module: u64, typeid: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteTypedDataPhysical(&self, offset: u64, module: u64, typeid: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTypedDataPhysical(&self, outputcontrol: u32, offset: u64, module: u64, typeid: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScope(&self, instructionoffset: *mut u64, scopeframe: *mut DEBUG_STACK_FRAME, scopecontext: *mut core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScope(&self, instructionoffset: u64, scopeframe: *const DEBUG_STACK_FRAME, scopecontext: *const core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetScope(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeSymbolGroup(&self, flags: u32, update: windows_core::Ref<'_, IDebugSymbolGroup>) -> windows_core::Result<IDebugSymbolGroup> {
        self.not_implemented()
    }
    fn CreateSymbolGroup(&self) -> windows_core::Result<IDebugSymbolGroup> {
        self.not_implemented()
    }
    fn StartSymbolMatch(&self, pattern: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNextSymbolMatch(&self, handle: u64, buffer: windows_core::PSTR, buffersize: u32, matchsize: *mut u32, offset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSymbolMatch(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reload(&self, module: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolPath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolPath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSymbolPath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImagePath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetImagePath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendImagePath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePathElement(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, elementsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSourcePath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSourcePath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFile(&self, startelement: u32, file: &windows_core::PCSTR, flags: u32, foundelement: *mut u32, buffer: windows_core::PSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileLineOffsets(&self, file: &windows_core::PCSTR, buffer: *mut u64, bufferlines: u32, filelines: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleVersionInformation(&self, index: u32, base: u64, item: &windows_core::PCSTR, buffer: *mut core::ffi::c_void, buffersize: u32, verinfosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleNameString(&self, which: u32, index: u32, base: u64, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConstantName(&self, module: u64, typeid: u32, value: u64, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldName(&self, module: u64, typeid: u32, fieldindex: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTypeOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddTypeOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTypeOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTypeOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameByOffsetWide(&self, offset: u64, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByNameWide(&self, symbol: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNearNameByOffsetWide(&self, offset: u64, delta: i32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineByOffsetWide(&self, offset: u64, line: *mut u32, filebuffer: windows_core::PWSTR, filebuffersize: u32, filesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByLineWide(&self, line: u32, file: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetModuleByModuleNameWide(&self, name: &windows_core::PCWSTR, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolModuleWide(&self, symbol: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetTypeNameWide(&self, module: u64, typeid: u32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTypeIdWide(&self, module: u64, name: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFieldOffsetWide(&self, module: u64, typeid: u32, field: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSymbolTypeIdWide(&self, symbol: &windows_core::PCWSTR, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeSymbolGroup2(&self, flags: u32, update: windows_core::Ref<'_, IDebugSymbolGroup2>) -> windows_core::Result<IDebugSymbolGroup2> {
        self.not_implemented()
    }
    fn CreateSymbolGroup2(&self) -> windows_core::Result<IDebugSymbolGroup2> {
        self.not_implemented()
    }
    fn StartSymbolMatchWide(&self, pattern: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNextSymbolMatchWide(&self, handle: u64, buffer: windows_core::PWSTR, buffersize: u32, matchsize: *mut u32, offset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReloadWide(&self, module: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolPathWide(&self, buffer: windows_core::PWSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolPathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSymbolPathWide(&self, addition: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImagePathWide(&self, buffer: windows_core::PWSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetImagePathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendImagePathWide(&self, addition: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePathWide(&self, buffer: windows_core::PWSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePathElementWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, elementsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSourcePathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSourcePathWide(&self, addition: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFileWide(&self, startelement: u32, file: &windows_core::PCWSTR, flags: u32, foundelement: *mut u32, buffer: windows_core::PWSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileLineOffsetsWide(&self, file: &windows_core::PCWSTR, buffer: *mut u64, bufferlines: u32, filelines: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleVersionInformationWide(&self, index: u32, base: u64, item: &windows_core::PCWSTR, buffer: *mut core::ffi::c_void, buffersize: u32, verinfosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleNameStringWide(&self, which: u32, index: u32, base: u64, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConstantNameWide(&self, module: u64, typeid: u32, value: u64, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldNameWide(&self, module: u64, typeid: u32, fieldindex: u32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsManagedModule(&self, index: u32, base: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByModuleName2(&self, name: &windows_core::PCSTR, startindex: u32, flags: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByModuleName2Wide(&self, name: &windows_core::PCWSTR, startindex: u32, flags: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByOffset2(&self, offset: u64, startindex: u32, flags: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSyntheticModule(&self, base: u64, size: u32, imagepath: &windows_core::PCSTR, modulename: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSyntheticModuleWide(&self, base: u64, size: u32, imagepath: &windows_core::PCWSTR, modulename: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSyntheticModule(&self, base: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentScopeFrameIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetScopeFrameByIndex(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScopeFromJitDebugInfo(&self, outputcontrol: u32, infooffset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScopeFromStoredEvent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputSymbolByOffset(&self, outputcontrol: u32, flags: u32, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFunctionEntryByOffset(&self, offset: u64, flags: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bufferneeded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldTypeAndOffset(&self, module: u64, containertypeid: u32, field: &windows_core::PCSTR, fieldtypeid: *mut u32, offset: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldTypeAndOffsetWide(&self, module: u64, containertypeid: u32, field: &windows_core::PCWSTR, fieldtypeid: *mut u32, offset: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSyntheticSymbol(&self, offset: u64, size: u32, name: &windows_core::PCSTR, flags: u32, id: *mut DEBUG_MODULE_AND_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSyntheticSymbolWide(&self, offset: u64, size: u32, name: &windows_core::PCWSTR, flags: u32, id: *mut DEBUG_MODULE_AND_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSyntheticSymbol(&self, id: *const DEBUG_MODULE_AND_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntriesByOffset(&self, offset: u64, flags: u32, ids: *mut DEBUG_MODULE_AND_ID, displacements: *mut u64, idscount: u32, entries: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntriesByName(&self, symbol: &windows_core::PCSTR, flags: u32, ids: *mut DEBUG_MODULE_AND_ID, idscount: u32, entries: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntriesByNameWide(&self, symbol: &windows_core::PCWSTR, flags: u32, ids: *mut DEBUG_MODULE_AND_ID, idscount: u32, entries: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryByToken(&self, modulebase: u64, token: u32) -> windows_core::Result<DEBUG_MODULE_AND_ID> {
        self.not_implemented()
    }
    fn GetSymbolEntryInformation(&self, id: *const DEBUG_MODULE_AND_ID, info: *mut DEBUG_SYMBOL_ENTRY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryString(&self, id: *const DEBUG_MODULE_AND_ID, which: u32, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryStringWide(&self, id: *const DEBUG_MODULE_AND_ID, which: u32, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryOffsetRegions(&self, id: *const DEBUG_MODULE_AND_ID, flags: u32, regions: *mut DEBUG_OFFSET_REGION, regionscount: u32, regionsavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryBySymbolEntry(&self, fromid: *const DEBUG_MODULE_AND_ID, flags: u32) -> windows_core::Result<DEBUG_MODULE_AND_ID> {
        self.not_implemented()
    }
    fn GetSourceEntriesByOffset(&self, offset: u64, flags: u32, entries: *mut DEBUG_SYMBOL_SOURCE_ENTRY, entriescount: u32, entriesavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntriesByLine(&self, line: u32, file: &windows_core::PCSTR, flags: u32, entries: *mut DEBUG_SYMBOL_SOURCE_ENTRY, entriescount: u32, entriesavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntriesByLineWide(&self, line: u32, file: &windows_core::PCWSTR, flags: u32, entries: *mut DEBUG_SYMBOL_SOURCE_ENTRY, entriescount: u32, entriesavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntryString(&self, entry: *const DEBUG_SYMBOL_SOURCE_ENTRY, which: u32, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntryStringWide(&self, entry: *const DEBUG_SYMBOL_SOURCE_ENTRY, which: u32, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntryOffsetRegions(&self, entry: *const DEBUG_SYMBOL_SOURCE_ENTRY, flags: u32, regions: *mut DEBUG_OFFSET_REGION, regionscount: u32, regionsavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntryBySourceEntry(&self, fromentry: *const DEBUG_SYMBOL_SOURCE_ENTRY, flags: u32, toentry: *mut DEBUG_SYMBOL_SOURCE_ENTRY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeEx(&self, instructionoffset: *mut u64, scopeframe: *mut DEBUG_STACK_FRAME_EX, scopecontext: *mut core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScopeEx(&self, instructionoffset: u64, scopeframe: *const DEBUG_STACK_FRAME_EX, scopecontext: *const core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameByInlineContext(&self, offset: u64, inlinecontext: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameByInlineContextWide(&self, offset: u64, inlinecontext: u32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineByInlineContext(&self, offset: u64, inlinecontext: u32, line: *mut u32, filebuffer: windows_core::PSTR, filebuffersize: u32, filesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineByInlineContextWide(&self, offset: u64, inlinecontext: u32, line: *mut u32, filebuffer: windows_core::PWSTR, filebuffersize: u32, filesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputSymbolByInlineContext(&self, outputcontrol: u32, flags: u32, offset: u64, inlinecontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugSymbols5_Impl for DebugExtensionsContractMock_Impl {
    fn GetSymbolOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameByOffset(&self, offset: u64, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByName(&self, symbol: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNearNameByOffset(&self, offset: u64, delta: i32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineByOffset(&self, offset: u64, line: *mut u32, filebuffer: windows_core::PSTR, filebuffersize: u32, filesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByLine(&self, line: u32, file: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNumberModules(&self, loaded: *mut u32, unloaded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByIndex(&self, index: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetModuleByModuleName(&self, name: &windows_core::PCSTR, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByOffset(&self, offset: u64, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleNames(&self, index: u32, base: u64, imagenamebuffer: windows_core::PSTR, imagenamebuffersize: u32, imagenamesize: *mut u32, modulenamebuffer: windows_core::PSTR, modulenamebuffersize: u32, modulenamesize: *mut u32, loadedimagenamebuffer: windows_core::PSTR, loadedimagenamebuffersize: u32, loadedimagenamesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleParameters(&self, count: u32, bases: *const u64, start: u32, params: *mut DEBUG_MODULE_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolModule(&self, symbol: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetTypeName(&self, module: u64, typeid: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTypeId(&self, module: u64, name: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTypeSize(&self, module: u64, typeid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFieldOffset(&self, module: u64, typeid: u32, field: &windows_core::PCSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSymbolTypeId(&self, symbol: &windows_core::PCSTR, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetTypeId(&self, offset: u64, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadTypedDataVirtual(&self, offset: u64, module: u64, typeid: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteTypedDataVirtual(&self, offset: u64, module: u64, typeid: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTypedDataVirtual(&self, outputcontrol: u32, offset: u64, module: u64, typeid: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadTypedDataPhysical(&self, offset: u64, module: u64, typeid: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteTypedDataPhysical(&self, offset: u64, module: u64, typeid: u32, buffer: *const core::ffi::c_void, buffersize: u32, byteswritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputTypedDataPhysical(&self, outputcontrol: u32, offset: u64, module: u64, typeid: u32, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScope(&self, instructionoffset: *mut u64, scopeframe: *mut DEBUG_STACK_FRAME, scopecontext: *mut core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScope(&self, instructionoffset: u64, scopeframe: *const DEBUG_STACK_FRAME, scopecontext: *const core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetScope(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeSymbolGroup(&self, flags: u32, update: windows_core::Ref<'_, IDebugSymbolGroup>) -> windows_core::Result<IDebugSymbolGroup> {
        self.not_implemented()
    }
    fn CreateSymbolGroup(&self) -> windows_core::Result<IDebugSymbolGroup> {
        self.not_implemented()
    }
    fn StartSymbolMatch(&self, pattern: &windows_core::PCSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNextSymbolMatch(&self, handle: u64, buffer: windows_core::PSTR, buffersize: u32, matchsize: *mut u32, offset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSymbolMatch(&self, handle: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reload(&self, module: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolPath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolPath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSymbolPath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImagePath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetImagePath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendImagePath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePath(&self, buffer: windows_core::PSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePathElement(&self, index: u32, buffer: windows_core::PSTR, buffersize: u32, elementsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSourcePath(&self, path: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSourcePath(&self, addition: &windows_core::PCSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFile(&self, startelement: u32, file: &windows_core::PCSTR, flags: u32, foundelement: *mut u32, buffer: windows_core::PSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileLineOffsets(&self, file: &windows_core::PCSTR, buffer: *mut u64, bufferlines: u32, filelines: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleVersionInformation(&self, index: u32, base: u64, item: &windows_core::PCSTR, buffer: *mut core::ffi::c_void, buffersize: u32, verinfosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleNameString(&self, which: u32, index: u32, base: u64, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConstantName(&self, module: u64, typeid: u32, value: u64, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldName(&self, module: u64, typeid: u32, fieldindex: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTypeOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddTypeOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTypeOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTypeOptions(&self, options: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameByOffsetWide(&self, offset: u64, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByNameWide(&self, symbol: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNearNameByOffsetWide(&self, offset: u64, delta: i32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineByOffsetWide(&self, offset: u64, line: *mut u32, filebuffer: windows_core::PWSTR, filebuffersize: u32, filesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOffsetByLineWide(&self, line: u32, file: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetModuleByModuleNameWide(&self, name: &windows_core::PCWSTR, startindex: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolModuleWide(&self, symbol: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetTypeNameWide(&self, module: u64, typeid: u32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTypeIdWide(&self, module: u64, name: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFieldOffsetWide(&self, module: u64, typeid: u32, field: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSymbolTypeIdWide(&self, symbol: &windows_core::PCWSTR, typeid: *mut u32, module: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeSymbolGroup2(&self, flags: u32, update: windows_core::Ref<'_, IDebugSymbolGroup2>) -> windows_core::Result<IDebugSymbolGroup2> {
        self.not_implemented()
    }
    fn CreateSymbolGroup2(&self) -> windows_core::Result<IDebugSymbolGroup2> {
        self.not_implemented()
    }
    fn StartSymbolMatchWide(&self, pattern: &windows_core::PCWSTR) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetNextSymbolMatchWide(&self, handle: u64, buffer: windows_core::PWSTR, buffersize: u32, matchsize: *mut u32, offset: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReloadWide(&self, module: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolPathWide(&self, buffer: windows_core::PWSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSymbolPathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSymbolPathWide(&self, addition: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImagePathWide(&self, buffer: windows_core::PWSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetImagePathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendImagePathWide(&self, addition: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePathWide(&self, buffer: windows_core::PWSTR, buffersize: u32, pathsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourcePathElementWide(&self, index: u32, buffer: windows_core::PWSTR, buffersize: u32, elementsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSourcePathWide(&self, path: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendSourcePathWide(&self, addition: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindSourceFileWide(&self, startelement: u32, file: &windows_core::PCWSTR, flags: u32, foundelement: *mut u32, buffer: windows_core::PWSTR, buffersize: u32, foundsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceFileLineOffsetsWide(&self, file: &windows_core::PCWSTR, buffer: *mut u64, bufferlines: u32, filelines: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleVersionInformationWide(&self, index: u32, base: u64, item: &windows_core::PCWSTR, buffer: *mut core::ffi::c_void, buffersize: u32, verinfosize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleNameStringWide(&self, which: u32, index: u32, base: u64, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConstantNameWide(&self, module: u64, typeid: u32, value: u64, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldNameWide(&self, module: u64, typeid: u32, fieldindex: u32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsManagedModule(&self, index: u32, base: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByModuleName2(&self, name: &windows_core::PCSTR, startindex: u32, flags: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByModuleName2Wide(&self, name: &windows_core::PCWSTR, startindex: u32, flags: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModuleByOffset2(&self, offset: u64, startindex: u32, flags: u32, index: *mut u32, base: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSyntheticModule(&self, base: u64, size: u32, imagepath: &windows_core::PCSTR, modulename: &windows_core::PCSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSyntheticModuleWide(&self, base: u64, size: u32, imagepath: &windows_core::PCWSTR, modulename: &windows_core::PCWSTR, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSyntheticModule(&self, base: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentScopeFrameIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetScopeFrameByIndex(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScopeFromJitDebugInfo(&self, outputcontrol: u32, infooffset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScopeFromStoredEvent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputSymbolByOffset(&self, outputcontrol: u32, flags: u32, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFunctionEntryByOffset(&self, offset: u64, flags: u32, buffer: *mut core::ffi::c_void, buffersize: u32, bufferneeded: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldTypeAndOffset(&self, module: u64, containertypeid: u32, field: &windows_core::PCSTR, fieldtypeid: *mut u32, offset: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldTypeAndOffsetWide(&self, module: u64, containertypeid: u32, field: &windows_core::PCWSTR, fieldtypeid: *mut u32, offset: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSyntheticSymbol(&self, offset: u64, size: u32, name: &windows_core::PCSTR, flags: u32, id: *mut DEBUG_MODULE_AND_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSyntheticSymbolWide(&self, offset: u64, size: u32, name: &windows_core::PCWSTR, flags: u32, id: *mut DEBUG_MODULE_AND_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveSyntheticSymbol(&self, id: *const DEBUG_MODULE_AND_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntriesByOffset(&self, offset: u64, flags: u32, ids: *mut DEBUG_MODULE_AND_ID, displacements: *mut u64, idscount: u32, entries: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntriesByName(&self, symbol: &windows_core::PCSTR, flags: u32, ids: *mut DEBUG_MODULE_AND_ID, idscount: u32, entries: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntriesByNameWide(&self, symbol: &windows_core::PCWSTR, flags: u32, ids: *mut DEBUG_MODULE_AND_ID, idscount: u32, entries: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryByToken(&self, modulebase: u64, token: u32) -> windows_core::Result<DEBUG_MODULE_AND_ID> {
        self.not_implemented()
    }
    fn GetSymbolEntryInformation(&self, id: *const DEBUG_MODULE_AND_ID, info: *mut DEBUG_SYMBOL_ENTRY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryString(&self, id: *const DEBUG_MODULE_AND_ID, which: u32, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryStringWide(&self, id: *const DEBUG_MODULE_AND_ID, which: u32, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryOffsetRegions(&self, id: *const DEBUG_MODULE_AND_ID, flags: u32, regions: *mut DEBUG_OFFSET_REGION, regionscount: u32, regionsavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSymbolEntryBySymbolEntry(&self, fromid: *const DEBUG_MODULE_AND_ID, flags: u32) -> windows_core::Result<DEBUG_MODULE_AND_ID> {
        self.not_implemented()
    }
    fn GetSourceEntriesByOffset(&self, offset: u64, flags: u32, entries: *mut DEBUG_SYMBOL_SOURCE_ENTRY, entriescount: u32, entriesavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntriesByLine(&self, line: u32, file: &windows_core::PCSTR, flags: u32, entries: *mut DEBUG_SYMBOL_SOURCE_ENTRY, entriescount: u32, entriesavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntriesByLineWide(&self, line: u32, file: &windows_core::PCWSTR, flags: u32, entries: *mut DEBUG_SYMBOL_SOURCE_ENTRY, entriescount: u32, entriesavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntryString(&self, entry: *const DEBUG_SYMBOL_SOURCE_ENTRY, which: u32, buffer: windows_core::PSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntryStringWide(&self, entry: *const DEBUG_SYMBOL_SOURCE_ENTRY, which: u32, buffer: windows_core::PWSTR, buffersize: u32, stringsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntryOffsetRegions(&self, entry: *const DEBUG_SYMBOL_SOURCE_ENTRY, flags: u32, regions: *mut DEBUG_OFFSET_REGION, regionscount: u32, regionsavail: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceEntryBySourceEntry(&self, fromentry: *const DEBUG_SYMBOL_SOURCE_ENTRY, flags: u32, toentry: *mut DEBUG_SYMBOL_SOURCE_ENTRY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeEx(&self, instructionoffset: *mut u64, scopeframe: *mut DEBUG_STACK_FRAME_EX, scopecontext: *mut core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScopeEx(&self, instructionoffset: u64, scopeframe: *const DEBUG_STACK_FRAME_EX, scopecontext: *const core::ffi::c_void, scopecontextsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameByInlineContext(&self, offset: u64, inlinecontext: u32, namebuffer: windows_core::PSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameByInlineContextWide(&self, offset: u64, inlinecontext: u32, namebuffer: windows_core::PWSTR, namebuffersize: u32, namesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineByInlineContext(&self, offset: u64, inlinecontext: u32, line: *mut u32, filebuffer: windows_core::PSTR, filebuffersize: u32, filesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineByInlineContextWide(&self, offset: u64, inlinecontext: u32, line: *mut u32, filebuffer: windows_core::PWSTR, filebuffersize: u32, filesize: *mut u32, displacement: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputSymbolByInlineContext(&self, outputcontrol: u32, flags: u32, offset: u64, inlinecontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentScopeFrameIndexEx(&self, flags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetScopeFrameByIndexEx(&self, flags: u32, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugSystemObjects_Impl for DebugExtensionsContractMock_Impl {
    fn GetEventThread(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEventProcess(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentThreadId(&self, id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProcessId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentProcessId(&self, id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberThreads(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTotalNumberThreads(&self, total: *mut u32, largestprocess: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadIdsByIndex(&self, start: u32, count: u32, ids: *mut u32, sysids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadIdByProcessor(&self, processor: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetThreadIdByDataOffset(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadTeb(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetThreadIdByTeb(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadSystemId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetThreadIdBySystemId(&self, sysid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetThreadIdByHandle(&self, handle: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberProcesses(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProcessIdsByIndex(&self, start: u32, count: u32, ids: *mut u32, sysids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProcessDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProcessIdByDataOffset(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessPeb(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProcessIdByPeb(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessSystemId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProcessIdBySystemId(&self, sysid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProcessIdByHandle(&self, handle: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessExecutableName(&self, buffer: windows_core::PSTR, buffersize: u32, exesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugSystemObjects2_Impl for DebugExtensionsContractMock_Impl {
    fn GetEventThread(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEventProcess(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentThreadId(&self, id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProcessId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentProcessId(&self, id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberThreads(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTotalNumberThreads(&self, total: *mut u32, largestprocess: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadIdsByIndex(&self, start: u32, count: u32, ids: *mut u32, sysids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadIdByProcessor(&self, processor: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetThreadIdByDataOffset(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadTeb(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetThreadIdByTeb(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadSystemId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetThreadIdBySystemId(&self, sysid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetThreadIdByHandle(&self, handle: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberProcesses(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProcessIdsByIndex(&self, start: u32, count: u32, ids: *mut u32, sysids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProcessDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProcessIdByDataOffset(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessPeb(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProcessIdByPeb(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessSystemId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProcessIdBySystemId(&self, sysid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProcessIdByHandle(&self, handle: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessExecutableName(&self, buffer: windows_core::PSTR, buffersize: u32, exesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProcessUpTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetImplicitThreadDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetImplicitThreadDataOffset(&self, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImplicitProcessDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetImplicitProcessDataOffset(&self, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugSystemObjects3_Impl for DebugExtensionsContractMock_Impl {
    fn GetEventThread(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEventProcess(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentThreadId(&self, id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProcessId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentProcessId(&self, id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberThreads(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTotalNumberThreads(&self, total: *mut u32, largestprocess: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadIdsByIndex(&self, start: u32, count: u32, ids: *mut u32, sysids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadIdByProcessor(&self, processor: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetThreadIdByDataOffset(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadTeb(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetThreadIdByTeb(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadSystemId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetThreadIdBySystemId(&self, sysid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetThreadIdByHandle(&self, handle: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberProcesses(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProcessIdsByIndex(&self, start: u32, count: u32, ids: *mut u32, sysids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProcessDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProcessIdByDataOffset(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessPeb(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProcessIdByPeb(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessSystemId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProcessIdBySystemId(&self, sysid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProcessIdByHandle(&self, handle: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessExecutableName(&self, buffer: windows_core::PSTR, buffersize: u32, exesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProcessUpTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetImplicitThreadDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetImplicitThreadDataOffset(&self, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImplicitProcessDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetImplicitProcessDataOffset(&self, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventSystem(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentSystemId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentSystemId(&self, id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberSystems(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSystemIdsByIndex(&self, start: u32, count: u32, ids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTotalNumberThreadsAndProcesses(&self, totalthreads: *mut u32, totalprocesses: *mut u32, largestprocessthreads: *mut u32, largestsystemthreads: *mut u32, largestsystemprocesses: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentSystemServer(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetSystemByServer(&self, server: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentSystemServerName(&self, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDebugSystemObjects4_Impl for DebugExtensionsContractMock_Impl {
    fn GetEventThread(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetEventProcess(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentThreadId(&self, id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProcessId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentProcessId(&self, id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberThreads(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTotalNumberThreads(&self, total: *mut u32, largestprocess: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadIdsByIndex(&self, start: u32, count: u32, ids: *mut u32, sysids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadIdByProcessor(&self, processor: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetThreadIdByDataOffset(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadTeb(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetThreadIdByTeb(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadSystemId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetThreadIdBySystemId(&self, sysid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentThreadHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetThreadIdByHandle(&self, handle: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNumberProcesses(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProcessIdsByIndex(&self, start: u32, count: u32, ids: *mut u32, sysids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProcessDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProcessIdByDataOffset(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessPeb(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProcessIdByPeb(&self, offset: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessSystemId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProcessIdBySystemId(&self, sysid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessHandle(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetProcessIdByHandle(&self, handle: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentProcessExecutableName(&self, buffer: windows_core::PSTR, buffersize: u32, exesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProcessUpTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetImplicitThreadDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetImplicitThreadDataOffset(&self, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImplicitProcessDataOffset(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetImplicitProcessDataOffset(&self, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventSystem(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentSystemId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCurrentSystemId(&self, id: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberSystems(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSystemIdsByIndex(&self, start: u32, count: u32, ids: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTotalNumberThreadsAndProcesses(&self, totalthreads: *mut u32, totalprocesses: *mut u32, largestprocessthreads: *mut u32, largestsystemthreads: *mut u32, largestsystemprocesses: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentSystemServer(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetSystemByServer(&self, server: u64) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetCurrentSystemServerName(&self, buffer: windows_core::PSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentProcessExecutableNameWide(&self, buffer: windows_core::PWSTR, buffersize: u32, exesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentSystemServerNameWide(&self, buffer: windows_core::PWSTR, buffersize: u32, namesize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDynamicConceptProviderConcept_Impl for DebugExtensionsContractMock_Impl {
    fn GetConcept(&self, contextobject: windows_core::Ref<'_, IModelObject>, conceptid: *const windows_core::GUID, conceptinterface: windows_core::OutRef<'_, windows_core::IUnknown>, conceptmetadata: windows_core::OutRef<'_, IKeyStore>, hasconcept: *mut bool) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetConcept(&self, contextobject: windows_core::Ref<'_, IModelObject>, conceptid: *const windows_core::GUID, conceptinterface: windows_core::Ref<'_, windows_core::IUnknown>, conceptmetadata: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyParent(&self, parentmodel: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyParentChange(&self, parentmodel: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyDestruct(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDynamicKeyProviderConcept_Impl for DebugExtensionsContractMock_Impl {
    fn GetKey(&self, contextobject: windows_core::Ref<'_, IModelObject>, key: &windows_core::PCWSTR, keyvalue: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>, haskey: *mut bool) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKey(&self, contextobject: windows_core::Ref<'_, IModelObject>, key: &windows_core::PCWSTR, keyvalue: windows_core::Ref<'_, IModelObject>, metadata: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateKeys(&self, contextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<IKeyEnumerator> {
        self.not_implemented()
    }
}

impl IEquatableConcept_Impl for DebugExtensionsContractMock_Impl {
    fn AreObjectsEqual(&self, contextobject: windows_core::Ref<'_, IModelObject>, otherobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<bool> {
        self.not_implemented()
    }
}

impl IHostDataModelAccess_Impl for DebugExtensionsContractMock_Impl {
    fn GetDataModel(&self, manager: windows_core::OutRef<'_, IDataModelManager>, host: windows_core::OutRef<'_, IDebugHost>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IIndexableConcept_Impl for DebugExtensionsContractMock_Impl {
    fn GetDimensionality(&self, contextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetAt(&self, contextobject: windows_core::Ref<'_, IModelObject>, indexercount: u64, indexers: *const Option<IModelObject>, object: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(&self, contextobject: windows_core::Ref<'_, IModelObject>, indexercount: u64, indexers: *const Option<IModelObject>, value: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IIterableConcept_Impl for DebugExtensionsContractMock_Impl {
    fn GetDefaultIndexDimensionality(&self, contextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetIterator(&self, contextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<IModelIterator> {
        self.not_implemented()
    }
}

impl IKeyEnumerator_Impl for DebugExtensionsContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNext(&self, key: *mut windows_core::BSTR, value: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IKeyStore_Impl for DebugExtensionsContractMock_Impl {
    fn GetKey(&self, key: &windows_core::PCWSTR, object: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKey(&self, key: &windows_core::PCWSTR, object: windows_core::Ref<'_, IModelObject>, metadata: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeyValue(&self, key: &windows_core::PCWSTR, object: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKeyValue(&self, key: &windows_core::PCWSTR, object: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearKeys(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IModelIterator_Impl for DebugExtensionsContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNext(&self, object: windows_core::OutRef<'_, IModelObject>, dimensions: u64, indexers: *mut Option<IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IModelKeyReference_Impl for DebugExtensionsContractMock_Impl {
    fn GetKeyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetOriginalObject(&self) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn GetContextObject(&self) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn GetKey(&self, object: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeyValue(&self, object: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKey(&self, object: windows_core::Ref<'_, IModelObject>, metadata: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKeyValue(&self, object: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IModelKeyReference2_Impl for DebugExtensionsContractMock_Impl {
    fn OverrideContextObject(&self, newcontextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IModelMethod_Impl for DebugExtensionsContractMock_Impl {
    fn Call(&self, pcontextobject: windows_core::Ref<'_, IModelObject>, argcount: u64, pparguments: *const Option<IModelObject>, ppresult: windows_core::OutRef<'_, IModelObject>, ppmetadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IModelObject_Impl for DebugExtensionsContractMock_Impl {
    fn GetContext(&self) -> windows_core::Result<IDebugHostContext> {
        self.not_implemented()
    }
    fn GetKind(&self) -> windows_core::Result<ModelObjectKind> {
        self.not_implemented()
    }
    fn GetIntrinsicValue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetIntrinsicValueAs(&self, vt: windows::Win32::System::Variant::VARENUM) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetKeyValue(&self, key: &windows_core::PCWSTR, object: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKeyValue(&self, key: &windows_core::PCWSTR, object: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateKeyValues(&self) -> windows_core::Result<IKeyEnumerator> {
        self.not_implemented()
    }
    fn GetRawValue(&self, kind: SymbolKind, name: &windows_core::PCWSTR, searchflags: u32) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn EnumerateRawValues(&self, kind: SymbolKind, searchflags: u32) -> windows_core::Result<IRawEnumerator> {
        self.not_implemented()
    }
    fn Dereference(&self) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn TryCastToRuntimeType(&self) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn GetConcept(&self, conceptid: *const windows_core::GUID, conceptinterface: windows_core::OutRef<'_, windows_core::IUnknown>, conceptmetadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLocation(&self) -> windows_core::Result<Location> {
        self.not_implemented()
    }
    fn GetTypeInfo(&self) -> windows_core::Result<IDebugHostType> {
        self.not_implemented()
    }
    fn GetTargetInfo(&self, location: *mut Location, r#type: windows_core::OutRef<'_, IDebugHostType>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNumberOfParentModels(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetParentModel(&self, i: u64, model: windows_core::OutRef<'_, IModelObject>, contextobject: windows_core::OutRef<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddParentModel(&self, model: windows_core::Ref<'_, IModelObject>, contextobject: windows_core::Ref<'_, IModelObject>, r#override: u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveParentModel(&self, model: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKey(&self, key: &windows_core::PCWSTR, object: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeyReference(&self, key: &windows_core::PCWSTR, objectreference: windows_core::OutRef<'_, IModelObject>, metadata: windows_core::OutRef<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKey(&self, key: &windows_core::PCWSTR, object: windows_core::Ref<'_, IModelObject>, metadata: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearKeys(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateKeys(&self) -> windows_core::Result<IKeyEnumerator> {
        self.not_implemented()
    }
    fn EnumerateKeyReferences(&self) -> windows_core::Result<IKeyEnumerator> {
        self.not_implemented()
    }
    fn SetConcept(&self, conceptid: *const windows_core::GUID, conceptinterface: windows_core::Ref<'_, windows_core::IUnknown>, conceptmetadata: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearConcepts(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRawReference(&self, kind: SymbolKind, name: &windows_core::PCWSTR, searchflags: u32) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn EnumerateRawReferences(&self, kind: SymbolKind, searchflags: u32) -> windows_core::Result<IRawEnumerator> {
        self.not_implemented()
    }
    fn SetContextForDataModel(&self, datamodelobject: windows_core::Ref<'_, IModelObject>, context: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextForDataModel(&self, datamodelobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Compare(&self, other: windows_core::Ref<'_, IModelObject>, ppresult: windows_core::OutRef<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEqualTo(&self, other: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<bool> {
        self.not_implemented()
    }
}

impl IModelPropertyAccessor_Impl for DebugExtensionsContractMock_Impl {
    fn GetValue(&self, key: &windows_core::PCWSTR, contextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
    fn SetValue(&self, key: &windows_core::PCWSTR, contextobject: windows_core::Ref<'_, IModelObject>, value: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPreferredRuntimeTypeConcept_Impl for DebugExtensionsContractMock_Impl {
    fn CastToPreferredRuntimeType(&self, contextobject: windows_core::Ref<'_, IModelObject>) -> windows_core::Result<IModelObject> {
        self.not_implemented()
    }
}

impl IRawEnumerator_Impl for DebugExtensionsContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNext(&self, name: *mut windows_core::BSTR, kind: *mut SymbolKind, value: windows_core::OutRef<'_, IModelObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStringDisplayableConcept_Impl for DebugExtensionsContractMock_Impl {
    fn ToDisplayString(&self, contextobject: windows_core::Ref<'_, IModelObject>, metadata: windows_core::Ref<'_, IKeyStore>) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

#[test]
fn debug_extensions_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(DebugExtensionsContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<ICodeAddressConcept>();
            let _ = (interface.vtable().GetContainingSymbol)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IComparableConcept>();
            let _ = (interface.vtable().CompareObjects)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelConcept>();
            let _ = (interface.vtable().InitializeObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelManager>();
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().CreateNoValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateErrorObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypedObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypedObjectReference)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSyntheticObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateDataModelObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateIntrinsicObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypedIntrinsicObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModelForTypeSignature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModelForType)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterModelForTypeSignature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterModelForTypeSignature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterExtensionForTypeSignature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterExtensionForTypeSignature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateMetadataStore)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRootNamespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterNamedModel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterNamedModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AcquireNamedModel)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelManager2>();
            let _ = (interface.vtable().AcquireSubNamespace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypedIntrinsicObjectEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelNameBinder>();
            let _ = (interface.vtable().BindValue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BindReference)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateValues)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateReferences)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScript>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Populate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unlink)(interface.as_raw());
            let _ = (interface.vtable().IsInvocable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InvokeMain)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptClient>();
            let _ = (interface.vtable().ReportError)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptDebug>();
            let _ = (interface.vtable().GetDebugState)(interface.as_raw());
            let _ = (interface.vtable().GetCurrentPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBreakpoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindBreakpointById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateBreakpoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventFilter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartDebugging)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopDebugging)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptDebug2>();
            let _ = (interface.vtable().SetBreakpointAtFunction)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptDebugBreakpoint>();
            let _ = (interface.vtable().GetId)(interface.as_raw());
            let _ = (interface.vtable().IsEnabled)(interface.as_raw());
            let _ = (interface.vtable().Enable)(interface.as_raw());
            let _ = (interface.vtable().Disable)(interface.as_raw());
            let _ = (interface.vtable().Remove)(interface.as_raw());
            let _ = (interface.vtable().GetPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptDebugBreakpointEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptDebugClient>();
            let _ = (interface.vtable().NotifyDebugEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptDebugStack>();
            let _ = (interface.vtable().GetFrameCount)(interface.as_raw());
            let _ = (interface.vtable().GetStackFrame)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptDebugStackFrame>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsTransitionPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Evaluate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateLocals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateArguments)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptDebugVariableSetEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptHostContext>();
            let _ = (interface.vtable().NotifyScriptChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNamespaceObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptManager>();
            let _ = (interface.vtable().GetDefaultNameBinder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterScriptProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterScriptProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindProviderForScriptType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindProviderForScriptExtension)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateScriptProviders)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptProvider>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateScript)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultTemplateContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateTemplates)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptProviderEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptTemplate>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataModelScriptTemplateEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugAdvanced>();
            let _ = (interface.vtable().GetThreadContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetThreadContext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugAdvanced2>();
            let _ = (interface.vtable().GetThreadContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetThreadContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Request)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSourceFileAndToken)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemObjectInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugAdvanced3>();
            let _ = (interface.vtable().GetThreadContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetThreadContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Request)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSourceFileAndToken)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemObjectInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileInformationWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSourceFileAndTokenWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolInformationWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugAdvanced4>();
            let _ = (interface.vtable().GetThreadContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetThreadContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Request)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSourceFileAndToken)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemObjectInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileInformationWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSourceFileAndTokenWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolInformationWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolInformationWideEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugBreakpoint>();
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAdder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDataParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPassCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPassCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentPassCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMatchThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMatchThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffsetExpression)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOffsetExpression)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParameters)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugBreakpoint2>();
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAdder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDataParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPassCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPassCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentPassCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMatchThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMatchThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffsetExpression)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOffsetExpression)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCommandWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCommandWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffsetExpressionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOffsetExpressionWide)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugBreakpoint3>();
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAdder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDataParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPassCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPassCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentPassCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMatchThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMatchThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffsetExpression)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOffsetExpression)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCommandWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCommandWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffsetExpressionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOffsetExpressionWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGuid)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugClient>();
            let _ = (interface.vtable().AttachKernel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIds)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenDumpFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteDumpFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectSession)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TerminateProcesses)(interface.as_raw());
            let _ = (interface.vtable().DetachProcesses)(interface.as_raw());
            let _ = (interface.vtable().EndSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExitCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DispatchCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExitDispatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FlushCallbacks)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDebugClient2>();
            let _ = (interface.vtable().AttachKernel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIds)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenDumpFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteDumpFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectSession)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TerminateProcesses)(interface.as_raw());
            let _ = (interface.vtable().DetachProcesses)(interface.as_raw());
            let _ = (interface.vtable().EndSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExitCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DispatchCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExitDispatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FlushCallbacks)(interface.as_raw());
            let _ = (interface.vtable().WriteDumpFile2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitForProcessServerEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsKernelDebuggerEnabled)(interface.as_raw());
            let _ = (interface.vtable().TerminateCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().DetachCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().AbandonCurrentProcess)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDebugClient3>();
            let _ = (interface.vtable().AttachKernel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIds)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenDumpFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteDumpFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectSession)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TerminateProcesses)(interface.as_raw());
            let _ = (interface.vtable().DetachProcesses)(interface.as_raw());
            let _ = (interface.vtable().EndSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExitCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DispatchCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExitDispatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FlushCallbacks)(interface.as_raw());
            let _ = (interface.vtable().WriteDumpFile2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitForProcessServerEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsKernelDebuggerEnabled)(interface.as_raw());
            let _ = (interface.vtable().TerminateCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().DetachCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().AbandonCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttachWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugClient4>();
            let _ = (interface.vtable().AttachKernel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIds)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenDumpFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteDumpFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectSession)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TerminateProcesses)(interface.as_raw());
            let _ = (interface.vtable().DetachProcesses)(interface.as_raw());
            let _ = (interface.vtable().EndSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExitCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DispatchCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExitDispatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FlushCallbacks)(interface.as_raw());
            let _ = (interface.vtable().WriteDumpFile2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitForProcessServerEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsKernelDebuggerEnabled)(interface.as_raw());
            let _ = (interface.vtable().TerminateCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().DetachCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().AbandonCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttachWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenDumpFileWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteDumpFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberDumpFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDumpFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDumpFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugClient5>();
            let _ = (interface.vtable().AttachKernel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIds)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenDumpFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteDumpFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectSession)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TerminateProcesses)(interface.as_raw());
            let _ = (interface.vtable().DetachProcesses)(interface.as_raw());
            let _ = (interface.vtable().EndSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExitCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DispatchCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExitDispatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FlushCallbacks)(interface.as_raw());
            let _ = (interface.vtable().WriteDumpFile2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitForProcessServerEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsKernelDebuggerEnabled)(interface.as_raw());
            let _ = (interface.vtable().TerminateCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().DetachCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().AbandonCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttachWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenDumpFileWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteDumpFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberDumpFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDumpFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDumpFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachKernelWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptionsWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptionsWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServerWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServerWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServerWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServersWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefixWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefixWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentityWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentityWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateProcess2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcess2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PushOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PushOutputLinePrefixWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PopOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberEventCallbacks)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetQuitLockString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuitLockString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuitLockStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuitLockStringWide)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugClient6>();
            let _ = (interface.vtable().AttachKernel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIds)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenDumpFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteDumpFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectSession)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TerminateProcesses)(interface.as_raw());
            let _ = (interface.vtable().DetachProcesses)(interface.as_raw());
            let _ = (interface.vtable().EndSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExitCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DispatchCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExitDispatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FlushCallbacks)(interface.as_raw());
            let _ = (interface.vtable().WriteDumpFile2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitForProcessServerEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsKernelDebuggerEnabled)(interface.as_raw());
            let _ = (interface.vtable().TerminateCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().DetachCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().AbandonCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttachWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenDumpFileWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteDumpFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberDumpFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDumpFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDumpFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachKernelWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptionsWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptionsWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServerWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServerWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServerWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServersWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefixWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefixWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentityWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentityWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateProcess2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcess2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PushOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PushOutputLinePrefixWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PopOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberEventCallbacks)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetQuitLockString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuitLockString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuitLockStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuitLockStringWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventContextCallbacks)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugClient7>();
            let _ = (interface.vtable().AttachKernel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIds)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenDumpFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteDumpFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectSession)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TerminateProcesses)(interface.as_raw());
            let _ = (interface.vtable().DetachProcesses)(interface.as_raw());
            let _ = (interface.vtable().EndSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExitCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DispatchCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExitDispatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FlushCallbacks)(interface.as_raw());
            let _ = (interface.vtable().WriteDumpFile2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitForProcessServerEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsKernelDebuggerEnabled)(interface.as_raw());
            let _ = (interface.vtable().TerminateCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().DetachCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().AbandonCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttachWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenDumpFileWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteDumpFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberDumpFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDumpFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDumpFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachKernelWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptionsWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptionsWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServerWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServerWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServerWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServersWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefixWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefixWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentityWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentityWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateProcess2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcess2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PushOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PushOutputLinePrefixWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PopOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberEventCallbacks)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetQuitLockString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuitLockString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuitLockStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuitLockStringWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventContextCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientContext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugClient8>();
            let _ = (interface.vtable().AttachKernel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisconnectProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIds)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenDumpFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteDumpFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectSession)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TerminateProcesses)(interface.as_raw());
            let _ = (interface.vtable().DetachProcesses)(interface.as_raw());
            let _ = (interface.vtable().EndSession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExitCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DispatchCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExitDispatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOtherOutputMask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FlushCallbacks)(interface.as_raw());
            let _ = (interface.vtable().WriteDumpFile2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndProcessServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitForProcessServerEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsKernelDebuggerEnabled)(interface.as_raw());
            let _ = (interface.vtable().TerminateCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().DetachCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().AbandonCurrentProcess)(interface.as_raw());
            let _ = (interface.vtable().GetRunningProcessSystemIdByExecutableNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRunningProcessDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttachWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenDumpFileWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteDumpFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddDumpInformationFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberDumpFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDumpFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDumpFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AttachKernelWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKernelConnectionOptionsWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKernelConnectionOptionsWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartProcessServerWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectProcessServerWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StartServerWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputServersWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputLinePrefixWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputLinePrefixWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentityWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputIdentityWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventCallbacksWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateProcess2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcess2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessAndAttach2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PushOutputLinePrefix)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PushOutputLinePrefixWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PopOutputLinePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberInputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOutputCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberEventCallbacks)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetQuitLockString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuitLockString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuitLockStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQuitLockStringWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventContextCallbacks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenDumpFileWide2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugControl>();
            let _ = (interface.vtable().GetInterrupt)(interface.as_raw());
            let _ = (interface.vtable().SetInterrupt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseLogFile)(interface.as_raw());
            let _ = (interface.vtable().GetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Input)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReturnInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Output)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPrompt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPromptText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputCurrentState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVersionInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Assemble)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Disassemble)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisassembleEffectiveOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputDisassembly)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputDisassemblyLines)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearInstruction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReturnOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDebuggeeType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActualProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutingProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberProcessors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemVersion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPointer64Bit)(interface.as_raw());
            let _ = (interface.vtable().ReadBugCheckData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberSupportedProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessorTypeNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextMacro)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextMacro)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Evaluate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteCommandFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberBreakpoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBreakpointByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBreakpoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBreakpoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtensionByPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CallExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionFunction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis32)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis64)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberEventFilters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WaitForEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastEventInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugControl2>();
            let _ = (interface.vtable().GetInterrupt)(interface.as_raw());
            let _ = (interface.vtable().SetInterrupt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseLogFile)(interface.as_raw());
            let _ = (interface.vtable().GetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Input)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReturnInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Output)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPrompt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPromptText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputCurrentState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVersionInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Assemble)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Disassemble)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisassembleEffectiveOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputDisassembly)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputDisassemblyLines)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearInstruction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReturnOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDebuggeeType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActualProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutingProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberProcessors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemVersion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPointer64Bit)(interface.as_raw());
            let _ = (interface.vtable().ReadBugCheckData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberSupportedProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessorTypeNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextMacro)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextMacro)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Evaluate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteCommandFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberBreakpoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBreakpointByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBreakpoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBreakpoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtensionByPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CallExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionFunction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis32)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis64)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberEventFilters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WaitForEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastEventInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentTimeDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemUpTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDumpFormatFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberTextReplacements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextReplacement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextReplacement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTextReplacements)(interface.as_raw());
            let _ = (interface.vtable().OutputTextReplacements)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugControl3>();
            let _ = (interface.vtable().GetInterrupt)(interface.as_raw());
            let _ = (interface.vtable().SetInterrupt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseLogFile)(interface.as_raw());
            let _ = (interface.vtable().GetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Input)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReturnInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Output)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPrompt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPromptText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputCurrentState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVersionInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Assemble)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Disassemble)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisassembleEffectiveOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputDisassembly)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputDisassemblyLines)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearInstruction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReturnOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDebuggeeType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActualProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutingProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberProcessors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemVersion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPointer64Bit)(interface.as_raw());
            let _ = (interface.vtable().ReadBugCheckData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberSupportedProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessorTypeNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextMacro)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextMacro)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Evaluate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteCommandFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberBreakpoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBreakpointByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBreakpoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBreakpoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtensionByPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CallExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionFunction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis32)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis64)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberEventFilters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WaitForEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastEventInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentTimeDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemUpTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDumpFormatFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberTextReplacements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextReplacement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextReplacement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTextReplacements)(interface.as_raw());
            let _ = (interface.vtable().OutputTextReplacements)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntaxByName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberExpressionSyntaxes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntaxNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventIndexDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentEventIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNextEventIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugControl4>();
            let _ = (interface.vtable().GetInterrupt)(interface.as_raw());
            let _ = (interface.vtable().SetInterrupt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseLogFile)(interface.as_raw());
            let _ = (interface.vtable().GetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Input)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReturnInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Output)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPrompt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPromptText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputCurrentState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVersionInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Assemble)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Disassemble)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisassembleEffectiveOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputDisassembly)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputDisassemblyLines)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearInstruction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReturnOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDebuggeeType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActualProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutingProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberProcessors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemVersion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPointer64Bit)(interface.as_raw());
            let _ = (interface.vtable().ReadBugCheckData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberSupportedProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessorTypeNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextMacro)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextMacro)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Evaluate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteCommandFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberBreakpoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBreakpointByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBreakpoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBreakpoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtensionByPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CallExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionFunction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis32)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis64)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberEventFilters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WaitForEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastEventInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentTimeDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemUpTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDumpFormatFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberTextReplacements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextReplacement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextReplacement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTextReplacements)(interface.as_raw());
            let _ = (interface.vtable().OutputTextReplacements)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntaxByName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberExpressionSyntaxes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntaxNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventIndexDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentEventIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNextEventIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLogFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFileWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InputWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReturnInputWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVaListWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputVaListWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptVaListWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPromptTextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AssembleWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisassembleWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessorTypeNamesWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextMacroWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextMacroWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EvaluateWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteCommandFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointByIndex2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointById2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBreakpoint2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBreakpoint2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddExtensionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionByPathWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CallExtensionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionFunctionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterTextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterCommandWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilterCommandWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterArgumentWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterArgumentWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterSecondCommandWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterSecondCommandWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastEventInformationWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextReplacementWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextReplacementWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntaxByNameWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntaxNamesWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventIndexDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLogFile2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLogFile2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile2Wide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemVersionValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemVersionString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemVersionStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContextStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputContextStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStoredEventInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetManagedStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetManagedStatusWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetManagedStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugControl5>();
            let _ = (interface.vtable().GetInterrupt)(interface.as_raw());
            let _ = (interface.vtable().SetInterrupt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseLogFile)(interface.as_raw());
            let _ = (interface.vtable().GetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Input)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReturnInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Output)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPrompt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPromptText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputCurrentState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVersionInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Assemble)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Disassemble)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisassembleEffectiveOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputDisassembly)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputDisassemblyLines)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearInstruction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReturnOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDebuggeeType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActualProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutingProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberProcessors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemVersion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPointer64Bit)(interface.as_raw());
            let _ = (interface.vtable().ReadBugCheckData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberSupportedProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessorTypeNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextMacro)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextMacro)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Evaluate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteCommandFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberBreakpoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBreakpointByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBreakpoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBreakpoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtensionByPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CallExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionFunction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis32)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis64)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberEventFilters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WaitForEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastEventInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentTimeDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemUpTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDumpFormatFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberTextReplacements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextReplacement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextReplacement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTextReplacements)(interface.as_raw());
            let _ = (interface.vtable().OutputTextReplacements)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntaxByName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberExpressionSyntaxes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntaxNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventIndexDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentEventIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNextEventIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLogFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFileWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InputWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReturnInputWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVaListWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputVaListWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptVaListWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPromptTextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AssembleWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisassembleWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessorTypeNamesWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextMacroWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextMacroWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EvaluateWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteCommandFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointByIndex2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointById2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBreakpoint2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBreakpoint2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddExtensionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionByPathWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CallExtensionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionFunctionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterTextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterCommandWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilterCommandWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterArgumentWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterArgumentWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterSecondCommandWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterSecondCommandWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastEventInformationWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextReplacementWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextReplacementWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntaxByNameWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntaxNamesWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventIndexDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLogFile2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLogFile2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile2Wide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemVersionValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemVersionString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemVersionStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContextStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputContextStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStoredEventInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetManagedStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetManagedStatusWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetManagedStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStackTraceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputStackTraceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContextStackTraceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputContextStackTraceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointByGuid)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugControl6>();
            let _ = (interface.vtable().GetInterrupt)(interface.as_raw());
            let _ = (interface.vtable().SetInterrupt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseLogFile)(interface.as_raw());
            let _ = (interface.vtable().GetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Input)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReturnInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Output)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPrompt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPromptText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputCurrentState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVersionInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Assemble)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Disassemble)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisassembleEffectiveOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputDisassembly)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputDisassemblyLines)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearInstruction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReturnOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDebuggeeType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActualProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutingProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberProcessors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemVersion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPointer64Bit)(interface.as_raw());
            let _ = (interface.vtable().ReadBugCheckData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberSupportedProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessorTypeNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextMacro)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextMacro)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Evaluate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteCommandFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberBreakpoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBreakpointByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBreakpoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBreakpoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtensionByPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CallExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionFunction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis32)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis64)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberEventFilters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WaitForEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastEventInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentTimeDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemUpTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDumpFormatFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberTextReplacements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextReplacement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextReplacement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTextReplacements)(interface.as_raw());
            let _ = (interface.vtable().OutputTextReplacements)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntaxByName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberExpressionSyntaxes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntaxNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventIndexDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentEventIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNextEventIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLogFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFileWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InputWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReturnInputWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVaListWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputVaListWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptVaListWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPromptTextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AssembleWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisassembleWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessorTypeNamesWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextMacroWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextMacroWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EvaluateWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteCommandFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointByIndex2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointById2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBreakpoint2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBreakpoint2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddExtensionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionByPathWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CallExtensionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionFunctionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterTextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterCommandWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilterCommandWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterArgumentWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterArgumentWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterSecondCommandWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterSecondCommandWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastEventInformationWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextReplacementWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextReplacementWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntaxByNameWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntaxNamesWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventIndexDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLogFile2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLogFile2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile2Wide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemVersionValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemVersionString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemVersionStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContextStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputContextStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStoredEventInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetManagedStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetManagedStatusWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetManagedStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStackTraceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputStackTraceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContextStackTraceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputContextStackTraceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointByGuid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExecutionStatusEx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSynchronizationStatus)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugControl7>();
            let _ = (interface.vtable().GetInterrupt)(interface.as_raw());
            let _ = (interface.vtable().SetInterrupt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterruptTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLogFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseLogFile)(interface.as_raw());
            let _ = (interface.vtable().GetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Input)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReturnInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Output)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPrompt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptVaList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPromptText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputCurrentState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVersionInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotifyEventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Assemble)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Disassemble)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisassembleEffectiveOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputDisassembly)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputDisassemblyLines)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearInstruction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReturnOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDebuggeeType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActualProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutingProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPossibleExecutingProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberProcessors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemVersion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPointer64Bit)(interface.as_raw());
            let _ = (interface.vtable().ReadBugCheckData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberSupportedProcessorTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedProcessorTypes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessorTypeNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEffectiveProcessorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExecutionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCodeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEngineOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSystemErrorControl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextMacro)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextMacro)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRadix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Evaluate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteCommandFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberBreakpoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBreakpointByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBreakpoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBreakpoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtensionByPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CallExtension)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionFunction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis32)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWindbgExtensionApis64)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberEventFilters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilterCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterArgument)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterSecondCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WaitForEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastEventInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentTimeDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemUpTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDumpFormatFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberTextReplacements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextReplacement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextReplacement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTextReplacements)(interface.as_raw());
            let _ = (interface.vtable().OutputTextReplacements)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAssemblyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntaxByName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberExpressionSyntaxes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntaxNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventIndexDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentEventIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNextEventIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLogFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFileWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InputWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReturnInputWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputVaListWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlledOutputVaListWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputPromptVaListWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPromptTextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AssembleWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisassembleWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProcessorTypeNamesWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextMacroWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextMacroWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EvaluateWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExecuteCommandFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointByIndex2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointById2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBreakpoint2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveBreakpoint2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddExtensionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionByPathWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CallExtensionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtensionFunctionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterTextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventFilterCommandWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventFilterCommandWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecificFilterArgumentWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSpecificFilterArgumentWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExceptionFilterSecondCommandWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExceptionFilterSecondCommandWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastEventInformationWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextReplacementWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTextReplacementWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExpressionSyntaxByNameWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpressionSyntaxNamesWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventIndexDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLogFile2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLogFile2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLogFile2Wide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemVersionValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemVersionString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSystemVersionStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContextStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputContextStackTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStoredEventInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetManagedStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetManagedStatusWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetManagedStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStackTraceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputStackTraceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContextStackTraceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputContextStackTraceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBreakpointByGuid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExecutionStatusEx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSynchronizationStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDebuggeeType2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugDataSpaces>();
            let _ = (interface.vtable().ReadVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SearchVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadVirtualUncached)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteVirtualUncached)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadPointersVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePointersVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadIo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteIo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadMsr)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteMsr)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadBusData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteBusData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CheckLowMemory)(interface.as_raw());
            let _ = (interface.vtable().ReadDebuggerData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadProcessorSystemData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugDataSpaces2>();
            let _ = (interface.vtable().ReadVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SearchVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadVirtualUncached)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteVirtualUncached)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadPointersVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePointersVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadIo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteIo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadMsr)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteMsr)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadBusData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteBusData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CheckLowMemory)(interface.as_raw());
            let _ = (interface.vtable().ReadDebuggerData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadProcessorSystemData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().VirtualToPhysical)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVirtualTranslationPhysicalOffsets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadHandleData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FillVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FillPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryVirtual)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugDataSpaces3>();
            let _ = (interface.vtable().ReadVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SearchVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadVirtualUncached)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteVirtualUncached)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadPointersVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePointersVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadIo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteIo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadMsr)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteMsr)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadBusData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteBusData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CheckLowMemory)(interface.as_raw());
            let _ = (interface.vtable().ReadDebuggerData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadProcessorSystemData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().VirtualToPhysical)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVirtualTranslationPhysicalOffsets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadHandleData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FillVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FillPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryVirtual)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadImageNtHeaders)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadTagged)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StartEnumTagged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextTagged)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndEnumTagged)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugDataSpaces4>();
            let _ = (interface.vtable().ReadVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SearchVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadVirtualUncached)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteVirtualUncached)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadPointersVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePointersVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteControl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadIo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteIo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadMsr)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteMsr)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadBusData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteBusData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CheckLowMemory)(interface.as_raw());
            let _ = (interface.vtable().ReadDebuggerData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadProcessorSystemData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().VirtualToPhysical)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVirtualTranslationPhysicalOffsets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadHandleData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FillVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FillPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryVirtual)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadImageNtHeaders)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadTagged)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StartEnumTagged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextTagged)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndEnumTagged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffsetInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextDifferentlyValidOffsetVirtual)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValidRegionVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SearchVirtual2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadMultiByteStringVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadMultiByteStringVirtualWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadUnicodeStringVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadUnicodeStringVirtualWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadPhysical2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePhysical2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugEventCallbacks>();
            let _ = (interface.vtable().GetInterestMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Breakpoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Exception)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateThread)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExitThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateProcessA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExitProcess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadModule)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnloadModule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SystemError)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SessionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeDebuggeeState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeEngineState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeSymbolState)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugEventCallbacksWide>();
            let _ = (interface.vtable().GetInterestMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Breakpoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Exception)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateThread)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExitThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateProcessA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExitProcess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadModule)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnloadModule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SystemError)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SessionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeDebuggeeState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeEngineState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeSymbolState)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugEventContextCallbacks>();
            let _ = (interface.vtable().GetInterestMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Breakpoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Exception)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateThread)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExitThread)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProcessA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExitProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadModule)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnloadModule)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SystemError)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SessionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeDebuggeeState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeEngineState)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeSymbolState)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugFailureAnalysis>();
            let _ = (interface.vtable().GetFailureClass)(interface.as_raw());
            let _ = (interface.vtable().GetFailureType)(interface.as_raw());
            let _ = (interface.vtable().GetFailureCode)(interface.as_raw());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUlong)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUlong64)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NextEntry)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugFailureAnalysis2>();
            let _ = (interface.vtable().GetFailureClass)(interface.as_raw());
            let _ = (interface.vtable().GetFailureType)(interface.as_raw());
            let _ = (interface.vtable().GetFailureCode)(interface.as_raw());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUlong)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUlong64)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NextEntry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExtensionCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUlong)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUlong64)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddExtensionCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddUlong)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddUlong64)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDebugFATagControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAnalysisXml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddStructuredAnalysisData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugFailureAnalysis3>();
            let _ = (interface.vtable().GetFailureClass)(interface.as_raw());
            let _ = (interface.vtable().GetFailureType)(interface.as_raw());
            let _ = (interface.vtable().GetFailureCode)(interface.as_raw());
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUlong)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUlong64)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NextEntry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExtensionCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUlong)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUlong64)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddExtensionCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddUlong)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddUlong64)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDebugFATagControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAnalysisXml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddStructuredAnalysisData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AttributeGet)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AttributeGetName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AttributeSet)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BlameApplication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BlameProcess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BlameThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BlameStitch)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BlameTEB)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BlameETHREAD)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProblemClassIsSet)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProblemClassDelete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProblemClassSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProblemClassSetBSTR)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAdditionalXML)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAdditionalXML)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteAdditionalXML)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHost>();
            let _ = (interface.vtable().GetHostDefinedInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultMetadata)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostBaseClass>();
            let _ = (interface.vtable().GetOffset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbol>();
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateChildren)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContainingModule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompareAgainst)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostConstant>();
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostContext>();
            let _ = (interface.vtable().IsEqualTo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostData>();
            let _ = (interface.vtable().GetLocationKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostErrorSink>();
            let _ = (interface.vtable().ReportError)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostEvaluator>();
            let _ = (interface.vtable().EvaluateExpression)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EvaluateExtendedExpression)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostEvaluator2>();
            let _ = (interface.vtable().AssignTo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostExtensibility>();
            let _ = (interface.vtable().CreateFunctionAlias)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DestroyFunctionAlias)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostField>();
            let _ = (interface.vtable().GetLocationKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostMemory>();
            let _ = (interface.vtable().ReadBytes)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteBytes)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadPointers)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WritePointers)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisplayStringForLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostMemory2>();
            let _ = (interface.vtable().LinearizeLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostModule>();
            let _ = (interface.vtable().GetImageName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBaseLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindTypeByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSymbolByRVA)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindSymbolByName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostModule2>();
            let _ = (interface.vtable().FindContainingSymbolByRVA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostModuleSignature>();
            let _ = (interface.vtable().IsMatch)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostPublic>();
            let _ = (interface.vtable().GetLocationKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostScriptHost>();
            let _ = (interface.vtable().CreateContext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostStatus>();
            let _ = (interface.vtable().PollUserInterrupt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbol2>();
            let _ = (interface.vtable().GetLanguage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbolEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostSymbols>();
            let _ = (interface.vtable().CreateModuleSignature)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypeSignature)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTypeSignatureForModuleRange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateModules)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindModuleByName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindModuleByLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMostDerivedObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostType>();
            let _ = (interface.vtable().GetTypeKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBaseType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHashCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIntrinsicType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBitField)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPointerKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMemberType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreatePointerTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetArrayDimensionality)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetArrayDimensions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateArrayOf)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionCallingConvention)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionReturnType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionParameterTypeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionParameterTypeAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsGeneric)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGenericArgumentCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGenericArgumentAt)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostType2>();
            let _ = (interface.vtable().IsTypedef)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypedefBaseType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypedefFinalBaseType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionVarArgsKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionInstancePointerType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugHostTypeSignature>();
            let _ = (interface.vtable().GetHashCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsMatch)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CompareAgainst)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugInputCallbacks>();
            let _ = (interface.vtable().StartInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndInput)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDebugOutputCallbacks>();
            let _ = (interface.vtable().Output)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugOutputCallbacks2>();
            let _ = (interface.vtable().Output)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInterestMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Output2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugOutputCallbacksWide>();
            let _ = (interface.vtable().Output)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugOutputStream>();
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugPlmClient>();
            let _ = (interface.vtable().LaunchPlmPackageForDebugWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugPlmClient2>();
            let _ = (interface.vtable().LaunchPlmPackageForDebugWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LaunchPlmBgTaskForDebugWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugPlmClient3>();
            let _ = (interface.vtable().LaunchPlmPackageForDebugWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LaunchPlmBgTaskForDebugWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryPlmPackageWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryPlmPackageList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnablePlmPackageDebugWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DisablePlmPackageDebugWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SuspendPlmPackageWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ResumePlmPackageWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TerminatePlmPackageWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LaunchAndDebugPlmAppWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ActivateAndDebugPlmBgTaskWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugRegisters>();
            let _ = (interface.vtable().GetNumberRegisters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIndexByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputRegisters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInstructionOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStackOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFrameOffset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugRegisters2>();
            let _ = (interface.vtable().GetNumberRegisters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIndexByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputRegisters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInstructionOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStackOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFrameOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIndexByNameWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberPseudoRegisters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPseudoDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPseudoDescriptionWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPseudoIndexByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPseudoIndexByNameWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPseudoValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPseudoValues)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValues2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValues2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputRegisters2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInstructionOffset2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStackOffset2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFrameOffset2)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugSymbolGroup>();
            let _ = (interface.vtable().GetNumberSymbols)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSymbol)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSymbolByName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveSymbolByIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExpandSymbol)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputSymbols)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteSymbol)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputAsType)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugSymbolGroup2>();
            let _ = (interface.vtable().GetNumberSymbols)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSymbol)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSymbolByName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveSymbolByIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExpandSymbol)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputSymbols)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteSymbol)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputAsType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSymbolWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSymbolByNameWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteSymbolWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputAsTypeWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolTypeName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolTypeNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolOffset)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolRegister)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolValueText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolValueTextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryInformation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugSymbols>();
            let _ = (interface.vtable().GetSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNameByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearNameByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLineByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByLine)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberModules)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolModule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeSize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScope)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScope)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetScope)(interface.as_raw());
            let _ = (interface.vtable().GetScopeSymbolGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSymbolGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartSymbolMatch)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextSymbolMatch)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndSymbolMatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolPath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSymbolPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSymbolPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImagePath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetImagePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendImagePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourcePath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourcePathElement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSourcePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSourcePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindSourceFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileLineOffsets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugSymbols2>();
            let _ = (interface.vtable().GetSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNameByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearNameByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLineByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByLine)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberModules)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolModule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeSize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScope)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScope)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetScope)(interface.as_raw());
            let _ = (interface.vtable().GetScopeSymbolGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSymbolGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartSymbolMatch)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextSymbolMatch)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndSymbolMatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolPath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSymbolPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSymbolPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImagePath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetImagePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendImagePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourcePath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourcePathElement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSourcePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSourcePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindSourceFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileLineOffsets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleVersionInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleNameString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConstantName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTypeOptions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugSymbols3>();
            let _ = (interface.vtable().GetSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNameByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearNameByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLineByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByLine)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberModules)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolModule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeSize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScope)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScope)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetScope)(interface.as_raw());
            let _ = (interface.vtable().GetScopeSymbolGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSymbolGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartSymbolMatch)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextSymbolMatch)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndSymbolMatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolPath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSymbolPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSymbolPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImagePath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetImagePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendImagePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourcePath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourcePathElement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSourcePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSourcePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindSourceFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileLineOffsets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleVersionInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleNameString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConstantName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNameByOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByNameWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearNameByOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLineByOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByLineWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolModuleWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeIdWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolTypeIdWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScopeSymbolGroup2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSymbolGroup2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartSymbolMatchWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextSymbolMatchWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReloadWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolPathWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSymbolPathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSymbolPathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImagePathWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetImagePathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendImagePathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourcePathWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourcePathElementWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSourcePathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSourcePathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindSourceFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileLineOffsetsWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleVersionInformationWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleNameStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConstantNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsManagedModule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleName2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleName2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByOffset2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSyntheticModule)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSyntheticModuleWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSyntheticModule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentScopeFrameIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScopeFrameByIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScopeFromJitDebugInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScopeFromStoredEvent)(interface.as_raw());
            let _ = (interface.vtable().OutputSymbolByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionEntryByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldTypeAndOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldTypeAndOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSyntheticSymbol)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSyntheticSymbolWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSyntheticSymbol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolEntriesByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntriesByName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntriesByNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryByToken)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryOffsetRegions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryBySymbolEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntriesByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntriesByLine)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntriesByLineWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntryString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntryStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntryOffsetRegions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntryBySourceEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugSymbols4>();
            let _ = (interface.vtable().GetSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNameByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearNameByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLineByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByLine)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberModules)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolModule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeSize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScope)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScope)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetScope)(interface.as_raw());
            let _ = (interface.vtable().GetScopeSymbolGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSymbolGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartSymbolMatch)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextSymbolMatch)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndSymbolMatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolPath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSymbolPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSymbolPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImagePath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetImagePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendImagePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourcePath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourcePathElement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSourcePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSourcePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindSourceFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileLineOffsets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleVersionInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleNameString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConstantName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNameByOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByNameWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearNameByOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLineByOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByLineWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolModuleWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeIdWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolTypeIdWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScopeSymbolGroup2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSymbolGroup2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartSymbolMatchWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextSymbolMatchWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReloadWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolPathWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSymbolPathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSymbolPathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImagePathWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetImagePathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendImagePathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourcePathWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourcePathElementWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSourcePathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSourcePathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindSourceFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileLineOffsetsWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleVersionInformationWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleNameStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConstantNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsManagedModule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleName2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleName2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByOffset2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSyntheticModule)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSyntheticModuleWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSyntheticModule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentScopeFrameIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScopeFrameByIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScopeFromJitDebugInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScopeFromStoredEvent)(interface.as_raw());
            let _ = (interface.vtable().OutputSymbolByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionEntryByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldTypeAndOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldTypeAndOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSyntheticSymbol)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSyntheticSymbolWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSyntheticSymbol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolEntriesByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntriesByName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntriesByNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryByToken)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryOffsetRegions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryBySymbolEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntriesByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntriesByLine)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntriesByLineWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntryString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntryStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntryOffsetRegions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntryBySourceEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScopeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScopeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNameByInlineContext)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNameByInlineContextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLineByInlineContext)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLineByInlineContextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputSymbolByInlineContext)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugSymbols5>();
            let _ = (interface.vtable().GetSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSymbolOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNameByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearNameByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLineByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByLine)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberModules)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleParameters)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolModule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeSize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetTypeId)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputTypedDataVirtual)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputTypedDataPhysical)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScope)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScope)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResetScope)(interface.as_raw());
            let _ = (interface.vtable().GetScopeSymbolGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSymbolGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartSymbolMatch)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextSymbolMatch)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndSymbolMatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolPath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSymbolPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSymbolPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImagePath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetImagePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendImagePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourcePath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourcePathElement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSourcePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSourcePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindSourceFile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileLineOffsets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleVersionInformation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleNameString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConstantName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTypeOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNameByOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByNameWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNearNameByOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLineByOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOffsetByLineWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolModuleWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeIdWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolTypeIdWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScopeSymbolGroup2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSymbolGroup2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartSymbolMatchWide)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextSymbolMatchWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReloadWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolPathWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSymbolPathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSymbolPathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImagePathWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetImagePathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendImagePathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourcePathWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourcePathElementWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSourcePathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendSourcePathWide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindSourceFileWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceFileLineOffsetsWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleVersionInformationWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleNameStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConstantNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsManagedModule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleName2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByModuleName2Wide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetModuleByOffset2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSyntheticModule)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSyntheticModuleWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSyntheticModule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentScopeFrameIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScopeFrameByIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScopeFromJitDebugInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScopeFromStoredEvent)(interface.as_raw());
            let _ = (interface.vtable().OutputSymbolByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFunctionEntryByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldTypeAndOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldTypeAndOffsetWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSyntheticSymbol)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddSyntheticSymbolWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSyntheticSymbol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSymbolEntriesByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntriesByName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntriesByNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryByToken)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryInformation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryOffsetRegions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSymbolEntryBySymbolEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntriesByOffset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntriesByLine)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntriesByLineWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntryString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntryStringWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntryOffsetRegions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceEntryBySourceEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScopeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScopeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNameByInlineContext)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNameByInlineContextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLineByInlineContext)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLineByInlineContextWide)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OutputSymbolByInlineContext)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentScopeFrameIndexEx)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScopeFrameByIndexEx)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugSystemObjects>();
            let _ = (interface.vtable().GetEventThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventProcess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTotalNumberThreads)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadIdsByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadIdByProcessor)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdByDataOffset)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadTeb)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdByTeb)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadSystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdBySystemId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdByHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberProcesses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdsByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdByDataOffset)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessPeb)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdByPeb)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessSystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdBySystemId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdByHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugSystemObjects2>();
            let _ = (interface.vtable().GetEventThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventProcess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTotalNumberThreads)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadIdsByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadIdByProcessor)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdByDataOffset)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadTeb)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdByTeb)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadSystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdBySystemId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdByHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberProcesses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdsByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdByDataOffset)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessPeb)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdByPeb)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessSystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdBySystemId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdByHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessUpTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImplicitThreadDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImplicitThreadDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImplicitProcessDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImplicitProcessDataOffset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugSystemObjects3>();
            let _ = (interface.vtable().GetEventThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventProcess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTotalNumberThreads)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadIdsByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadIdByProcessor)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdByDataOffset)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadTeb)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdByTeb)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadSystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdBySystemId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdByHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberProcesses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdsByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdByDataOffset)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessPeb)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdByPeb)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessSystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdBySystemId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdByHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessUpTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImplicitThreadDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImplicitThreadDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImplicitProcessDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImplicitProcessDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventSystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentSystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberSystems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemIdsByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTotalNumberThreadsAndProcesses)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemByServer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemServerName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugSystemObjects4>();
            let _ = (interface.vtable().GetEventThread)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventProcess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberThreads)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTotalNumberThreads)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadIdsByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadIdByProcessor)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdByDataOffset)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadTeb)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdByTeb)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadSystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdBySystemId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentThreadHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadIdByHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberProcesses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdsByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdByDataOffset)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessPeb)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdByPeb)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessSystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdBySystemId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProcessIdByHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessExecutableName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessUpTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImplicitThreadDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImplicitThreadDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImplicitProcessDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImplicitProcessDataOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventSystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentSystemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberSystems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemIdsByIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTotalNumberThreadsAndProcesses)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSystemByServer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemServerName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentProcessExecutableNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentSystemServerNameWide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDynamicConceptProviderConcept>();
            let _ = (interface.vtable().GetConcept)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetConcept)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyParent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyParentChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyDestruct)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDynamicKeyProviderConcept>();
            let _ = (interface.vtable().GetKey)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKey)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateKeys)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEquatableConcept>();
            let _ = (interface.vtable().AreObjectsEqual)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostDataModelAccess>();
            let _ = (interface.vtable().GetDataModel)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIndexableConcept>();
            let _ = (interface.vtable().GetDimensionality)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIterableConcept>();
            let _ = (interface.vtable().GetDefaultIndexDimensionality)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIterator)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKeyEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IKeyStore>();
            let _ = (interface.vtable().GetKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeyValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKeyValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearKeys)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IModelIterator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IModelKeyReference>();
            let _ = (interface.vtable().GetKeyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginalObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContextObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKey)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeyValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKey)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKeyValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IModelKeyReference2>();
            let _ = (interface.vtable().OverrideContextObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IModelMethod>();
            let _ = (interface.vtable().Call)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IModelObject>();
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKind)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIntrinsicValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIntrinsicValueAs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeyValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKeyValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateKeyValues)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRawValue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateRawValues)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Dereference)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TryCastToRuntimeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConcept)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTargetInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumberOfParentModels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParentModel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddParentModel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveParentModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetKeyReference)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearKeys)(interface.as_raw());
            let _ = (interface.vtable().EnumerateKeys)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateKeyReferences)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetConcept)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearConcepts)(interface.as_raw());
            let _ = (interface.vtable().GetRawReference)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateRawReferences)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetContextForDataModel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContextForDataModel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Compare)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsEqualTo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IModelPropertyAccessor>();
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPreferredRuntimeTypeConcept>();
            let _ = (interface.vtable().CastToPreferredRuntimeType)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRawEnumerator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStringDisplayableConcept>();
            let _ = (interface.vtable().ToDisplayString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        2892,
        "every cataloged Windows.Win32.System.Diagnostics.Debug.Extensions COM method and required base vtable slot was dispatched"
    );
}
