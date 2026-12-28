#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Media::Speech::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IEnumSpObjectTokens,
    ISpAudio,
    ISpStreamFormat,
    IStream,
    ISequentialStream,
    ISpCFGInterpreter,
    ISpCFGInterpreterSite,
    ISpContainerLexicon,
    ISpLexicon,
    ISpDataKey,
    ISpDisplayAlternates,
    ISpEnginePronunciation,
    ISpErrorLog,
    ISpEventSink,
    ISpEventSource,
    ISpNotifySource,
    ISpEventSource2,
    ISpGramCompBackend,
    ISpGrammarBuilder,
    ISpGrammarBuilder2,
    ISpGrammarCompiler,
    ISpITNProcessor,
    ISpMMSysAudio,
    ISpNotifySink,
    ISpNotifyTranslator,
    ISpObjectToken,
    ISpObjectTokenCategory,
    ISpObjectTokenEnumBuilder,
    ISpObjectTokenInit,
    ISpObjectWithToken,
    ISpPhoneConverter,
    ISpPhoneticAlphabetConverter,
    ISpPhoneticAlphabetSelection,
    ISpPhrase,
    ISpPhrase2,
    ISpPhraseAlt,
    ISpPhraseBuilder,
    ISpPrivateEngineCallEx,
    ISpProperties,
    ISpRecoContext,
    ISpRecoContext2,
    ISpRecoGrammar,
    ISpRecoGrammar2,
    ISpRecoResult,
    ISpRecoResult2,
    ISpRecognizer,
    ISpRecognizer2,
    ISpRegDataKey,
    ISpResourceManager,
    IServiceProvider,
    ISpSRAlternates,
    ISpSRAlternates2,
    ISpSREngine,
    ISpSREngine2,
    ISpSREngineSite,
    ISpSREngineSite2,
    ISpSerializeState,
    ISpShortcut,
    ISpStream,
    ISpStreamFormatConverter,
    ISpTTSEngine,
    ISpTTSEngineSite,
    ISpTaskManager,
    ISpThreadControl,
    ISpTokenUI,
    ISpTranscript,
    ISpVoice,
    ISpXMLRecoResult,
    ISpeechAudio,
    ISpeechBaseStream,
    IDispatch,
    ISpeechAudioBufferInfo,
    ISpeechAudioFormat,
    ISpeechAudioStatus,
    ISpeechCustomStream,
    ISpeechDataKey,
    ISpeechFileStream,
    ISpeechGrammarRule,
    ISpeechGrammarRuleState,
    ISpeechGrammarRuleStateTransition,
    ISpeechGrammarRuleStateTransitions,
    ISpeechGrammarRules,
    ISpeechLexicon,
    ISpeechLexiconPronunciation,
    ISpeechLexiconPronunciations,
    ISpeechLexiconWord,
    ISpeechLexiconWords,
    ISpeechMMSysAudio,
    ISpeechMemoryStream,
    ISpeechObjectToken,
    ISpeechObjectTokenCategory,
    ISpeechObjectTokens,
    ISpeechPhoneConverter,
    ISpeechPhraseAlternate,
    ISpeechPhraseAlternates,
    ISpeechPhraseElement,
    ISpeechPhraseElements,
    ISpeechPhraseInfo,
    ISpeechPhraseInfoBuilder,
    ISpeechPhraseProperties,
    ISpeechPhraseProperty,
    ISpeechPhraseReplacement,
    ISpeechPhraseReplacements,
    ISpeechPhraseRule,
    ISpeechPhraseRules,
    ISpeechRecoContext,
    ISpeechRecoGrammar,
    ISpeechRecoResult,
    ISpeechRecoResult2,
    ISpeechRecoResultDispatch,
    ISpeechRecoResultTimes,
    ISpeechRecognizer,
    ISpeechRecognizerStatus,
    ISpeechResourceLoader,
    ISpeechTextSelectionInformation,
    ISpeechVoice,
    ISpeechVoiceStatus,
    ISpeechWaveFormatEx,
    ISpeechXMLRecoResult,
    _ISpPrivateEngineCall
)]
#[derive(Default)]
struct SpeechContractMock {
    invocations: AtomicUsize,
}

impl SpeechContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_istream!(SpeechContractMock_Impl);
impl_com_contract_isequentialstream!(SpeechContractMock_Impl);
impl_com_contract_idispatch!(SpeechContractMock_Impl);

