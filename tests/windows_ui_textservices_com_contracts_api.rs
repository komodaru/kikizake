#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::UI::TextServices::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IAccClientDocMgr,
    IAccDictionary,
    IAccServerDocMgr,
    IAccStore,
    IAnchor,
    IClonableWrapper,
    ICoCreateLocally,
    ICoCreatedLocally,
    IDocWrap,
    IEnumITfCompositionView,
    IEnumSpeechCommands,
    IEnumTfCandidates,
    IEnumTfContextViews,
    IEnumTfContexts,
    IEnumTfDisplayAttributeInfo,
    IEnumTfDocumentMgrs,
    IEnumTfFunctionProviders,
    IEnumTfInputProcessorProfiles,
    IEnumTfLangBarItems,
    IEnumTfLanguageProfiles,
    IEnumTfLatticeElements,
    IEnumTfProperties,
    IEnumTfPropertyValue,
    IEnumTfRanges,
    IEnumTfUIElements,
    IInternalDocWrap,
    ISpeechCommandProvider,
    ITextStoreACP,
    ITextStoreACP2,
    ITextStoreACPEx,
    ITextStoreACPServices,
    ITextStoreACPSink,
    ITextStoreACPSinkEx,
    ITextStoreAnchor,
    ITextStoreAnchorEx,
    ITextStoreAnchorSink,
    ITextStoreSinkAnchorEx,
    ITfActiveLanguageProfileNotifySink,
    ITfCandidateList,
    ITfCandidateListUIElement,
    ITfUIElement,
    ITfCandidateListUIElementBehavior,
    ITfCandidateString,
    ITfCategoryMgr,
    ITfCleanupContextDurationSink,
    ITfCleanupContextSink,
    ITfClientId,
    ITfCompartment,
    ITfCompartmentEventSink,
    ITfCompartmentMgr,
    ITfComposition,
    ITfCompositionSink,
    ITfCompositionView,
    ITfConfigureSystemKeystrokeFeed,
    ITfContext,
    ITfContextComposition,
    ITfContextKeyEventSink,
    ITfContextOwner,
    ITfContextOwnerCompositionServices,
    ITfContextOwnerCompositionSink,
    ITfContextOwnerServices,
    ITfContextView,
    ITfCreatePropertyStore,
    ITfDisplayAttributeInfo,
    ITfDisplayAttributeMgr,
    ITfDisplayAttributeNotifySink,
    ITfDisplayAttributeProvider,
    ITfDocumentMgr,
    ITfEditRecord,
    ITfEditSession,
    ITfEditTransactionSink,
    ITfFnAdviseText,
    ITfFunction,
    ITfFnBalloon,
    ITfFnConfigure,
    ITfFnConfigureRegisterEudc,
    ITfFnConfigureRegisterWord,
    ITfFnCustomSpeechCommand,
    ITfFnGetLinguisticAlternates,
    ITfFnGetPreferredTouchKeyboardLayout,
    ITfFnGetSAPIObject,
    ITfFnLMInternal,
    ITfFnLMProcessor,
    ITfFnLangProfileUtil,
    ITfFnPlayBack,
    ITfFnPropertyUIStatus,
    ITfFnReconversion,
    ITfFnSearchCandidateProvider,
    ITfFnShowHelp,
    ITfFunctionProvider,
    ITfInputProcessorProfileActivationSink,
    ITfInputProcessorProfileMgr,
    ITfInputProcessorProfileSubstituteLayout,
    ITfInputProcessorProfiles,
    ITfInputProcessorProfilesEx,
    ITfInputScope,
    ITfInputScope2,
    ITfInsertAtSelection,
    ITfIntegratableCandidateListUIElement,
    ITfKeyEventSink,
    ITfKeyTraceEventSink,
    ITfKeystrokeMgr,
    ITfLMLattice,
    ITfLangBarEventSink,
    ITfLangBarItem,
    ITfLangBarItemBalloon,
    ITfLangBarItemBitmap,
    ITfLangBarItemBitmapButton,
    ITfLangBarItemButton,
    ITfLangBarItemMgr,
    ITfLangBarItemSink,
    ITfLangBarMgr,
    ITfLanguageProfileNotifySink,
    ITfMSAAControl,
    ITfMenu,
    ITfMessagePump,
    ITfMouseSink,
    ITfMouseTracker,
    ITfMouseTrackerACP,
    ITfPersistentPropertyLoaderACP,
    ITfPreservedKeyNotifySink,
    ITfProperty,
    ITfReadOnlyProperty,
    ITfPropertyStore,
    ITfQueryEmbedded,
    ITfRange,
    ITfRangeACP,
    ITfRangeBackup,
    ITfReadingInformationUIElement,
    ITfReverseConversion,
    ITfReverseConversionList,
    ITfReverseConversionMgr,
    ITfSource,
    ITfSourceSingle,
    ITfSpeechUIServer,
    ITfStatusSink,
    ITfSystemDeviceTypeLangBarItem,
    ITfSystemLangBarItem,
    ITfSystemLangBarItemSink,
    ITfSystemLangBarItemText,
    ITfTextEditSink,
    ITfTextInputProcessor,
    ITfTextInputProcessorEx,
    ITfTextLayoutSink,
    ITfThreadFocusSink,
    ITfThreadMgr,
    ITfThreadMgr2,
    ITfThreadMgrEventSink,
    ITfThreadMgrEx,
    ITfToolTipUIElement,
    ITfTransitoryExtensionSink,
    ITfTransitoryExtensionUIElement,
    ITfUIElementMgr,
    ITfUIElementSink,
    IUIManagerEventSink,
    IVersionInfo
)]
#[derive(Default)]
struct TextServicesContractMock {
    invocations: AtomicUsize,
}

impl TextServicesContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IAccClientDocMgr_Impl for TextServicesContractMock_Impl {
    fn GetDocuments(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumUnknown> {
        self.not_implemented()
    }
    fn LookupByHWND(&self, hwnd: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn LookupByPoint(&self, pt: &windows::Win32::Foundation::POINT, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetFocused(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IAccDictionary_Impl for TextServicesContractMock_Impl {
    fn GetLocalizedString(&self, term: *const windows_core::GUID, lcid: u32, presult: *mut windows_core::BSTR, plcid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParentTerm(&self, term: *const windows_core::GUID) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetMnemonicString(&self, term: *const windows_core::GUID) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LookupMnemonicTerm(&self, bstrmnemonic: &windows_core::BSTR) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn ConvertValueToString(&self, term: *const windows_core::GUID, lcid: u32, varvalue: &windows::Win32::System::Variant::VARIANT, pbstrresult: *mut windows_core::BSTR, plcid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAccServerDocMgr_Impl for TextServicesContractMock_Impl {
    fn NewDocument(&self, riid: *const windows_core::GUID, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RevokeDocument(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDocumentFocus(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAccStore_Impl for TextServicesContractMock_Impl {
    fn Register(&self, riid: *const windows_core::GUID, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unregister(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDocuments(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumUnknown> {
        self.not_implemented()
    }
    fn LookupByHWND(&self, hwnd: windows::Win32::Foundation::HWND, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn LookupByPoint(&self, pt: &windows::Win32::Foundation::POINT, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn OnDocumentFocus(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFocused(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IAnchor_Impl for TextServicesContractMock_Impl {
    fn SetGravity(&self, gravity: TsGravity) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGravity(&self) -> windows_core::Result<TsGravity> {
        self.not_implemented()
    }
    fn IsEqual(&self, pawith: windows_core::Ref<'_, IAnchor>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Compare(&self, pawith: windows_core::Ref<'_, IAnchor>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Shift(&self, dwflags: u32, cchreq: i32, pcch: *mut i32, pahaltanchor: windows_core::Ref<'_, IAnchor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShiftTo(&self, pasite: windows_core::Ref<'_, IAnchor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShiftRegion(&self, dwflags: u32, dir: TsShiftDir) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetChangeHistoryMask(&self, dwmask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChangeHistory(&self) -> windows_core::Result<ANCHOR_CHANGE_HISTORY_FLAGS> {
        self.not_implemented()
    }
    fn ClearChangeHistory(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IAnchor> {
        self.not_implemented()
    }
}

impl IClonableWrapper_Impl for TextServicesContractMock_Impl {
    fn CloneNewWrapper(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICoCreateLocally_Impl for TextServicesContractMock_Impl {
    fn CoCreateLocally(&self, rclsid: *const windows_core::GUID, dwclscontext: u32, riid: *const windows_core::GUID, punk: windows_core::OutRef<'_, windows_core::IUnknown>, riidparam: *const windows_core::GUID, punkparam: windows_core::Ref<'_, windows_core::IUnknown>, varparam: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICoCreatedLocally_Impl for TextServicesContractMock_Impl {
    fn LocalInit(&self, punklocalobject: windows_core::Ref<'_, windows_core::IUnknown>, riidparam: *const windows_core::GUID, punkparam: windows_core::Ref<'_, windows_core::IUnknown>, varparam: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDocWrap_Impl for TextServicesContractMock_Impl {
    fn SetDoc(&self, riid: *const windows_core::GUID, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWrappedDoc(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IEnumITfCompositionView_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumITfCompositionView> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, rgcompositionview: *mut Option<ITfCompositionView>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumSpeechCommands_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumSpeechCommands> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, pspcmds: *mut *mut u16, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfCandidates_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfCandidates> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, ppcand: *mut Option<ITfCandidateString>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfContextViews_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfContextViews> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, rgviews: *mut Option<ITfContextView>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfContexts_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfContexts> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, rgcontext: *mut Option<ITfContext>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfDisplayAttributeInfo_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfDisplayAttributeInfo> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, rginfo: *mut Option<ITfDisplayAttributeInfo>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfDocumentMgrs_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfDocumentMgrs> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, rgdocumentmgr: *mut Option<ITfDocumentMgr>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfFunctionProviders_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfFunctionProviders> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, ppcmdobj: *mut Option<ITfFunctionProvider>, pcfetch: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfInputProcessorProfiles_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfInputProcessorProfiles> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, pprofile: *mut TF_INPUTPROCESSORPROFILE, pcfetch: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfLangBarItems_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfLangBarItems> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, ppitem: *mut Option<ITfLangBarItem>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfLanguageProfiles_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfLanguageProfiles> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, pprofile: *mut TF_LANGUAGEPROFILE, pcfetch: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfLatticeElements_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfLatticeElements> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, rgselements: *mut TF_LMLATTELEMENT, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfProperties_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfProperties> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, ppprop: *mut Option<ITfProperty>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfPropertyValue_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfPropertyValue> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, rgvalues: *mut TF_PROPERTYVAL, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfRanges_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfRanges> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, pprange: *mut Option<ITfRange>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTfUIElements_Impl for TextServicesContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IEnumTfUIElements> {
        self.not_implemented()
    }
    fn Next(&self, ulcount: u32, ppelement: *mut Option<ITfUIElement>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInternalDocWrap_Impl for TextServicesContractMock_Impl {
    fn NotifyRevoke(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechCommandProvider_Impl for TextServicesContractMock_Impl {
    fn EnumSpeechCommands(&self, langid: u16) -> windows_core::Result<IEnumSpeechCommands> {
        self.not_implemented()
    }
    fn ProcessCommand(&self, pszcommand: &windows_core::PCWSTR, cch: u32, langid: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextStoreACP_Impl for TextServicesContractMock_Impl {
    fn AdviseSink(&self, riid: *const windows_core::GUID, punk: windows_core::Ref<'_, windows_core::IUnknown>, dwmask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnadviseSink(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestLock(&self, dwlockflags: u32) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<TS_STATUS> {
        self.not_implemented()
    }
    fn QueryInsert(&self, acpteststart: i32, acptestend: i32, cch: u32, pacpresultstart: *mut i32, pacpresultend: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSelection(&self, ulindex: u32, ulcount: u32, pselection: *mut TS_SELECTION_ACP, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSelection(&self, ulcount: u32, pselection: *const TS_SELECTION_ACP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetText(&self, acpstart: i32, acpend: i32, pchplain: windows_core::PWSTR, cchplainreq: u32, pcchplainret: *mut u32, prgruninfo: *mut TS_RUNINFO, cruninforeq: u32, pcruninforet: *mut u32, pacpnext: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetText(&self, dwflags: u32, acpstart: i32, acpend: i32, pchtext: &windows_core::PCWSTR, cch: u32) -> windows_core::Result<TS_TEXTCHANGE> {
        self.not_implemented()
    }
    fn GetFormattedText(&self, acpstart: i32, acpend: i32) -> windows_core::Result<windows::Win32::System::Com::IDataObject> {
        self.not_implemented()
    }
    fn GetEmbedded(&self, acppos: i32, rguidservice: *const windows_core::GUID, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn QueryInsertEmbedded(&self, pguidservice: *const windows_core::GUID, pformatetc: *const windows::Win32::System::Com::FORMATETC) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn InsertEmbedded(&self, dwflags: u32, acpstart: i32, acpend: i32, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<TS_TEXTCHANGE> {
        self.not_implemented()
    }
    fn InsertTextAtSelection(&self, dwflags: u32, pchtext: &windows_core::PCWSTR, cch: u32, pacpstart: *mut i32, pacpend: *mut i32, pchange: *mut TS_TEXTCHANGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertEmbeddedAtSelection(&self, dwflags: u32, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, pacpstart: *mut i32, pacpend: *mut i32, pchange: *mut TS_TEXTCHANGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestSupportedAttrs(&self, dwflags: u32, cfilterattrs: u32, pafilterattrs: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestAttrsAtPosition(&self, acppos: i32, cfilterattrs: u32, pafilterattrs: *const windows_core::GUID, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestAttrsTransitioningAtPosition(&self, acppos: i32, cfilterattrs: u32, pafilterattrs: *const windows_core::GUID, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindNextAttrTransition(&self, acpstart: i32, acphalt: i32, cfilterattrs: u32, pafilterattrs: *const windows_core::GUID, dwflags: u32, pacpnext: *mut i32, pffound: *mut windows_core::BOOL, plfoundoffset: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RetrieveRequestedAttrs(&self, ulcount: u32, paattrvals: *mut TS_ATTRVAL, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEndACP(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetActiveView(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetACPFromPoint(&self, vcview: u32, ptscreen: *const windows::Win32::Foundation::POINT, dwflags: u32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetTextExt(&self, vcview: u32, acpstart: i32, acpend: i32, prc: *mut windows::Win32::Foundation::RECT, pfclipped: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScreenExt(&self, vcview: u32) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn GetWnd(&self, vcview: u32) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
}

impl ITextStoreACP2_Impl for TextServicesContractMock_Impl {
    fn AdviseSink(&self, riid: *const windows_core::GUID, punk: windows_core::Ref<'_, windows_core::IUnknown>, dwmask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnadviseSink(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestLock(&self, dwlockflags: u32) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<TS_STATUS> {
        self.not_implemented()
    }
    fn QueryInsert(&self, acpteststart: i32, acptestend: i32, cch: u32, pacpresultstart: *mut i32, pacpresultend: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSelection(&self, ulindex: u32, ulcount: u32, pselection: *mut TS_SELECTION_ACP, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSelection(&self, ulcount: u32, pselection: *const TS_SELECTION_ACP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetText(&self, acpstart: i32, acpend: i32, pchplain: windows_core::PWSTR, cchplainreq: u32, pcchplainret: *mut u32, prgruninfo: *mut TS_RUNINFO, cruninforeq: u32, pcruninforet: *mut u32, pacpnext: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetText(&self, dwflags: u32, acpstart: i32, acpend: i32, pchtext: &windows_core::PCWSTR, cch: u32) -> windows_core::Result<TS_TEXTCHANGE> {
        self.not_implemented()
    }
    fn GetFormattedText(&self, acpstart: i32, acpend: i32) -> windows_core::Result<windows::Win32::System::Com::IDataObject> {
        self.not_implemented()
    }
    fn GetEmbedded(&self, acppos: i32, rguidservice: *const windows_core::GUID, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn QueryInsertEmbedded(&self, pguidservice: *const windows_core::GUID, pformatetc: *const windows::Win32::System::Com::FORMATETC) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn InsertEmbedded(&self, dwflags: u32, acpstart: i32, acpend: i32, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<TS_TEXTCHANGE> {
        self.not_implemented()
    }
    fn InsertTextAtSelection(&self, dwflags: u32, pchtext: &windows_core::PCWSTR, cch: u32, pacpstart: *mut i32, pacpend: *mut i32, pchange: *mut TS_TEXTCHANGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertEmbeddedAtSelection(&self, dwflags: u32, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, pacpstart: *mut i32, pacpend: *mut i32, pchange: *mut TS_TEXTCHANGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestSupportedAttrs(&self, dwflags: u32, cfilterattrs: u32, pafilterattrs: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestAttrsAtPosition(&self, acppos: i32, cfilterattrs: u32, pafilterattrs: *const windows_core::GUID, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestAttrsTransitioningAtPosition(&self, acppos: i32, cfilterattrs: u32, pafilterattrs: *const windows_core::GUID, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindNextAttrTransition(&self, acpstart: i32, acphalt: i32, cfilterattrs: u32, pafilterattrs: *const windows_core::GUID, dwflags: u32, pacpnext: *mut i32, pffound: *mut windows_core::BOOL, plfoundoffset: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RetrieveRequestedAttrs(&self, ulcount: u32, paattrvals: *mut TS_ATTRVAL, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEndACP(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetActiveView(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetACPFromPoint(&self, vcview: u32, ptscreen: *const windows::Win32::Foundation::POINT, dwflags: u32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetTextExt(&self, vcview: u32, acpstart: i32, acpend: i32, prc: *mut windows::Win32::Foundation::RECT, pfclipped: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScreenExt(&self, vcview: u32) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
}

impl ITextStoreACPEx_Impl for TextServicesContractMock_Impl {
    fn ScrollToRect(&self, acpstart: i32, acpend: i32, rc: &windows::Win32::Foundation::RECT, dwposition: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextStoreACPServices_Impl for TextServicesContractMock_Impl {
    fn Serialize(&self, pprop: windows_core::Ref<'_, ITfProperty>, prange: windows_core::Ref<'_, ITfRange>, phdr: *mut TF_PERSISTENT_PROPERTY_HEADER_ACP, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unserialize(&self, pprop: windows_core::Ref<'_, ITfProperty>, phdr: *const TF_PERSISTENT_PROPERTY_HEADER_ACP, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, ploader: windows_core::Ref<'_, ITfPersistentPropertyLoaderACP>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ForceLoadProperty(&self, pprop: windows_core::Ref<'_, ITfProperty>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateRange(&self, acpstart: i32, acpend: i32) -> windows_core::Result<ITfRangeACP> {
        self.not_implemented()
    }
}

impl ITextStoreACPSink_Impl for TextServicesContractMock_Impl {
    fn OnTextChange(&self, dwflags: TEXT_STORE_TEXT_CHANGE_FLAGS, pchange: *const TS_TEXTCHANGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSelectionChange(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLayoutChange(&self, lcode: TsLayoutCode, vcview: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStatusChange(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAttrsChange(&self, acpstart: i32, acpend: i32, cattrs: u32, paattrs: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLockGranted(&self, dwlockflags: TEXT_STORE_LOCK_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStartEditTransaction(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEndEditTransaction(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextStoreACPSinkEx_Impl for TextServicesContractMock_Impl {
    fn OnDisconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextStoreAnchor_Impl for TextServicesContractMock_Impl {
    fn AdviseSink(&self, riid: *const windows_core::GUID, punk: windows_core::Ref<'_, windows_core::IUnknown>, dwmask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnadviseSink(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestLock(&self, dwlockflags: u32) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<TS_STATUS> {
        self.not_implemented()
    }
    fn QueryInsert(&self, pateststart: windows_core::Ref<'_, IAnchor>, patestend: windows_core::Ref<'_, IAnchor>, cch: u32, pparesultstart: windows_core::OutRef<'_, IAnchor>, pparesultend: windows_core::OutRef<'_, IAnchor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSelection(&self, ulindex: u32, ulcount: u32, pselection: *mut TS_SELECTION_ANCHOR, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSelection(&self, ulcount: u32, pselection: *const TS_SELECTION_ANCHOR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetText(&self, dwflags: u32, pastart: windows_core::Ref<'_, IAnchor>, paend: windows_core::Ref<'_, IAnchor>, pchtext: windows_core::PWSTR, cchreq: u32, pcch: *mut u32, fupdateanchor: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetText(&self, dwflags: u32, pastart: windows_core::Ref<'_, IAnchor>, paend: windows_core::Ref<'_, IAnchor>, pchtext: &windows_core::PCWSTR, cch: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFormattedText(&self, pastart: windows_core::Ref<'_, IAnchor>, paend: windows_core::Ref<'_, IAnchor>) -> windows_core::Result<windows::Win32::System::Com::IDataObject> {
        self.not_implemented()
    }
    fn GetEmbedded(&self, dwflags: u32, papos: windows_core::Ref<'_, IAnchor>, rguidservice: *const windows_core::GUID, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn InsertEmbedded(&self, dwflags: u32, pastart: windows_core::Ref<'_, IAnchor>, paend: windows_core::Ref<'_, IAnchor>, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestSupportedAttrs(&self, dwflags: u32, cfilterattrs: u32, pafilterattrs: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestAttrsAtPosition(&self, papos: windows_core::Ref<'_, IAnchor>, cfilterattrs: u32, pafilterattrs: *const windows_core::GUID, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestAttrsTransitioningAtPosition(&self, papos: windows_core::Ref<'_, IAnchor>, cfilterattrs: u32, pafilterattrs: *const windows_core::GUID, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindNextAttrTransition(&self, pastart: windows_core::Ref<'_, IAnchor>, pahalt: windows_core::Ref<'_, IAnchor>, cfilterattrs: u32, pafilterattrs: *const windows_core::GUID, dwflags: u32, pffound: *mut windows_core::BOOL, plfoundoffset: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RetrieveRequestedAttrs(&self, ulcount: u32, paattrvals: *mut TS_ATTRVAL, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStart(&self) -> windows_core::Result<IAnchor> {
        self.not_implemented()
    }
    fn GetEnd(&self) -> windows_core::Result<IAnchor> {
        self.not_implemented()
    }
    fn GetActiveView(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAnchorFromPoint(&self, vcview: u32, ptscreen: *const windows::Win32::Foundation::POINT, dwflags: u32) -> windows_core::Result<IAnchor> {
        self.not_implemented()
    }
    fn GetTextExt(&self, vcview: u32, pastart: windows_core::Ref<'_, IAnchor>, paend: windows_core::Ref<'_, IAnchor>, prc: *mut windows::Win32::Foundation::RECT, pfclipped: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScreenExt(&self, vcview: u32) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn GetWnd(&self, vcview: u32) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn QueryInsertEmbedded(&self, pguidservice: *const windows_core::GUID, pformatetc: *const windows::Win32::System::Com::FORMATETC) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn InsertTextAtSelection(&self, dwflags: u32, pchtext: &windows_core::PCWSTR, cch: u32, ppastart: windows_core::OutRef<'_, IAnchor>, ppaend: windows_core::OutRef<'_, IAnchor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertEmbeddedAtSelection(&self, dwflags: u32, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, ppastart: windows_core::OutRef<'_, IAnchor>, ppaend: windows_core::OutRef<'_, IAnchor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextStoreAnchorEx_Impl for TextServicesContractMock_Impl {
    fn ScrollToRect(&self, pstart: windows_core::Ref<'_, IAnchor>, pend: windows_core::Ref<'_, IAnchor>, rc: &windows::Win32::Foundation::RECT, dwposition: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextStoreAnchorSink_Impl for TextServicesContractMock_Impl {
    fn OnTextChange(&self, dwflags: TEXT_STORE_CHANGE_FLAGS, pastart: windows_core::Ref<'_, IAnchor>, paend: windows_core::Ref<'_, IAnchor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSelectionChange(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLayoutChange(&self, lcode: TsLayoutCode, vcview: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStatusChange(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAttrsChange(&self, pastart: windows_core::Ref<'_, IAnchor>, paend: windows_core::Ref<'_, IAnchor>, cattrs: u32, paattrs: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLockGranted(&self, dwlockflags: TEXT_STORE_LOCK_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStartEditTransaction(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEndEditTransaction(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextStoreSinkAnchorEx_Impl for TextServicesContractMock_Impl {
    fn OnDisconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfActiveLanguageProfileNotifySink_Impl for TextServicesContractMock_Impl {
    fn OnActivated(&self, clsid: *const windows_core::GUID, guidprofile: *const windows_core::GUID, factivated: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfCandidateList_Impl for TextServicesContractMock_Impl {
    fn EnumCandidates(&self) -> windows_core::Result<IEnumTfCandidates> {
        self.not_implemented()
    }
    fn GetCandidate(&self, nindex: u32) -> windows_core::Result<ITfCandidateString> {
        self.not_implemented()
    }
    fn GetCandidateNum(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetResult(&self, nindex: u32, imcr: TfCandidateResult) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfCandidateListUIElement_Impl for TextServicesContractMock_Impl {
    fn GetUpdatedFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDocumentMgr(&self) -> windows_core::Result<ITfDocumentMgr> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSelection(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetString(&self, uindex: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPageIndex(&self, pindex: *mut u32, usize: u32, pupagecnt: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPageIndex(&self, pindex: *const u32, upagecnt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentPage(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ITfUIElement_Impl for TextServicesContractMock_Impl {
    fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetGUID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Show(&self, bshow: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsShown(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITfCandidateListUIElementBehavior_Impl for TextServicesContractMock_Impl {
    fn SetSelection(&self, nindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finalize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfCandidateString_Impl for TextServicesContractMock_Impl {
    fn GetString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ITfCategoryMgr_Impl for TextServicesContractMock_Impl {
    fn RegisterCategory(&self, rclsid: *const windows_core::GUID, rcatid: *const windows_core::GUID, rguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterCategory(&self, rclsid: *const windows_core::GUID, rcatid: *const windows_core::GUID, rguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumCategoriesInItem(&self, rguid: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Com::IEnumGUID> {
        self.not_implemented()
    }
    fn EnumItemsInCategory(&self, rcatid: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Com::IEnumGUID> {
        self.not_implemented()
    }
    fn FindClosestCategory(&self, rguid: *const windows_core::GUID, pcatid: *mut windows_core::GUID, ppcatidlist: *const *const windows_core::GUID, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterGUIDDescription(&self, rclsid: *const windows_core::GUID, rguid: *const windows_core::GUID, pchdesc: &windows_core::PCWSTR, cch: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterGUIDDescription(&self, rclsid: *const windows_core::GUID, rguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGUIDDescription(&self, rguid: *const windows_core::GUID) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RegisterGUIDDWORD(&self, rclsid: *const windows_core::GUID, rguid: *const windows_core::GUID, dw: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterGUIDDWORD(&self, rclsid: *const windows_core::GUID, rguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGUIDDWORD(&self, rguid: *const windows_core::GUID) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RegisterGUID(&self, rguid: *const windows_core::GUID) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetGUID(&self, guidatom: u32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn IsEqualTfGuidAtom(&self, guidatom: u32, rguid: *const windows_core::GUID) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITfCleanupContextDurationSink_Impl for TextServicesContractMock_Impl {
    fn OnStartCleanupContext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEndCleanupContext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfCleanupContextSink_Impl for TextServicesContractMock_Impl {
    fn OnCleanupContext(&self, ecwrite: u32, pic: windows_core::Ref<'_, ITfContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfClientId_Impl for TextServicesContractMock_Impl {
    fn GetClientId(&self, rclsid: *const windows_core::GUID) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ITfCompartment_Impl for TextServicesContractMock_Impl {
    fn SetValue(&self, tid: u32, pvarvalue: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITfCompartmentEventSink_Impl for TextServicesContractMock_Impl {
    fn OnChange(&self, rguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfCompartmentMgr_Impl for TextServicesContractMock_Impl {
    fn GetCompartment(&self, rguid: *const windows_core::GUID) -> windows_core::Result<ITfCompartment> {
        self.not_implemented()
    }
    fn ClearCompartment(&self, tid: u32, rguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumCompartments(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumGUID> {
        self.not_implemented()
    }
}

impl ITfComposition_Impl for TextServicesContractMock_Impl {
    fn GetRange(&self) -> windows_core::Result<ITfRange> {
        self.not_implemented()
    }
    fn ShiftStart(&self, ecwrite: u32, pnewstart: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShiftEnd(&self, ecwrite: u32, pnewend: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndComposition(&self, ecwrite: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfCompositionSink_Impl for TextServicesContractMock_Impl {
    fn OnCompositionTerminated(&self, ecwrite: u32, pcomposition: windows_core::Ref<'_, ITfComposition>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfCompositionView_Impl for TextServicesContractMock_Impl {
    fn GetOwnerClsid(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetRange(&self) -> windows_core::Result<ITfRange> {
        self.not_implemented()
    }
}

impl ITfConfigureSystemKeystrokeFeed_Impl for TextServicesContractMock_Impl {
    fn DisableSystemKeystrokeFeed(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableSystemKeystrokeFeed(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfContext_Impl for TextServicesContractMock_Impl {
    fn RequestEditSession(&self, tid: u32, pes: windows_core::Ref<'_, ITfEditSession>, dwflags: TF_CONTEXT_EDIT_CONTEXT_FLAGS) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn InWriteSession(&self, tid: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetSelection(&self, ec: u32, ulindex: u32, ulcount: u32, pselection: *mut TF_SELECTION, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSelection(&self, ec: u32, ulcount: u32, pselection: *const TF_SELECTION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStart(&self, ec: u32) -> windows_core::Result<ITfRange> {
        self.not_implemented()
    }
    fn GetEnd(&self, ec: u32) -> windows_core::Result<ITfRange> {
        self.not_implemented()
    }
    fn GetActiveView(&self) -> windows_core::Result<ITfContextView> {
        self.not_implemented()
    }
    fn EnumViews(&self) -> windows_core::Result<IEnumTfContextViews> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<TS_STATUS> {
        self.not_implemented()
    }
    fn GetProperty(&self, guidprop: *const windows_core::GUID) -> windows_core::Result<ITfProperty> {
        self.not_implemented()
    }
    fn GetAppProperty(&self, guidprop: *const windows_core::GUID) -> windows_core::Result<ITfReadOnlyProperty> {
        self.not_implemented()
    }
    fn TrackProperties(&self, prgprop: *const *const windows_core::GUID, cprop: u32, prgappprop: *const *const windows_core::GUID, cappprop: u32) -> windows_core::Result<ITfReadOnlyProperty> {
        self.not_implemented()
    }
    fn EnumProperties(&self) -> windows_core::Result<IEnumTfProperties> {
        self.not_implemented()
    }
    fn GetDocumentMgr(&self) -> windows_core::Result<ITfDocumentMgr> {
        self.not_implemented()
    }
    fn CreateRangeBackup(&self, ec: u32, prange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<ITfRangeBackup> {
        self.not_implemented()
    }
}

impl ITfContextComposition_Impl for TextServicesContractMock_Impl {
    fn StartComposition(&self, ecwrite: u32, pcompositionrange: windows_core::Ref<'_, ITfRange>, psink: windows_core::Ref<'_, ITfCompositionSink>) -> windows_core::Result<ITfComposition> {
        self.not_implemented()
    }
    fn EnumCompositions(&self) -> windows_core::Result<IEnumITfCompositionView> {
        self.not_implemented()
    }
    fn FindComposition(&self, ecread: u32, ptestrange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<IEnumITfCompositionView> {
        self.not_implemented()
    }
    fn TakeOwnership(&self, ecwrite: u32, pcomposition: windows_core::Ref<'_, ITfCompositionView>, psink: windows_core::Ref<'_, ITfCompositionSink>) -> windows_core::Result<ITfComposition> {
        self.not_implemented()
    }
}

impl ITfContextKeyEventSink_Impl for TextServicesContractMock_Impl {
    fn OnKeyDown(&self, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn OnKeyUp(&self, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn OnTestKeyDown(&self, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn OnTestKeyUp(&self, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITfContextOwner_Impl for TextServicesContractMock_Impl {
    fn GetACPFromPoint(&self, ptscreen: *const windows::Win32::Foundation::POINT, dwflags: u32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetTextExt(&self, acpstart: i32, acpend: i32, prc: *mut windows::Win32::Foundation::RECT, pfclipped: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScreenExt(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<TS_STATUS> {
        self.not_implemented()
    }
    fn GetWnd(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn GetAttribute(&self, rguidattribute: *const windows_core::GUID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITfContextOwnerCompositionServices_Impl for TextServicesContractMock_Impl {
    fn TerminateComposition(&self, pcomposition: windows_core::Ref<'_, ITfCompositionView>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfContextOwnerCompositionSink_Impl for TextServicesContractMock_Impl {
    fn OnStartComposition(&self, pcomposition: windows_core::Ref<'_, ITfCompositionView>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn OnUpdateComposition(&self, pcomposition: windows_core::Ref<'_, ITfCompositionView>, prangenew: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEndComposition(&self, pcomposition: windows_core::Ref<'_, ITfCompositionView>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfContextOwnerServices_Impl for TextServicesContractMock_Impl {
    fn OnLayoutChange(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStatusChange(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAttributeChange(&self, rguidattribute: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Serialize(&self, pprop: windows_core::Ref<'_, ITfProperty>, prange: windows_core::Ref<'_, ITfRange>, phdr: *mut TF_PERSISTENT_PROPERTY_HEADER_ACP, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unserialize(&self, pprop: windows_core::Ref<'_, ITfProperty>, phdr: *const TF_PERSISTENT_PROPERTY_HEADER_ACP, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, ploader: windows_core::Ref<'_, ITfPersistentPropertyLoaderACP>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ForceLoadProperty(&self, pprop: windows_core::Ref<'_, ITfProperty>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateRange(&self, acpstart: i32, acpend: i32) -> windows_core::Result<ITfRangeACP> {
        self.not_implemented()
    }
}

impl ITfContextView_Impl for TextServicesContractMock_Impl {
    fn GetRangeFromPoint(&self, ec: u32, ppt: *const windows::Win32::Foundation::POINT, dwflags: u32) -> windows_core::Result<ITfRange> {
        self.not_implemented()
    }
    fn GetTextExt(&self, ec: u32, prange: windows_core::Ref<'_, ITfRange>, prc: *mut windows::Win32::Foundation::RECT, pfclipped: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScreenExt(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn GetWnd(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
}

impl ITfCreatePropertyStore_Impl for TextServicesContractMock_Impl {
    fn IsStoreSerializable(&self, guidprop: *const windows_core::GUID, prange: windows_core::Ref<'_, ITfRange>, ppropstore: windows_core::Ref<'_, ITfPropertyStore>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CreatePropertyStore(&self, guidprop: *const windows_core::GUID, prange: windows_core::Ref<'_, ITfRange>, cb: u32, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<ITfPropertyStore> {
        self.not_implemented()
    }
}

impl ITfDisplayAttributeInfo_Impl for TextServicesContractMock_Impl {
    fn GetGUID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetAttributeInfo(&self, pda: *mut TF_DISPLAYATTRIBUTE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAttributeInfo(&self, pda: *const TF_DISPLAYATTRIBUTE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfDisplayAttributeMgr_Impl for TextServicesContractMock_Impl {
    fn OnUpdateInfo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumDisplayAttributeInfo(&self) -> windows_core::Result<IEnumTfDisplayAttributeInfo> {
        self.not_implemented()
    }
    fn GetDisplayAttributeInfo(&self, guid: *const windows_core::GUID, ppinfo: windows_core::OutRef<'_, ITfDisplayAttributeInfo>, pclsidowner: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfDisplayAttributeNotifySink_Impl for TextServicesContractMock_Impl {
    fn OnUpdateInfo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfDisplayAttributeProvider_Impl for TextServicesContractMock_Impl {
    fn EnumDisplayAttributeInfo(&self) -> windows_core::Result<IEnumTfDisplayAttributeInfo> {
        self.not_implemented()
    }
    fn GetDisplayAttributeInfo(&self, guid: *const windows_core::GUID) -> windows_core::Result<ITfDisplayAttributeInfo> {
        self.not_implemented()
    }
}

impl ITfDocumentMgr_Impl for TextServicesContractMock_Impl {
    fn CreateContext(&self, tidowner: u32, dwflags: u32, punk: windows_core::Ref<'_, windows_core::IUnknown>, ppic: windows_core::OutRef<'_, ITfContext>, pectextstore: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Push(&self, pic: windows_core::Ref<'_, ITfContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pop(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTop(&self) -> windows_core::Result<ITfContext> {
        self.not_implemented()
    }
    fn GetBase(&self) -> windows_core::Result<ITfContext> {
        self.not_implemented()
    }
    fn EnumContexts(&self) -> windows_core::Result<IEnumTfContexts> {
        self.not_implemented()
    }
}

impl ITfEditRecord_Impl for TextServicesContractMock_Impl {
    fn GetSelectionStatus(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetTextAndPropertyUpdates(&self, dwflags: GET_TEXT_AND_PROPERTY_UPDATES_FLAGS, prgproperties: *const *const windows_core::GUID, cproperties: u32) -> windows_core::Result<IEnumTfRanges> {
        self.not_implemented()
    }
}

impl ITfEditSession_Impl for TextServicesContractMock_Impl {
    fn DoEditSession(&self, ec: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfEditTransactionSink_Impl for TextServicesContractMock_Impl {
    fn OnStartEditTransaction(&self, pic: windows_core::Ref<'_, ITfContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEndEditTransaction(&self, pic: windows_core::Ref<'_, ITfContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnAdviseText_Impl for TextServicesContractMock_Impl {
    fn OnTextUpdate(&self, prange: windows_core::Ref<'_, ITfRange>, pchtext: &windows_core::PCWSTR, cch: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLatticeUpdate(&self, prange: windows_core::Ref<'_, ITfRange>, plattice: windows_core::Ref<'_, ITfLMLattice>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFunction_Impl for TextServicesContractMock_Impl {
    fn GetDisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITfFnBalloon_Impl for TextServicesContractMock_Impl {
    fn UpdateBalloon(&self, style: TfLBBalloonStyle, pch: &windows_core::PCWSTR, cch: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnConfigure_Impl for TextServicesContractMock_Impl {
    fn Show(&self, hwndparent: windows::Win32::Foundation::HWND, langid: u16, rguidprofile: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnConfigureRegisterEudc_Impl for TextServicesContractMock_Impl {
    fn Show(&self, hwndparent: windows::Win32::Foundation::HWND, langid: u16, rguidprofile: *const windows_core::GUID, bstrregistered: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnConfigureRegisterWord_Impl for TextServicesContractMock_Impl {
    fn Show(&self, hwndparent: windows::Win32::Foundation::HWND, langid: u16, rguidprofile: *const windows_core::GUID, bstrregistered: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnCustomSpeechCommand_Impl for TextServicesContractMock_Impl {
    fn SetSpeechCommandProvider(&self, pspcmdprovider: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnGetLinguisticAlternates_Impl for TextServicesContractMock_Impl {
    fn GetAlternates(&self, prange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<ITfCandidateList> {
        self.not_implemented()
    }
}

impl ITfFnGetPreferredTouchKeyboardLayout_Impl for TextServicesContractMock_Impl {
    fn GetLayout(&self, ptkblayouttype: *mut TKBLayoutType, pwpreferredlayoutid: *const u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnGetSAPIObject_Impl for TextServicesContractMock_Impl {
    fn Get(&self, sobj: TfSapiObject) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ITfFnLMInternal_Impl for TextServicesContractMock_Impl {
    fn ProcessLattice(&self, prange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnLMProcessor_Impl for TextServicesContractMock_Impl {
    fn QueryRange(&self, prange: windows_core::Ref<'_, ITfRange>, ppnewrange: windows_core::OutRef<'_, ITfRange>, pfaccepted: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryLangID(&self, langid: u16) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetReconversion(&self, prange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<ITfCandidateList> {
        self.not_implemented()
    }
    fn Reconvert(&self, prange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryKey(&self, fup: windows_core::BOOL, vkey: windows::Win32::Foundation::WPARAM, lparamkeydata: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn InvokeKey(&self, fup: windows_core::BOOL, vkey: windows::Win32::Foundation::WPARAM, lparamkeydata: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvokeFunc(&self, pic: windows_core::Ref<'_, ITfContext>, refguidfunc: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnLangProfileUtil_Impl for TextServicesContractMock_Impl {
    fn RegisterActiveProfiles(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsProfileAvailableForLang(&self, langid: u16) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITfFnPlayBack_Impl for TextServicesContractMock_Impl {
    fn QueryRange(&self, prange: windows_core::Ref<'_, ITfRange>, ppnewrange: windows_core::OutRef<'_, ITfRange>, pfplayable: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Play(&self, prange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnPropertyUIStatus_Impl for TextServicesContractMock_Impl {
    fn GetStatus(&self, refguidprop: *const windows_core::GUID) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetStatus(&self, refguidprop: *const windows_core::GUID, dw: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnReconversion_Impl for TextServicesContractMock_Impl {
    fn QueryRange(&self, prange: windows_core::Ref<'_, ITfRange>, ppnewrange: windows_core::OutRef<'_, ITfRange>, pfconvertable: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReconversion(&self, prange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<ITfCandidateList> {
        self.not_implemented()
    }
    fn Reconvert(&self, prange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnSearchCandidateProvider_Impl for TextServicesContractMock_Impl {
    fn GetSearchCandidates(&self, bstrquery: &windows_core::BSTR, bstrapplicationid: &windows_core::BSTR) -> windows_core::Result<ITfCandidateList> {
        self.not_implemented()
    }
    fn SetResult(&self, bstrquery: &windows_core::BSTR, bstrapplicationid: &windows_core::BSTR, bstrresult: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFnShowHelp_Impl for TextServicesContractMock_Impl {
    fn Show(&self, hwndparent: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfFunctionProvider_Impl for TextServicesContractMock_Impl {
    fn GetType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetFunction(&self, rguid: *const windows_core::GUID, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ITfInputProcessorProfileActivationSink_Impl for TextServicesContractMock_Impl {
    fn OnActivated(&self, dwprofiletype: u32, langid: u16, clsid: *const windows_core::GUID, catid: *const windows_core::GUID, guidprofile: *const windows_core::GUID, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfInputProcessorProfileMgr_Impl for TextServicesContractMock_Impl {
    fn ActivateProfile(&self, dwprofiletype: u32, langid: u16, clsid: *const windows_core::GUID, guidprofile: *const windows_core::GUID, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeactivateProfile(&self, dwprofiletype: u32, langid: u16, clsid: *const windows_core::GUID, guidprofile: *const windows_core::GUID, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProfile(&self, dwprofiletype: u32, langid: u16, clsid: *const windows_core::GUID, guidprofile: *const windows_core::GUID, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, pprofile: *mut TF_INPUTPROCESSORPROFILE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumProfiles(&self, langid: u16) -> windows_core::Result<IEnumTfInputProcessorProfiles> {
        self.not_implemented()
    }
    fn ReleaseInputProcessor(&self, rclsid: *const windows_core::GUID, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterProfile(&self, rclsid: *const windows_core::GUID, langid: u16, guidprofile: *const windows_core::GUID, pchdesc: &windows_core::PCWSTR, cchdesc: u32, pchiconfile: &windows_core::PCWSTR, cchfile: u32, uiconindex: u32, hklsubstitute: windows::Win32::UI::Input::KeyboardAndMouse::HKL, dwpreferredlayout: u32, benabledbydefault: windows_core::BOOL, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterProfile(&self, rclsid: *const windows_core::GUID, langid: u16, guidprofile: *const windows_core::GUID, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActiveProfile(&self, catid: *const windows_core::GUID, pprofile: *mut TF_INPUTPROCESSORPROFILE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfInputProcessorProfileSubstituteLayout_Impl for TextServicesContractMock_Impl {
    fn GetSubstituteKeyboardLayout(&self, rclsid: *const windows_core::GUID, langid: u16, guidprofile: *const windows_core::GUID) -> windows_core::Result<windows::Win32::UI::Input::KeyboardAndMouse::HKL> {
        self.not_implemented()
    }
}

impl ITfInputProcessorProfiles_Impl for TextServicesContractMock_Impl {
    fn Register(&self, rclsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unregister(&self, rclsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddLanguageProfile(&self, rclsid: *const windows_core::GUID, langid: u16, guidprofile: *const windows_core::GUID, pchdesc: &windows_core::PCWSTR, cchdesc: u32, pchiconfile: &windows_core::PCWSTR, cchfile: u32, uiconindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveLanguageProfile(&self, rclsid: *const windows_core::GUID, langid: u16, guidprofile: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumInputProcessorInfo(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumGUID> {
        self.not_implemented()
    }
    fn GetDefaultLanguageProfile(&self, langid: u16, catid: *const windows_core::GUID, pclsid: *mut windows_core::GUID, pguidprofile: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultLanguageProfile(&self, langid: u16, rclsid: *const windows_core::GUID, guidprofiles: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivateLanguageProfile(&self, rclsid: *const windows_core::GUID, langid: u16, guidprofiles: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActiveLanguageProfile(&self, rclsid: *const windows_core::GUID, plangid: *mut u16, pguidprofile: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLanguageProfileDescription(&self, rclsid: *const windows_core::GUID, langid: u16, guidprofile: *const windows_core::GUID) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCurrentLanguage(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn ChangeCurrentLanguage(&self, langid: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLanguageList(&self, pplangid: *mut *mut u16, pulcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumLanguageProfiles(&self, langid: u16) -> windows_core::Result<IEnumTfLanguageProfiles> {
        self.not_implemented()
    }
    fn EnableLanguageProfile(&self, rclsid: *const windows_core::GUID, langid: u16, guidprofile: *const windows_core::GUID, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEnabledLanguageProfile(&self, rclsid: *const windows_core::GUID, langid: u16, guidprofile: *const windows_core::GUID) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn EnableLanguageProfileByDefault(&self, rclsid: *const windows_core::GUID, langid: u16, guidprofile: *const windows_core::GUID, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SubstituteKeyboardLayout(&self, rclsid: *const windows_core::GUID, langid: u16, guidprofile: *const windows_core::GUID, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfInputProcessorProfilesEx_Impl for TextServicesContractMock_Impl {
    fn SetLanguageProfileDisplayName(&self, rclsid: *const windows_core::GUID, langid: u16, guidprofile: *const windows_core::GUID, pchfile: &windows_core::PCWSTR, cchfile: u32, uresid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfInputScope_Impl for TextServicesContractMock_Impl {
    fn GetInputScopes(&self, pprginputscopes: *mut *mut InputScope, pccount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPhrase(&self, ppbstrphrases: *mut *mut windows_core::BSTR, pccount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRegularExpression(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSRGS(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetXML(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITfInputScope2_Impl for TextServicesContractMock_Impl {
    fn EnumWordList(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumString> {
        self.not_implemented()
    }
}

impl ITfInsertAtSelection_Impl for TextServicesContractMock_Impl {
    fn InsertTextAtSelection(&self, ec: u32, dwflags: INSERT_TEXT_AT_SELECTION_FLAGS, pchtext: &windows_core::PCWSTR, cch: i32) -> windows_core::Result<ITfRange> {
        self.not_implemented()
    }
    fn InsertEmbeddedAtSelection(&self, ec: u32, dwflags: u32, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<ITfRange> {
        self.not_implemented()
    }
}

impl ITfIntegratableCandidateListUIElement_Impl for TextServicesContractMock_Impl {
    fn SetIntegrationStyle(&self, guidintegrationstyle: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSelectionStyle(&self) -> windows_core::Result<TfIntegratableCandidateListSelectionStyle> {
        self.not_implemented()
    }
    fn OnKeyDown(&self, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn ShowCandidateNumbers(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn FinalizeExactCompositionString(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfKeyEventSink_Impl for TextServicesContractMock_Impl {
    fn OnSetFocus(&self, fforeground: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTestKeyDown(&self, pic: windows_core::Ref<'_, ITfContext>, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn OnTestKeyUp(&self, pic: windows_core::Ref<'_, ITfContext>, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn OnKeyDown(&self, pic: windows_core::Ref<'_, ITfContext>, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn OnKeyUp(&self, pic: windows_core::Ref<'_, ITfContext>, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn OnPreservedKey(&self, pic: windows_core::Ref<'_, ITfContext>, rguid: *const windows_core::GUID) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITfKeyTraceEventSink_Impl for TextServicesContractMock_Impl {
    fn OnKeyTraceDown(&self, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnKeyTraceUp(&self, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfKeystrokeMgr_Impl for TextServicesContractMock_Impl {
    fn AdviseKeyEventSink(&self, tid: u32, psink: windows_core::Ref<'_, ITfKeyEventSink>, fforeground: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnadviseKeyEventSink(&self, tid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetForeground(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn TestKeyDown(&self, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn TestKeyUp(&self, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn KeyDown(&self, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn KeyUp(&self, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetPreservedKey(&self, pic: windows_core::Ref<'_, ITfContext>, pprekey: *const TF_PRESERVEDKEY) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn IsPreservedKey(&self, rguid: *const windows_core::GUID, pprekey: *const TF_PRESERVEDKEY) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn PreserveKey(&self, tid: u32, rguid: *const windows_core::GUID, prekey: *const TF_PRESERVEDKEY, pchdesc: &windows_core::PCWSTR, cchdesc: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnpreserveKey(&self, rguid: *const windows_core::GUID, pprekey: *const TF_PRESERVEDKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPreservedKeyDescription(&self, rguid: *const windows_core::GUID, pchdesc: &windows_core::PCWSTR, cchdesc: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPreservedKeyDescription(&self, rguid: *const windows_core::GUID) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SimulatePreservedKey(&self, pic: windows_core::Ref<'_, ITfContext>, rguid: *const windows_core::GUID) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITfLMLattice_Impl for TextServicesContractMock_Impl {
    fn QueryType(&self, rguidtype: *const windows_core::GUID) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn EnumLatticeElements(&self, dwframestart: u32, rguidtype: *const windows_core::GUID) -> windows_core::Result<IEnumTfLatticeElements> {
        self.not_implemented()
    }
}

impl ITfLangBarEventSink_Impl for TextServicesContractMock_Impl {
    fn OnSetFocus(&self, dwthreadid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadTerminate(&self, dwthreadid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnThreadItemChange(&self, dwthreadid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnModalInput(&self, dwthreadid: u32, umsg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowFloating(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemFloatingRect(&self, dwthreadid: u32, rguid: *const windows_core::GUID) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
}

impl ITfLangBarItem_Impl for TextServicesContractMock_Impl {
    fn GetInfo(&self, pinfo: *mut TF_LANGBARITEMINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Show(&self, fshow: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTooltipString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITfLangBarItemBalloon_Impl for TextServicesContractMock_Impl {
    fn OnClick(&self, click: TfLBIClick, pt: &windows::Win32::Foundation::POINT, prcarea: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPreferredSize(&self, pszdefault: *const windows::Win32::Foundation::SIZE) -> windows_core::Result<windows::Win32::Foundation::SIZE> {
        self.not_implemented()
    }
    fn GetBalloonInfo(&self) -> windows_core::Result<TF_LBBALLOONINFO> {
        self.not_implemented()
    }
}

impl ITfLangBarItemBitmap_Impl for TextServicesContractMock_Impl {
    fn OnClick(&self, click: TfLBIClick, pt: &windows::Win32::Foundation::POINT, prcarea: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPreferredSize(&self, pszdefault: *const windows::Win32::Foundation::SIZE) -> windows_core::Result<windows::Win32::Foundation::SIZE> {
        self.not_implemented()
    }
    fn DrawBitmap(&self, bmwidth: i32, bmheight: i32, dwflags: u32, phbmp: *mut windows::Win32::Graphics::Gdi::HBITMAP, phbmpmask: *mut windows::Win32::Graphics::Gdi::HBITMAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfLangBarItemBitmapButton_Impl for TextServicesContractMock_Impl {
    fn OnClick(&self, click: TfLBIClick, pt: &windows::Win32::Foundation::POINT, prcarea: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitMenu(&self, pmenu: windows_core::Ref<'_, ITfMenu>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnMenuSelect(&self, wid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPreferredSize(&self, pszdefault: *const windows::Win32::Foundation::SIZE) -> windows_core::Result<windows::Win32::Foundation::SIZE> {
        self.not_implemented()
    }
    fn DrawBitmap(&self, bmwidth: i32, bmheight: i32, dwflags: u32, phbmp: *mut windows::Win32::Graphics::Gdi::HBITMAP, phbmpmask: *mut windows::Win32::Graphics::Gdi::HBITMAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITfLangBarItemButton_Impl for TextServicesContractMock_Impl {
    fn OnClick(&self, click: TfLBIClick, pt: &windows::Win32::Foundation::POINT, prcarea: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitMenu(&self, pmenu: windows_core::Ref<'_, ITfMenu>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnMenuSelect(&self, wid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIcon(&self) -> windows_core::Result<windows::Win32::UI::WindowsAndMessaging::HICON> {
        self.not_implemented()
    }
    fn GetText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITfLangBarItemMgr_Impl for TextServicesContractMock_Impl {
    fn EnumItems(&self) -> windows_core::Result<IEnumTfLangBarItems> {
        self.not_implemented()
    }
    fn GetItem(&self, rguid: *const windows_core::GUID) -> windows_core::Result<ITfLangBarItem> {
        self.not_implemented()
    }
    fn AddItem(&self, punk: windows_core::Ref<'_, ITfLangBarItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveItem(&self, punk: windows_core::Ref<'_, ITfLangBarItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdviseItemSink(&self, punk: windows_core::Ref<'_, ITfLangBarItemSink>, pdwcookie: *mut u32, rguiditem: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnadviseItemSink(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemFloatingRect(&self, dwthreadid: u32, rguid: *const windows_core::GUID) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn GetItemsStatus(&self, ulcount: u32, prgguid: *const windows_core::GUID, pdwstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemNum(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetItems(&self, ulcount: u32, ppitem: windows_core::OutRef<'_, ITfLangBarItem>, pinfo: *mut TF_LANGBARITEMINFO, pdwstatus: *mut u32, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdviseItemsSink(&self, ulcount: u32, ppunk: *const Option<ITfLangBarItemSink>, pguiditem: *const windows_core::GUID, pdwcookie: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnadviseItemsSink(&self, ulcount: u32, pdwcookie: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfLangBarItemSink_Impl for TextServicesContractMock_Impl {
    fn OnUpdate(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfLangBarMgr_Impl for TextServicesContractMock_Impl {
    fn AdviseEventSink(&self, psink: windows_core::Ref<'_, ITfLangBarEventSink>, hwnd: windows::Win32::Foundation::HWND, dwflags: u32, pdwcookie: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnadviseEventSink(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadMarshalInterface(&self, dwthreadid: u32, dwtype: u32, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetThreadLangBarItemMgr(&self, dwthreadid: u32, pplbi: windows_core::OutRef<'_, ITfLangBarItemMgr>, pdwthreadid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputProcessorProfiles(&self, dwthreadid: u32, ppaip: windows_core::OutRef<'_, ITfInputProcessorProfiles>, pdwthreadid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestoreLastFocus(&self, pdwthreadid: *mut u32, fprev: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetModalInput(&self, psink: windows_core::Ref<'_, ITfLangBarEventSink>, dwthreadid: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowFloating(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetShowFloatingStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ITfLanguageProfileNotifySink_Impl for TextServicesContractMock_Impl {
    fn OnLanguageChange(&self, langid: u16) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn OnLanguageChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfMSAAControl_Impl for TextServicesContractMock_Impl {
    fn SystemEnableMSAA(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SystemDisableMSAA(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfMenu_Impl for TextServicesContractMock_Impl {
    fn AddMenuItem(&self, uid: u32, dwflags: u32, hbmp: windows::Win32::Graphics::Gdi::HBITMAP, hbmpmask: windows::Win32::Graphics::Gdi::HBITMAP, pch: &windows_core::PCWSTR, cch: u32, ppmenu: windows_core::OutRef<'_, ITfMenu>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfMessagePump_Impl for TextServicesContractMock_Impl {
    fn PeekMessageA(&self, pmsg: *mut windows::Win32::UI::WindowsAndMessaging::MSG, hwnd: windows::Win32::Foundation::HWND, wmsgfiltermin: u32, wmsgfiltermax: u32, wremovemsg: u32, pfresult: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMessageA(&self, pmsg: *mut windows::Win32::UI::WindowsAndMessaging::MSG, hwnd: windows::Win32::Foundation::HWND, wmsgfiltermin: u32, wmsgfiltermax: u32, pfresult: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PeekMessageW(&self, pmsg: *mut windows::Win32::UI::WindowsAndMessaging::MSG, hwnd: windows::Win32::Foundation::HWND, wmsgfiltermin: u32, wmsgfiltermax: u32, wremovemsg: u32, pfresult: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMessageW(&self, pmsg: *mut windows::Win32::UI::WindowsAndMessaging::MSG, hwnd: windows::Win32::Foundation::HWND, wmsgfiltermin: u32, wmsgfiltermax: u32, pfresult: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfMouseSink_Impl for TextServicesContractMock_Impl {
    fn OnMouseEvent(&self, uedge: u32, uquadrant: u32, dwbtnstatus: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITfMouseTracker_Impl for TextServicesContractMock_Impl {
    fn AdviseMouseSink(&self, range: windows_core::Ref<'_, ITfRange>, psink: windows_core::Ref<'_, ITfMouseSink>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn UnadviseMouseSink(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfMouseTrackerACP_Impl for TextServicesContractMock_Impl {
    fn AdviseMouseSink(&self, range: windows_core::Ref<'_, ITfRangeACP>, psink: windows_core::Ref<'_, ITfMouseSink>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn UnadviseMouseSink(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfPersistentPropertyLoaderACP_Impl for TextServicesContractMock_Impl {
    fn LoadProperty(&self, phdr: *const TF_PERSISTENT_PROPERTY_HEADER_ACP) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
}

impl ITfPreservedKeyNotifySink_Impl for TextServicesContractMock_Impl {
    fn OnUpdated(&self, pprekey: *const TF_PRESERVEDKEY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfProperty_Impl for TextServicesContractMock_Impl {
    fn FindRange(&self, ec: u32, prange: windows_core::Ref<'_, ITfRange>, pprange: windows_core::OutRef<'_, ITfRange>, apos: TfAnchor) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValueStore(&self, ec: u32, prange: windows_core::Ref<'_, ITfRange>, ppropstore: windows_core::Ref<'_, ITfPropertyStore>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValue(&self, ec: u32, prange: windows_core::Ref<'_, ITfRange>, pvarvalue: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self, ec: u32, prange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfReadOnlyProperty_Impl for TextServicesContractMock_Impl {
    fn GetType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn EnumRanges(&self, ec: u32, ppenum: windows_core::OutRef<'_, IEnumTfRanges>, ptargetrange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValue(&self, ec: u32, prange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetContext(&self) -> windows_core::Result<ITfContext> {
        self.not_implemented()
    }
}

impl ITfPropertyStore_Impl for TextServicesContractMock_Impl {
    fn GetType(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetDataType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetData(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn OnTextUpdated(&self, dwflags: u32, prangenew: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Shrink(&self, prangenew: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Divide(&self, prangethis: windows_core::Ref<'_, ITfRange>, prangenew: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<ITfPropertyStore> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ITfPropertyStore> {
        self.not_implemented()
    }
    fn GetPropertyRangeCreator(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Serialize(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ITfQueryEmbedded_Impl for TextServicesContractMock_Impl {
    fn QueryInsertEmbedded(&self, pguidservice: *const windows_core::GUID, pformatetc: *const windows::Win32::System::Com::FORMATETC) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITfRange_Impl for TextServicesContractMock_Impl {
    fn GetText(&self, ec: u32, dwflags: u32, pchtext: windows_core::PWSTR, cchmax: u32, pcch: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetText(&self, ec: u32, dwflags: u32, pchtext: &windows_core::PCWSTR, cch: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFormattedText(&self, ec: u32) -> windows_core::Result<windows::Win32::System::Com::IDataObject> {
        self.not_implemented()
    }
    fn GetEmbedded(&self, ec: u32, rguidservice: *const windows_core::GUID, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn InsertEmbedded(&self, ec: u32, dwflags: u32, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShiftStart(&self, ec: u32, cchreq: i32, pcch: *mut i32, phalt: *const TF_HALTCOND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShiftEnd(&self, ec: u32, cchreq: i32, pcch: *mut i32, phalt: *const TF_HALTCOND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShiftStartToRange(&self, ec: u32, prange: windows_core::Ref<'_, ITfRange>, apos: TfAnchor) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShiftEndToRange(&self, ec: u32, prange: windows_core::Ref<'_, ITfRange>, apos: TfAnchor) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShiftStartRegion(&self, ec: u32, dir: TfShiftDir) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn ShiftEndRegion(&self, ec: u32, dir: TfShiftDir) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsEmpty(&self, ec: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Collapse(&self, ec: u32, apos: TfAnchor) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEqualStart(&self, ec: u32, pwith: windows_core::Ref<'_, ITfRange>, apos: TfAnchor) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsEqualEnd(&self, ec: u32, pwith: windows_core::Ref<'_, ITfRange>, apos: TfAnchor) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CompareStart(&self, ec: u32, pwith: windows_core::Ref<'_, ITfRange>, apos: TfAnchor) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CompareEnd(&self, ec: u32, pwith: windows_core::Ref<'_, ITfRange>, apos: TfAnchor) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AdjustForInsert(&self, ec: u32, cchinsert: u32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetGravity(&self, pgstart: *mut TfGravity, pgend: *mut TfGravity) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGravity(&self, ec: u32, gstart: TfGravity, gend: TfGravity) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ITfRange> {
        self.not_implemented()
    }
    fn GetContext(&self) -> windows_core::Result<ITfContext> {
        self.not_implemented()
    }
}

impl ITfRangeACP_Impl for TextServicesContractMock_Impl {
    fn GetExtent(&self, pacpanchor: *mut i32, pcch: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExtent(&self, acpanchor: i32, cch: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfRangeBackup_Impl for TextServicesContractMock_Impl {
    fn Restore(&self, ec: u32, prange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfReadingInformationUIElement_Impl for TextServicesContractMock_Impl {
    fn GetUpdatedFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetContext(&self) -> windows_core::Result<ITfContext> {
        self.not_implemented()
    }
    fn GetString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetMaxReadingStringLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetErrorIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsVerticalOrderPreferred(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITfReverseConversion_Impl for TextServicesContractMock_Impl {
    fn DoReverseConversion(&self, lpstr: &windows_core::PCWSTR) -> windows_core::Result<ITfReverseConversionList> {
        self.not_implemented()
    }
}

impl ITfReverseConversionList_Impl for TextServicesContractMock_Impl {
    fn GetLength(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetString(&self, uindex: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITfReverseConversionMgr_Impl for TextServicesContractMock_Impl {
    fn GetReverseConversion(&self, langid: u16, guidprofile: *const windows_core::GUID, dwflag: u32) -> windows_core::Result<ITfReverseConversion> {
        self.not_implemented()
    }
}

impl ITfSource_Impl for TextServicesContractMock_Impl {
    fn AdviseSink(&self, riid: *const windows_core::GUID, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn UnadviseSink(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfSourceSingle_Impl for TextServicesContractMock_Impl {
    fn AdviseSingleSink(&self, tid: u32, riid: *const windows_core::GUID, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnadviseSingleSink(&self, tid: u32, riid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfSpeechUIServer_Impl for TextServicesContractMock_Impl {
    fn Initialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowUI(&self, fshow: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateBalloon(&self, style: TfLBBalloonStyle, pch: &windows_core::PCWSTR, cch: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfStatusSink_Impl for TextServicesContractMock_Impl {
    fn OnStatusChange(&self, pic: windows_core::Ref<'_, ITfContext>, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfSystemDeviceTypeLangBarItem_Impl for TextServicesContractMock_Impl {
    fn SetIconMode(&self, dwflags: LANG_BAR_ITEM_ICON_MODE_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIconMode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ITfSystemLangBarItem_Impl for TextServicesContractMock_Impl {
    fn SetIcon(&self, hicon: windows::Win32::UI::WindowsAndMessaging::HICON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTooltipString(&self, pchtooltip: &windows_core::PCWSTR, cch: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfSystemLangBarItemSink_Impl for TextServicesContractMock_Impl {
    fn InitMenu(&self, pmenu: windows_core::Ref<'_, ITfMenu>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnMenuSelect(&self, wid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfSystemLangBarItemText_Impl for TextServicesContractMock_Impl {
    fn SetItemText(&self, pch: &windows_core::PCWSTR, cch: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITfTextEditSink_Impl for TextServicesContractMock_Impl {
    fn OnEndEdit(&self, pic: windows_core::Ref<'_, ITfContext>, ecreadonly: u32, peditrecord: windows_core::Ref<'_, ITfEditRecord>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfTextInputProcessor_Impl for TextServicesContractMock_Impl {
    fn Activate(&self, ptim: windows_core::Ref<'_, ITfThreadMgr>, tid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Deactivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfTextInputProcessorEx_Impl for TextServicesContractMock_Impl {
    fn ActivateEx(&self, ptim: windows_core::Ref<'_, ITfThreadMgr>, tid: u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfTextLayoutSink_Impl for TextServicesContractMock_Impl {
    fn OnLayoutChange(&self, pic: windows_core::Ref<'_, ITfContext>, lcode: TfLayoutCode, pview: windows_core::Ref<'_, ITfContextView>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfThreadFocusSink_Impl for TextServicesContractMock_Impl {
    fn OnSetThreadFocus(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnKillThreadFocus(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfThreadMgr_Impl for TextServicesContractMock_Impl {
    fn Activate(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Deactivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDocumentMgr(&self) -> windows_core::Result<ITfDocumentMgr> {
        self.not_implemented()
    }
    fn EnumDocumentMgrs(&self) -> windows_core::Result<IEnumTfDocumentMgrs> {
        self.not_implemented()
    }
    fn GetFocus(&self) -> windows_core::Result<ITfDocumentMgr> {
        self.not_implemented()
    }
    fn SetFocus(&self, pdimfocus: windows_core::Ref<'_, ITfDocumentMgr>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssociateFocus(&self, hwnd: windows::Win32::Foundation::HWND, pdimnew: windows_core::Ref<'_, ITfDocumentMgr>) -> windows_core::Result<ITfDocumentMgr> {
        self.not_implemented()
    }
    fn IsThreadFocus(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetFunctionProvider(&self, clsid: *const windows_core::GUID) -> windows_core::Result<ITfFunctionProvider> {
        self.not_implemented()
    }
    fn EnumFunctionProviders(&self) -> windows_core::Result<IEnumTfFunctionProviders> {
        self.not_implemented()
    }
    fn GetGlobalCompartment(&self) -> windows_core::Result<ITfCompartmentMgr> {
        self.not_implemented()
    }
}

impl ITfThreadMgr2_Impl for TextServicesContractMock_Impl {
    fn Activate(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Deactivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDocumentMgr(&self) -> windows_core::Result<ITfDocumentMgr> {
        self.not_implemented()
    }
    fn EnumDocumentMgrs(&self) -> windows_core::Result<IEnumTfDocumentMgrs> {
        self.not_implemented()
    }
    fn GetFocus(&self) -> windows_core::Result<ITfDocumentMgr> {
        self.not_implemented()
    }
    fn SetFocus(&self, pdimfocus: windows_core::Ref<'_, ITfDocumentMgr>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsThreadFocus(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetFunctionProvider(&self, clsid: *const windows_core::GUID) -> windows_core::Result<ITfFunctionProvider> {
        self.not_implemented()
    }
    fn EnumFunctionProviders(&self) -> windows_core::Result<IEnumTfFunctionProviders> {
        self.not_implemented()
    }
    fn GetGlobalCompartment(&self) -> windows_core::Result<ITfCompartmentMgr> {
        self.not_implemented()
    }
    fn ActivateEx(&self, ptid: *mut u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActiveFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SuspendKeystrokeHandling(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResumeKeystrokeHandling(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfThreadMgrEventSink_Impl for TextServicesContractMock_Impl {
    fn OnInitDocumentMgr(&self, pdim: windows_core::Ref<'_, ITfDocumentMgr>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnUninitDocumentMgr(&self, pdim: windows_core::Ref<'_, ITfDocumentMgr>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSetFocus(&self, pdimfocus: windows_core::Ref<'_, ITfDocumentMgr>, pdimprevfocus: windows_core::Ref<'_, ITfDocumentMgr>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPushContext(&self, pic: windows_core::Ref<'_, ITfContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPopContext(&self, pic: windows_core::Ref<'_, ITfContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITfThreadMgrEx_Impl for TextServicesContractMock_Impl {
    fn ActivateEx(&self, ptid: *mut u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActiveFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ITfToolTipUIElement_Impl for TextServicesContractMock_Impl {
    fn GetString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITfTransitoryExtensionSink_Impl for TextServicesContractMock_Impl {
    fn OnTransitoryExtensionUpdated(&self, pic: windows_core::Ref<'_, ITfContext>, ecreadonly: u32, presultrange: windows_core::Ref<'_, ITfRange>, pcompositionrange: windows_core::Ref<'_, ITfRange>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITfTransitoryExtensionUIElement_Impl for TextServicesContractMock_Impl {
    fn GetDocumentMgr(&self) -> windows_core::Result<ITfDocumentMgr> {
        self.not_implemented()
    }
}

impl ITfUIElementMgr_Impl for TextServicesContractMock_Impl {
    fn BeginUIElement(&self, pelement: windows_core::Ref<'_, ITfUIElement>, pbshow: *mut windows_core::BOOL, pdwuielementid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateUIElement(&self, dwuielementid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndUIElement(&self, dwuielementid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUIElement(&self, dwuielementid: u32) -> windows_core::Result<ITfUIElement> {
        self.not_implemented()
    }
    fn EnumUIElements(&self) -> windows_core::Result<IEnumTfUIElements> {
        self.not_implemented()
    }
}

impl ITfUIElementSink_Impl for TextServicesContractMock_Impl {
    fn BeginUIElement(&self, dwuielementid: u32, pbshow: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateUIElement(&self, dwuielementid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndUIElement(&self, dwuielementid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIManagerEventSink_Impl for TextServicesContractMock_Impl {
    fn OnWindowOpening(&self, prcbounds: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnWindowOpened(&self, prcbounds: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnWindowUpdating(&self, prcupdatedbounds: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnWindowUpdated(&self, prcupdatedbounds: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnWindowClosing(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnWindowClosed(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVersionInfo_Impl for TextServicesContractMock_Impl {
    fn GetSubcomponentCount(&self, ulsub: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetImplementationID(&self, ulsub: u32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetBuildVersion(&self, ulsub: u32, pdwmajor: *mut u32, pdwminor: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetComponentDescription(&self, ulsub: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetInstanceDescription(&self, ulsub: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

#[test]
fn textservices_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(TextServicesContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAccClientDocMgr>();
            let _ = (interface.vtable().GetDocuments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LookupByHWND)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LookupByPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFocused)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccDictionary>();
            let _ = (interface.vtable().GetLocalizedString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParentTerm)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMnemonicString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LookupMnemonicTerm)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertValueToString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccServerDocMgr>();
            let _ = (interface.vtable().NewDocument)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RevokeDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDocumentFocus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccStore>();
            let _ = (interface.vtable().Register)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unregister)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocuments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LookupByHWND)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LookupByPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDocumentFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFocused)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAnchor>();
            let _ = (interface.vtable().SetGravity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGravity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEqual)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Compare)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Shift)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShiftTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShiftRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetChangeHistoryMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChangeHistory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearChangeHistory)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IClonableWrapper>();
            let _ = (interface.vtable().CloneNewWrapper)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICoCreateLocally>();
            let _ = (interface.vtable().CoCreateLocally)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICoCreatedLocally>();
            let _ = (interface.vtable().LocalInit)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDocWrap>();
            let _ = (interface.vtable().SetDoc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWrappedDoc)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumITfCompositionView>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSpeechCommands>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfCandidates>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfContextViews>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfContexts>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfDisplayAttributeInfo>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfDocumentMgrs>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfFunctionProviders>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfInputProcessorProfiles>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfLangBarItems>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfLanguageProfiles>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfLatticeElements>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfProperties>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfPropertyValue>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfRanges>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTfUIElements>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternalDocWrap>();
            let _ = (interface.vtable().NotifyRevoke)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpeechCommandProvider>();
            let _ = (interface.vtable().EnumSpeechCommands)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextStoreACP>();
            let _ = (interface.vtable().AdviseSink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnadviseSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestLock)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryInsert)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSelection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFormattedText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEmbedded)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryInsertEmbedded)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertEmbedded)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertTextAtSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertEmbeddedAtSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestSupportedAttrs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAttrsAtPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAttrsTransitioningAtPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindNextAttrTransition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RetrieveRequestedAttrs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEndACP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActiveView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetACPFromPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextExt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScreenExt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWnd)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextStoreACP2>();
            let _ = (interface.vtable().AdviseSink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnadviseSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestLock)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryInsert)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSelection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFormattedText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEmbedded)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryInsertEmbedded)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertEmbedded)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertTextAtSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertEmbeddedAtSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestSupportedAttrs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAttrsAtPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAttrsTransitioningAtPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindNextAttrTransition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RetrieveRequestedAttrs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEndACP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActiveView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetACPFromPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextExt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScreenExt)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextStoreACPEx>();
            let _ = (interface.vtable().ScrollToRect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextStoreACPServices>();
            let _ = (interface.vtable().Serialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unserialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ForceLoadProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextStoreACPSink>();
            let _ = (interface.vtable().OnTextChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnSelectionChange)(interface.as_raw());
            let _ = (interface.vtable().OnLayoutChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnStatusChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnAttrsChange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnLockGranted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnStartEditTransaction)(interface.as_raw());
            let _ = (interface.vtable().OnEndEditTransaction)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITextStoreACPSinkEx>();
            let _ = (interface.vtable().OnDisconnect)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITextStoreAnchor>();
            let _ = (interface.vtable().AdviseSink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnadviseSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestLock)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryInsert)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSelection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFormattedText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEmbedded)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertEmbedded)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestSupportedAttrs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAttrsAtPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestAttrsTransitioningAtPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindNextAttrTransition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RetrieveRequestedAttrs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActiveView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAnchorFromPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextExt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScreenExt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWnd)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryInsertEmbedded)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertTextAtSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertEmbeddedAtSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextStoreAnchorEx>();
            let _ = (interface.vtable().ScrollToRect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextStoreAnchorSink>();
            let _ = (interface.vtable().OnTextChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnSelectionChange)(interface.as_raw());
            let _ = (interface.vtable().OnLayoutChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnStatusChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnAttrsChange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnLockGranted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnStartEditTransaction)(interface.as_raw());
            let _ = (interface.vtable().OnEndEditTransaction)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITextStoreSinkAnchorEx>();
            let _ = (interface.vtable().OnDisconnect)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITfActiveLanguageProfileNotifySink>();
            let _ = (interface.vtable().OnActivated)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfCandidateList>();
            let _ = (interface.vtable().EnumCandidates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCandidate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCandidateNum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetResult)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfCandidateListUIElement>();
            let _ = (interface.vtable().GetUpdatedFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocumentMgr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPageIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPageIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentPage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfUIElement>();
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGUID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsShown)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfCandidateListUIElementBehavior>();
            let _ = (interface.vtable().SetSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finalize)(interface.as_raw());
            let _ = (interface.vtable().Abort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITfCandidateString>();
            let _ = (interface.vtable().GetString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIndex)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfCategoryMgr>();
            let _ = (interface.vtable().RegisterCategory)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterCategory)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumCategoriesInItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumItemsInCategory)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindClosestCategory)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterGUIDDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterGUIDDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGUIDDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterGUIDDWORD)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterGUIDDWORD)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGUIDDWORD)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterGUID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGUID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsEqualTfGuidAtom)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfCleanupContextDurationSink>();
            let _ = (interface.vtable().OnStartCleanupContext)(interface.as_raw());
            let _ = (interface.vtable().OnEndCleanupContext)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITfCleanupContextSink>();
            let _ = (interface.vtable().OnCleanupContext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfClientId>();
            let _ = (interface.vtable().GetClientId)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfCompartment>();
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfCompartmentEventSink>();
            let _ = (interface.vtable().OnChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfCompartmentMgr>();
            let _ = (interface.vtable().GetCompartment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearCompartment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumCompartments)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfComposition>();
            let _ = (interface.vtable().GetRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShiftStart)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ShiftEnd)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndComposition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfCompositionSink>();
            let _ = (interface.vtable().OnCompositionTerminated)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfCompositionView>();
            let _ = (interface.vtable().GetOwnerClsid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfConfigureSystemKeystrokeFeed>();
            let _ = (interface.vtable().DisableSystemKeystrokeFeed)(interface.as_raw());
            let _ = (interface.vtable().EnableSystemKeystrokeFeed)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITfContext>();
            let _ = (interface.vtable().RequestEditSession)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InWriteSession)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStart)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEnd)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActiveView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumViews)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAppProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TrackProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocumentMgr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRangeBackup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfContextComposition>();
            let _ = (interface.vtable().StartComposition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumCompositions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindComposition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TakeOwnership)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfContextKeyEventSink>();
            let _ = (interface.vtable().OnKeyDown)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnKeyUp)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnTestKeyDown)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnTestKeyUp)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfContextOwner>();
            let _ = (interface.vtable().GetACPFromPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextExt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScreenExt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttribute)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfContextOwnerCompositionServices>();
            let _ = (interface.vtable().TerminateComposition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfContextOwnerCompositionSink>();
            let _ = (interface.vtable().OnStartComposition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnUpdateComposition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnEndComposition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfContextOwnerServices>();
            let _ = (interface.vtable().OnLayoutChange)(interface.as_raw());
            let _ = (interface.vtable().OnStatusChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnAttributeChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Serialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unserialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ForceLoadProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfContextView>();
            let _ = (interface.vtable().GetRangeFromPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextExt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScreenExt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWnd)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfCreatePropertyStore>();
            let _ = (interface.vtable().IsStoreSerializable)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreatePropertyStore)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfDisplayAttributeInfo>();
            let _ = (interface.vtable().GetGUID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttributeInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAttributeInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITfDisplayAttributeMgr>();
            let _ = (interface.vtable().OnUpdateInfo)(interface.as_raw());
            let _ = (interface.vtable().EnumDisplayAttributeInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayAttributeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfDisplayAttributeNotifySink>();
            let _ = (interface.vtable().OnUpdateInfo)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITfDisplayAttributeProvider>();
            let _ = (interface.vtable().EnumDisplayAttributeInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayAttributeInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfDocumentMgr>();
            let _ = (interface.vtable().CreateContext)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Push)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumContexts)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfEditRecord>();
            let _ = (interface.vtable().GetSelectionStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextAndPropertyUpdates)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfEditSession>();
            let _ = (interface.vtable().DoEditSession)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfEditTransactionSink>();
            let _ = (interface.vtable().OnStartEditTransaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnEndEditTransaction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnAdviseText>();
            let _ = (interface.vtable().OnTextUpdate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnLatticeUpdate)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFunction>();
            let _ = (interface.vtable().GetDisplayName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnBalloon>();
            let _ = (interface.vtable().UpdateBalloon)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnConfigure>();
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnConfigureRegisterEudc>();
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnConfigureRegisterWord>();
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnCustomSpeechCommand>();
            let _ = (interface.vtable().SetSpeechCommandProvider)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnGetLinguisticAlternates>();
            let _ = (interface.vtable().GetAlternates)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnGetPreferredTouchKeyboardLayout>();
            let _ = (interface.vtable().GetLayout)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnGetSAPIObject>();
            let _ = (interface.vtable().Get)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnLMInternal>();
            let _ = (interface.vtable().ProcessLattice)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnLMProcessor>();
            let _ = (interface.vtable().QueryRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryLangID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReconversion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Reconvert)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryKey)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InvokeKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InvokeFunc)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnLangProfileUtil>();
            let _ = (interface.vtable().RegisterActiveProfiles)(interface.as_raw());
            let _ = (interface.vtable().IsProfileAvailableForLang)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnPlayBack>();
            let _ = (interface.vtable().QueryRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Play)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnPropertyUIStatus>();
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStatus)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnReconversion>();
            let _ = (interface.vtable().QueryRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReconversion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Reconvert)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnSearchCandidateProvider>();
            let _ = (interface.vtable().GetSearchCandidates)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetResult)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFnShowHelp>();
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfFunctionProvider>();
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfInputProcessorProfileActivationSink>();
            let _ = (interface.vtable().OnActivated)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfInputProcessorProfileMgr>();
            let _ = (interface.vtable().ActivateProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeactivateProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumProfiles)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseInputProcessor)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActiveProfile)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfInputProcessorProfileSubstituteLayout>();
            let _ = (interface.vtable().GetSubstituteKeyboardLayout)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfInputProcessorProfiles>();
            let _ = (interface.vtable().Register)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unregister)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddLanguageProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveLanguageProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumInputProcessorInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultLanguageProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultLanguageProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ActivateLanguageProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActiveLanguageProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLanguageProfileDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeCurrentLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguageList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumLanguageProfiles)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnableLanguageProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsEnabledLanguageProfile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnableLanguageProfileByDefault)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SubstituteKeyboardLayout)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfInputProcessorProfilesEx>();
            let _ = (interface.vtable().SetLanguageProfileDisplayName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfInputScope>();
            let _ = (interface.vtable().GetInputScopes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPhrase)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRegularExpression)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSRGS)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetXML)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfInputScope2>();
            let _ = (interface.vtable().EnumWordList)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfInsertAtSelection>();
            let _ = (interface.vtable().InsertTextAtSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertEmbeddedAtSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfIntegratableCandidateListUIElement>();
            let _ = (interface.vtable().SetIntegrationStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectionStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnKeyDown)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowCandidateNumbers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FinalizeExactCompositionString)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITfKeyEventSink>();
            let _ = (interface.vtable().OnSetFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnTestKeyDown)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnTestKeyUp)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnKeyDown)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnKeyUp)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnPreservedKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfKeyTraceEventSink>();
            let _ = (interface.vtable().OnKeyTraceDown)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnKeyTraceUp)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfKeystrokeMgr>();
            let _ = (interface.vtable().AdviseKeyEventSink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnadviseKeyEventSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetForeground)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TestKeyDown)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TestKeyUp)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KeyDown)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KeyUp)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreservedKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsPreservedKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreserveKey)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnpreserveKey)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPreservedKeyDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreservedKeyDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SimulatePreservedKey)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfLMLattice>();
            let _ = (interface.vtable().QueryType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumLatticeElements)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfLangBarEventSink>();
            let _ = (interface.vtable().OnSetFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnThreadTerminate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnThreadItemChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnModalInput)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowFloating)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemFloatingRect)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfLangBarItem>();
            let _ = (interface.vtable().GetInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTooltipString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfLangBarItemBalloon>();
            let _ = (interface.vtable().OnClick)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreferredSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBalloonInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfLangBarItemBitmap>();
            let _ = (interface.vtable().OnClick)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreferredSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DrawBitmap)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfLangBarItemBitmapButton>();
            let _ = (interface.vtable().OnClick)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InitMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnMenuSelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreferredSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DrawBitmap)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfLangBarItemButton>();
            let _ = (interface.vtable().OnClick)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InitMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnMenuSelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfLangBarItemMgr>();
            let _ = (interface.vtable().EnumItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AdviseItemSink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnadviseItemSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItemFloatingRect)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemsStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemNum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItems)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AdviseItemsSink)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnadviseItemsSink)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfLangBarItemSink>();
            let _ = (interface.vtable().OnUpdate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfLangBarMgr>();
            let _ = (interface.vtable().AdviseEventSink)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnadviseEventSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadMarshalInterface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetThreadLangBarItemMgr)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputProcessorProfiles)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RestoreLastFocus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetModalInput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowFloating)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetShowFloatingStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfLanguageProfileNotifySink>();
            let _ = (interface.vtable().OnLanguageChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnLanguageChanged)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITfMSAAControl>();
            let _ = (interface.vtable().SystemEnableMSAA)(interface.as_raw());
            let _ = (interface.vtable().SystemDisableMSAA)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITfMenu>();
            let _ = (interface.vtable().AddMenuItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfMessagePump>();
            let _ = (interface.vtable().PeekMessageA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMessageA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PeekMessageW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMessageW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfMouseSink>();
            let _ = (interface.vtable().OnMouseEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfMouseTracker>();
            let _ = (interface.vtable().AdviseMouseSink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnadviseMouseSink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfMouseTrackerACP>();
            let _ = (interface.vtable().AdviseMouseSink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnadviseMouseSink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfPersistentPropertyLoaderACP>();
            let _ = (interface.vtable().LoadProperty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfPreservedKeyNotifySink>();
            let _ = (interface.vtable().OnUpdated)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfProperty>();
            let _ = (interface.vtable().FindRange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValueStore)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfReadOnlyProperty>();
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumRanges)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfPropertyStore>();
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnTextUpdated)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Shrink)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Divide)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyRangeCreator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Serialize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfQueryEmbedded>();
            let _ = (interface.vtable().QueryInsertEmbedded)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfRange>();
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFormattedText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEmbedded)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertEmbedded)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShiftStart)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShiftEnd)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShiftStartToRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShiftEndToRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShiftStartRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShiftEndRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsEmpty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Collapse)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsEqualStart)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsEqualEnd)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CompareStart)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CompareEnd)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AdjustForInsert)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGravity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGravity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfRangeACP>();
            let _ = (interface.vtable().GetExtent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExtent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfRangeBackup>();
            let _ = (interface.vtable().Restore)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfReadingInformationUIElement>();
            let _ = (interface.vtable().GetUpdatedFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxReadingStringLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetErrorIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsVerticalOrderPreferred)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfReverseConversion>();
            let _ = (interface.vtable().DoReverseConversion)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfReverseConversionList>();
            let _ = (interface.vtable().GetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetString)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfReverseConversionMgr>();
            let _ = (interface.vtable().GetReverseConversion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfSource>();
            let _ = (interface.vtable().AdviseSink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnadviseSink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfSourceSingle>();
            let _ = (interface.vtable().AdviseSingleSink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnadviseSingleSink)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfSpeechUIServer>();
            let _ = (interface.vtable().Initialize)(interface.as_raw());
            let _ = (interface.vtable().ShowUI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateBalloon)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfStatusSink>();
            let _ = (interface.vtable().OnStatusChange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfSystemDeviceTypeLangBarItem>();
            let _ = (interface.vtable().SetIconMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIconMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfSystemLangBarItem>();
            let _ = (interface.vtable().SetIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTooltipString)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfSystemLangBarItemSink>();
            let _ = (interface.vtable().InitMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnMenuSelect)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfSystemLangBarItemText>();
            let _ = (interface.vtable().SetItemText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfTextEditSink>();
            let _ = (interface.vtable().OnEndEdit)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfTextInputProcessor>();
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Deactivate)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITfTextInputProcessorEx>();
            let _ = (interface.vtable().ActivateEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfTextLayoutSink>();
            let _ = (interface.vtable().OnLayoutChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfThreadFocusSink>();
            let _ = (interface.vtable().OnSetThreadFocus)(interface.as_raw());
            let _ = (interface.vtable().OnKillThreadFocus)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITfThreadMgr>();
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Deactivate)(interface.as_raw());
            let _ = (interface.vtable().CreateDocumentMgr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumDocumentMgrs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AssociateFocus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsThreadFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionProvider)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumFunctionProviders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGlobalCompartment)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfThreadMgr2>();
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Deactivate)(interface.as_raw());
            let _ = (interface.vtable().CreateDocumentMgr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumDocumentMgrs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsThreadFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFunctionProvider)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumFunctionProviders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGlobalCompartment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActivateEx)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActiveFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SuspendKeystrokeHandling)(interface.as_raw());
            let _ = (interface.vtable().ResumeKeystrokeHandling)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITfThreadMgrEventSink>();
            let _ = (interface.vtable().OnInitDocumentMgr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnUninitDocumentMgr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnSetFocus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnPushContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnPopContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfThreadMgrEx>();
            let _ = (interface.vtable().ActivateEx)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActiveFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfToolTipUIElement>();
            let _ = (interface.vtable().GetString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfTransitoryExtensionSink>();
            let _ = (interface.vtable().OnTransitoryExtensionUpdated)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfTransitoryExtensionUIElement>();
            let _ = (interface.vtable().GetDocumentMgr)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfUIElementMgr>();
            let _ = (interface.vtable().BeginUIElement)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateUIElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndUIElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUIElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumUIElements)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITfUIElementSink>();
            let _ = (interface.vtable().BeginUIElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateUIElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndUIElement)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIManagerEventSink>();
            let _ = (interface.vtable().OnWindowOpening)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnWindowOpened)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnWindowUpdating)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnWindowUpdated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnWindowClosing)(interface.as_raw());
            let _ = (interface.vtable().OnWindowClosed)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IVersionInfo>();
            let _ = (interface.vtable().GetSubcomponentCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetImplementationID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBuildVersion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetComponentDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInstanceDescription)(interface.as_raw(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        622,
        "every cataloged Windows.Win32.UI.TextServices COM method and required base vtable slot was dispatched"
    );
}