impl IEnumSpObjectTokens_Impl for SpeechContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        pelt: windows_core::OutRef<'_, ISpObjectToken>,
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
    fn Clone(&self) -> windows_core::Result<IEnumSpObjectTokens> {
        self.not_implemented()
    }
    fn Item(&self, index: u32) -> windows_core::Result<ISpObjectToken> {
        self.not_implemented()
    }
    fn GetCount(&self, pcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpAudio_Impl for SpeechContractMock_Impl {
    fn SetState(&self, newstate: SPAUDIOSTATE, ullreserved: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFormat(
        &self,
        rguidfmtid: *const windows_core::GUID,
        pwaveformatex: *const windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self, pstatus: *mut SPAUDIOSTATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBufferInfo(&self, pbuffinfo: *const SPAUDIOBUFFERINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBufferInfo(&self, pbuffinfo: *mut SPAUDIOBUFFERINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultFormat(
        &self,
        pformatid: *mut windows_core::GUID,
        ppcomemwaveformatex: *mut *mut windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventHandle(&self) -> windows::Win32::Foundation::HANDLE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetVolumeLevel(&self, plevel: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVolumeLevel(&self, level: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBufferNotifySize(&self, pcbsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBufferNotifySize(&self, cbsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpStreamFormat_Impl for SpeechContractMock_Impl {
    fn GetFormat(
        &self,
        pguidformatid: *const windows_core::GUID,
    ) -> windows_core::Result<*mut windows::Win32::Media::Audio::WAVEFORMATEX> {
        self.not_implemented()
    }
}

impl ISpCFGInterpreter_Impl for SpeechContractMock_Impl {
    fn InitGrammar(
        &self,
        pszgrammarname: &windows_core::PCWSTR,
        pvgrammardata: *const *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Interpret(
        &self,
        pphrase: windows_core::Ref<'_, ISpPhraseBuilder>,
        ulfirstelement: u32,
        ulcountofelements: u32,
        psite: windows_core::Ref<'_, ISpCFGInterpreterSite>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpCFGInterpreterSite_Impl for SpeechContractMock_Impl {
    fn AddTextReplacement(&self, preplace: *const SPPHRASEREPLACEMENT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddProperty(&self, pproperty: *const SPPHRASEPROPERTY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResourceValue(
        &self,
        pszresourcename: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ISpContainerLexicon_Impl for SpeechContractMock_Impl {
    fn AddLexicon(
        &self,
        paddlexicon: windows_core::Ref<'_, ISpLexicon>,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpLexicon_Impl for SpeechContractMock_Impl {
    fn GetPronunciations(
        &self,
        pszword: &windows_core::PCWSTR,
        langid: u16,
        dwflags: u32,
        pwordpronunciationlist: *mut SPWORDPRONUNCIATIONLIST,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPronunciation(
        &self,
        pszword: &windows_core::PCWSTR,
        langid: u16,
        epartofspeech: SPPARTOFSPEECH,
        pszpronunciation: *const u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemovePronunciation(
        &self,
        pszword: &windows_core::PCWSTR,
        langid: u16,
        epartofspeech: SPPARTOFSPEECH,
        pszpronunciation: *const u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGeneration(&self, pdwgeneration: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGenerationChange(
        &self,
        dwflags: u32,
        pdwgeneration: *mut u32,
        pwordlist: *mut SPWORDLIST,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWords(
        &self,
        dwflags: u32,
        pdwgeneration: *mut u32,
        pdwcookie: *mut u32,
        pwordlist: *mut SPWORDLIST,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpDataKey_Impl for SpeechContractMock_Impl {
    fn SetData(
        &self,
        pszvaluename: &windows_core::PCWSTR,
        cbdata: u32,
        pdata: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetData(
        &self,
        pszvaluename: &windows_core::PCWSTR,
        pcbdata: *mut u32,
        pdata: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStringValue(
        &self,
        pszvaluename: &windows_core::PCWSTR,
        pszvalue: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStringValue(
        &self,
        pszvaluename: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetDWORD(
        &self,
        pszvaluename: &windows_core::PCWSTR,
        dwvalue: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDWORD(
        &self,
        pszvaluename: &windows_core::PCWSTR,
        pdwvalue: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenKey(&self, pszsubkeyname: &windows_core::PCWSTR) -> windows_core::Result<ISpDataKey> {
        self.not_implemented()
    }
    fn CreateKey(&self, pszsubkey: &windows_core::PCWSTR) -> windows_core::Result<ISpDataKey> {
        self.not_implemented()
    }
    fn DeleteKey(&self, pszsubkey: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteValue(&self, pszvaluename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumKeys(&self, index: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn EnumValues(&self, index: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ISpDisplayAlternates_Impl for SpeechContractMock_Impl {
    fn GetDisplayAlternates(
        &self,
        pphrase: *const SPDISPLAYPHRASE,
        crequestcount: u32,
        ppcomemphrases: *mut *mut SPDISPLAYPHRASE,
        pcphrasesreturned: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFullStopTrailSpace(&self, ultrailspace: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpEnginePronunciation_Impl for SpeechContractMock_Impl {
    fn Normalize(
        &self,
        pszword: &windows_core::PCWSTR,
        pszleftcontext: &windows_core::PCWSTR,
        pszrightcontext: &windows_core::PCWSTR,
        langid: u16,
        pnormalizationlist: *mut SPNORMALIZATIONLIST,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPronunciations(
        &self,
        pszword: &windows_core::PCWSTR,
        pszleftcontext: &windows_core::PCWSTR,
        pszrightcontext: &windows_core::PCWSTR,
        langid: u16,
        penginepronunciationlist: *mut SPWORDPRONUNCIATIONLIST,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpErrorLog_Impl for SpeechContractMock_Impl {
    fn AddError(
        &self,
        llinenumber: i32,
        hr: windows_core::HRESULT,
        pszdescription: &windows_core::PCWSTR,
        pszhelpfile: &windows_core::PCWSTR,
        dwhelpcontext: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpEventSink_Impl for SpeechContractMock_Impl {
    fn AddEvents(&self, peventarray: *const SPEVENT, ulcount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventInterest(&self, pulleventinterest: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpEventSource_Impl for SpeechContractMock_Impl {
    fn SetInterest(
        &self,
        ulleventinterest: u64,
        ullqueuedinterest: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEvents(
        &self,
        ulcount: u32,
        peventarray: *mut SPEVENT,
        pulfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInfo(&self, pinfo: *mut SPEVENTSOURCEINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpNotifySource_Impl for SpeechContractMock_Impl {
    fn SetNotifySink(
        &self,
        pnotifysink: windows_core::Ref<'_, ISpNotifySink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNotifyWindowMessage(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        msg: u32,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNotifyCallbackFunction(
        &self,
        pfncallback: *mut SPNOTIFYCALLBACK,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNotifyCallbackInterface(
        &self,
        pspcallback: windows_core::Ref<'_, ISpNotifyCallback>,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNotifyWin32Event(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForNotifyEvent(&self, dwmilliseconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotifyEventHandle(&self) -> windows::Win32::Foundation::HANDLE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ISpEventSource2_Impl for SpeechContractMock_Impl {
    fn GetEventsEx(
        &self,
        ulcount: u32,
        peventarray: *mut SPEVENTEX,
        pulfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpGramCompBackend_Impl for SpeechContractMock_Impl {
    fn SetSaveObjects(
        &self,
        pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        perrorlog: windows_core::Ref<'_, ISpErrorLog>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitFromBinaryGrammar(
        &self,
        pbinarydata: *const SPBINARYGRAMMAR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpGrammarBuilder_Impl for SpeechContractMock_Impl {
    fn ResetGrammar(&self, newlanguage: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRule(
        &self,
        pszrulename: &windows_core::PCWSTR,
        dwruleid: u32,
        dwattributes: u32,
        fcreateifnotexist: windows_core::BOOL,
        phinitialstate: *mut SPSTATEHANDLE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearRule(&self, hstate: SPSTATEHANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateNewState(
        &self,
        hstate: SPSTATEHANDLE,
        phstate: *mut SPSTATEHANDLE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddWordTransition(
        &self,
        hfromstate: SPSTATEHANDLE,
        htostate: SPSTATEHANDLE,
        psz: &windows_core::PCWSTR,
        pszseparators: &windows_core::PCWSTR,
        ewordtype: SPGRAMMARWORDTYPE,
        weight: f32,
        ppropinfo: *const SPPROPERTYINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRuleTransition(
        &self,
        hfromstate: SPSTATEHANDLE,
        htostate: SPSTATEHANDLE,
        hrule: SPSTATEHANDLE,
        weight: f32,
        ppropinfo: *const SPPROPERTYINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddResource(
        &self,
        hrulestate: SPSTATEHANDLE,
        pszresourcename: &windows_core::PCWSTR,
        pszresourcevalue: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(&self, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpGrammarBuilder2_Impl for SpeechContractMock_Impl {
    fn AddTextSubset(
        &self,
        hfromstate: SPSTATEHANDLE,
        htostate: SPSTATEHANDLE,
        psz: &windows_core::PCWSTR,
        ematchmode: SPMATCHINGMODE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPhoneticAlphabet(&self, phoneticalphabet: PHONETICALPHABET) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpGrammarCompiler_Impl for SpeechContractMock_Impl {
    fn CompileStream(
        &self,
        psource: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        pdest: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        pheader: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        preserved: windows_core::Ref<'_, windows_core::IUnknown>,
        perrorlog: windows_core::Ref<'_, ISpErrorLog>,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpITNProcessor_Impl for SpeechContractMock_Impl {
    fn LoadITNGrammar(&self, pszclsid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ITNPhrase(
        &self,
        pphrase: windows_core::Ref<'_, ISpPhraseBuilder>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpMMSysAudio_Impl for SpeechContractMock_Impl {
    fn GetDeviceId(&self, pudeviceid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDeviceId(&self, udeviceid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMMHandle(&self, phandle: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLineId(&self, pulineid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLineId(&self, ulineid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpNotifySink_Impl for SpeechContractMock_Impl {
    fn Notify(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpNotifyTranslator_Impl for SpeechContractMock_Impl {
    fn InitWindowMessage(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        msg: u32,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitCallback(
        &self,
        pfncallback: *mut SPNOTIFYCALLBACK,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitSpNotifyCallback(
        &self,
        pspcallback: windows_core::Ref<'_, ISpNotifyCallback>,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitWin32Event(
        &self,
        hevent: windows::Win32::Foundation::HANDLE,
        fclosehandleonrelease: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Wait(&self, dwmilliseconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventHandle(&self) -> windows::Win32::Foundation::HANDLE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ISpObjectToken_Impl for SpeechContractMock_Impl {
    fn SetId(
        &self,
        pszcategoryid: &windows_core::PCWSTR,
        psztokenid: &windows_core::PCWSTR,
        fcreateifnotexist: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetCategory(&self) -> windows_core::Result<ISpObjectTokenCategory> {
        self.not_implemented()
    }
    fn CreateInstance(
        &self,
        punkouter: windows_core::Ref<'_, windows_core::IUnknown>,
        dwclscontext: u32,
        riid: *const windows_core::GUID,
        ppvobject: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStorageFileName(
        &self,
        clsidcaller: *const windows_core::GUID,
        pszvaluename: &windows_core::PCWSTR,
        pszfilenamespecifier: &windows_core::PCWSTR,
        nfolder: u32,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn RemoveStorageFileName(
        &self,
        clsidcaller: *const windows_core::GUID,
        pszkeyname: &windows_core::PCWSTR,
        fdeletefile: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, pclsidcaller: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsUISupported(
        &self,
        psztypeofui: &windows_core::PCWSTR,
        pvextradata: *mut core::ffi::c_void,
        cbextradata: u32,
        punkobject: windows_core::Ref<'_, windows_core::IUnknown>,
        pfsupported: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayUI(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        psztitle: &windows_core::PCWSTR,
        psztypeofui: &windows_core::PCWSTR,
        pvextradata: *mut core::ffi::c_void,
        cbextradata: u32,
        punkobject: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MatchesAttributes(
        &self,
        pszattributes: &windows_core::PCWSTR,
        pfmatches: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpObjectTokenCategory_Impl for SpeechContractMock_Impl {
    fn SetId(
        &self,
        pszcategoryid: &windows_core::PCWSTR,
        fcreateifnotexist: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetDataKey(&self, spdkl: SPDATAKEYLOCATION) -> windows_core::Result<ISpDataKey> {
        self.not_implemented()
    }
    fn EnumTokens(
        &self,
        pzsreqattribs: &windows_core::PCWSTR,
        pszoptattribs: &windows_core::PCWSTR,
    ) -> windows_core::Result<IEnumSpObjectTokens> {
        self.not_implemented()
    }
    fn SetDefaultTokenId(&self, psztokenid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultTokenId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ISpObjectTokenEnumBuilder_Impl for SpeechContractMock_Impl {
    fn SetAttribs(
        &self,
        pszreqattribs: &windows_core::PCWSTR,
        pszoptattribs: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTokens(
        &self,
        ctokens: u32,
        ptoken: *const Option<ISpObjectToken>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTokensFromDataKey(
        &self,
        pdatakey: windows_core::Ref<'_, ISpDataKey>,
        pszsubkey: &windows_core::PCWSTR,
        pszcategoryid: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTokensFromTokenEnum(
        &self,
        ptokenenum: windows_core::Ref<'_, IEnumSpObjectTokens>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Sort(&self, psztokenidtolistfirst: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpObjectTokenInit_Impl for SpeechContractMock_Impl {
    fn InitFromDataKey(
        &self,
        pszcategoryid: &windows_core::PCWSTR,
        psztokenid: &windows_core::PCWSTR,
        pdatakey: windows_core::Ref<'_, ISpDataKey>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpObjectWithToken_Impl for SpeechContractMock_Impl {
    fn SetObjectToken(
        &self,
        ptoken: windows_core::Ref<'_, ISpObjectToken>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectToken(&self) -> windows_core::Result<ISpObjectToken> {
        self.not_implemented()
    }
}

impl ISpPhoneConverter_Impl for SpeechContractMock_Impl {
    fn PhoneToId(&self, pszphone: &windows_core::PCWSTR) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn IdToPhone(
        &self,
        pid: *const u16,
        pszphone: windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpPhoneticAlphabetConverter_Impl for SpeechContractMock_Impl {
    fn GetLangId(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn SetLangId(&self, langid: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SAPI2UPS(
        &self,
        pszsapiid: *const u16,
        pszupsid: *mut u16,
        cmaxlength: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UPS2SAPI(
        &self,
        pszupsid: *const u16,
        pszsapiid: *mut u16,
        cmaxlength: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxConvertLength(
        &self,
        csrclength: u32,
        bsapi2ups: windows_core::BOOL,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ISpPhoneticAlphabetSelection_Impl for SpeechContractMock_Impl {
    fn IsAlphabetUPS(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetAlphabetToUPS(&self, fforceups: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpPhrase_Impl for SpeechContractMock_Impl {
    fn GetPhrase(&self) -> windows_core::Result<*mut SPPHRASE> {
        self.not_implemented()
    }
    fn GetSerializedPhrase(&self) -> windows_core::Result<*mut SPSERIALIZEDPHRASE> {
        self.not_implemented()
    }
    fn GetText(
        &self,
        ulstart: u32,
        ulcount: u32,
        fusetextreplacements: windows_core::BOOL,
        ppszcomemtext: *mut windows_core::PWSTR,
        pbdisplayattributes: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Discard(&self, dwvaluetypes: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpPhrase2_Impl for SpeechContractMock_Impl {
    fn GetXMLResult(
        &self,
        ppszcomemxmlresult: *mut windows_core::PWSTR,
        options: SPXMLRESULTOPTIONS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetXMLErrorInfo(
        &self,
        psemanticerrorinfo: *mut SPSEMANTICERRORINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAudio(
        &self,
        ulstartelement: u32,
        celements: u32,
    ) -> windows_core::Result<ISpStreamFormat> {
        self.not_implemented()
    }
}

impl ISpPhraseAlt_Impl for SpeechContractMock_Impl {
    fn GetAltInfo(
        &self,
        ppparent: windows_core::OutRef<'_, ISpPhrase>,
        pulstartelementinparent: *mut u32,
        pcelementsinparent: *mut u32,
        pcelementsinalt: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpPhraseBuilder_Impl for SpeechContractMock_Impl {
    fn InitFromPhrase(&self, pphrase: *const SPPHRASE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitFromSerializedPhrase(
        &self,
        pphrase: *const SPSERIALIZEDPHRASE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddElements(
        &self,
        celements: u32,
        pelement: *const SPPHRASEELEMENT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRules(
        &self,
        hparent: SPPHRASERULEHANDLE,
        prule: *const SPPHRASERULE,
    ) -> windows_core::Result<SPPHRASERULEHANDLE> {
        self.not_implemented()
    }
    fn AddProperties(
        &self,
        hparent: SPPHRASEPROPERTYHANDLE,
        pproperty: *const SPPHRASEPROPERTY,
    ) -> windows_core::Result<SPPHRASEPROPERTYHANDLE> {
        self.not_implemented()
    }
    fn AddReplacements(
        &self,
        creplacements: u32,
        preplacements: *const SPPHRASEREPLACEMENT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpPrivateEngineCallEx_Impl for SpeechContractMock_Impl {
    fn CallEngineSynchronize(
        &self,
        pinframe: *const core::ffi::c_void,
        ulinframesize: u32,
        ppcomemoutframe: *mut *mut core::ffi::c_void,
        puloutframesize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CallEngineImmediate(
        &self,
        pinframe: *const core::ffi::c_void,
        ulinframesize: u32,
        ppcomemoutframe: *mut *mut core::ffi::c_void,
        puloutframesize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpProperties_Impl for SpeechContractMock_Impl {
    fn SetPropertyNum(
        &self,
        pname: &windows_core::PCWSTR,
        lvalue: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyNum(
        &self,
        pname: &windows_core::PCWSTR,
        plvalue: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPropertyString(
        &self,
        pname: &windows_core::PCWSTR,
        pvalue: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyString(
        &self,
        pname: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ISpRecoContext_Impl for SpeechContractMock_Impl {
    fn GetRecognizer(&self) -> windows_core::Result<ISpRecognizer> {
        self.not_implemented()
    }
    fn CreateGrammar(&self, ullgrammarid: u64) -> windows_core::Result<ISpRecoGrammar> {
        self.not_implemented()
    }
    fn GetStatus(&self, pstatus: *mut SPRECOCONTEXTSTATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxAlternates(&self, pcalternates: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMaxAlternates(&self, calternates: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAudioOptions(
        &self,
        options: SPAUDIOOPTIONS,
        paudioformatid: *const windows_core::GUID,
        pwaveformatex: *const windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAudioOptions(
        &self,
        poptions: *mut SPAUDIOOPTIONS,
        paudioformatid: *mut windows_core::GUID,
        ppcomemwfex: *mut *mut windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeserializeResult(
        &self,
        pserializedresult: *const SPSERIALIZEDRESULT,
    ) -> windows_core::Result<ISpRecoResult> {
        self.not_implemented()
    }
    fn Bookmark(
        &self,
        options: SPBOOKMARKOPTIONS,
        ullstreamposition: u64,
        lparamevent: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAdaptationData(
        &self,
        padaptationdata: &windows_core::PCWSTR,
        cch: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVoice(
        &self,
        pvoice: windows_core::Ref<'_, ISpVoice>,
        fallowformatchanges: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVoice(&self) -> windows_core::Result<ISpVoice> {
        self.not_implemented()
    }
    fn SetVoicePurgeEvent(&self, ulleventinterest: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVoicePurgeEvent(&self, pulleventinterest: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetContextState(&self, econtextstate: SPCONTEXTSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextState(&self, pecontextstate: *mut SPCONTEXTSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpRecoContext2_Impl for SpeechContractMock_Impl {
    fn SetGrammarOptions(&self, egrammaroptions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGrammarOptions(&self, pegrammaroptions: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAdaptationData2(
        &self,
        padaptationdata: &windows_core::PCWSTR,
        cch: u32,
        ptopicname: &windows_core::PCWSTR,
        eadaptationsettings: u32,
        erelevance: SPADAPTATIONRELEVANCE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpRecoGrammar_Impl for SpeechContractMock_Impl {
    fn GetGrammarId(&self, pullgrammarid: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecoContext(&self) -> windows_core::Result<ISpRecoContext> {
        self.not_implemented()
    }
    fn LoadCmdFromFile(
        &self,
        pszfilename: &windows_core::PCWSTR,
        options: SPLOADOPTIONS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadCmdFromObject(
        &self,
        rcid: *const windows_core::GUID,
        pszgrammarname: &windows_core::PCWSTR,
        options: SPLOADOPTIONS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadCmdFromResource(
        &self,
        hmodule: windows::Win32::Foundation::HMODULE,
        pszresourcename: &windows_core::PCWSTR,
        pszresourcetype: &windows_core::PCWSTR,
        wlanguage: u16,
        options: SPLOADOPTIONS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadCmdFromMemory(
        &self,
        pgrammar: *const SPBINARYGRAMMAR,
        options: SPLOADOPTIONS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadCmdFromProprietaryGrammar(
        &self,
        rguidparam: *const windows_core::GUID,
        pszstringparam: &windows_core::PCWSTR,
        pvdataprarm: *const core::ffi::c_void,
        cbdatasize: u32,
        options: SPLOADOPTIONS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRuleState(
        &self,
        pszname: &windows_core::PCWSTR,
        preserved: *mut core::ffi::c_void,
        newstate: SPRULESTATE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRuleIdState(&self, ulruleid: u32, newstate: SPRULESTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadDictation(
        &self,
        psztopicname: &windows_core::PCWSTR,
        options: SPLOADOPTIONS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnloadDictation(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDictationState(&self, newstate: SPRULESTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWordSequenceData(
        &self,
        ptext: &windows_core::PCWSTR,
        cchtext: u32,
        pinfo: *const SPTEXTSELECTIONINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextSelection(&self, pinfo: *const SPTEXTSELECTIONINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPronounceable(
        &self,
        pszword: &windows_core::PCWSTR,
        pwordpronounceable: *mut SPWORDPRONOUNCEABLE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGrammarState(&self, egrammarstate: SPGRAMMARSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveCmd(
        &self,
        pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        ppszcomemerrortext: *mut windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGrammarState(&self, pegrammarstate: *mut SPGRAMMARSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpRecoGrammar2_Impl for SpeechContractMock_Impl {
    fn GetRules(
        &self,
        ppcomemrules: *mut *mut SPRULE,
        punumrules: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadCmdFromFile2(
        &self,
        pszfilename: &windows_core::PCWSTR,
        options: SPLOADOPTIONS,
        pszsharinguri: &windows_core::PCWSTR,
        pszbaseuri: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadCmdFromMemory2(
        &self,
        pgrammar: *const SPBINARYGRAMMAR,
        options: SPLOADOPTIONS,
        pszsharinguri: &windows_core::PCWSTR,
        pszbaseuri: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRulePriority(
        &self,
        pszrulename: &windows_core::PCWSTR,
        ulruleid: u32,
        nrulepriority: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRuleWeight(
        &self,
        pszrulename: &windows_core::PCWSTR,
        ulruleid: u32,
        flweight: f32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDictationWeight(&self, flweight: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGrammarLoader(
        &self,
        ploader: windows_core::Ref<'_, ISpeechResourceLoader>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSMLSecurityManager(
        &self,
        psmlsecuritymanager: windows_core::Ref<
            '_,
            windows::Win32::System::Com::Urlmon::IInternetSecurityManager,
        >,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpRecoResult_Impl for SpeechContractMock_Impl {
    fn GetResultTimes(&self, ptimes: *mut SPRECORESULTTIMES) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAlternates(
        &self,
        ulstartelement: u32,
        celements: u32,
        ulrequestcount: u32,
        ppphrases: *mut Option<ISpPhraseAlt>,
        pcphrasesreturned: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAudio(
        &self,
        ulstartelement: u32,
        celements: u32,
    ) -> windows_core::Result<ISpStreamFormat> {
        self.not_implemented()
    }
    fn SpeakAudio(
        &self,
        ulstartelement: u32,
        celements: u32,
        dwflags: u32,
        pulstreamnumber: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Serialize(
        &self,
        ppcomemserializedresult: *mut *mut SPSERIALIZEDRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScaleAudio(
        &self,
        paudioformatid: *const windows_core::GUID,
        pwaveformatex: *const windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecoContext(&self) -> windows_core::Result<ISpRecoContext> {
        self.not_implemented()
    }
}

impl ISpRecoResult2_Impl for SpeechContractMock_Impl {
    fn CommitAlternate(
        &self,
        pphrasealt: windows_core::Ref<'_, ISpPhraseAlt>,
    ) -> windows_core::Result<ISpRecoResult> {
        self.not_implemented()
    }
    fn CommitText(
        &self,
        ulstartelement: u32,
        celements: u32,
        pszcorrecteddata: &windows_core::PCWSTR,
        ecommitflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextFeedback(
        &self,
        pszfeedback: &windows_core::PCWSTR,
        fsuccessful: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpRecognizer_Impl for SpeechContractMock_Impl {
    fn SetRecognizer(
        &self,
        precognizer: windows_core::Ref<'_, ISpObjectToken>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecognizer(&self) -> windows_core::Result<ISpObjectToken> {
        self.not_implemented()
    }
    fn SetInput(
        &self,
        punkinput: windows_core::Ref<'_, windows_core::IUnknown>,
        fallowformatchanges: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputObjectToken(&self) -> windows_core::Result<ISpObjectToken> {
        self.not_implemented()
    }
    fn GetInputStream(&self) -> windows_core::Result<ISpStreamFormat> {
        self.not_implemented()
    }
    fn CreateRecoContext(&self) -> windows_core::Result<ISpRecoContext> {
        self.not_implemented()
    }
    fn GetRecoProfile(&self) -> windows_core::Result<ISpObjectToken> {
        self.not_implemented()
    }
    fn SetRecoProfile(
        &self,
        ptoken: windows_core::Ref<'_, ISpObjectToken>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSharedInstance(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecoState(&self, pstate: *mut SPRECOSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRecoState(&self, newstate: SPRECOSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self, pstatus: *mut SPRECOGNIZERSTATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFormat(
        &self,
        waveformattype: SPSTREAMFORMATTYPE,
        pformatid: *mut windows_core::GUID,
        ppcomemwfex: *mut *mut windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsUISupported(
        &self,
        psztypeofui: &windows_core::PCWSTR,
        pvextradata: *mut core::ffi::c_void,
        cbextradata: u32,
        pfsupported: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayUI(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        psztitle: &windows_core::PCWSTR,
        psztypeofui: &windows_core::PCWSTR,
        pvextradata: *mut core::ffi::c_void,
        cbextradata: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EmulateRecognition(
        &self,
        pphrase: windows_core::Ref<'_, ISpPhrase>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpRecognizer2_Impl for SpeechContractMock_Impl {
    fn EmulateRecognitionEx(
        &self,
        pphrase: windows_core::Ref<'_, ISpPhrase>,
        dwcompareflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTrainingState(
        &self,
        fdoingtraining: windows_core::BOOL,
        fadaptfromtrainingdata: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetAcousticModelAdaptation(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpRegDataKey_Impl for SpeechContractMock_Impl {
    fn SetKey(
        &self,
        hkey: windows::Win32::System::Registry::HKEY,
        freadonly: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpResourceManager_Impl for SpeechContractMock_Impl {
    fn SetObject(
        &self,
        guidserviceid: *const windows_core::GUID,
        punkobject: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObject(
        &self,
        guidserviceid: *const windows_core::GUID,
        objectclsid: *const windows_core::GUID,
        objectiid: *const windows_core::GUID,
        freleasewhenlastexternalrefreleased: windows_core::BOOL,
        ppobject: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServiceProvider_Impl for SpeechContractMock_Impl {
    fn QueryService(
        &self,
        guidservice: *const windows_core::GUID,
        riid: *const windows_core::GUID,
        ppvobject: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpSRAlternates_Impl for SpeechContractMock_Impl {
    fn GetAlternates(
        &self,
        paltrequest: *const SPPHRASEALTREQUEST,
        ppalts: *mut *mut SPPHRASEALT,
        pcalts: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(
        &self,
        paltrequest: *const SPPHRASEALTREQUEST,
        palt: *const SPPHRASEALT,
        ppvresultextra: *mut *mut core::ffi::c_void,
        pcbresultextra: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpSRAlternates2_Impl for SpeechContractMock_Impl {
    fn CommitText(
        &self,
        paltrequest: *const SPPHRASEALTREQUEST,
        pcsznewtext: &windows_core::PCWSTR,
        commitflags: SPCOMMITFLAGS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpSREngine_Impl for SpeechContractMock_Impl {
    fn SetSite(&self, psite: windows_core::Ref<'_, ISpSREngineSite>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInputAudioFormat(
        &self,
        pguidsourceformatid: *const windows_core::GUID,
        psourcewaveformatex: *const windows::Win32::Media::Audio::WAVEFORMATEX,
        pguiddesiredformatid: *mut windows_core::GUID,
        ppcomemdesiredwaveformatex: *mut *mut windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecognizeStream(
        &self,
        rguidfmtid: *const windows_core::GUID,
        pwaveformatex: *const windows::Win32::Media::Audio::WAVEFORMATEX,
        hrequestsync: windows::Win32::Foundation::HANDLE,
        hdataavailable: windows::Win32::Foundation::HANDLE,
        hexit: windows::Win32::Foundation::HANDLE,
        fnewaudiostream: windows_core::BOOL,
        frealtimeaudio: windows_core::BOOL,
        paudioobjecttoken: windows_core::Ref<'_, ISpObjectToken>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRecoProfile(
        &self,
        pprofile: windows_core::Ref<'_, ISpObjectToken>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCreateGrammar(
        &self,
        pvenginerecocontext: *const core::ffi::c_void,
        hsapigrammar: SPGRAMMARHANDLE,
        ppvenginegrammarcontext: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDeleteGrammar(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadProprietaryGrammar(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        rguidparam: *const windows_core::GUID,
        pszstringparam: &windows_core::PCWSTR,
        pvdataparam: *const core::ffi::c_void,
        uldatasize: u32,
        options: SPLOADOPTIONS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnloadProprietaryGrammar(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProprietaryRuleState(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        pszname: &windows_core::PCWSTR,
        preserved: *const core::ffi::c_void,
        newstate: SPRULESTATE,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetProprietaryRuleIdState(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        dwruleid: u32,
        newstate: SPRULESTATE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadSLM(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        psztopicname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnloadSLM(&self, pvenginegrammar: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSLMState(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        newstate: SPRULESTATE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWordSequenceData(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        ptext: &windows_core::PCWSTR,
        cchtext: u32,
        pinfo: *const SPTEXTSELECTIONINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextSelection(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        pinfo: *const SPTEXTSELECTIONINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPronounceable(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        pszword: &windows_core::PCWSTR,
    ) -> windows_core::Result<SPWORDPRONOUNCEABLE> {
        self.not_implemented()
    }
    fn OnCreateRecoContext(
        &self,
        hsapirecocontext: SPRECOCONTEXTHANDLE,
        ppvenginecontext: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDeleteRecoContext(
        &self,
        pvenginecontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrivateCall(
        &self,
        pvenginecontext: *const core::ffi::c_void,
        pcallframe: *mut core::ffi::c_void,
        ulcallframesize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAdaptationData(
        &self,
        pvenginecontext: *const core::ffi::c_void,
        padaptationdata: &windows_core::PCWSTR,
        cch: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPropertyNum(
        &self,
        esrc: SPPROPSRC,
        pvsrcobj: *const core::ffi::c_void,
        pname: &windows_core::PCWSTR,
        lvalue: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyNum(
        &self,
        esrc: SPPROPSRC,
        pvsrcobj: *const core::ffi::c_void,
        pname: &windows_core::PCWSTR,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPropertyString(
        &self,
        esrc: SPPROPSRC,
        pvsrcobj: *const core::ffi::c_void,
        pname: &windows_core::PCWSTR,
        pvalue: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyString(
        &self,
        esrc: SPPROPSRC,
        pvsrcobj: *const core::ffi::c_void,
        pname: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetGrammarState(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        egrammarstate: SPGRAMMARSTATE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WordNotify(
        &self,
        action: SPCFGNOTIFY,
        cwords: u32,
        pwords: *const SPWORDENTRY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RuleNotify(
        &self,
        action: SPCFGNOTIFY,
        crules: u32,
        prules: *const SPRULEENTRY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrivateCallEx(
        &self,
        pvenginecontext: *const core::ffi::c_void,
        pincallframe: *const core::ffi::c_void,
        ulincallframesize: u32,
        ppvcomemresponse: *mut *mut core::ffi::c_void,
        pulresponsesize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetContextState(
        &self,
        pvenginecontext: *const core::ffi::c_void,
        econtextstate: SPCONTEXTSTATE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpSREngine2_Impl for SpeechContractMock_Impl {
    fn PrivateCallImmediate(
        &self,
        pvenginecontext: *const core::ffi::c_void,
        pincallframe: *const core::ffi::c_void,
        ulincallframesize: u32,
        ppvcomemresponse: *mut *mut core::ffi::c_void,
        pulresponsesize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAdaptationData2(
        &self,
        pvenginecontext: *const core::ffi::c_void,
        padaptationdata: &windows_core::PCWSTR,
        cch: u32,
        ptopicname: &windows_core::PCWSTR,
        esettings: SPADAPTATIONSETTINGS,
        erelevance: SPADAPTATIONRELEVANCE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGrammarPrefix(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        pszprefix: &windows_core::PCWSTR,
        fisprefixrequired: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRulePriority(
        &self,
        hrule: SPRULEHANDLE,
        pvclientrulecontext: *const core::ffi::c_void,
        nrulepriority: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EmulateRecognition(
        &self,
        pphrase: windows_core::Ref<'_, ISpPhrase>,
        dwcompareflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSLMWeight(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        flweight: f32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRuleWeight(
        &self,
        hrule: SPRULEHANDLE,
        pvclientrulecontext: *const core::ffi::c_void,
        flweight: f32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTrainingState(
        &self,
        fdoingtraining: windows_core::BOOL,
        fadaptfromtrainingdata: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetAcousticModelAdaptation(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnLoadCFG(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        pgrammardata: *const SPBINARYGRAMMAR,
        ulgrammarid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnUnloadCFG(
        &self,
        pvenginegrammar: *const core::ffi::c_void,
        ulgrammarid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpSREngineSite_Impl for SpeechContractMock_Impl {
    fn Read(&self, pv: *const core::ffi::c_void, cb: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DataAvailable(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBufferNotifySize(&self, cbsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParseFromTransitions(
        &self,
        pparseinfo: *const SPPARSEINFO,
    ) -> windows_core::Result<ISpPhraseBuilder> {
        self.not_implemented()
    }
    fn Recognition(&self, presultinfo: *const SPRECORESULTINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddEvent(
        &self,
        pevent: *const SPEVENT,
        hsapirecocontext: SPRECOCONTEXTHANDLE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Synchronize(&self, ullprocessedthrupos: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWordInfo(
        &self,
        pwordentry: *mut SPWORDENTRY,
        options: SPWORDINFOOPT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWordClientContext(
        &self,
        hword: SPWORDHANDLE,
        pvclientcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRuleInfo(
        &self,
        pruleentry: *mut SPRULEENTRY,
        options: SPRULEINFOOPT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRuleClientContext(
        &self,
        hrule: SPRULEHANDLE,
        pvclientcontext: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStateInfo(
        &self,
        hstate: SPSTATEHANDLE,
        pstateinfo: *mut SPSTATEINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResource(
        &self,
        hrule: SPRULEHANDLE,
        pszresourcename: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetTransitionProperty(
        &self,
        id: SPTRANSITIONID,
    ) -> windows_core::Result<*mut SPTRANSITIONPROPERTY> {
        self.not_implemented()
    }
    fn IsAlternate(&self, hrule: SPRULEHANDLE, haltrule: SPRULEHANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxAlternates(&self, hrule: SPRULEHANDLE) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetContextMaxAlternates(&self, hcontext: SPRECOCONTEXTHANDLE) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn UpdateRecoPos(&self, ullcurrentrecopos: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpSREngineSite2_Impl for SpeechContractMock_Impl {
    fn AddEventEx(
        &self,
        pevent: *const SPEVENTEX,
        hsapirecocontext: SPRECOCONTEXTHANDLE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateRecoPosEx(
        &self,
        ullcurrentrecopos: u64,
        ullcurrentrecotime: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRuleTransition(
        &self,
        ulgrammarid: u32,
        ruleindex: u32,
        ptrans: *mut SPTRANSITIONENTRY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecognitionEx(&self, presultinfo: *const SPRECORESULTINFOEX) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpSerializeState_Impl for SpeechContractMock_Impl {
    fn GetSerializedState(
        &self,
        ppbdata: *mut *mut u8,
        pulsize: *mut u32,
        dwreserved: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSerializedState(
        &self,
        pbdata: *const u8,
        ulsize: u32,
        dwreserved: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpShortcut_Impl for SpeechContractMock_Impl {
    fn AddShortcut(
        &self,
        pszdisplay: &windows_core::PCWSTR,
        langid: u16,
        pszspoken: &windows_core::PCWSTR,
        shtype: SPSHORTCUTTYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveShortcut(
        &self,
        pszdisplay: &windows_core::PCWSTR,
        langid: u16,
        pszspoken: &windows_core::PCWSTR,
        shtype: SPSHORTCUTTYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetShortcuts(
        &self,
        langid: u16,
        pshortcutpairlist: *mut SPSHORTCUTPAIRLIST,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGeneration(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetWordsFromGenerationChange(
        &self,
        pdwgeneration: *mut u32,
        pwordlist: *mut SPWORDLIST,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWords(
        &self,
        pdwgeneration: *mut u32,
        pdwcookie: *mut u32,
        pwordlist: *mut SPWORDLIST,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetShortcutsForGeneration(
        &self,
        pdwgeneration: *mut u32,
        pdwcookie: *mut u32,
        pshortcutpairlist: *mut SPSHORTCUTPAIRLIST,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGenerationChange(
        &self,
        pdwgeneration: *mut u32,
        pshortcutpairlist: *mut SPSHORTCUTPAIRLIST,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpStream_Impl for SpeechContractMock_Impl {
    fn SetBaseStream(
        &self,
        pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        rguidformat: *const windows_core::GUID,
        pwaveformatex: *const windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBaseStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn BindToFile(
        &self,
        pszfilename: &windows_core::PCWSTR,
        emode: SPFILEMODE,
        pformatid: *const windows_core::GUID,
        pwaveformatex: *const windows::Win32::Media::Audio::WAVEFORMATEX,
        ulleventinterest: u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpStreamFormatConverter_Impl for SpeechContractMock_Impl {
    fn SetBaseStream(
        &self,
        pstream: windows_core::Ref<'_, ISpStreamFormat>,
        fsetformattobasestreamformat: windows_core::BOOL,
        fwritetobasestream: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBaseStream(&self) -> windows_core::Result<ISpStreamFormat> {
        self.not_implemented()
    }
    fn SetFormat(
        &self,
        rguidformatidofconvertedstream: *const windows_core::GUID,
        pwaveformatexofconvertedstream: *const windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetSeekPosition(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScaleConvertedToBaseOffset(
        &self,
        ulloffsetconvertedstream: u64,
    ) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn ScaleBaseToConvertedOffset(&self, ulloffsetbasestream: u64) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl ISpTTSEngine_Impl for SpeechContractMock_Impl {
    fn Speak(
        &self,
        dwspeakflags: u32,
        rguidformatid: *const windows_core::GUID,
        pwaveformatex: *const windows::Win32::Media::Audio::WAVEFORMATEX,
        ptextfraglist: *const SPVTEXTFRAG,
        poutputsite: windows_core::Ref<'_, ISpTTSEngineSite>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputFormat(
        &self,
        ptargetfmtid: *const windows_core::GUID,
        ptargetwaveformatex: *const windows::Win32::Media::Audio::WAVEFORMATEX,
        poutputformatid: *mut windows_core::GUID,
        ppcomemoutputwaveformatex: *mut *mut windows::Win32::Media::Audio::WAVEFORMATEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpTTSEngineSite_Impl for SpeechContractMock_Impl {
    fn GetActions(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Write(&self, pbuff: *const core::ffi::c_void, cb: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRate(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetVolume(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetSkipInfo(
        &self,
        petype: *mut SPVSKIPTYPE,
        plnumitems: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CompleteSkip(&self, ulnumskipped: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpTaskManager_Impl for SpeechContractMock_Impl {
    fn SetThreadPoolInfo(&self, ppoolinfo: *const SPTMTHREADINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThreadPoolInfo(&self) -> windows_core::Result<SPTMTHREADINFO> {
        self.not_implemented()
    }
    fn QueueTask(
        &self,
        ptask: windows_core::Ref<'_, ISpTask>,
        pvtaskdata: *const core::ffi::c_void,
        hcompevent: windows::Win32::Foundation::HANDLE,
        pdwgroupid: *mut u32,
        ptaskid: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateReoccurringTask(
        &self,
        ptask: windows_core::Ref<'_, ISpTask>,
        pvtaskdata: *const core::ffi::c_void,
        hcompevent: windows::Win32::Foundation::HANDLE,
    ) -> windows_core::Result<ISpNotifySink> {
        self.not_implemented()
    }
    fn CreateThreadControl(
        &self,
        ptask: windows_core::Ref<'_, ISpThreadTask>,
        pvtaskdata: *const core::ffi::c_void,
        npriority: i32,
    ) -> windows_core::Result<ISpThreadControl> {
        self.not_implemented()
    }
    fn TerminateTask(&self, dwtaskid: u32, ulwaitperiod: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateTaskGroup(&self, dwgroupid: u32, ulwaitperiod: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpThreadControl_Impl for SpeechContractMock_Impl {
    fn StartThread(&self, dwflags: u32) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn WaitForThreadDone(
        &self,
        fforcestop: windows_core::BOOL,
        phrthreadresult: *mut windows_core::HRESULT,
        mstimeout: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TerminateThread(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ThreadHandle(&self) -> windows::Win32::Foundation::HANDLE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn ThreadId(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn NotifyEvent(&self) -> windows::Win32::Foundation::HANDLE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn WindowHandle(&self) -> windows::Win32::Foundation::HWND {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn ThreadCompleteEvent(&self) -> windows::Win32::Foundation::HANDLE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn ExitThreadEvent(&self) -> windows::Win32::Foundation::HANDLE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ISpTokenUI_Impl for SpeechContractMock_Impl {
    fn IsUISupported(
        &self,
        psztypeofui: &windows_core::PCWSTR,
        pvextradata: *const core::ffi::c_void,
        cbextradata: u32,
        punkobject: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn DisplayUI(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        psztitle: &windows_core::PCWSTR,
        psztypeofui: &windows_core::PCWSTR,
        pvextradata: *const core::ffi::c_void,
        cbextradata: u32,
        ptoken: windows_core::Ref<'_, ISpObjectToken>,
        punkobject: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpTranscript_Impl for SpeechContractMock_Impl {
    fn GetTranscript(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn AppendTranscript(&self, psztranscript: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpVoice_Impl for SpeechContractMock_Impl {
    fn SetOutput(
        &self,
        punkoutput: windows_core::Ref<'_, windows_core::IUnknown>,
        fallowformatchanges: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutputObjectToken(&self) -> windows_core::Result<ISpObjectToken> {
        self.not_implemented()
    }
    fn GetOutputStream(&self) -> windows_core::Result<ISpStreamFormat> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVoice(&self, ptoken: windows_core::Ref<'_, ISpObjectToken>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVoice(&self) -> windows_core::Result<ISpObjectToken> {
        self.not_implemented()
    }
    fn Speak(
        &self,
        pwcs: &windows_core::PCWSTR,
        dwflags: u32,
        pulstreamnumber: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SpeakStream(
        &self,
        pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        dwflags: u32,
        pulstreamnumber: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(
        &self,
        pstatus: *mut SPVOICESTATUS,
        ppszlastbookmark: *mut windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(
        &self,
        pitemtype: &windows_core::PCWSTR,
        lnumitems: i32,
        pulnumskipped: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPriority(&self, epriority: SPVPRIORITY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPriority(&self, pepriority: *mut SPVPRIORITY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAlertBoundary(&self, eboundary: SPEVENTENUM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAlertBoundary(&self, peboundary: *mut SPEVENTENUM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRate(&self, rateadjust: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRate(&self, prateadjust: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVolume(&self, usvolume: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVolume(&self, pusvolume: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitUntilDone(&self, mstimeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSyncSpeakTimeout(&self, mstimeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSyncSpeakTimeout(&self, pmstimeout: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SpeakCompleteEvent(&self) -> windows::Win32::Foundation::HANDLE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn IsUISupported(
        &self,
        psztypeofui: &windows_core::PCWSTR,
        pvextradata: *mut core::ffi::c_void,
        cbextradata: u32,
        pfsupported: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayUI(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        psztitle: &windows_core::PCWSTR,
        psztypeofui: &windows_core::PCWSTR,
        pvextradata: *mut core::ffi::c_void,
        cbextradata: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpXMLRecoResult_Impl for SpeechContractMock_Impl {
    fn GetXMLResult(
        &self,
        ppszcomemxmlresult: *mut windows_core::PWSTR,
        options: SPXMLRESULTOPTIONS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetXMLErrorInfo(
        &self,
        psemanticerrorinfo: *mut SPSEMANTICERRORINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechAudio_Impl for SpeechContractMock_Impl {
    fn Status(&self) -> windows_core::Result<ISpeechAudioStatus> {
        self.not_implemented()
    }
    fn BufferInfo(&self) -> windows_core::Result<ISpeechAudioBufferInfo> {
        self.not_implemented()
    }
    fn DefaultFormat(&self) -> windows_core::Result<ISpeechAudioFormat> {
        self.not_implemented()
    }
    fn Volume(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetVolume(&self, volume: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BufferNotifySize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBufferNotifySize(&self, buffernotifysize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventHandle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetState(&self, state: SpeechAudioState) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechBaseStream_Impl for SpeechContractMock_Impl {
    fn Format(&self) -> windows_core::Result<ISpeechAudioFormat> {
        self.not_implemented()
    }
    fn putref_Format(
        &self,
        audioformat: windows_core::Ref<'_, ISpeechAudioFormat>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Read(
        &self,
        buffer: *mut windows::Win32::System::Variant::VARIANT,
        numberofbytes: i32,
        bytesread: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Write(
        &self,
        buffer: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Seek(
        &self,
        position: &windows::Win32::System::Variant::VARIANT,
        origin: SpeechStreamSeekPositionType,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ISpeechAudioBufferInfo_Impl for SpeechContractMock_Impl {
    fn MinNotification(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinNotification(&self, minnotification: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BufferSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBufferSize(&self, buffersize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventBias(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEventBias(&self, eventbias: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechAudioFormat_Impl for SpeechContractMock_Impl {
    fn Type(&self) -> windows_core::Result<SpeechAudioFormatType> {
        self.not_implemented()
    }
    fn SetType(&self, audioformat: SpeechAudioFormatType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Guid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetGuid(&self, guid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWaveFormatEx(&self) -> windows_core::Result<ISpeechWaveFormatEx> {
        self.not_implemented()
    }
    fn SetWaveFormatEx(
        &self,
        speechwaveformatex: windows_core::Ref<'_, ISpeechWaveFormatEx>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechAudioStatus_Impl for SpeechContractMock_Impl {
    fn FreeBufferSpace(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NonBlockingIO(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<SpeechAudioState> {
        self.not_implemented()
    }
    fn CurrentSeekPosition(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CurrentDevicePosition(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ISpeechCustomStream_Impl for SpeechContractMock_Impl {
    fn BaseStream(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn putref_BaseStream(
        &self,
        punkstream: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechDataKey_Impl for SpeechContractMock_Impl {
    fn SetBinaryValue(
        &self,
        valuename: &windows_core::BSTR,
        value: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBinaryValue(
        &self,
        valuename: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetStringValue(
        &self,
        valuename: &windows_core::BSTR,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStringValue(
        &self,
        valuename: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLongValue(&self, valuename: &windows_core::BSTR, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLongValue(&self, valuename: &windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn OpenKey(&self, subkeyname: &windows_core::BSTR) -> windows_core::Result<ISpeechDataKey> {
        self.not_implemented()
    }
    fn CreateKey(&self, subkeyname: &windows_core::BSTR) -> windows_core::Result<ISpeechDataKey> {
        self.not_implemented()
    }
    fn DeleteKey(&self, subkeyname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteValue(&self, valuename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumKeys(&self, index: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EnumValues(&self, index: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ISpeechFileStream_Impl for SpeechContractMock_Impl {
    fn Open(
        &self,
        filename: &windows_core::BSTR,
        filemode: SpeechStreamFileMode,
        doevents: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechGrammarRule_Impl for SpeechContractMock_Impl {
    fn Attributes(&self) -> windows_core::Result<SpeechRuleAttributes> {
        self.not_implemented()
    }
    fn InitialState(&self) -> windows_core::Result<ISpeechGrammarRuleState> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddResource(
        &self,
        resourcename: &windows_core::BSTR,
        resourcevalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddState(&self) -> windows_core::Result<ISpeechGrammarRuleState> {
        self.not_implemented()
    }
}

impl ISpeechGrammarRuleState_Impl for SpeechContractMock_Impl {
    fn Rule(&self) -> windows_core::Result<ISpeechGrammarRule> {
        self.not_implemented()
    }
    fn Transitions(&self) -> windows_core::Result<ISpeechGrammarRuleStateTransitions> {
        self.not_implemented()
    }
    fn AddWordTransition(
        &self,
        deststate: windows_core::Ref<'_, ISpeechGrammarRuleState>,
        words: &windows_core::BSTR,
        separators: &windows_core::BSTR,
        r#type: SpeechGrammarWordType,
        propertyname: &windows_core::BSTR,
        propertyid: i32,
        propertyvalue: *const windows::Win32::System::Variant::VARIANT,
        weight: f32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRuleTransition(
        &self,
        destinationstate: windows_core::Ref<'_, ISpeechGrammarRuleState>,
        rule: windows_core::Ref<'_, ISpeechGrammarRule>,
        propertyname: &windows_core::BSTR,
        propertyid: i32,
        propertyvalue: *const windows::Win32::System::Variant::VARIANT,
        weight: f32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSpecialTransition(
        &self,
        destinationstate: windows_core::Ref<'_, ISpeechGrammarRuleState>,
        r#type: SpeechSpecialTransitionType,
        propertyname: &windows_core::BSTR,
        propertyid: i32,
        propertyvalue: *const windows::Win32::System::Variant::VARIANT,
        weight: f32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechGrammarRuleStateTransition_Impl for SpeechContractMock_Impl {
    fn Type(&self) -> windows_core::Result<SpeechGrammarRuleStateTransitionType> {
        self.not_implemented()
    }
    fn Text(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Rule(&self) -> windows_core::Result<ISpeechGrammarRule> {
        self.not_implemented()
    }
    fn Weight(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PropertyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PropertyId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PropertyValue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn NextState(&self) -> windows_core::Result<ISpeechGrammarRuleState> {
        self.not_implemented()
    }
}

impl ISpeechGrammarRuleStateTransitions_Impl for SpeechContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<ISpeechGrammarRuleStateTransition> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISpeechGrammarRules_Impl for SpeechContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FindRule(
        &self,
        rulenameorid: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<ISpeechGrammarRule> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<ISpeechGrammarRule> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Dynamic(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Add(
        &self,
        rulename: &windows_core::BSTR,
        attributes: SpeechRuleAttributes,
        ruleid: i32,
    ) -> windows_core::Result<ISpeechGrammarRule> {
        self.not_implemented()
    }
    fn Commit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitAndSave(
        &self,
        errortext: *mut windows_core::BSTR,
        savestream: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechLexicon_Impl for SpeechContractMock_Impl {
    fn GenerationId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetWords(
        &self,
        flags: SpeechLexiconType,
        generationid: *mut i32,
        words: windows_core::OutRef<'_, ISpeechLexiconWords>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPronunciation(
        &self,
        bstrword: &windows_core::BSTR,
        langid: i32,
        partofspeech: SpeechPartOfSpeech,
        bstrpronunciation: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPronunciationByPhoneIds(
        &self,
        bstrword: &windows_core::BSTR,
        langid: i32,
        partofspeech: SpeechPartOfSpeech,
        phoneids: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemovePronunciation(
        &self,
        bstrword: &windows_core::BSTR,
        langid: i32,
        partofspeech: SpeechPartOfSpeech,
        bstrpronunciation: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemovePronunciationByPhoneIds(
        &self,
        bstrword: &windows_core::BSTR,
        langid: i32,
        partofspeech: SpeechPartOfSpeech,
        phoneids: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPronunciations(
        &self,
        bstrword: &windows_core::BSTR,
        langid: i32,
        typeflags: SpeechLexiconType,
    ) -> windows_core::Result<ISpeechLexiconPronunciations> {
        self.not_implemented()
    }
    fn GetGenerationChange(
        &self,
        generationid: *mut i32,
        ppwords: windows_core::OutRef<'_, ISpeechLexiconWords>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechLexiconPronunciation_Impl for SpeechContractMock_Impl {
    fn Type(&self) -> windows_core::Result<SpeechLexiconType> {
        self.not_implemented()
    }
    fn LangId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PartOfSpeech(&self) -> windows_core::Result<SpeechPartOfSpeech> {
        self.not_implemented()
    }
    fn PhoneIds(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Symbolic(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ISpeechLexiconPronunciations_Impl for SpeechContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<ISpeechLexiconPronunciation> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISpeechLexiconWord_Impl for SpeechContractMock_Impl {
    fn LangId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<SpeechWordType> {
        self.not_implemented()
    }
    fn Word(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Pronunciations(&self) -> windows_core::Result<ISpeechLexiconPronunciations> {
        self.not_implemented()
    }
}

impl ISpeechLexiconWords_Impl for SpeechContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<ISpeechLexiconWord> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISpeechMMSysAudio_Impl for SpeechContractMock_Impl {
    fn DeviceId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDeviceId(&self, deviceid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LineId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLineId(&self, lineid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MMHandle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ISpeechMemoryStream_Impl for SpeechContractMock_Impl {
    fn SetData(&self, data: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetData(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ISpeechObjectToken_Impl for SpeechContractMock_Impl {
    fn Id(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DataKey(&self) -> windows_core::Result<ISpeechDataKey> {
        self.not_implemented()
    }
    fn Category(&self) -> windows_core::Result<ISpeechObjectTokenCategory> {
        self.not_implemented()
    }
    fn GetDescription(&self, locale: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetId(
        &self,
        id: &windows_core::BSTR,
        categoryid: &windows_core::BSTR,
        createifnotexist: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttribute(
        &self,
        attributename: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreateInstance(
        &self,
        punkouter: windows_core::Ref<'_, windows_core::IUnknown>,
        clscontext: SpeechTokenContext,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Remove(&self, objectstorageclsid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStorageFileName(
        &self,
        objectstorageclsid: &windows_core::BSTR,
        keyname: &windows_core::BSTR,
        filename: &windows_core::BSTR,
        folder: SpeechTokenShellFolder,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RemoveStorageFileName(
        &self,
        objectstorageclsid: &windows_core::BSTR,
        keyname: &windows_core::BSTR,
        deletefile: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsUISupported(
        &self,
        typeofui: &windows_core::BSTR,
        extradata: *const windows::Win32::System::Variant::VARIANT,
        object: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn DisplayUI(
        &self,
        hwnd: i32,
        title: &windows_core::BSTR,
        typeofui: &windows_core::BSTR,
        extradata: *const windows::Win32::System::Variant::VARIANT,
        object: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MatchesAttributes(
        &self,
        attributes: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ISpeechObjectTokenCategory_Impl for SpeechContractMock_Impl {
    fn Id(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDefault(&self, tokenid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Default(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetId(
        &self,
        id: &windows_core::BSTR,
        createifnotexist: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDataKey(&self, location: SpeechDataKeyLocation) -> windows_core::Result<ISpeechDataKey> {
        self.not_implemented()
    }
    fn EnumerateTokens(
        &self,
        requiredattributes: &windows_core::BSTR,
        optionalattributes: &windows_core::BSTR,
    ) -> windows_core::Result<ISpeechObjectTokens> {
        self.not_implemented()
    }
}

impl ISpeechObjectTokens_Impl for SpeechContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<ISpeechObjectToken> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISpeechPhoneConverter_Impl for SpeechContractMock_Impl {
    fn LanguageId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLanguageId(&self, languageid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PhoneToId(
        &self,
        phonemes: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn IdToPhone(
        &self,
        idarray: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ISpeechPhraseAlternate_Impl for SpeechContractMock_Impl {
    fn RecoResult(&self) -> windows_core::Result<ISpeechRecoResult> {
        self.not_implemented()
    }
    fn StartElementInResult(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberOfElementsInResult(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PhraseInfo(&self) -> windows_core::Result<ISpeechPhraseInfo> {
        self.not_implemented()
    }
    fn Commit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechPhraseAlternates_Impl for SpeechContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<ISpeechPhraseAlternate> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISpeechPhraseElement_Impl for SpeechContractMock_Impl {
    fn AudioTimeOffset(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AudioSizeTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AudioStreamOffset(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AudioSizeBytes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RetainedStreamOffset(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RetainedSizeBytes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DisplayText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LexicalForm(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Pronunciation(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn DisplayAttributes(&self) -> windows_core::Result<SpeechDisplayAttributes> {
        self.not_implemented()
    }
    fn RequiredConfidence(&self) -> windows_core::Result<SpeechEngineConfidence> {
        self.not_implemented()
    }
    fn ActualConfidence(&self) -> windows_core::Result<SpeechEngineConfidence> {
        self.not_implemented()
    }
    fn EngineConfidence(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
}

impl ISpeechPhraseElements_Impl for SpeechContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<ISpeechPhraseElement> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISpeechPhraseInfo_Impl for SpeechContractMock_Impl {
    fn LanguageId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GrammarId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn StartTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AudioStreamPosition(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AudioSizeBytes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RetainedSizeBytes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AudioSizeTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Rule(&self) -> windows_core::Result<ISpeechPhraseRule> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<ISpeechPhraseProperties> {
        self.not_implemented()
    }
    fn Elements(&self) -> windows_core::Result<ISpeechPhraseElements> {
        self.not_implemented()
    }
    fn Replacements(&self) -> windows_core::Result<ISpeechPhraseReplacements> {
        self.not_implemented()
    }
    fn EngineId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EnginePrivateData(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SaveToMemory(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetText(
        &self,
        startelement: i32,
        elements: i32,
        usereplacements: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDisplayAttributes(
        &self,
        startelement: i32,
        elements: i32,
        usereplacements: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<SpeechDisplayAttributes> {
        self.not_implemented()
    }
}

impl ISpeechPhraseInfoBuilder_Impl for SpeechContractMock_Impl {
    fn RestorePhraseFromMemory(
        &self,
        phraseinmemory: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<ISpeechPhraseInfo> {
        self.not_implemented()
    }
}

impl ISpeechPhraseProperties_Impl for SpeechContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<ISpeechPhraseProperty> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISpeechPhraseProperty_Impl for SpeechContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn FirstElement(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberOfElements(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn EngineConfidence(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn Confidence(&self) -> windows_core::Result<SpeechEngineConfidence> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<ISpeechPhraseProperty> {
        self.not_implemented()
    }
    fn Children(&self) -> windows_core::Result<ISpeechPhraseProperties> {
        self.not_implemented()
    }
}

impl ISpeechPhraseReplacement_Impl for SpeechContractMock_Impl {
    fn DisplayAttributes(&self) -> windows_core::Result<SpeechDisplayAttributes> {
        self.not_implemented()
    }
    fn Text(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn FirstElement(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberOfElements(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ISpeechPhraseReplacements_Impl for SpeechContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<ISpeechPhraseReplacement> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISpeechPhraseRule_Impl for SpeechContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FirstElement(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberOfElements(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<ISpeechPhraseRule> {
        self.not_implemented()
    }
    fn Children(&self) -> windows_core::Result<ISpeechPhraseRules> {
        self.not_implemented()
    }
    fn Confidence(&self) -> windows_core::Result<SpeechEngineConfidence> {
        self.not_implemented()
    }
    fn EngineConfidence(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
}

impl ISpeechPhraseRules_Impl for SpeechContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<ISpeechPhraseRule> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISpeechRecoContext_Impl for SpeechContractMock_Impl {
    fn Recognizer(&self) -> windows_core::Result<ISpeechRecognizer> {
        self.not_implemented()
    }
    fn AudioInputInterferenceStatus(&self) -> windows_core::Result<SpeechInterference> {
        self.not_implemented()
    }
    fn RequestedUIType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn putref_Voice(&self, voice: windows_core::Ref<'_, ISpeechVoice>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Voice(&self) -> windows_core::Result<ISpeechVoice> {
        self.not_implemented()
    }
    fn SetAllowVoiceFormatMatchingOnNextSet(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowVoiceFormatMatchingOnNextSet(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetVoicePurgeEvent(&self, eventinterest: SpeechRecoEvents) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VoicePurgeEvent(&self) -> windows_core::Result<SpeechRecoEvents> {
        self.not_implemented()
    }
    fn SetEventInterests(&self, eventinterest: SpeechRecoEvents) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventInterests(&self) -> windows_core::Result<SpeechRecoEvents> {
        self.not_implemented()
    }
    fn SetCmdMaxAlternates(&self, maxalternates: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CmdMaxAlternates(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetState(&self, state: SpeechRecoContextState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<SpeechRecoContextState> {
        self.not_implemented()
    }
    fn SetRetainedAudio(&self, option: SpeechRetainedAudioOptions) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RetainedAudio(&self) -> windows_core::Result<SpeechRetainedAudioOptions> {
        self.not_implemented()
    }
    fn putref_RetainedAudioFormat(
        &self,
        format: windows_core::Ref<'_, ISpeechAudioFormat>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RetainedAudioFormat(&self) -> windows_core::Result<ISpeechAudioFormat> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateGrammar(
        &self,
        grammarid: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<ISpeechRecoGrammar> {
        self.not_implemented()
    }
    fn CreateResultFromMemory(
        &self,
        resultblock: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<ISpeechRecoResult> {
        self.not_implemented()
    }
    fn Bookmark(
        &self,
        options: SpeechBookmarkOptions,
        streampos: &windows::Win32::System::Variant::VARIANT,
        bookmarkid: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAdaptationData(&self, adaptationstring: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechRecoGrammar_Impl for SpeechContractMock_Impl {
    fn Id(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn RecoContext(&self) -> windows_core::Result<ISpeechRecoContext> {
        self.not_implemented()
    }
    fn SetState(&self, state: SpeechGrammarState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<SpeechGrammarState> {
        self.not_implemented()
    }
    fn Rules(&self) -> windows_core::Result<ISpeechGrammarRules> {
        self.not_implemented()
    }
    fn Reset(&self, newlanguage: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CmdLoadFromFile(
        &self,
        filename: &windows_core::BSTR,
        loadoption: SpeechLoadOption,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CmdLoadFromObject(
        &self,
        classid: &windows_core::BSTR,
        grammarname: &windows_core::BSTR,
        loadoption: SpeechLoadOption,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CmdLoadFromResource(
        &self,
        hmodule: i32,
        resourcename: &windows::Win32::System::Variant::VARIANT,
        resourcetype: &windows::Win32::System::Variant::VARIANT,
        languageid: i32,
        loadoption: SpeechLoadOption,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CmdLoadFromMemory(
        &self,
        grammardata: &windows::Win32::System::Variant::VARIANT,
        loadoption: SpeechLoadOption,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CmdLoadFromProprietaryGrammar(
        &self,
        proprietaryguid: &windows_core::BSTR,
        proprietarystring: &windows_core::BSTR,
        proprietarydata: &windows::Win32::System::Variant::VARIANT,
        loadoption: SpeechLoadOption,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CmdSetRuleState(
        &self,
        name: &windows_core::BSTR,
        state: SpeechRuleState,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CmdSetRuleIdState(&self, ruleid: i32, state: SpeechRuleState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DictationLoad(
        &self,
        topicname: &windows_core::BSTR,
        loadoption: SpeechLoadOption,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DictationUnload(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DictationSetState(&self, state: SpeechRuleState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWordSequenceData(
        &self,
        text: &windows_core::BSTR,
        textlength: i32,
        info: windows_core::Ref<'_, ISpeechTextSelectionInformation>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextSelection(
        &self,
        info: windows_core::Ref<'_, ISpeechTextSelectionInformation>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPronounceable(
        &self,
        word: &windows_core::BSTR,
    ) -> windows_core::Result<SpeechWordPronounceable> {
        self.not_implemented()
    }
}

impl ISpeechRecoResult_Impl for SpeechContractMock_Impl {
    fn RecoContext(&self) -> windows_core::Result<ISpeechRecoContext> {
        self.not_implemented()
    }
    fn Times(&self) -> windows_core::Result<ISpeechRecoResultTimes> {
        self.not_implemented()
    }
    fn putref_AudioFormat(
        &self,
        format: windows_core::Ref<'_, ISpeechAudioFormat>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioFormat(&self) -> windows_core::Result<ISpeechAudioFormat> {
        self.not_implemented()
    }
    fn PhraseInfo(&self) -> windows_core::Result<ISpeechPhraseInfo> {
        self.not_implemented()
    }
    fn Alternates(
        &self,
        requestcount: i32,
        startelement: i32,
        elements: i32,
    ) -> windows_core::Result<ISpeechPhraseAlternates> {
        self.not_implemented()
    }
    fn Audio(&self, startelement: i32, elements: i32) -> windows_core::Result<ISpeechMemoryStream> {
        self.not_implemented()
    }
    fn SpeakAudio(
        &self,
        startelement: i32,
        elements: i32,
        flags: SpeechVoiceSpeakFlags,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SaveToMemory(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn DiscardResultInfo(&self, valuetypes: SpeechDiscardType) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechRecoResult2_Impl for SpeechContractMock_Impl {
    fn SetTextFeedback(
        &self,
        feedback: &windows_core::BSTR,
        wassuccessful: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechRecoResultDispatch_Impl for SpeechContractMock_Impl {
    fn RecoContext(&self) -> windows_core::Result<ISpeechRecoContext> {
        self.not_implemented()
    }
    fn Times(&self) -> windows_core::Result<ISpeechRecoResultTimes> {
        self.not_implemented()
    }
    fn putref_AudioFormat(
        &self,
        format: windows_core::Ref<'_, ISpeechAudioFormat>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioFormat(&self) -> windows_core::Result<ISpeechAudioFormat> {
        self.not_implemented()
    }
    fn PhraseInfo(&self) -> windows_core::Result<ISpeechPhraseInfo> {
        self.not_implemented()
    }
    fn Alternates(
        &self,
        requestcount: i32,
        startelement: i32,
        elements: i32,
    ) -> windows_core::Result<ISpeechPhraseAlternates> {
        self.not_implemented()
    }
    fn Audio(&self, startelement: i32, elements: i32) -> windows_core::Result<ISpeechMemoryStream> {
        self.not_implemented()
    }
    fn SpeakAudio(
        &self,
        startelement: i32,
        elements: i32,
        flags: SpeechVoiceSpeakFlags,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SaveToMemory(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn DiscardResultInfo(&self, valuetypes: SpeechDiscardType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetXMLResult(
        &self,
        options: SPXMLRESULTOPTIONS,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetXMLErrorInfo(
        &self,
        linenumber: *mut i32,
        scriptline: *mut windows_core::BSTR,
        source: *mut windows_core::BSTR,
        description: *mut windows_core::BSTR,
        resultcode: *mut windows_core::HRESULT,
        iserror: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTextFeedback(
        &self,
        feedback: &windows_core::BSTR,
        wassuccessful: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechRecoResultTimes_Impl for SpeechContractMock_Impl {
    fn StreamTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Length(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn TickCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn OffsetFromStart(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ISpeechRecognizer_Impl for SpeechContractMock_Impl {
    fn putref_Recognizer(
        &self,
        recognizer: windows_core::Ref<'_, ISpeechObjectToken>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Recognizer(&self) -> windows_core::Result<ISpeechObjectToken> {
        self.not_implemented()
    }
    fn SetAllowAudioInputFormatChangesOnNextSet(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowAudioInputFormatChangesOnNextSet(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn putref_AudioInput(
        &self,
        audioinput: windows_core::Ref<'_, ISpeechObjectToken>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioInput(&self) -> windows_core::Result<ISpeechObjectToken> {
        self.not_implemented()
    }
    fn putref_AudioInputStream(
        &self,
        audioinputstream: windows_core::Ref<'_, ISpeechBaseStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioInputStream(&self) -> windows_core::Result<ISpeechBaseStream> {
        self.not_implemented()
    }
    fn IsShared(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetState(&self, state: SpeechRecognizerState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<SpeechRecognizerState> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<ISpeechRecognizerStatus> {
        self.not_implemented()
    }
    fn putref_Profile(
        &self,
        profile: windows_core::Ref<'_, ISpeechObjectToken>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Profile(&self) -> windows_core::Result<ISpeechObjectToken> {
        self.not_implemented()
    }
    fn EmulateRecognition(
        &self,
        textelements: &windows::Win32::System::Variant::VARIANT,
        elementdisplayattributes: *const windows::Win32::System::Variant::VARIANT,
        languageid: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateRecoContext(&self) -> windows_core::Result<ISpeechRecoContext> {
        self.not_implemented()
    }
    fn GetFormat(&self, r#type: SpeechFormatType) -> windows_core::Result<ISpeechAudioFormat> {
        self.not_implemented()
    }
    fn SetPropertyNumber(
        &self,
        name: &windows_core::BSTR,
        value: i32,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetPropertyNumber(
        &self,
        name: &windows_core::BSTR,
        value: *mut i32,
        supported: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPropertyString(
        &self,
        name: &windows_core::BSTR,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetPropertyString(
        &self,
        name: &windows_core::BSTR,
        value: *mut windows_core::BSTR,
        supported: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsUISupported(
        &self,
        typeofui: &windows_core::BSTR,
        extradata: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn DisplayUI(
        &self,
        hwndparent: i32,
        title: &windows_core::BSTR,
        typeofui: &windows_core::BSTR,
        extradata: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecognizers(
        &self,
        requiredattributes: &windows_core::BSTR,
        optionalattributes: &windows_core::BSTR,
    ) -> windows_core::Result<ISpeechObjectTokens> {
        self.not_implemented()
    }
    fn GetAudioInputs(
        &self,
        requiredattributes: &windows_core::BSTR,
        optionalattributes: &windows_core::BSTR,
    ) -> windows_core::Result<ISpeechObjectTokens> {
        self.not_implemented()
    }
    fn GetProfiles(
        &self,
        requiredattributes: &windows_core::BSTR,
        optionalattributes: &windows_core::BSTR,
    ) -> windows_core::Result<ISpeechObjectTokens> {
        self.not_implemented()
    }
}

impl ISpeechRecognizerStatus_Impl for SpeechContractMock_Impl {
    fn AudioStatus(&self) -> windows_core::Result<ISpeechAudioStatus> {
        self.not_implemented()
    }
    fn CurrentStreamPosition(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CurrentStreamNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberOfActiveRules(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ClsidEngine(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SupportedLanguages(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ISpeechResourceLoader_Impl for SpeechContractMock_Impl {
    fn LoadResource(
        &self,
        bstrresourceuri: &windows_core::BSTR,
        falwaysreload: windows::Win32::Foundation::VARIANT_BOOL,
        pstream: windows_core::OutRef<'_, windows_core::IUnknown>,
        pbstrmimetype: *mut windows_core::BSTR,
        pfmodified: *mut windows::Win32::Foundation::VARIANT_BOOL,
        pbstrredirecturl: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLocalCopy(
        &self,
        bstrresourceuri: &windows_core::BSTR,
        pbstrlocalpath: *mut windows_core::BSTR,
        pbstrmimetype: *mut windows_core::BSTR,
        pbstrredirecturl: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseLocalCopy(&self, pbstrlocalpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechTextSelectionInformation_Impl for SpeechContractMock_Impl {
    fn SetActiveOffset(&self, activeoffset: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActiveOffset(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetActiveLength(&self, activelength: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActiveLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSelectionOffset(&self, selectionoffset: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectionOffset(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSelectionLength(&self, selectionlength: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectionLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ISpeechVoice_Impl for SpeechContractMock_Impl {
    fn Status(&self) -> windows_core::Result<ISpeechVoiceStatus> {
        self.not_implemented()
    }
    fn Voice(&self) -> windows_core::Result<ISpeechObjectToken> {
        self.not_implemented()
    }
    fn putref_Voice(
        &self,
        voice: windows_core::Ref<'_, ISpeechObjectToken>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioOutput(&self) -> windows_core::Result<ISpeechObjectToken> {
        self.not_implemented()
    }
    fn putref_AudioOutput(
        &self,
        audiooutput: windows_core::Ref<'_, ISpeechObjectToken>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AudioOutputStream(&self) -> windows_core::Result<ISpeechBaseStream> {
        self.not_implemented()
    }
    fn putref_AudioOutputStream(
        &self,
        audiooutputstream: windows_core::Ref<'_, ISpeechBaseStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rate(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRate(&self, rate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Volume(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetVolume(&self, volume: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllowAudioOutputFormatChangesOnNextSet(
        &self,
        allow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowAudioOutputFormatChangesOnNextSet(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn EventInterests(&self) -> windows_core::Result<SpeechVoiceEvents> {
        self.not_implemented()
    }
    fn SetEventInterests(&self, eventinterestflags: SpeechVoiceEvents) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPriority(&self, priority: SpeechVoicePriority) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<SpeechVoicePriority> {
        self.not_implemented()
    }
    fn SetAlertBoundary(&self, boundary: SpeechVoiceEvents) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AlertBoundary(&self) -> windows_core::Result<SpeechVoiceEvents> {
        self.not_implemented()
    }
    fn SetSynchronousSpeakTimeout(&self, mstimeout: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SynchronousSpeakTimeout(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Speak(
        &self,
        text: &windows_core::BSTR,
        flags: SpeechVoiceSpeakFlags,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SpeakStream(
        &self,
        stream: windows_core::Ref<'_, ISpeechBaseStream>,
        flags: SpeechVoiceSpeakFlags,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, r#type: &windows_core::BSTR, numitems: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetVoices(
        &self,
        requiredattributes: &windows_core::BSTR,
        optionalattributes: &windows_core::BSTR,
    ) -> windows_core::Result<ISpeechObjectTokens> {
        self.not_implemented()
    }
    fn GetAudioOutputs(
        &self,
        requiredattributes: &windows_core::BSTR,
        optionalattributes: &windows_core::BSTR,
    ) -> windows_core::Result<ISpeechObjectTokens> {
        self.not_implemented()
    }
    fn WaitUntilDone(
        &self,
        mstimeout: i32,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SpeakCompleteEvent(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsUISupported(
        &self,
        typeofui: &windows_core::BSTR,
        extradata: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn DisplayUI(
        &self,
        hwndparent: i32,
        title: &windows_core::BSTR,
        typeofui: &windows_core::BSTR,
        extradata: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechVoiceStatus_Impl for SpeechContractMock_Impl {
    fn CurrentStreamNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LastStreamNumberQueued(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LastHResult(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RunningState(&self) -> windows_core::Result<SpeechRunState> {
        self.not_implemented()
    }
    fn InputWordPosition(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InputWordLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InputSentencePosition(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InputSentenceLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LastBookmark(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LastBookmarkId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PhonemeId(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn VisemeId(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
}

impl ISpeechWaveFormatEx_Impl for SpeechContractMock_Impl {
    fn FormatTag(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn SetFormatTag(&self, formattag: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Channels(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn SetChannels(&self, channels: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SamplesPerSec(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSamplesPerSec(&self, samplespersec: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AvgBytesPerSec(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAvgBytesPerSec(&self, avgbytespersec: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BlockAlign(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn SetBlockAlign(&self, blockalign: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BitsPerSample(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn SetBitsPerSample(&self, bitspersample: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExtraData(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetExtraData(
        &self,
        extradata: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpeechXMLRecoResult_Impl for SpeechContractMock_Impl {
    fn GetXMLResult(
        &self,
        options: SPXMLRESULTOPTIONS,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetXMLErrorInfo(
        &self,
        linenumber: *mut i32,
        scriptline: *mut windows_core::BSTR,
        source: *mut windows_core::BSTR,
        description: *mut windows_core::BSTR,
        resultcode: *mut i32,
        iserror: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl _ISpPrivateEngineCall_Impl for SpeechContractMock_Impl {
    fn CallEngine(
        &self,
        pcallframe: *mut core::ffi::c_void,
        ulcallframesize: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CallEngineEx(
        &self,
        pinframe: *const core::ffi::c_void,
        ulinframesize: u32,
        ppcomemoutframe: *mut *mut core::ffi::c_void,
        puloutframesize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn speech_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(SpeechContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IEnumSpObjectTokens>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpAudio>();
            let _ = (interface.vtable().SetState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBufferInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBufferInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EventHandle)(interface.as_raw());
            let _ = (interface.vtable().GetVolumeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVolumeLevel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetBufferNotifySize)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetBufferNotifySize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpStreamFormat>();
            let _ = (interface.vtable().GetFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IStream>();
            let _ = (interface.vtable().Seek)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyTo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Revert)(interface.as_raw());
            let _ = (interface.vtable().LockRegion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnlockRegion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Stat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISequentialStream>();
            let _ = (interface.vtable().Read)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Write)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpCFGInterpreter>();
            let _ = (interface.vtable().InitGrammar)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Interpret)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpCFGInterpreterSite>();
            let _ = (interface.vtable().AddTextReplacement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetResourceValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpContainerLexicon>();
            let _ = (interface.vtable().AddLexicon)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpLexicon>();
            let _ = (interface.vtable().GetPronunciations)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddPronunciation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemovePronunciation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetGeneration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGenerationChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetWords)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpDataKey>();
            let _ = (interface.vtable().SetData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStringValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStringValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDWORD)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDWORD)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OpenKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumKeys)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumValues)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpDisplayAlternates>();
            let _ = (interface.vtable().GetDisplayAlternates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetFullStopTrailSpace)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpEnginePronunciation>();
            let _ = (interface.vtable().Normalize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPronunciations)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpErrorLog>();
            let _ = (interface.vtable().AddError)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpEventSink>();
            let _ = (interface.vtable().AddEvents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEventInterest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpEventSource>();
            let _ = (interface.vtable().SetInterest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEvents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpNotifySource>();
            let _ = (interface.vtable().SetNotifySink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotifyWindowMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNotifyCallbackFunction)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNotifyCallbackInterface)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNotifyWin32Event)(interface.as_raw());
            let _ = (interface.vtable().WaitForNotifyEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNotifyEventHandle)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpEventSource2>();
            let _ = (interface.vtable().GetEventsEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpGramCompBackend>();
            let _ = (interface.vtable().SetSaveObjects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().InitFromBinaryGrammar)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpGrammarBuilder>();
            let _ = (interface.vtable().ResetGrammar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRule)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ClearRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateNewState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddWordTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddRuleTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpGrammarBuilder2>();
            let _ = (interface.vtable().AddTextSubset)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetPhoneticAlphabet)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpGrammarCompiler>();
            let _ = (interface.vtable().CompileStream)(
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
            let interface = object.as_interface::<ISpITNProcessor>();
            let _ = (interface.vtable().LoadITNGrammar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ITNPhrase)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpMMSysAudio>();
            let _ = (interface.vtable().GetDeviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDeviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMMHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLineId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLineId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpNotifySink>();
            let _ = (interface.vtable().Notify)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpNotifyTranslator>();
            let _ = (interface.vtable().InitWindowMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitCallback)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitSpNotifyCallback)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitWin32Event)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Wait)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventHandle)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpObjectToken>();
            let _ = (interface.vtable().SetId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStorageFileName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveStorageFileName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUISupported)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DisplayUI)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MatchesAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpObjectTokenCategory>();
            let _ = (interface.vtable().SetId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumTokens)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDefaultTokenId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultTokenId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpObjectTokenEnumBuilder>();
            let _ = (interface.vtable().SetAttribs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddTokens)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddTokensFromDataKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().AddTokensFromTokenEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sort)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpObjectTokenInit>();
            let _ = (interface.vtable().InitFromDataKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpObjectWithToken>();
            let _ = (interface.vtable().SetObjectToken)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObjectToken)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpPhoneConverter>();
            let _ = (interface.vtable().PhoneToId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IdToPhone)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpPhoneticAlphabetConverter>();
            let _ = (interface.vtable().GetLangId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLangId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SAPI2UPS)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UPS2SAPI)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMaxConvertLength)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpPhoneticAlphabetSelection>();
            let _ = (interface.vtable().IsAlphabetUPS)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAlphabetToUPS)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpPhrase>();
            let _ = (interface.vtable().GetPhrase)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetSerializedPhrase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Discard)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpPhrase2>();
            let _ = (interface.vtable().GetXMLResult)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetXMLErrorInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAudio)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpPhraseAlt>();
            let _ = (interface.vtable().GetAltInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Commit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpPhraseBuilder>();
            let _ = (interface.vtable().InitFromPhrase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitFromSerializedPhrase)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AddElements)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddRules)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddReplacements)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpPrivateEngineCallEx>();
            let _ = (interface.vtable().CallEngineSynchronize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CallEngineImmediate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpProperties>();
            let _ = (interface.vtable().SetPropertyNum)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyNum)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPropertyString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpRecoContext>();
            let _ = (interface.vtable().GetRecognizer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateGrammar)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxAlternates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxAlternates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAudioOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAudioOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeserializeResult)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Bookmark)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAdaptationData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Pause)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVoice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetVoice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVoicePurgeEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVoicePurgeEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContextState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContextState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpRecoContext2>();
            let _ = (interface.vtable().SetGrammarOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGrammarOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAdaptationData2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpRecoGrammar>();
            let _ = (interface.vtable().GetGrammarId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecoContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadCmdFromFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadCmdFromObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadCmdFromResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadCmdFromMemory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadCmdFromProprietaryGrammar)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRuleState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRuleIdState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadDictation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnloadDictation)(interface.as_raw());
            let _ = (interface.vtable().SetDictationState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWordSequenceData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTextSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPronounceable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetGrammarState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveCmd)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetGrammarState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpRecoGrammar2>();
            let _ = (interface.vtable().GetRules)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadCmdFromFile2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadCmdFromMemory2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRulePriority)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRuleWeight)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDictationWeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGrammarLoader)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSMLSecurityManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpRecoResult>();
            let _ = (interface.vtable().GetResultTimes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlternates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAudio)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SpeakAudio)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Serialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScaleAudio)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRecoContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpRecoResult2>();
            let _ = (interface.vtable().CommitAlternate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CommitText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTextFeedback)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpRecognizer>();
            let _ = (interface.vtable().SetRecognizer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecognizer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInput)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetInputObjectToken)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRecoContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecoProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRecoProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSharedInstance)(interface.as_raw());
            let _ = (interface.vtable().GetRecoState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRecoState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsUISupported)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DisplayUI)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EmulateRecognition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpRecognizer2>();
            let _ = (interface.vtable().EmulateRecognitionEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTrainingState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ResetAcousticModelAdaptation)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpRegDataKey>();
            let _ = (interface.vtable().SetKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpResourceManager>();
            let _ = (interface.vtable().SetObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IServiceProvider>();
            let _ = (interface.vtable().QueryService)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpSRAlternates>();
            let _ = (interface.vtable().GetAlternates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Commit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpSRAlternates2>();
            let _ = (interface.vtable().CommitText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpSREngine>();
            let _ = (interface.vtable().SetSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputAudioFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RecognizeStream)(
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
            let _ = (interface.vtable().SetRecoProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnCreateGrammar)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnDeleteGrammar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadProprietaryGrammar)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnloadProprietaryGrammar)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProprietaryRuleState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProprietaryRuleIdState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadSLM)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnloadSLM)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSLMState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetWordSequenceData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTextSelection)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsPronounceable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnCreateRecoContext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OnDeleteRecoContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateCall)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAdaptationData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPropertyNum)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyNum)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPropertyString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetGrammarState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WordNotify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RuleNotify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PrivateCallEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetContextState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpSREngine2>();
            let _ = (interface.vtable().PrivateCallImmediate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAdaptationData2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetGrammarPrefix)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRulePriority)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EmulateRecognition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSLMWeight)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRuleWeight)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTrainingState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ResetAcousticModelAdaptation)(interface.as_raw());
            let _ = (interface.vtable().OnLoadCFG)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnUnloadCFG)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpSREngineSite>();
            let _ = (interface.vtable().Read)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DataAvailable)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetBufferNotifySize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParseFromTransitions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Recognition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Synchronize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWordInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetWordClientContext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRuleInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRuleClientContext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStateInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTransitionProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsAlternate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMaxAlternates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetContextMaxAlternates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UpdateRecoPos)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpSREngineSite2>();
            let _ = (interface.vtable().AddEventEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UpdateRecoPosEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRuleTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RecognitionEx)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpSerializeState>();
            let _ = (interface.vtable().GetSerializedState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSerializedState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpShortcut>();
            let _ = (interface.vtable().AddShortcut)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveShortcut)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetShortcuts)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetGeneration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWordsFromGenerationChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetWords)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetShortcutsForGeneration)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetGenerationChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpStream>();
            let _ = (interface.vtable().SetBaseStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBaseStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BindToFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpStreamFormatConverter>();
            let _ = (interface.vtable().SetBaseStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBaseStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ResetSeekPosition)(interface.as_raw());
            let _ = (interface.vtable().ScaleConvertedToBaseOffset)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ScaleBaseToConvertedOffset)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpTTSEngine>();
            let _ = (interface.vtable().Speak)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOutputFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpTTSEngineSite>();
            let _ = (interface.vtable().GetActions)(interface.as_raw());
            let _ = (interface.vtable().Write)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSkipInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CompleteSkip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpTaskManager>();
            let _ = (interface.vtable().SetThreadPoolInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetThreadPoolInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueueTask)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateReoccurringTask)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateThreadControl)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TerminateTask)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TerminateTaskGroup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpThreadControl>();
            let _ = (interface.vtable().StartThread)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WaitForThreadDone)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TerminateThread)(interface.as_raw());
            let _ = (interface.vtable().ThreadHandle)(interface.as_raw());
            let _ = (interface.vtable().ThreadId)(interface.as_raw());
            let _ = (interface.vtable().NotifyEvent)(interface.as_raw());
            let _ = (interface.vtable().WindowHandle)(interface.as_raw());
            let _ = (interface.vtable().ThreadCompleteEvent)(interface.as_raw());
            let _ = (interface.vtable().ExitThreadEvent)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpTokenUI>();
            let _ = (interface.vtable().IsUISupported)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DisplayUI)(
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
            let interface = object.as_interface::<ISpTranscript>();
            let _ = (interface.vtable().GetTranscript)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendTranscript)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpVoice>();
            let _ = (interface.vtable().SetOutput)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetOutputObjectToken)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().SetVoice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVoice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Speak)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SpeakStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAlertBoundary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlertBoundary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitUntilDone)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSyncSpeakTimeout)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetSyncSpeakTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SpeakCompleteEvent)(interface.as_raw());
            let _ = (interface.vtable().IsUISupported)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DisplayUI)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpXMLRecoResult>();
            let _ = (interface.vtable().GetXMLResult)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetXMLErrorInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechAudio>();
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BufferInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Volume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BufferNotifySize)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetBufferNotifySize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechBaseStream>();
            let _ = (interface.vtable().Format)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Format)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Read)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Write)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Seek)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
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
            let interface = object.as_interface::<ISpeechAudioBufferInfo>();
            let _ = (interface.vtable().MinNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BufferSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBufferSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventBias)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventBias)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechAudioFormat>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Guid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWaveFormatEx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWaveFormatEx)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechAudioStatus>();
            let _ = (interface.vtable().FreeBufferSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NonBlockingIO)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CurrentSeekPosition)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CurrentDevicePosition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechCustomStream>();
            let _ = (interface.vtable().BaseStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_BaseStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechDataKey>();
            let _ = (interface.vtable().SetBinaryValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBinaryValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStringValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStringValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLongValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLongValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OpenKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumKeys)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumValues)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechFileStream>();
            let _ = (interface.vtable().Open)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpeechGrammarRule>();
            let _ = (interface.vtable().Attributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitialState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().AddResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechGrammarRuleState>();
            let _ = (interface.vtable().Rule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Transitions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddWordTransition)(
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
            let _ = (interface.vtable().AddRuleTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddSpecialTransition)(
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
            let interface = object.as_interface::<ISpeechGrammarRuleStateTransition>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Weight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PropertyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PropertyId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PropertyValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NextState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechGrammarRuleStateTransitions>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechGrammarRules>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindRule)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Dynamic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Commit)(interface.as_raw());
            let _ = (interface.vtable().CommitAndSave)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechLexicon>();
            let _ = (interface.vtable().GenerationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWords)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddPronunciation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddPronunciationByPhoneIds)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemovePronunciation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemovePronunciationByPhoneIds)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPronunciations)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetGenerationChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechLexiconPronunciation>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LangId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PartOfSpeech)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PhoneIds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Symbolic)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechLexiconPronunciations>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechLexiconWord>();
            let _ = (interface.vtable().LangId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Word)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pronunciations)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechLexiconWords>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechMMSysAudio>();
            let _ = (interface.vtable().DeviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDeviceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LineId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLineId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MMHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechMemoryStream>();
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechObjectToken>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Category)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStorageFileName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveStorageFileName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsUISupported)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DisplayUI)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MatchesAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechObjectTokenCategory>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefault)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Default)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDataKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumerateTokens)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechObjectTokens>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechPhoneConverter>();
            let _ = (interface.vtable().LanguageId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLanguageId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PhoneToId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IdToPhone)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechPhraseAlternate>();
            let _ = (interface.vtable().RecoResult)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().StartElementInResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfElementsInResult)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PhraseInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISpeechPhraseAlternates>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechPhraseElement>();
            let _ = (interface.vtable().AudioTimeOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioSizeTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioStreamOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioSizeBytes)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RetainedStreamOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RetainedSizeBytes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LexicalForm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pronunciation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequiredConfidence)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActualConfidence)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EngineConfidence)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechPhraseElements>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechPhraseInfo>();
            let _ = (interface.vtable().LanguageId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GrammarId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartTime)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AudioStreamPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioSizeBytes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RetainedSizeBytes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioSizeTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Elements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Replacements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EngineId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnginePrivateData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveToMemory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDisplayAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechPhraseInfoBuilder>();
            let _ = (interface.vtable().RestorePhraseFromMemory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechPhraseProperties>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechPhraseProperty>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FirstElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfElements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EngineConfidence)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Confidence)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Children)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechPhraseReplacement>();
            let _ = (interface.vtable().DisplayAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FirstElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfElements)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechPhraseReplacements>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechPhraseRule>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FirstElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfElements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Children)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Confidence)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EngineConfidence)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechPhraseRules>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechRecoContext>();
            let _ = (interface.vtable().Recognizer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioInputInterferenceStatus)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RequestedUIType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Voice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Voice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllowVoiceFormatMatchingOnNextSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AllowVoiceFormatMatchingOnNextSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetVoicePurgeEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VoicePurgeEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventInterests)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventInterests)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetCmdMaxAlternates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CmdMaxAlternates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRetainedAudio)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RetainedAudio)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_RetainedAudioFormat)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().RetainedAudioFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().CreateGrammar)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateResultFromMemory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Bookmark)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAdaptationData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechRecoGrammar>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecoContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CmdLoadFromFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CmdLoadFromObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CmdLoadFromResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CmdLoadFromMemory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CmdLoadFromProprietaryGrammar)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CmdSetRuleState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CmdSetRuleIdState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DictationLoad)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DictationUnload)(interface.as_raw());
            let _ = (interface.vtable().DictationSetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWordSequenceData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTextSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPronounceable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechRecoResult>();
            let _ = (interface.vtable().RecoContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Times)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_AudioFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PhraseInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Alternates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Audio)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SpeakAudio)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SaveToMemory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiscardResultInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechRecoResult2>();
            let _ = (interface.vtable().SetTextFeedback)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechRecoResultDispatch>();
            let _ = (interface.vtable().RecoContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Times)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_AudioFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PhraseInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Alternates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Audio)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SpeakAudio)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SaveToMemory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiscardResultInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetXMLResult)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetXMLErrorInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTextFeedback)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechRecoResultTimes>();
            let _ = (interface.vtable().StreamTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TickCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OffsetFromStart)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechRecognizer>();
            let _ = (interface.vtable().putref_Recognizer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recognizer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllowAudioInputFormatChangesOnNextSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AllowAudioInputFormatChangesOnNextSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().putref_AudioInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_AudioInputStream)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AudioInputStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsShared)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Profile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Profile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EmulateRecognition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRecoContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPropertyNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPropertyString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsUISupported)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DisplayUI)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRecognizers)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAudioInputs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProfiles)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechRecognizerStatus>();
            let _ = (interface.vtable().AudioStatus)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CurrentStreamPosition)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CurrentStreamNumber)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().NumberOfActiveRules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClsidEngine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportedLanguages)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechResourceLoader>();
            let _ = (interface.vtable().LoadResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLocalCopy)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReleaseLocalCopy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechTextSelectionInformation>();
            let _ = (interface.vtable().SetActiveOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActiveOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActiveLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActiveLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelectionOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectionOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelectionLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectionLength)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechVoice>();
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Voice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Voice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioOutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_AudioOutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AudioOutputStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_AudioOutputStream)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Rate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Volume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllowAudioOutputFormatChangesOnNextSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AllowAudioOutputFormatChangesOnNextSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EventInterests)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventInterests)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAlertBoundary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AlertBoundary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSynchronousSpeakTimeout)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SynchronousSpeakTimeout)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Speak)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SpeakStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().Skip)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetVoices)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAudioOutputs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WaitUntilDone)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SpeakCompleteEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUISupported)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DisplayUI)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISpeechVoiceStatus>();
            let _ =
                (interface.vtable().CurrentStreamNumber)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().LastStreamNumberQueued)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastHResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunningState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InputWordPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InputWordLength)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().InputSentencePosition)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().InputSentenceLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastBookmark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastBookmarkId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PhonemeId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VisemeId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechWaveFormatEx>();
            let _ = (interface.vtable().FormatTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormatTag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Channels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChannels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SamplesPerSec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSamplesPerSec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AvgBytesPerSec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAvgBytesPerSec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BlockAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBlockAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BitsPerSample)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBitsPerSample)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtraData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExtraData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpeechXMLRecoResult>();
            let _ = (interface.vtable().GetXMLResult)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetXMLErrorInfo)(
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
            let interface = object.as_interface::<_ISpPrivateEngineCall>();
            let _ = (interface.vtable().CallEngine)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CallEngineEx)(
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
        758,
        "every cataloged Windows.Win32.Media.Speech COM method and required base vtable slot was dispatched"
    );
}
