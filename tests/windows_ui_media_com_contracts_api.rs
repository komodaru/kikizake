#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Data::Xml::XmlLite::*;
use windows::Win32::Gaming::*;
use windows::Win32::Media::Audio::Apo::*;
use windows::Win32::Media::Audio::Endpoints::*;
use windows::Win32::Media::DxMediaObjects::*;
use windows::Win32::Media::LibrarySharingServices::*;
use windows::Win32::System::AssessmentTool::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::SideShow::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::ColorSystem::*;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::Input::Ime::*;
use windows::Win32::UI::Input::Ink::*;
use windows::Win32::UI::Input::Touch::*;
use windows::Win32::UI::LegacyWindowsEnvironmentFeatures::*;
use windows::Win32::UI::Ribbon::*;
use windows::Win32::UI::Shell::PropertiesSystem::*;
use windows::Win32::UI::Wpf::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IActiveIME,
    IActiveIME2,
    IActiveIMMApp,
    IActiveIMMIME,
    IActiveIMMMessagePumpOwner,
    IActiveIMMRegistrar,
    IEnumInputContext,
    IEnumRegisterWordA,
    IEnumRegisterWordW,
    IFECommon,
    IFEDictionary,
    IFELanguage,
    IImePad,
    IImePadApplet,
    IImePlugInDictDictionaryList,
    IImeSpecifyApplets,
    IXmlReader,
    IXmlResolver,
    IXmlWriter,
    IXmlWriterLite,
    IInertiaProcessor,
    IManipulationProcessor,
    _IManipulationEvents,
    IMILBitmapEffect,
    IMILBitmapEffectConnections,
    IMILBitmapEffectConnectionsInfo,
    IMILBitmapEffectConnector,
    IMILBitmapEffectConnectorInfo,
    IMILBitmapEffectEvents,
    IMILBitmapEffectFactory,
    IMILBitmapEffectGroup,
    IMILBitmapEffectGroupImpl,
    IMILBitmapEffectImpl,
    IMILBitmapEffectInputConnector,
    IMILBitmapEffectInteriorInputConnector,
    IMILBitmapEffectInteriorOutputConnector,
    IMILBitmapEffectOutputConnector,
    IMILBitmapEffectOutputConnectorImpl,
    IMILBitmapEffectPrimitive,
    IMILBitmapEffectPrimitiveImpl,
    IMILBitmapEffectRenderContext,
    IMILBitmapEffectRenderContextImpl,
    IMILBitmapEffects,
    IGameExplorer,
    IGameExplorer2,
    IGameStatistics,
    IGameStatisticsMgr,
    IXblIdpAuthManager,
    IXblIdpAuthManager2,
    IXblIdpAuthTokenResult,
    IXblIdpAuthTokenResult2,
    IImageList,
    IImageList2,
    ISideShowBulkCapabilities,
    ISideShowCapabilities,
    ISideShowCapabilitiesCollection,
    ISideShowContent,
    ISideShowContentManager,
    ISideShowEvents,
    ISideShowKeyCollection,
    ISideShowNotification,
    ISideShowNotificationManager,
    ISideShowPropVariantCollection,
    ISideShowSession,
    IAudioEndpointFormatControl,
    IAudioEndpointLastBufferControl,
    IAudioEndpointOffloadStreamMeter,
    IAudioEndpointOffloadStreamMute,
    IAudioEndpointOffloadStreamVolume,
    IAudioEndpointVolume,
    IAudioEndpointVolumeCallback,
    IAudioEndpointVolumeEx,
    IAudioLfxControl,
    IAudioMeterInformation,
    IHardwareAudioEngineBase,
    IDMOQualityControl,
    IDMOVideoOutputOptimizations,
    IEnumDMO,
    IMediaBuffer,
    IMediaObject,
    IMediaObjectInPlace,
    IApoAuxiliaryInputConfiguration,
    IApoAuxiliaryInputRT,
    IAudioDeviceModulesClient,
    IAudioMediaType,
    IAudioProcessingObject,
    IAudioProcessingObjectConfiguration,
    IAudioProcessingObjectLoggingService,
    IAudioProcessingObjectNotifications,
    IAudioProcessingObjectNotifications2,
    IAudioProcessingObjectRT,
    IAudioProcessingObjectRTQueueService,
    IAudioProcessingObjectVBR,
    IAudioSystemEffects2,
    IAudioSystemEffects,
    IAudioSystemEffects3,
    IAudioSystemEffectsCustomFormats,
    IUIApplication,
    IUICollection,
    IUICollectionChangedEvent,
    IUICommandHandler,
    IUIContextualUI,
    IUIEventLogger,
    IUIEventingManager,
    IUIFramework,
    IUIImage,
    IUIImageFromBitmap,
    IUIRibbon,
    IUISimplePropertySet,
    IWindowsMediaLibrarySharingDevice,
    IDispatch,
    IWindowsMediaLibrarySharingDeviceProperties,
    IWindowsMediaLibrarySharingDeviceProperty,
    IWindowsMediaLibrarySharingDevices,
    IWindowsMediaLibrarySharingServices,
    IADesktopP2,
    IActiveDesktopP,
    IBriefcaseInitiator,
    IEmptyVolumeCache,
    IEmptyVolumeCache2,
    IEmptyVolumeCacheCallBack,
    IReconcilableObject,
    IReconcileInitiator,
    IInkCommitRequestHandler,
    IInkD2DRenderer,
    IInkD2DRenderer2,
    IInkDesktopHost,
    IInkHostWorkItem,
    IInkPresenterDesktop,
    IDeviceModelPlugIn,
    IGamutMapModelPlugIn,
    IAccessibleWinSAT,
    IAccessible,
    IInitiateWinSATAssessment,
    IProvideWinSATAssessmentInfo,
    IProvideWinSATResultsInfo,
    IProvideWinSATVisuals,
    IQueryAllWinSATAssessments,
    IQueryOEMWinSATCustomization,
    IQueryRecentWinSATAssessment,
    IWinSATInitiateEvents,
    ICreateObject,
    IDelayedPropertyStoreFactory,
    IPropertyStoreFactory,
    IInitializeWithFile,
    IInitializeWithStream,
    INamedPropertyStore,
    IObjectWithPropertyKey,
    IPersistSerializedPropStorage,
    IPersistSerializedPropStorage2,
    IPropertyChange,
    IPropertyChangeArray,
    IPropertyDescription,
    IPropertyDescription2,
    IPropertyDescriptionAliasInfo,
    IPropertyDescriptionList,
    IPropertyDescriptionRelatedPropertyInfo,
    IPropertyDescriptionSearchInfo,
    IPropertyEnumType,
    IPropertyEnumType2,
    IPropertyEnumTypeList,
    IPropertyStore,
    IPropertyStoreCache,
    IPropertyStoreCapabilities,
    IPropertySystem,
    IPropertySystemChangeNotify,
    IPropertyUI
)]
#[derive(Default)]
struct UiMediaContractMock {
    invocations: AtomicUsize,
}

impl UiMediaContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(UiMediaContractMock_Impl);

impl IActiveIME_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Inquire(&self, dwsysteminfoflags: u32, pimeinfo: *mut IMEINFO, szwndclass: windows_core::PWSTR, pdwprivate: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConversionList(&self, himc: HIMC, szsource: &windows_core::PCWSTR, uflag: u32, ubuflen: u32, pdest: *mut CANDIDATELIST, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Configure(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, hwnd: windows::Win32::Foundation::HWND, dwmode: u32, pregisterword: *const REGISTERWORDW) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Destroy(&self, ureserved: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Escape(&self, himc: HIMC, uescape: u32, pdata: *mut core::ffi::c_void, plresult: *mut windows::Win32::Foundation::LRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetActiveContext(&self, himc: HIMC, fflag: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessKey(&self, himc: HIMC, uvirkey: u32, lparam: u32, pbkeystate: *const u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Notify(&self, himc: HIMC, dwaction: u32, dwindex: u32, dwvalue: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Select(&self, himc: HIMC, fselect: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCompositionString(&self, himc: HIMC, dwindex: u32, pcomp: *const core::ffi::c_void, dwcomplen: u32, pread: *const core::ffi::c_void, dwreadlen: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ToAsciiEx(&self, uvirkey: u32, uscancode: u32, pbkeystate: *const u8, fustate: u32, himc: HIMC, pdwtransbuf: *mut u32, pusize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterWord(&self, szreading: &windows_core::PCWSTR, dwstyle: u32, szstring: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterWord(&self, szreading: &windows_core::PCWSTR, dwstyle: u32, szstring: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRegisterWordStyle(&self, nitem: u32, pstylebuf: *mut STYLEBUFW, pubufsize: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumRegisterWord(&self, szreading: &windows_core::PCWSTR, dwstyle: u32, szregister: &windows_core::PCWSTR, pdata: *const core::ffi::c_void) -> windows_core::Result<IEnumRegisterWordW>;);
    impl_com_contract_result_method!(fn GetCodePageA(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetLangId(&self) -> windows_core::Result<u16>;);
}

impl IActiveIME2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Sleep(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unsleep(&self, fdead: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IActiveIMMApp_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn AssociateContext(&self, hwnd: windows::Win32::Foundation::HWND, hime: HIMC) -> windows_core::Result<HIMC>;);
    impl_com_contract_result_method!(fn ConfigureIMEA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, hwnd: windows::Win32::Foundation::HWND, dwmode: u32, pdata: *const REGISTERWORDA) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConfigureIMEW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, hwnd: windows::Win32::Foundation::HWND, dwmode: u32, pdata: *const REGISTERWORDW) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateContext(&self) -> windows_core::Result<HIMC>;);
    impl_com_contract_result_method!(fn DestroyContext(&self, hime: HIMC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumRegisterWordA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, szreading: &windows_core::PCSTR, dwstyle: u32, szregister: &windows_core::PCSTR, pdata: *const core::ffi::c_void) -> windows_core::Result<IEnumRegisterWordA>;);
    impl_com_contract_result_method!(fn EnumRegisterWordW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, szreading: &windows_core::PCWSTR, dwstyle: u32, szregister: &windows_core::PCWSTR, pdata: *const core::ffi::c_void) -> windows_core::Result<IEnumRegisterWordW>;);
    impl_com_contract_result_method!(fn EscapeA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, himc: HIMC, uescape: u32, pdata: *mut core::ffi::c_void, plresult: *mut windows::Win32::Foundation::LRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EscapeW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, himc: HIMC, uescape: u32, pdata: *mut core::ffi::c_void, plresult: *mut windows::Win32::Foundation::LRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCandidateListA(&self, himc: HIMC, dwindex: u32, ubuflen: u32, pcandlist: *mut CANDIDATELIST, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCandidateListW(&self, himc: HIMC, dwindex: u32, ubuflen: u32, pcandlist: *mut CANDIDATELIST, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCandidateListCountA(&self, himc: HIMC, pdwlistsize: *mut u32, pdwbuflen: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCandidateListCountW(&self, himc: HIMC, pdwlistsize: *mut u32, pdwbuflen: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCandidateWindow(&self, himc: HIMC, dwindex: u32, pcandidate: *mut CANDIDATEFORM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCompositionFontA(&self, himc: HIMC, plf: *mut windows::Win32::Graphics::Gdi::LOGFONTA) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCompositionFontW(&self, himc: HIMC, plf: *mut windows::Win32::Graphics::Gdi::LOGFONTW) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCompositionStringA(&self, himc: HIMC, dwindex: u32, dwbuflen: u32, plcopied: *mut i32, pbuf: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCompositionStringW(&self, himc: HIMC, dwindex: u32, dwbuflen: u32, plcopied: *mut i32, pbuf: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCompositionWindow(&self, himc: HIMC, pcompform: *mut COMPOSITIONFORM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetContext(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<HIMC>;);
    impl_com_contract_result_method!(fn GetConversionListA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, himc: HIMC, psrc: &windows_core::PCSTR, ubuflen: u32, uflag: u32, pdst: *mut CANDIDATELIST, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConversionListW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, himc: HIMC, psrc: &windows_core::PCWSTR, ubuflen: u32, uflag: u32, pdst: *mut CANDIDATELIST, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConversionStatus(&self, himc: HIMC, pfdwconversion: *mut u32, pfdwsentence: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDefaultIMEWnd(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<windows::Win32::Foundation::HWND>;);
    impl_com_contract_result_method!(fn GetDescriptionA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, ubuflen: u32, szdescription: windows_core::PSTR, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDescriptionW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, ubuflen: u32, szdescription: windows_core::PWSTR, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetGuideLineA(&self, himc: HIMC, dwindex: u32, dwbuflen: u32, pbuf: windows_core::PSTR, pdwresult: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetGuideLineW(&self, himc: HIMC, dwindex: u32, dwbuflen: u32, pbuf: windows_core::PWSTR, pdwresult: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIMEFileNameA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, ubuflen: u32, szfilename: windows_core::PSTR, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIMEFileNameW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, ubuflen: u32, szfilename: windows_core::PWSTR, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOpenStatus(&self, himc: HIMC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, fdwindex: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetRegisterWordStyleA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, nitem: u32, pstylebuf: *mut STYLEBUFA, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRegisterWordStyleW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, nitem: u32, pstylebuf: *mut STYLEBUFW, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStatusWindowPos(&self, himc: HIMC) -> windows_core::Result<windows::Win32::Foundation::POINT>;);
    impl_com_contract_result_method!(fn GetVirtualKey(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn InstallIMEA(&self, szimefilename: &windows_core::PCSTR, szlayouttext: &windows_core::PCSTR) -> windows_core::Result<windows::Win32::UI::Input::KeyboardAndMouse::HKL>;);
    impl_com_contract_result_method!(fn InstallIMEW(&self, szimefilename: &windows_core::PCWSTR, szlayouttext: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::UI::Input::KeyboardAndMouse::HKL>;);
    impl_com_contract_result_method!(fn IsIME(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsUIMessageA(&self, hwndime: windows::Win32::Foundation::HWND, msg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsUIMessageW(&self, hwndime: windows::Win32::Foundation::HWND, msg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NotifyIME(&self, himc: HIMC, dwaction: u32, dwindex: u32, dwvalue: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterWordA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, szreading: &windows_core::PCSTR, dwstyle: u32, szregister: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterWordW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, szreading: &windows_core::PCWSTR, dwstyle: u32, szregister: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReleaseContext(&self, hwnd: windows::Win32::Foundation::HWND, himc: HIMC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCandidateWindow(&self, himc: HIMC, pcandidate: *const CANDIDATEFORM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCompositionFontA(&self, himc: HIMC, plf: *const windows::Win32::Graphics::Gdi::LOGFONTA) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCompositionFontW(&self, himc: HIMC, plf: *const windows::Win32::Graphics::Gdi::LOGFONTW) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCompositionStringA(&self, himc: HIMC, dwindex: u32, pcomp: *const core::ffi::c_void, dwcomplen: u32, pread: *const core::ffi::c_void, dwreadlen: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCompositionStringW(&self, himc: HIMC, dwindex: u32, pcomp: *const core::ffi::c_void, dwcomplen: u32, pread: *const core::ffi::c_void, dwreadlen: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCompositionWindow(&self, himc: HIMC, pcompform: *const COMPOSITIONFORM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetConversionStatus(&self, himc: HIMC, fdwconversion: u32, fdwsentence: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetOpenStatus(&self, himc: HIMC, fopen: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetStatusWindowPos(&self, himc: HIMC, pptpos: *const windows::Win32::Foundation::POINT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SimulateHotKey(&self, hwnd: windows::Win32::Foundation::HWND, dwhotkeyid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterWordA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, szreading: &windows_core::PCSTR, dwstyle: u32, szunregister: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterWordW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, szreading: &windows_core::PCWSTR, dwstyle: u32, szunregister: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Activate(&self, frestorelayout: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Deactivate(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnDefWindowProc(&self, hwnd: windows::Win32::Foundation::HWND, msg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows::Win32::Foundation::LRESULT>;);
    impl_com_contract_result_method!(fn FilterClientWindows(&self, aaclasslist: *const u16, usize: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCodePageA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetLangId(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn AssociateContextEx(&self, hwnd: windows::Win32::Foundation::HWND, himc: HIMC, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisableIME(&self, idthread: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetImeMenuItemsA(&self, himc: HIMC, dwflags: u32, dwtype: u32, pimeparentmenu: *const IMEMENUITEMINFOA, pimemenu: *mut IMEMENUITEMINFOA, dwsize: u32, pdwresult: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetImeMenuItemsW(&self, himc: HIMC, dwflags: u32, dwtype: u32, pimeparentmenu: *const IMEMENUITEMINFOW, pimemenu: *mut IMEMENUITEMINFOW, dwsize: u32, pdwresult: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumInputContext(&self, idthread: u32) -> windows_core::Result<IEnumInputContext>;);
}

impl IActiveIMMIME_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn AssociateContext(&self, hwnd: windows::Win32::Foundation::HWND, hime: HIMC) -> windows_core::Result<HIMC>;);
    impl_com_contract_result_method!(fn ConfigureIMEA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, hwnd: windows::Win32::Foundation::HWND, dwmode: u32, pdata: *const REGISTERWORDA) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConfigureIMEW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, hwnd: windows::Win32::Foundation::HWND, dwmode: u32, pdata: *const REGISTERWORDW) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateContext(&self) -> windows_core::Result<HIMC>;);
    impl_com_contract_result_method!(fn DestroyContext(&self, hime: HIMC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumRegisterWordA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, szreading: &windows_core::PCSTR, dwstyle: u32, szregister: &windows_core::PCSTR, pdata: *const core::ffi::c_void) -> windows_core::Result<IEnumRegisterWordA>;);
    impl_com_contract_result_method!(fn EnumRegisterWordW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, szreading: &windows_core::PCWSTR, dwstyle: u32, szregister: &windows_core::PCWSTR, pdata: *const core::ffi::c_void) -> windows_core::Result<IEnumRegisterWordW>;);
    impl_com_contract_result_method!(fn EscapeA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, himc: HIMC, uescape: u32, pdata: *mut core::ffi::c_void, plresult: *mut windows::Win32::Foundation::LRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EscapeW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, himc: HIMC, uescape: u32, pdata: *mut core::ffi::c_void, plresult: *mut windows::Win32::Foundation::LRESULT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCandidateListA(&self, himc: HIMC, dwindex: u32, ubuflen: u32, pcandlist: *mut CANDIDATELIST, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCandidateListW(&self, himc: HIMC, dwindex: u32, ubuflen: u32, pcandlist: *mut CANDIDATELIST, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCandidateListCountA(&self, himc: HIMC, pdwlistsize: *mut u32, pdwbuflen: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCandidateListCountW(&self, himc: HIMC, pdwlistsize: *mut u32, pdwbuflen: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCandidateWindow(&self, himc: HIMC, dwindex: u32, pcandidate: *mut CANDIDATEFORM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCompositionFontA(&self, himc: HIMC, plf: *mut windows::Win32::Graphics::Gdi::LOGFONTA) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCompositionFontW(&self, himc: HIMC, plf: *mut windows::Win32::Graphics::Gdi::LOGFONTW) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCompositionStringA(&self, himc: HIMC, dwindex: u32, dwbuflen: u32, plcopied: *mut i32, pbuf: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCompositionStringW(&self, himc: HIMC, dwindex: u32, dwbuflen: u32, plcopied: *mut i32, pbuf: *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCompositionWindow(&self, himc: HIMC, pcompform: *mut COMPOSITIONFORM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetContext(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<HIMC>;);
    impl_com_contract_result_method!(fn GetConversionListA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, himc: HIMC, psrc: &windows_core::PCSTR, ubuflen: u32, uflag: u32, pdst: *mut CANDIDATELIST, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConversionListW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, himc: HIMC, psrc: &windows_core::PCWSTR, ubuflen: u32, uflag: u32, pdst: *mut CANDIDATELIST, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConversionStatus(&self, himc: HIMC, pfdwconversion: *mut u32, pfdwsentence: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDefaultIMEWnd(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<windows::Win32::Foundation::HWND>;);
    impl_com_contract_result_method!(fn GetDescriptionA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, ubuflen: u32, szdescription: windows_core::PSTR, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDescriptionW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, ubuflen: u32, szdescription: windows_core::PWSTR, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetGuideLineA(&self, himc: HIMC, dwindex: u32, dwbuflen: u32, pbuf: windows_core::PSTR, pdwresult: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetGuideLineW(&self, himc: HIMC, dwindex: u32, dwbuflen: u32, pbuf: windows_core::PWSTR, pdwresult: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIMEFileNameA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, ubuflen: u32, szfilename: windows_core::PSTR, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIMEFileNameW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, ubuflen: u32, szfilename: windows_core::PWSTR, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOpenStatus(&self, himc: HIMC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, fdwindex: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetRegisterWordStyleA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, nitem: u32, pstylebuf: *mut STYLEBUFA, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRegisterWordStyleW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, nitem: u32, pstylebuf: *mut STYLEBUFW, pucopied: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStatusWindowPos(&self, himc: HIMC) -> windows_core::Result<windows::Win32::Foundation::POINT>;);
    impl_com_contract_result_method!(fn GetVirtualKey(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn InstallIMEA(&self, szimefilename: &windows_core::PCSTR, szlayouttext: &windows_core::PCSTR) -> windows_core::Result<windows::Win32::UI::Input::KeyboardAndMouse::HKL>;);
    impl_com_contract_result_method!(fn InstallIMEW(&self, szimefilename: &windows_core::PCWSTR, szlayouttext: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::UI::Input::KeyboardAndMouse::HKL>;);
    impl_com_contract_result_method!(fn IsIME(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsUIMessageA(&self, hwndime: windows::Win32::Foundation::HWND, msg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsUIMessageW(&self, hwndime: windows::Win32::Foundation::HWND, msg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NotifyIME(&self, himc: HIMC, dwaction: u32, dwindex: u32, dwvalue: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterWordA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, szreading: &windows_core::PCSTR, dwstyle: u32, szregister: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterWordW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, szreading: &windows_core::PCWSTR, dwstyle: u32, szregister: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReleaseContext(&self, hwnd: windows::Win32::Foundation::HWND, himc: HIMC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCandidateWindow(&self, himc: HIMC, pcandidate: *const CANDIDATEFORM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCompositionFontA(&self, himc: HIMC, plf: *const windows::Win32::Graphics::Gdi::LOGFONTA) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCompositionFontW(&self, himc: HIMC, plf: *const windows::Win32::Graphics::Gdi::LOGFONTW) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCompositionStringA(&self, himc: HIMC, dwindex: u32, pcomp: *const core::ffi::c_void, dwcomplen: u32, pread: *const core::ffi::c_void, dwreadlen: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCompositionStringW(&self, himc: HIMC, dwindex: u32, pcomp: *const core::ffi::c_void, dwcomplen: u32, pread: *const core::ffi::c_void, dwreadlen: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCompositionWindow(&self, himc: HIMC, pcompform: *const COMPOSITIONFORM) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetConversionStatus(&self, himc: HIMC, fdwconversion: u32, fdwsentence: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetOpenStatus(&self, himc: HIMC, fopen: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetStatusWindowPos(&self, himc: HIMC, pptpos: *const windows::Win32::Foundation::POINT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SimulateHotKey(&self, hwnd: windows::Win32::Foundation::HWND, dwhotkeyid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterWordA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, szreading: &windows_core::PCSTR, dwstyle: u32, szunregister: &windows_core::PCSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterWordW(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL, szreading: &windows_core::PCWSTR, dwstyle: u32, szunregister: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GenerateMessage(&self, himc: HIMC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LockIMC(&self, himc: HIMC) -> windows_core::Result<*mut INPUTCONTEXT>;);
    impl_com_contract_result_method!(fn UnlockIMC(&self, himc: HIMC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIMCLockCount(&self, himc: HIMC) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn CreateIMCC(&self, dwsize: u32) -> windows_core::Result<HIMCC>;);
    impl_com_contract_result_method!(fn DestroyIMCC(&self, himcc: HIMCC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LockIMCC(&self, himcc: HIMCC, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnlockIMCC(&self, himcc: HIMCC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReSizeIMCC(&self, himcc: HIMCC, dwsize: u32) -> windows_core::Result<HIMCC>;);
    impl_com_contract_result_method!(fn GetIMCCSize(&self, himcc: HIMCC) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetIMCCLockCount(&self, himcc: HIMCC) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetHotKey(&self, dwhotkeyid: u32, pumodifiers: *mut u32, puvkey: *mut u32, phkl: *mut windows::Win32::UI::Input::KeyboardAndMouse::HKL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetHotKey(&self, dwhotkeyid: u32, umodifiers: u32, uvkey: u32, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateSoftKeyboard(&self, utype: u32, howner: windows::Win32::Foundation::HWND, x: i32, y: i32) -> windows_core::Result<windows::Win32::Foundation::HWND>;);
    impl_com_contract_result_method!(fn DestroySoftKeyboard(&self, hsoftkbdwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShowSoftKeyboard(&self, hsoftkbdwnd: windows::Win32::Foundation::HWND, ncmdshow: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCodePageA(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetLangId(&self, hkl: windows::Win32::UI::Input::KeyboardAndMouse::HKL) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn KeybdEvent(&self, lgidime: u16, bvk: u8, bscan: u8, dwflags: u32, dwextrainfo: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LockModal(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnlockModal(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AssociateContextEx(&self, hwnd: windows::Win32::Foundation::HWND, himc: HIMC, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisableIME(&self, idthread: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetImeMenuItemsA(&self, himc: HIMC, dwflags: u32, dwtype: u32, pimeparentmenu: *const IMEMENUITEMINFOA, pimemenu: *mut IMEMENUITEMINFOA, dwsize: u32, pdwresult: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetImeMenuItemsW(&self, himc: HIMC, dwflags: u32, dwtype: u32, pimeparentmenu: *const IMEMENUITEMINFOW, pimemenu: *mut IMEMENUITEMINFOW, dwsize: u32, pdwresult: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumInputContext(&self, idthread: u32) -> windows_core::Result<IEnumInputContext>;);
    impl_com_contract_result_method!(fn RequestMessageA(&self, himc: HIMC, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows::Win32::Foundation::LRESULT>;);
    impl_com_contract_result_method!(fn RequestMessageW(&self, himc: HIMC, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows::Win32::Foundation::LRESULT>;);
    impl_com_contract_result_method!(fn SendIMCA(&self, hwnd: windows::Win32::Foundation::HWND, umsg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows::Win32::Foundation::LRESULT>;);
    impl_com_contract_result_method!(fn SendIMCW(&self, hwnd: windows::Win32::Foundation::HWND, umsg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows::Win32::Foundation::LRESULT>;);
    impl_com_contract_result_method!(fn IsSleeping(&self) -> windows_core::Result<()>;);
}

impl IActiveIMMMessagePumpOwner_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Start(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn End(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnTranslateMessage(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Pause(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Resume(&self, dwcookie: u32) -> windows_core::Result<()>;);
}

impl IActiveIMMRegistrar_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn RegisterIME(&self, rclsid: *const windows_core::GUID, lgid: u16, psziconfile: &windows_core::PCWSTR, pszdesc: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterIME(&self, rclsid: *const windows_core::GUID) -> windows_core::Result<()>;);
}

impl IEnumInputContext_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<IEnumInputContext>;);
    impl_com_contract_result_method!(fn Next(&self, ulcount: u32, rginputcontext: *mut HIMC, pcfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, ulcount: u32) -> windows_core::Result<()>;);
}

impl IEnumRegisterWordA_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<IEnumRegisterWordA>;);
    impl_com_contract_result_method!(fn Next(&self, ulcount: u32, rgregisterword: *mut REGISTERWORDA, pcfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, ulcount: u32) -> windows_core::Result<()>;);
}

impl IEnumRegisterWordW_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<IEnumRegisterWordW>;);
    impl_com_contract_result_method!(fn Next(&self, ulcount: u32, rgregisterword: *mut REGISTERWORDW, pcfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, ulcount: u32) -> windows_core::Result<()>;);
}

impl IFECommon_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn IsDefaultIME(&self, szname: &windows_core::PCSTR, cszname: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDefaultIME(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InvokeWordRegDialog(&self, pimedlg: *mut IMEDLG) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InvokeDictToolDialog(&self, pimedlg: *mut IMEDLG) -> windows_core::Result<()>;);
}

impl IFEDictionary_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Open(&self, pchdictpath: windows_core::PSTR, pshf: *mut IMESHF) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetHeader(&self, pchdictpath: windows_core::PSTR, pshf: *mut IMESHF, pjfmt: *mut IMEFMT, pultype: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DisplayProperty(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPosTable(&self, prgpostbl: *mut *mut POSTBL, pcpostbl: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetWords(&self, pwchfirst: &windows_core::PCWSTR, pwchlast: &windows_core::PCWSTR, pwchdisplay: &windows_core::PCWSTR, ulpos: u32, ulselect: u32, ulwordsrc: u32, pchbuffer: *mut u8, cbbuffer: u32, pcwrd: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NextWords(&self, pchbuffer: *mut u8, cbbuffer: u32, pcwrd: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Create(&self, pchdictpath: &windows_core::PCSTR, pshf: *mut IMESHF) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetHeader(&self, pshf: *mut IMESHF) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn ExistWord(&self, pwrd: *mut IMEWRD) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn ExistDependency(&self, pdp: *mut IMEDP) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterWord(&self, reg: IMEREG, pwrd: *mut IMEWRD) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterDependency(&self, reg: IMEREG, pdp: *mut IMEDP) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDependencies(&self, pwchkakarireading: &windows_core::PCWSTR, pwchkakaridisplay: &windows_core::PCWSTR, ulkakaripos: u32, pwchukereading: &windows_core::PCWSTR, pwchukedisplay: &windows_core::PCWSTR, ulukepos: u32, jrel: IMEREL, ulwordsrc: u32, pchbuffer: *mut u8, cbbuffer: u32, pcdp: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn NextDependencies(&self, pchbuffer: *mut u8, cbbuffer: u32, pcdp: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertFromOldMSIME(&self, pchdic: &windows_core::PCSTR, pfnlog: PFNLOG, reg: IMEREG) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ConvertFromUserToSys(&self) -> windows_core::Result<()>;);
}

impl IFELanguage_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Open(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetJMorphResult(&self, dwrequest: u32, dwcmode: u32, cwchinput: i32, pwchinput: &windows_core::PCWSTR, pfcinfo: *mut u32, ppresult: *mut *mut MORRSLT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConversionModeCaps(&self, pdwcaps: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPhonetic(&self, string: &windows_core::BSTR, start: i32, length: i32, phonetic: *mut windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConversion(&self, string: &windows_core::BSTR, start: i32, length: i32, result: *mut windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IImePad_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Request(&self, piimepadapplet: windows_core::Ref<'_, IImePadApplet>, reqid: &IME_PAD_REQUEST_FLAGS, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()>;);
}

impl IImePadApplet_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, lpiimepad: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Terminate(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAppletConfig(&self, lpappletcfg: *mut IMEAPPLETCFG) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateUI(&self, hwndparent: windows::Win32::Foundation::HWND, lpimeappletui: *mut IMEAPPLETUI) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Notify(&self, lpimepad: windows_core::Ref<'_, windows_core::IUnknown>, notify: i32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<()>;);
}

impl IImePlugInDictDictionaryList_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetDictionariesInUse(&self, prgdictionaryguid: *mut *mut windows::Win32::System::Com::SAFEARRAY, prgdatecreated: *mut *mut windows::Win32::System::Com::SAFEARRAY, prgfencrypted: *mut *mut windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeleteDictionary(&self, bstrdictionaryguid: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IImeSpecifyApplets_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetAppletIIDList(&self, refiid: *const windows_core::GUID, lpiidlist: *mut APPLETIDLIST) -> windows_core::Result<()>;);
}

impl IXmlReader_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetInput(&self, pinput: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, nproperty: u32) -> windows_core::Result<isize>;);
    impl_com_contract_result_method!(fn SetProperty(&self, nproperty: u32, pvalue: isize) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn Read(&self, pnodetype: *mut XmlNodeType) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn GetNodeType(&self) -> windows_core::Result<XmlNodeType>;);
    impl_com_contract_default_method!(fn MoveToFirstAttribute(&self) -> windows_core::HRESULT;);
    impl_com_contract_default_method!(fn MoveToNextAttribute(&self) -> windows_core::HRESULT;);
    impl_com_contract_default_method!(fn MoveToAttributeByName(&self, pwszlocalname: &windows_core::PCWSTR, pwsznamespaceuri: &windows_core::PCWSTR) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn MoveToElement(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetQualifiedName(&self, ppwszqualifiedname: *mut windows_core::PCWSTR, pcwchqualifiedname: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNamespaceUri(&self, ppwsznamespaceuri: *mut windows_core::PCWSTR, pcwchnamespaceuri: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLocalName(&self, ppwszlocalname: *mut windows_core::PCWSTR, pcwchlocalname: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPrefix(&self, ppwszprefix: *mut windows_core::PCWSTR, pcwchprefix: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetValue(&self, ppwszvalue: *mut windows_core::PCWSTR, pcwchvalue: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn ReadValueChunk(&self, pwchbuffer: windows_core::PWSTR, cwchchunksize: u32, pcwchread: *mut u32) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn GetBaseUri(&self, ppwszbaseuri: *mut windows_core::PCWSTR, pcwchbaseuri: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn IsDefault(&self) -> windows_core::BOOL;);
    impl_com_contract_default_method!(fn IsEmptyElement(&self) -> windows_core::BOOL;);
    impl_com_contract_result_method!(fn GetLineNumber(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetLinePosition(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetAttributeCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetDepth(&self) -> windows_core::Result<u32>;);
    impl_com_contract_default_method!(fn IsEOF(&self) -> windows_core::BOOL;);
}

impl IXmlResolver_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn ResolveUri(&self, pwszbaseuri: &windows_core::PCWSTR, pwszpublicidentifier: &windows_core::PCWSTR, pwszsystemidentifier: &windows_core::PCWSTR) -> windows_core::Result<windows_core::IUnknown>;);
}

impl IXmlWriter_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetOutput(&self, poutput: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, nproperty: u32) -> windows_core::Result<isize>;);
    impl_com_contract_result_method!(fn SetProperty(&self, nproperty: u32, pvalue: isize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteAttributes(&self, preader: windows_core::Ref<'_, IXmlReader>, fwritedefaultattributes: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteAttributeString(&self, pwszprefix: &windows_core::PCWSTR, pwszlocalname: &windows_core::PCWSTR, pwsznamespaceuri: &windows_core::PCWSTR, pwszvalue: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteCData(&self, pwsztext: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteCharEntity(&self, wch: u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteChars(&self, pwch: &windows_core::PCWSTR, cwch: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteComment(&self, pwszcomment: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteDocType(&self, pwszname: &windows_core::PCWSTR, pwszpublicid: &windows_core::PCWSTR, pwszsystemid: &windows_core::PCWSTR, pwszsubset: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteElementString(&self, pwszprefix: &windows_core::PCWSTR, pwszlocalname: &windows_core::PCWSTR, pwsznamespaceuri: &windows_core::PCWSTR, pwszvalue: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteEndDocument(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteEndElement(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteEntityRef(&self, pwszname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteFullEndElement(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteName(&self, pwszname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteNmToken(&self, pwsznmtoken: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteNode(&self, preader: windows_core::Ref<'_, IXmlReader>, fwritedefaultattributes: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteNodeShallow(&self, preader: windows_core::Ref<'_, IXmlReader>, fwritedefaultattributes: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteProcessingInstruction(&self, pwszname: &windows_core::PCWSTR, pwsztext: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteQualifiedName(&self, pwszlocalname: &windows_core::PCWSTR, pwsznamespaceuri: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteRaw(&self, pwszdata: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteRawChars(&self, pwch: &windows_core::PCWSTR, cwch: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteStartDocument(&self, standalone: XmlStandalone) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteStartElement(&self, pwszprefix: &windows_core::PCWSTR, pwszlocalname: &windows_core::PCWSTR, pwsznamespaceuri: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteString(&self, pwsztext: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteSurrogateCharEntity(&self, wchlow: u16, wchhigh: u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteWhitespace(&self, pwszwhitespace: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Flush(&self) -> windows_core::Result<()>;);
}

impl IXmlWriterLite_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetOutput(&self, poutput: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProperty(&self, nproperty: u32) -> windows_core::Result<isize>;);
    impl_com_contract_result_method!(fn SetProperty(&self, nproperty: u32, pvalue: isize) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteAttributes(&self, preader: windows_core::Ref<'_, IXmlReader>, fwritedefaultattributes: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteAttributeString(&self, pwszqname: &windows_core::PCWSTR, cwszqname: u32, pwszvalue: &windows_core::PCWSTR, cwszvalue: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteCData(&self, pwsztext: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteCharEntity(&self, wch: u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteChars(&self, pwch: &windows_core::PCWSTR, cwch: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteComment(&self, pwszcomment: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteDocType(&self, pwszname: &windows_core::PCWSTR, pwszpublicid: &windows_core::PCWSTR, pwszsystemid: &windows_core::PCWSTR, pwszsubset: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteElementString(&self, pwszqname: &windows_core::PCWSTR, cwszqname: u32, pwszvalue: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteEndDocument(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteEndElement(&self, pwszqname: &windows_core::PCWSTR, cwszqname: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteEntityRef(&self, pwszname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteFullEndElement(&self, pwszqname: &windows_core::PCWSTR, cwszqname: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteName(&self, pwszname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteNmToken(&self, pwsznmtoken: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteNode(&self, preader: windows_core::Ref<'_, IXmlReader>, fwritedefaultattributes: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteNodeShallow(&self, preader: windows_core::Ref<'_, IXmlReader>, fwritedefaultattributes: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteProcessingInstruction(&self, pwszname: &windows_core::PCWSTR, pwsztext: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteRaw(&self, pwszdata: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteRawChars(&self, pwch: &windows_core::PCWSTR, cwch: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteStartDocument(&self, standalone: XmlStandalone) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteStartElement(&self, pwszqname: &windows_core::PCWSTR, cwszqname: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteString(&self, pwsztext: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteSurrogateCharEntity(&self, wchlow: u16, wchhigh: u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteWhitespace(&self, pwszwhitespace: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Flush(&self) -> windows_core::Result<()>;);
}

impl IInertiaProcessor_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn InitialOriginX(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetInitialOriginX(&self, x: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InitialOriginY(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetInitialOriginY(&self, y: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InitialVelocityX(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetInitialVelocityX(&self, x: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InitialVelocityY(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetInitialVelocityY(&self, y: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InitialAngularVelocity(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetInitialAngularVelocity(&self, velocity: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InitialExpansionVelocity(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetInitialExpansionVelocity(&self, velocity: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InitialRadius(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetInitialRadius(&self, radius: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BoundaryLeft(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetBoundaryLeft(&self, left: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BoundaryTop(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetBoundaryTop(&self, top: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BoundaryRight(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetBoundaryRight(&self, right: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BoundaryBottom(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetBoundaryBottom(&self, bottom: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ElasticMarginLeft(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetElasticMarginLeft(&self, left: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ElasticMarginTop(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetElasticMarginTop(&self, top: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ElasticMarginRight(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetElasticMarginRight(&self, right: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ElasticMarginBottom(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetElasticMarginBottom(&self, bottom: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DesiredDisplacement(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetDesiredDisplacement(&self, displacement: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DesiredRotation(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetDesiredRotation(&self, rotation: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DesiredExpansion(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetDesiredExpansion(&self, expansion: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DesiredDeceleration(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetDesiredDeceleration(&self, deceleration: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DesiredAngularDeceleration(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetDesiredAngularDeceleration(&self, deceleration: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DesiredExpansionDeceleration(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetDesiredExpansionDeceleration(&self, deceleration: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InitialTimestamp(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetInitialTimestamp(&self, timestamp: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Process(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn ProcessTime(&self, timestamp: u32) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn Complete(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CompleteTime(&self, timestamp: u32) -> windows_core::Result<()>;);
}

impl IManipulationProcessor_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SupportedManipulations(&self) -> windows_core::Result<MANIPULATION_PROCESSOR_MANIPULATIONS>;);
    impl_com_contract_result_method!(fn SetSupportedManipulations(&self, manipulations: MANIPULATION_PROCESSOR_MANIPULATIONS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PivotPointX(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetPivotPointX(&self, pivotpointx: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PivotPointY(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetPivotPointY(&self, pivotpointy: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PivotRadius(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetPivotRadius(&self, pivotradius: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CompleteManipulation(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessDown(&self, manipulatorid: u32, x: f32, y: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessMove(&self, manipulatorid: u32, x: f32, y: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessUp(&self, manipulatorid: u32, x: f32, y: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessDownWithTime(&self, manipulatorid: u32, x: f32, y: f32, timestamp: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessMoveWithTime(&self, manipulatorid: u32, x: f32, y: f32, timestamp: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessUpWithTime(&self, manipulatorid: u32, x: f32, y: f32, timestamp: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetVelocityX(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn GetVelocityY(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn GetExpansionVelocity(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn GetAngularVelocity(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn MinimumScaleRotateRadius(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetMinimumScaleRotateRadius(&self, minradius: f32) -> windows_core::Result<()>;);
}

impl _IManipulationEvents_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn ManipulationStarted(&self, x: f32, y: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ManipulationDelta(&self, x: f32, y: f32, translationdeltax: f32, translationdeltay: f32, scaledelta: f32, expansiondelta: f32, rotationdelta: f32, cumulativetranslationx: f32, cumulativetranslationy: f32, cumulativescale: f32, cumulativeexpansion: f32, cumulativerotation: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ManipulationCompleted(&self, x: f32, y: f32, cumulativetranslationx: f32, cumulativetranslationy: f32, cumulativescale: f32, cumulativeexpansion: f32, cumulativerotation: f32) -> windows_core::Result<()>;);
}

impl IMILBitmapEffect_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetOutput(&self, uiindex: u32, pcontext: windows_core::Ref<'_, IMILBitmapEffectRenderContext>) -> windows_core::Result<windows::Win32::Graphics::Imaging::IWICBitmapSource>;);
    impl_com_contract_result_method!(fn GetParentEffect(&self) -> windows_core::Result<IMILBitmapEffectGroup>;);
    impl_com_contract_result_method!(fn SetInputSource(&self, uiindex: u32, pbitmapsource: windows_core::Ref<'_, windows::Win32::Graphics::Imaging::IWICBitmapSource>) -> windows_core::Result<()>;);
}

impl IMILBitmapEffectConnections_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetInputConnector(&self, uiindex: u32) -> windows_core::Result<IMILBitmapEffectInputConnector>;);
    impl_com_contract_result_method!(fn GetOutputConnector(&self, uiindex: u32) -> windows_core::Result<IMILBitmapEffectOutputConnector>;);
}

impl IMILBitmapEffectConnectionsInfo_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetNumberInputs(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetNumberOutputs(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetInputConnectorInfo(&self, uiindex: u32) -> windows_core::Result<IMILBitmapEffectConnectorInfo>;);
    impl_com_contract_result_method!(fn GetOutputConnectorInfo(&self, uiindex: u32) -> windows_core::Result<IMILBitmapEffectConnectorInfo>;);
}

impl IMILBitmapEffectConnector_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn IsConnected(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn GetBitmapEffect(&self) -> windows_core::Result<IMILBitmapEffect>;);
}

impl IMILBitmapEffectConnectorInfo_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetIndex(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetOptimalFormat(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn GetNumberFormats(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetFormat(&self, ulindex: u32) -> windows_core::Result<windows_core::GUID>;);
}

impl IMILBitmapEffectEvents_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn PropertyChange(&self, peffect: windows_core::Ref<'_, IMILBitmapEffect>, bstrpropertyname: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DirtyRegion(&self, peffect: windows_core::Ref<'_, IMILBitmapEffect>, prect: *const MilRectD) -> windows_core::Result<()>;);
}

impl IMILBitmapEffectFactory_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn CreateEffect(&self, pguideffect: *const windows_core::GUID) -> windows_core::Result<IMILBitmapEffect>;);
    impl_com_contract_result_method!(fn CreateContext(&self) -> windows_core::Result<IMILBitmapEffectRenderContext>;);
    impl_com_contract_result_method!(fn CreateEffectOuter(&self) -> windows_core::Result<IMILBitmapEffect>;);
}

impl IMILBitmapEffectGroup_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetInteriorInputConnector(&self, uiindex: u32) -> windows_core::Result<IMILBitmapEffectOutputConnector>;);
    impl_com_contract_result_method!(fn GetInteriorOutputConnector(&self, uiindex: u32) -> windows_core::Result<IMILBitmapEffectInputConnector>;);
    impl_com_contract_result_method!(fn Add(&self, peffect: windows_core::Ref<'_, IMILBitmapEffect>) -> windows_core::Result<()>;);
}

impl IMILBitmapEffectGroupImpl_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Preprocess(&self, pcontext: windows_core::Ref<'_, IMILBitmapEffectRenderContext>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNumberChildren(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetChildren(&self) -> windows_core::Result<IMILBitmapEffects>;);
}

impl IMILBitmapEffectImpl_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn IsInPlaceModificationAllowed(&self, poutputconnector: windows_core::Ref<'_, IMILBitmapEffectOutputConnector>) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetParentEffect(&self, pparenteffect: windows_core::Ref<'_, IMILBitmapEffectGroup>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInputSource(&self, uiindex: u32) -> windows_core::Result<windows::Win32::Graphics::Imaging::IWICBitmapSource>;);
    impl_com_contract_result_method!(fn GetInputSourceBounds(&self, uiindex: u32, prect: *mut MilRectD) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInputBitmapSource(&self, uiindex: u32, prendercontext: windows_core::Ref<'_, IMILBitmapEffectRenderContext>, pfmodifyinplace: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<windows::Win32::Graphics::Imaging::IWICBitmapSource>;);
    impl_com_contract_result_method!(fn GetOutputBitmapSource(&self, uiindex: u32, prendercontext: windows_core::Ref<'_, IMILBitmapEffectRenderContext>, pfmodifyinplace: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<windows::Win32::Graphics::Imaging::IWICBitmapSource>;);
    impl_com_contract_result_method!(fn Initialize(&self, pinner: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl IMILBitmapEffectInputConnector_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn ConnectTo(&self, pconnector: windows_core::Ref<'_, IMILBitmapEffectOutputConnector>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConnection(&self) -> windows_core::Result<IMILBitmapEffectOutputConnector>;);
}

impl IMILBitmapEffectInteriorInputConnector_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetInputConnector(&self) -> windows_core::Result<IMILBitmapEffectInputConnector>;);
}

impl IMILBitmapEffectInteriorOutputConnector_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetOutputConnector(&self) -> windows_core::Result<IMILBitmapEffectOutputConnector>;);
}

impl IMILBitmapEffectOutputConnector_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetNumberConnections(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetConnection(&self, uiindex: u32) -> windows_core::Result<IMILBitmapEffectInputConnector>;);
}

impl IMILBitmapEffectOutputConnectorImpl_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn AddBackLink(&self, pconnection: windows_core::Ref<'_, IMILBitmapEffectInputConnector>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveBackLink(&self, pconnection: windows_core::Ref<'_, IMILBitmapEffectInputConnector>) -> windows_core::Result<()>;);
}

impl IMILBitmapEffectPrimitive_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetOutput(&self, uiindex: u32, pcontext: windows_core::Ref<'_, IMILBitmapEffectRenderContext>, pfmodifyinplace: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<windows::Win32::Graphics::Imaging::IWICBitmapSource>;);
    impl_com_contract_result_method!(fn TransformPoint(&self, uiindex: u32, p: *mut MilPoint2D, fforwardtransform: windows::Win32::Foundation::VARIANT_BOOL, pcontext: windows_core::Ref<'_, IMILBitmapEffectRenderContext>, pfpointtransformed: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TransformRect(&self, uiindex: u32, p: *mut MilRectD, fforwardtransform: windows::Win32::Foundation::VARIANT_BOOL, pcontext: windows_core::Ref<'_, IMILBitmapEffectRenderContext>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HasAffineTransform(&self, uiindex: u32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn HasInverseTransform(&self, uiindex: u32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn GetAffineMatrix(&self, uiindex: u32, pmatrix: *mut windows::Win32::Graphics::Dwm::MilMatrix3x2D) -> windows_core::Result<()>;);
}

impl IMILBitmapEffectPrimitiveImpl_Impl for UiMediaContractMock_Impl {
    impl_com_contract_default_method!(fn IsDirty(&self, uioutputindex: u32, pfdirty: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::HRESULT;);
    impl_com_contract_result_method!(fn IsVolatile(&self, uioutputindex: u32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IMILBitmapEffectRenderContext_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetOutputPixelFormat(&self, format: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputPixelFormat(&self) -> windows_core::Result<windows_core::GUID>;);
    impl_com_contract_result_method!(fn SetUseSoftwareRenderer(&self, fsoftware: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetInitialTransform(&self, pmatrix: *const MILMatrixF) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetFinalTransform(&self, pmatrix: *mut MILMatrixF) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetOutputDPI(&self, dbldpix: f64, dbldpiy: f64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputDPI(&self, pdbldpix: *mut f64, pdbldpiy: *mut f64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetRegionOfInterest(&self, prect: *const MilRectD) -> windows_core::Result<()>;);
}

impl IMILBitmapEffectRenderContextImpl_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetUseSoftwareRenderer(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn GetTransform(&self, pmatrix: *mut MILMatrixF) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdateTransform(&self, pmatrix: *const MILMatrixF) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputBounds(&self, prect: *mut MilRectD) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdateOutputBounds(&self, prect: *const MilRectD) -> windows_core::Result<()>;);
}

impl IMILBitmapEffects_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn Parent(&self) -> windows_core::Result<IMILBitmapEffectGroup>;);
    impl_com_contract_result_method!(fn Item(&self, uindex: u32) -> windows_core::Result<IMILBitmapEffect>;);
    impl_com_contract_result_method!(fn Count(&self) -> windows_core::Result<u32>;);
}

impl IGameExplorer_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn AddGame(&self, bstrgdfbinarypath: &windows_core::BSTR, bstrgameinstalldirectory: &windows_core::BSTR, installscope: GAME_INSTALL_SCOPE, pguidinstanceid: *mut windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveGame(&self, guidinstanceid: &windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdateGame(&self, guidinstanceid: &windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn VerifyAccess(&self, bstrgdfbinarypath: &windows_core::BSTR) -> windows_core::Result<windows_core::BOOL>;);
}

impl IGameExplorer2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn InstallGame(&self, binarygdfpath: &windows_core::PCWSTR, installdirectory: &windows_core::PCWSTR, installscope: GAME_INSTALL_SCOPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UninstallGame(&self, binarygdfpath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CheckAccess(&self, binarygdfpath: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL>;);
}

impl IGameStatistics_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetMaxCategoryLength(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetMaxNameLength(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetMaxValueLength(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetMaxCategories(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn GetMaxStatsPerCategory(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn SetCategoryTitle(&self, categoryindex: u16, title: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCategoryTitle(&self, categoryindex: u16) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetStatistic(&self, categoryindex: u16, statindex: u16, pname: *mut windows_core::PWSTR, pvalue: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetStatistic(&self, categoryindex: u16, statindex: u16, name: &windows_core::PCWSTR, value: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Save(&self, trackchanges: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetLastPlayedCategory(&self, categoryindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLastPlayedCategory(&self) -> windows_core::Result<u32>;);
}

impl IGameStatisticsMgr_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetGameStatistics(&self, gdfbinarypath: &windows_core::PCWSTR, opentype: GAMESTATS_OPEN_TYPE, popenresult: *mut GAMESTATS_OPEN_RESULT, ppistats: windows_core::OutRef<'_, IGameStatistics>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveGameStatistics(&self, gdfbinarypath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IXblIdpAuthManager_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetGamerAccount(&self, msaaccountid: &windows_core::PCWSTR, xuid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetGamerAccount(&self, msaaccountid: *mut windows_core::PWSTR, xuid: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetAppViewInitialized(&self, appsid: &windows_core::PCWSTR, msaaccountid: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEnvironment(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetSandbox(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetTokenAndSignatureWithTokenResult(&self, msaaccountid: &windows_core::PCWSTR, appsid: &windows_core::PCWSTR, msatarget: &windows_core::PCWSTR, msapolicy: &windows_core::PCWSTR, httpmethod: &windows_core::PCWSTR, uri: &windows_core::PCWSTR, headers: &windows_core::PCWSTR, body: *const u8, bodysize: u32, forcerefresh: windows_core::BOOL) -> windows_core::Result<IXblIdpAuthTokenResult>;);
}

impl IXblIdpAuthManager2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetUserlessTokenAndSignatureWithTokenResult(&self, appsid: &windows_core::PCWSTR, msatarget: &windows_core::PCWSTR, msapolicy: &windows_core::PCWSTR, httpmethod: &windows_core::PCWSTR, uri: &windows_core::PCWSTR, headers: &windows_core::PCWSTR, body: *const u8, bodysize: u32, forcerefresh: windows_core::BOOL) -> windows_core::Result<IXblIdpAuthTokenResult>;);
}

impl IXblIdpAuthTokenResult_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetStatus(&self) -> windows_core::Result<XBL_IDP_AUTH_TOKEN_STATUS>;);
    impl_com_contract_result_method!(fn GetErrorCode(&self) -> windows_core::Result<windows_core::HRESULT>;);
    impl_com_contract_result_method!(fn GetToken(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetSignature(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetSandbox(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetEnvironment(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetMsaAccountId(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetXuid(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetGamertag(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetAgeGroup(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetPrivileges(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetMsaTarget(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetMsaPolicy(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetMsaAppId(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetRedirect(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetMessage(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetHelpId(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetEnforcementBans(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetRestrictions(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetTitleRestrictions(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IXblIdpAuthTokenResult2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetModernGamertag(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetModernGamertagSuffix(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetUniqueModernGamertag(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IImageList_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Add(&self, hbmimage: windows::Win32::Graphics::Gdi::HBITMAP, hbmmask: windows::Win32::Graphics::Gdi::HBITMAP) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn ReplaceIcon(&self, i: i32, hicon: windows::Win32::UI::WindowsAndMessaging::HICON) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetOverlayImage(&self, iimage: i32, ioverlay: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Replace(&self, i: i32, hbmimage: windows::Win32::Graphics::Gdi::HBITMAP, hbmmask: windows::Win32::Graphics::Gdi::HBITMAP) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AddMasked(&self, hbmimage: windows::Win32::Graphics::Gdi::HBITMAP, crmask: windows::Win32::Foundation::COLORREF) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Draw(&self, pimldp: *const IMAGELISTDRAWPARAMS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Remove(&self, i: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetIcon(&self, i: i32, flags: u32) -> windows_core::Result<windows::Win32::UI::WindowsAndMessaging::HICON>;);
    impl_com_contract_result_method!(fn GetImageInfo(&self, i: i32, pimageinfo: *mut IMAGEINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Copy(&self, idst: i32, punksrc: windows_core::Ref<'_, windows_core::IUnknown>, isrc: i32, uflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Merge(&self, i1: i32, punk2: windows_core::Ref<'_, windows_core::IUnknown>, i2: i32, dx: i32, dy: i32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetImageRect(&self, i: i32) -> windows_core::Result<windows::Win32::Foundation::RECT>;);
    impl_com_contract_result_method!(fn GetIconSize(&self, cx: *mut i32, cy: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetIconSize(&self, cx: i32, cy: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetImageCount(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetImageCount(&self, unewcount: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetBkColor(&self, clrbk: windows::Win32::Foundation::COLORREF) -> windows_core::Result<windows::Win32::Foundation::COLORREF>;);
    impl_com_contract_result_method!(fn GetBkColor(&self) -> windows_core::Result<windows::Win32::Foundation::COLORREF>;);
    impl_com_contract_result_method!(fn BeginDrag(&self, itrack: i32, dxhotspot: i32, dyhotspot: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndDrag(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DragEnter(&self, hwndlock: windows::Win32::Foundation::HWND, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DragLeave(&self, hwndlock: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DragMove(&self, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDragCursorImage(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, idrag: i32, dxhotspot: i32, dyhotspot: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DragShowNolock(&self, fshow: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDragImage(&self, ppt: *mut windows::Win32::Foundation::POINT, ppthotspot: *mut windows::Win32::Foundation::POINT, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetItemFlags(&self, i: i32) -> windows_core::Result<IMAGE_LIST_ITEM_FLAGS>;);
    impl_com_contract_result_method!(fn GetOverlayImage(&self, ioverlay: i32) -> windows_core::Result<i32>;);
}

impl IImageList2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Resize(&self, cxnewiconsize: i32, cynewiconsize: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOriginalSize(&self, iimage: i32, dwflags: u32, pcx: *mut i32, pcy: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetOriginalSize(&self, iimage: i32, cx: i32, cy: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCallback(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCallback(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ForceImagePresent(&self, iimage: i32, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DiscardImages(&self, ifirstimage: i32, ilastimage: i32, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PreloadImages(&self, pimldp: *const IMAGELISTDRAWPARAMS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStatistics(&self, pils: *mut IMAGELISTSTATS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Initialize(&self, cx: i32, cy: i32, flags: IMAGELIST_CREATION_FLAGS, cinitial: i32, cgrow: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Replace2(&self, i: i32, hbmimage: windows::Win32::Graphics::Gdi::HBITMAP, hbmmask: windows::Win32::Graphics::Gdi::HBITMAP, punk: windows_core::Ref<'_, windows_core::IUnknown>, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ReplaceFromImageList(&self, i: i32, pil: windows_core::Ref<'_, IImageList>, isrc: i32, punk: windows_core::Ref<'_, windows_core::IUnknown>, dwflags: u32) -> windows_core::Result<()>;);
}

impl ISideShowBulkCapabilities_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetCapabilities(&self, in_keycollection: windows_core::Ref<'_, ISideShowKeyCollection>, inout_pvalues: windows_core::OutRef<'_, ISideShowPropVariantCollection>) -> windows_core::Result<()>;);
}

impl ISideShowCapabilities_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetCapability(&self, in_keycapability: *const windows::Win32::Foundation::PROPERTYKEY, inout_pvalue: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
}

impl ISideShowCapabilitiesCollection_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetAt(&self, in_dwindex: u32) -> windows_core::Result<ISideShowCapabilities>;);
}

impl ISideShowContent_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetContent(&self, in_picapabilities: windows_core::Ref<'_, ISideShowCapabilities>, out_pdwsize: *mut u32, out_ppbdata: *mut *mut u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ContentId(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn DifferentiateContent(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl ISideShowContentManager_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Add(&self, in_picontent: windows_core::Ref<'_, ISideShowContent>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Remove(&self, in_contentid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveAll(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEventSink(&self, in_pievents: windows_core::Ref<'_, ISideShowEvents>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDeviceCapabilities(&self) -> windows_core::Result<ISideShowCapabilitiesCollection>;);
}

impl ISideShowEvents_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn ContentMissing(&self, in_contentid: u32) -> windows_core::Result<ISideShowContent>;);
    impl_com_contract_result_method!(fn ApplicationEvent(&self, in_picapabilities: windows_core::Ref<'_, ISideShowCapabilities>, in_dweventid: u32, in_dweventsize: u32, in_pbeventdata: *const u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeviceAdded(&self, in_pidevice: windows_core::Ref<'_, ISideShowCapabilities>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DeviceRemoved(&self, in_pidevice: windows_core::Ref<'_, ISideShowCapabilities>) -> windows_core::Result<()>;);
}

impl ISideShowKeyCollection_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Add(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAt(&self, dwindex: u32, pkey: *mut windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCount(&self, pcelems: *const u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveAt(&self, dwindex: u32) -> windows_core::Result<()>;);
}

impl ISideShowNotification_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn NotificationId(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetNotificationId(&self, in_notificationid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Title(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn SetTitle(&self, in_pwsztitle: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Message(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn SetMessage(&self, in_pwszmessage: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Image(&self) -> windows_core::Result<windows::Win32::UI::WindowsAndMessaging::HICON>;);
    impl_com_contract_result_method!(fn SetImage(&self, in_hicon: windows::Win32::UI::WindowsAndMessaging::HICON) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ExpirationTime(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME>;);
    impl_com_contract_result_method!(fn SetExpirationTime(&self, in_ptime: *const windows::Win32::Foundation::SYSTEMTIME) -> windows_core::Result<()>;);
}

impl ISideShowNotificationManager_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Show(&self, in_pinotification: windows_core::Ref<'_, ISideShowNotification>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Revoke(&self, in_notificationid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RevokeAll(&self) -> windows_core::Result<()>;);
}

impl ISideShowPropVariantCollection_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Add(&self, pvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAt(&self, dwindex: u32, pvalue: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCount(&self, pcelems: *const u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveAt(&self, dwindex: u32) -> windows_core::Result<()>;);
}

impl ISideShowSession_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn RegisterContent(&self, in_applicationid: *const windows_core::GUID, in_endpointid: *const windows_core::GUID) -> windows_core::Result<ISideShowContentManager>;);
    impl_com_contract_result_method!(fn RegisterNotifications(&self, in_applicationid: *const windows_core::GUID) -> windows_core::Result<ISideShowNotificationManager>;);
}

impl IAudioEndpointFormatControl_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn ResetToDefault(&self, resetflags: u32) -> windows_core::Result<()>;);
}

impl IAudioEndpointLastBufferControl_Impl for UiMediaContractMock_Impl {
    impl_com_contract_default_method!(fn IsLastBufferControlSupported(&self) -> windows_core::BOOL;);
    impl_com_contract_default_method!(fn ReleaseOutputDataPointerForLastBuffer(&self, pconnectionproperty: *const windows::Win32::Media::Audio::Apo::APO_CONNECTION_PROPERTY););
}

impl IAudioEndpointOffloadStreamMeter_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetMeterChannelCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetMeteringData(&self, u32channelcount: u32) -> windows_core::Result<f32>;);
}

impl IAudioEndpointOffloadStreamMute_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetMute(&self, bmuted: u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMute(&self) -> windows_core::Result<u8>;);
}

impl IAudioEndpointOffloadStreamVolume_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetVolumeChannelCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetChannelVolumes(&self, u32channelcount: u32, pf32volumes: *const f32, u32curvetype: windows::Win32::Media::KernelStreaming::AUDIO_CURVE_TYPE, pcurveduration: *const i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetChannelVolumes(&self, u32channelcount: u32) -> windows_core::Result<f32>;);
}

impl IAudioEndpointVolume_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn RegisterControlChangeNotify(&self, pnotify: windows_core::Ref<'_, IAudioEndpointVolumeCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterControlChangeNotify(&self, pnotify: windows_core::Ref<'_, IAudioEndpointVolumeCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetChannelCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetMasterVolumeLevel(&self, fleveldb: f32, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetMasterVolumeLevelScalar(&self, flevel: f32, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMasterVolumeLevel(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn GetMasterVolumeLevelScalar(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetChannelVolumeLevel(&self, nchannel: u32, fleveldb: f32, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetChannelVolumeLevelScalar(&self, nchannel: u32, flevel: f32, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetChannelVolumeLevel(&self, nchannel: u32) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn GetChannelVolumeLevelScalar(&self, nchannel: u32) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetMute(&self, bmute: windows_core::BOOL, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMute(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetVolumeStepInfo(&self, pnstep: *mut u32, pnstepcount: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn VolumeStepUp(&self, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn VolumeStepDown(&self, pguideventcontext: *const windows_core::GUID) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryHardwareSupport(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetVolumeRange(&self, pflvolumemindb: *mut f32, pflvolumemaxdb: *mut f32, pflvolumeincrementdb: *mut f32) -> windows_core::Result<()>;);
}

impl IAudioEndpointVolumeCallback_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn OnNotify(&self, pnotify: *mut windows::Win32::Media::Audio::AUDIO_VOLUME_NOTIFICATION_DATA) -> windows_core::Result<()>;);
}

impl IAudioEndpointVolumeEx_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetVolumeRangeChannel(&self, ichannel: u32, pflvolumemindb: *mut f32, pflvolumemaxdb: *mut f32, pflvolumeincrementdb: *mut f32) -> windows_core::Result<()>;);
}

impl IAudioLfxControl_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetLocalEffectsState(&self, benabled: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLocalEffectsState(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IAudioMeterInformation_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetPeakValue(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn GetMeteringChannelCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetChannelsPeakValues(&self, u32channelcount: u32, afpeakvalues: *mut f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn QueryHardwareSupport(&self) -> windows_core::Result<u32>;);
}

impl IHardwareAudioEngineBase_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetAvailableOffloadConnectorCount(&self, _pwstrdeviceid: &windows_core::PCWSTR, _uconnectorid: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetEngineFormat(&self, pdevice: windows_core::Ref<'_, windows::Win32::Media::Audio::IMMDevice>, _brequestdeviceformat: windows_core::BOOL, _ppwfxformat: *mut *mut windows::Win32::Media::Audio::WAVEFORMATEX) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetEngineDeviceFormat(&self, pdevice: windows_core::Ref<'_, windows::Win32::Media::Audio::IMMDevice>, _pwfxformat: *mut windows::Win32::Media::Audio::WAVEFORMATEX) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetGfxState(&self, pdevice: windows_core::Ref<'_, windows::Win32::Media::Audio::IMMDevice>, _benable: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetGfxState(&self, pdevice: windows_core::Ref<'_, windows::Win32::Media::Audio::IMMDevice>) -> windows_core::Result<windows_core::BOOL>;);
}

impl IDMOQualityControl_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetNow(&self, rtnow: i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetStatus(&self, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetStatus(&self) -> windows_core::Result<u32>;);
}

impl IDMOVideoOutputOptimizations_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn QueryOperationModePreferences(&self, uloutputstreamindex: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn SetOperationMode(&self, uloutputstreamindex: u32, dwenabledfeatures: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCurrentOperationMode(&self, uloutputstreamindex: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetCurrentSampleRequirements(&self, uloutputstreamindex: u32) -> windows_core::Result<u32>;);
}

impl IEnumDMO_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Next(&self, citemstofetch: u32, pclsid: *mut windows_core::GUID, names: *mut windows_core::PWSTR, pcitemsfetched: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Skip(&self, citemstoskip: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<IEnumDMO>;);
}

impl IMediaBuffer_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetLength(&self, cblength: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMaxLength(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetBufferAndLength(&self, ppbuffer: *mut *mut u8, pcblength: *mut u32) -> windows_core::Result<()>;);
}

impl IMediaObject_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetStreamCount(&self, pcinputstreams: *mut u32, pcoutputstreams: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInputStreamInfo(&self, dwinputstreamindex: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetOutputStreamInfo(&self, dwoutputstreamindex: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetInputType(&self, dwinputstreamindex: u32, dwtypeindex: u32, pmt: *mut DMO_MEDIA_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputType(&self, dwoutputstreamindex: u32, dwtypeindex: u32, pmt: *mut DMO_MEDIA_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetInputType(&self, dwinputstreamindex: u32, pmt: *const DMO_MEDIA_TYPE, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetOutputType(&self, dwoutputstreamindex: u32, pmt: *const DMO_MEDIA_TYPE, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInputCurrentType(&self, dwinputstreamindex: u32, pmt: *mut DMO_MEDIA_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputCurrentType(&self, dwoutputstreamindex: u32, pmt: *mut DMO_MEDIA_TYPE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInputSizeInfo(&self, dwinputstreamindex: u32, pcbsize: *mut u32, pcbmaxlookahead: *mut u32, pcbalignment: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOutputSizeInfo(&self, dwoutputstreamindex: u32, pcbsize: *mut u32, pcbalignment: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInputMaxLatency(&self, dwinputstreamindex: u32) -> windows_core::Result<i64>;);
    impl_com_contract_result_method!(fn SetInputMaxLatency(&self, dwinputstreamindex: u32, rtmaxlatency: i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Flush(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Discontinuity(&self, dwinputstreamindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AllocateStreamingResources(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FreeStreamingResources(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetInputStatus(&self, dwinputstreamindex: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn ProcessInput(&self, dwinputstreamindex: u32, pbuffer: windows_core::Ref<'_, IMediaBuffer>, dwflags: u32, rttimestamp: i64, rttimelength: i64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ProcessOutput(&self, dwflags: u32, coutputbuffercount: u32, poutputbuffers: *mut DMO_OUTPUT_DATA_BUFFER, pdwstatus: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Lock(&self, block: i32) -> windows_core::Result<()>;);
}

impl IMediaObjectInPlace_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Process(&self, ulsize: u32, pdata: *mut u8, reftimestart: i64, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clone(&self) -> windows_core::Result<IMediaObjectInPlace>;);
    impl_com_contract_result_method!(fn GetLatency(&self) -> windows_core::Result<i64>;);
}

impl IApoAuxiliaryInputConfiguration_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn AddAuxiliaryInput(&self, dwinputid: u32, cbdatasize: u32, pbydata: *const u8, pinputconnection: *const APO_CONNECTION_DESCRIPTOR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveAuxiliaryInput(&self, dwinputid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsInputFormatSupported(&self, prequestedinputformat: windows_core::Ref<'_, IAudioMediaType>) -> windows_core::Result<IAudioMediaType>;);
}

impl IApoAuxiliaryInputRT_Impl for UiMediaContractMock_Impl {
    impl_com_contract_default_method!(fn AcceptInput(&self, dwinputid: u32, pinputconnection: *const APO_CONNECTION_PROPERTY););
}

impl IAudioDeviceModulesClient_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetAudioDeviceModulesManager(&self, paudiodevicemodulesmanager: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl IAudioMediaType_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn IsCompressedFormat(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsEqual(&self, piaudiotype: windows_core::Ref<'_, IAudioMediaType>) -> windows_core::Result<u32>;);
    impl_com_contract_default_method!(fn GetAudioFormat(&self) -> *mut windows::Win32::Media::Audio::WAVEFORMATEX;);
    impl_com_contract_result_method!(fn GetUncompressedAudioFormat(&self, puncompressedaudioformat: *mut UNCOMPRESSEDAUDIOFORMAT) -> windows_core::Result<()>;);
}

impl IAudioProcessingObject_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLatency(&self) -> windows_core::Result<i64>;);
    impl_com_contract_result_method!(fn GetRegistrationProperties(&self) -> windows_core::Result<*mut APO_REG_PROPERTIES>;);
    impl_com_contract_result_method!(fn Initialize(&self, cbdatasize: u32, pbydata: *const u8) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsInputFormatSupported(&self, poppositeformat: windows_core::Ref<'_, IAudioMediaType>, prequestedinputformat: windows_core::Ref<'_, IAudioMediaType>) -> windows_core::Result<IAudioMediaType>;);
    impl_com_contract_result_method!(fn IsOutputFormatSupported(&self, poppositeformat: windows_core::Ref<'_, IAudioMediaType>, prequestedoutputformat: windows_core::Ref<'_, IAudioMediaType>) -> windows_core::Result<IAudioMediaType>;);
    impl_com_contract_result_method!(fn GetInputChannelCount(&self) -> windows_core::Result<u32>;);
}

impl IAudioProcessingObjectConfiguration_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn LockForProcess(&self, u32numinputconnections: u32, ppinputconnections: *const *const APO_CONNECTION_DESCRIPTOR, u32numoutputconnections: u32, ppoutputconnections: *const *const APO_CONNECTION_DESCRIPTOR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnlockForProcess(&self) -> windows_core::Result<()>;);
}

impl IAudioProcessingObjectLoggingService_Impl for UiMediaContractMock_Impl {
    impl_com_contract_default_method!(fn ApoLog(&self, level: APO_LOG_LEVEL, format: &windows_core::PCWSTR););
}

impl IAudioProcessingObjectNotifications_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetApoNotificationRegistrationInfo(&self, aponotifications: *mut *mut APO_NOTIFICATION_DESCRIPTOR, count: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn HandleNotification(&self, aponotification: *const APO_NOTIFICATION););
}

impl IAudioProcessingObjectNotifications2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetApoNotificationRegistrationInfo2(&self, maxaponotificationtypesupported: APO_NOTIFICATION_TYPE, aponotifications: *mut *mut APO_NOTIFICATION_DESCRIPTOR, count: *mut u32) -> windows_core::Result<()>;);
}

impl IAudioProcessingObjectRT_Impl for UiMediaContractMock_Impl {
    impl_com_contract_default_method!(fn APOProcess(&self, u32numinputconnections: u32, ppinputconnections: *const *const APO_CONNECTION_PROPERTY, u32numoutputconnections: u32, ppoutputconnections: *mut *mut APO_CONNECTION_PROPERTY););
    impl_com_contract_default_method!(fn CalcInputFrames(&self, u32outputframecount: u32) -> u32;);
    impl_com_contract_default_method!(fn CalcOutputFrames(&self, u32inputframecount: u32) -> u32;);
}

impl IAudioProcessingObjectRTQueueService_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetRealTimeWorkQueue(&self) -> windows_core::Result<u32>;);
}

impl IAudioProcessingObjectVBR_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn CalcMaxInputFrames(&self, u32maxoutputframecount: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn CalcMaxOutputFrames(&self, u32maxinputframecount: u32) -> windows_core::Result<u32>;);
}

impl IAudioSystemEffects2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetEffectsList(&self, ppeffectsids: *mut *mut windows_core::GUID, pceffects: *mut u32, event: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()>;);
}

impl IAudioSystemEffects_Impl for UiMediaContractMock_Impl {
}

impl IAudioSystemEffects3_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetControllableSystemEffectsList(&self, effects: *mut *mut AUDIO_SYSTEMEFFECT, numeffects: *mut u32, event: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetAudioSystemEffectState(&self, effectid: &windows_core::GUID, state: AUDIO_SYSTEMEFFECT_STATE) -> windows_core::Result<()>;);
}

impl IAudioSystemEffectsCustomFormats_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetFormatCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetFormat(&self, nformat: u32) -> windows_core::Result<IAudioMediaType>;);
    impl_com_contract_result_method!(fn GetFormatRepresentation(&self, nformat: u32) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IUIApplication_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn OnViewChanged(&self, viewid: u32, typeid: UI_VIEWTYPE, view: windows_core::Ref<'_, windows_core::IUnknown>, verb: UI_VIEWVERB, ureasoncode: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnCreateUICommand(&self, commandid: u32, typeid: UI_COMMANDTYPE) -> windows_core::Result<IUICommandHandler>;);
    impl_com_contract_result_method!(fn OnDestroyUICommand(&self, commandid: u32, typeid: UI_COMMANDTYPE, commandhandler: windows_core::Ref<'_, IUICommandHandler>) -> windows_core::Result<()>;);
}

impl IUICollection_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetItem(&self, index: u32) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn Add(&self, item: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Insert(&self, index: u32, item: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveAt(&self, index: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Replace(&self, indexreplaced: u32, itemreplacewith: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Clear(&self) -> windows_core::Result<()>;);
}

impl IUICollectionChangedEvent_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn OnChanged(&self, action: UI_COLLECTIONCHANGE, oldindex: u32, olditem: windows_core::Ref<'_, windows_core::IUnknown>, newindex: u32, newitem: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl IUICommandHandler_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Execute(&self, commandid: u32, verb: UI_EXECUTIONVERB, key: *const windows::Win32::Foundation::PROPERTYKEY, currentvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, commandexecutionproperties: windows_core::Ref<'_, IUISimplePropertySet>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdateProperty(&self, commandid: u32, key: *const windows::Win32::Foundation::PROPERTYKEY, currentvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
}

impl IUIContextualUI_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn ShowAtLocation(&self, x: i32, y: i32) -> windows_core::Result<()>;);
}

impl IUIEventLogger_Impl for UiMediaContractMock_Impl {
    impl_com_contract_default_method!(fn OnUIEvent(&self, peventparams: *const UI_EVENTPARAMS););
}

impl IUIEventingManager_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetEventLogger(&self, eventlogger: windows_core::Ref<'_, IUIEventLogger>) -> windows_core::Result<()>;);
}

impl IUIFramework_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, framewnd: windows::Win32::Foundation::HWND, application: windows_core::Ref<'_, IUIApplication>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Destroy(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LoadUI(&self, instance: windows::Win32::Foundation::HINSTANCE, resourcename: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetView(&self, viewid: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetUICommandProperty(&self, commandid: u32, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
    impl_com_contract_result_method!(fn SetUICommandProperty(&self, commandid: u32, key: *const windows::Win32::Foundation::PROPERTYKEY, value: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InvalidateUICommand(&self, commandid: u32, flags: UI_INVALIDATIONS, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FlushPendingInvalidations(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetModes(&self, imodes: i32) -> windows_core::Result<()>;);
}

impl IUIImage_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetBitmap(&self) -> windows_core::Result<windows::Win32::Graphics::Gdi::HBITMAP>;);
}

impl IUIImageFromBitmap_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn CreateImage(&self, bitmap: windows::Win32::Graphics::Gdi::HBITMAP, options: UI_OWNERSHIP) -> windows_core::Result<IUIImage>;);
}

impl IUIRibbon_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetHeight(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn LoadSettingsFromStream(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveSettingsToStream(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()>;);
}

impl IUISimplePropertySet_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
}

impl IWindowsMediaLibrarySharingDevice_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn DeviceID(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Authorization(&self) -> windows_core::Result<WindowsMediaLibrarySharingDeviceAuthorizationStatus>;);
    impl_com_contract_result_method!(fn SetAuthorization(&self, authorization: WindowsMediaLibrarySharingDeviceAuthorizationStatus) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Properties(&self) -> windows_core::Result<IWindowsMediaLibrarySharingDeviceProperties>;);
}

impl IWindowsMediaLibrarySharingDeviceProperties_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn get_Item(&self, index: i32) -> windows_core::Result<IWindowsMediaLibrarySharingDeviceProperty>;);
    impl_com_contract_result_method!(fn Count(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn GetProperty(&self, name: &windows_core::BSTR) -> windows_core::Result<IWindowsMediaLibrarySharingDeviceProperty>;);
}

impl IWindowsMediaLibrarySharingDeviceProperty_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
}

impl IWindowsMediaLibrarySharingDevices_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn get_Item(&self, index: i32) -> windows_core::Result<IWindowsMediaLibrarySharingDevice>;);
    impl_com_contract_result_method!(fn Count(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn GetDevice(&self, deviceid: &windows_core::BSTR) -> windows_core::Result<IWindowsMediaLibrarySharingDevice>;);
}

impl IWindowsMediaLibrarySharingServices_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn showShareMediaCPL(&self, device: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn userHomeMediaSharingState(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetuserHomeMediaSharingState(&self, sharingenabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn userHomeMediaSharingLibraryName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetuserHomeMediaSharingLibraryName(&self, libraryname: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn computerHomeMediaSharingAllowedState(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetcomputerHomeMediaSharingAllowedState(&self, sharingallowed: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn userInternetMediaSharingState(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetuserInternetMediaSharingState(&self, sharingenabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn computerInternetMediaSharingAllowedState(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetcomputerInternetMediaSharingAllowedState(&self, sharingallowed: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn internetMediaSharingSecurityGroup(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetinternetMediaSharingSecurityGroup(&self, securitygroup: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn allowSharingToAllDevices(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetallowSharingToAllDevices(&self, sharingenabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setDefaultAuthorization(&self, macaddresses: &windows_core::BSTR, friendlyname: &windows_core::BSTR, authorization: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setAuthorizationState(&self, macaddress: &windows_core::BSTR, authorizationstate: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getAllDevices(&self) -> windows_core::Result<IWindowsMediaLibrarySharingDevices>;);
    impl_com_contract_result_method!(fn customSettingsApplied(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IADesktopP2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn ReReadWallpaper(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetADObjectFlags(&self, pdwflags: *mut u32, dwmask: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdateAllDesktopSubscriptions(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MakeDynamicChanges(&self, poleobj: windows_core::Ref<'_, windows::Win32::System::Ole::IOleObject>) -> windows_core::Result<()>;);
}

impl IActiveDesktopP_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetSafeMode(&self, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnsureUpdateHTML(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetScheme(&self, pwszschemename: &windows_core::PCWSTR, dwflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetScheme(&self, pwszschemename: windows_core::PWSTR, pdwcchbuffer: *mut u32, dwflags: u32) -> windows_core::Result<()>;);
}

impl IBriefcaseInitiator_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn IsMonikerInBriefcase(&self, pmk: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>) -> windows_core::Result<()>;);
}

impl IEmptyVolumeCache_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, hkregkey: windows::Win32::System::Registry::HKEY, pcwszvolume: &windows_core::PCWSTR, ppwszdisplayname: *mut windows_core::PWSTR, ppwszdescription: *mut windows_core::PWSTR, pdwflags: *mut EMPTY_VOLUME_CACHE_FLAGS) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSpaceUsed(&self, pdwlspaceused: *mut u64, picb: windows_core::Ref<'_, IEmptyVolumeCacheCallBack>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Purge(&self, dwlspacetofree: u64, picb: windows_core::Ref<'_, IEmptyVolumeCacheCallBack>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShowProperties(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Deactivate(&self) -> windows_core::Result<EMPTY_VOLUME_CACHE_FLAGS>;);
}

impl IEmptyVolumeCache2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn InitializeEx(&self, hkregkey: windows::Win32::System::Registry::HKEY, pcwszvolume: &windows_core::PCWSTR, pcwszkeyname: &windows_core::PCWSTR, ppwszdisplayname: *mut windows_core::PWSTR, ppwszdescription: *mut windows_core::PWSTR, ppwszbtntext: *mut windows_core::PWSTR, pdwflags: *mut EMPTY_VOLUME_CACHE_FLAGS) -> windows_core::Result<()>;);
}

impl IEmptyVolumeCacheCallBack_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn ScanProgress(&self, dwlspaceused: u64, dwflags: u32, pcwszstatus: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PurgeProgress(&self, dwlspacefreed: u64, dwlspacetofree: u64, dwflags: u32, pcwszstatus: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IReconcilableObject_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Reconcile(&self, pinitiator: windows_core::Ref<'_, IReconcileInitiator>, dwflags: u32, hwndowner: windows::Win32::Foundation::HWND, hwndprogressfeedback: windows::Win32::Foundation::HWND, ulcinput: u32, rgpmkotherinput: *mut Option<windows::Win32::System::Com::IMoniker>, ploutindex: *mut i32, pstgnewresidues: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IStorage>, pvreserved: *const core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetProgressFeedbackMaxEstimate(&self) -> windows_core::Result<u32>;);
}

impl IReconcileInitiator_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetAbortCallback(&self, punkforabort: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetProgressFeedback(&self, ulprogress: u32, ulprogressmax: u32) -> windows_core::Result<()>;);
}

impl IInkCommitRequestHandler_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn OnCommitRequested(&self) -> windows_core::Result<()>;);
}

impl IInkD2DRenderer_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Draw(&self, pd2d1devicecontext: windows_core::Ref<'_, windows_core::IUnknown>, pinkstrokeiterable: windows_core::Ref<'_, windows_core::IUnknown>, fhighcontrast: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IInkD2DRenderer2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Draw(&self, pd2d1devicecontext: windows_core::Ref<'_, windows_core::IUnknown>, pinkstrokeiterable: windows_core::Ref<'_, windows_core::IUnknown>, highcontrastadjustment: INK_HIGH_CONTRAST_ADJUSTMENT) -> windows_core::Result<()>;);
}

impl IInkDesktopHost_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn QueueWorkItem(&self, workitem: windows_core::Ref<'_, IInkHostWorkItem>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateInkPresenter(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateAndInitializeInkPresenter(&self, rootvisual: windows_core::Ref<'_, windows_core::IUnknown>, width: f32, height: f32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IInkHostWorkItem_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Invoke(&self) -> windows_core::Result<()>;);
}

impl IInkPresenterDesktop_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetRootVisual(&self, rootvisual: windows_core::Ref<'_, windows_core::IUnknown>, device: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCommitRequestHandler(&self, handler: windows_core::Ref<'_, IInkCommitRequestHandler>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSize(&self, width: *mut f32, height: *mut f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSize(&self, width: f32, height: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnHighContrastChanged(&self) -> windows_core::Result<()>;);
}

impl IDeviceModelPlugIn_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, bstrxml: &windows_core::BSTR, cnummodels: u32, imodelposition: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNumChannels(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn DeviceToColorimetricColors(&self, ccolors: u32, cchannels: u32, pdevicevalues: *const f32, pxyzcolors: *mut XYZColorF) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ColorimetricToDeviceColors(&self, ccolors: u32, cchannels: u32, pxyzcolors: *const XYZColorF) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn ColorimetricToDeviceColorsWithBlack(&self, ccolors: u32, cchannels: u32, pxyzcolors: *const XYZColorF, pblackinformation: *const BlackInformation) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetTransformDeviceModelInfo(&self, imodelposition: u32, pidevicemodelother: windows_core::Ref<'_, IDeviceModelPlugIn>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPrimarySamples(&self, pprimarycolor: *mut PrimaryXYZColors) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetGamutBoundaryMeshSize(&self, pnumvertices: *mut u32, pnumtriangles: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetGamutBoundaryMesh(&self, cchannels: u32, cvertices: u32, ctriangles: u32, pvertices: *mut f32, ptriangles: *mut GamutShellTriangle) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNeutralAxisSize(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetNeutralAxis(&self, ccolors: u32, pxyzcolors: *mut XYZColorF) -> windows_core::Result<()>;);
}

impl IGamutMapModelPlugIn_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, bstrxml: &windows_core::BSTR, psrcplugin: windows_core::Ref<'_, IDeviceModelPlugIn>, pdestplugin: windows_core::Ref<'_, IDeviceModelPlugIn>, psrcgbd: *const GamutBoundaryDescription, pdestgbd: *const GamutBoundaryDescription) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SourceToDestinationAppearanceColors(&self, ccolors: u32, pinputcolors: *const JChColorF, poutputcolors: *mut JChColorF) -> windows_core::Result<()>;);
}

impl IAccessibleWinSAT_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetAccessiblityData(&self, wsname: &windows_core::PCWSTR, wsvalue: &windows_core::PCWSTR, wsdesc: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IAccessible_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn accParent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn accChildCount(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn get_accChild(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn get_accName(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn get_accValue(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn get_accDescription(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn get_accRole(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn get_accState(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn get_accHelp(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn get_accHelpTopic(&self, pszhelpfile: *mut windows_core::BSTR, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn get_accKeyboardShortcut(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn accFocus(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn accSelection(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn get_accDefaultAction(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn accSelect(&self, flagsselect: i32, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn accLocation(&self, pxleft: *mut i32, pytop: *mut i32, pcxwidth: *mut i32, pcyheight: *mut i32, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn accNavigate(&self, navdir: i32, varstart: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn accHitTest(&self, xleft: i32, ytop: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn accDoDefaultAction(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn put_accName(&self, varchild: &windows::Win32::System::Variant::VARIANT, szname: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn put_accValue(&self, varchild: &windows::Win32::System::Variant::VARIANT, szvalue: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IInitiateWinSATAssessment_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn InitiateAssessment(&self, cmdline: &windows_core::PCWSTR, pcallbacks: windows_core::Ref<'_, IWinSATInitiateEvents>, callerhwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InitiateFormalAssessment(&self, pcallbacks: windows_core::Ref<'_, IWinSATInitiateEvents>, callerhwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CancelAssessment(&self) -> windows_core::Result<()>;);
}

impl IProvideWinSATAssessmentInfo_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Score(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Title(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Description(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IProvideWinSATResultsInfo_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetAssessmentInfo(&self, assessment: WINSAT_ASSESSMENT_TYPE) -> windows_core::Result<IProvideWinSATAssessmentInfo>;);
    impl_com_contract_result_method!(fn AssessmentState(&self) -> windows_core::Result<WINSAT_ASSESSMENT_STATE>;);
    impl_com_contract_result_method!(fn AssessmentDateTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SystemRating(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn RatingStateDesc(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IProvideWinSATVisuals_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn get_Bitmap(&self, bitmapsize: WINSAT_BITMAP_SIZE, state: WINSAT_ASSESSMENT_STATE, rating: f32) -> windows_core::Result<windows::Win32::Graphics::Gdi::HBITMAP>;);
}

impl IQueryAllWinSATAssessments_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn get_AllXML(&self, xpath: &windows_core::BSTR, namespaces: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Data::Xml::MsXml::IXMLDOMNodeList>;);
}

impl IQueryOEMWinSATCustomization_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetOEMPrePopulationInfo(&self) -> windows_core::Result<WINSAT_OEM_CUSTOMIZATION_STATE>;);
}

impl IQueryRecentWinSATAssessment_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn get_XML(&self, xpath: &windows_core::BSTR, namespaces: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Data::Xml::MsXml::IXMLDOMNodeList>;);
    impl_com_contract_result_method!(fn Info(&self) -> windows_core::Result<IProvideWinSATResultsInfo>;);
}

impl IWinSATInitiateEvents_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn WinSATComplete(&self, hresult: windows_core::HRESULT, strdescription: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WinSATUpdate(&self, ucurrenttick: u32, uticktotal: u32, strcurrentstate: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl ICreateObject_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn CreateObject(&self, clsid: *const windows_core::GUID, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IDelayedPropertyStoreFactory_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetDelayedPropertyStore(&self, flags: GETPROPERTYSTOREFLAGS, dwstoreid: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IPropertyStoreFactory_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetPropertyStore(&self, flags: GETPROPERTYSTOREFLAGS, punkfactory: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPropertyStoreForKeys(&self, rgkeys: *const windows::Win32::Foundation::PROPERTYKEY, ckeys: u32, flags: GETPROPERTYSTOREFLAGS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IInitializeWithFile_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pszfilepath: &windows_core::PCWSTR, grfmode: u32) -> windows_core::Result<()>;);
}

impl IInitializeWithStream_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn Initialize(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, grfmode: u32) -> windows_core::Result<()>;);
}

impl INamedPropertyStore_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetNamedValue(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
    impl_com_contract_result_method!(fn SetNamedValue(&self, pszname: &windows_core::PCWSTR, propvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetNameCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetNameAt(&self, iprop: u32) -> windows_core::Result<windows_core::BSTR>;);
}

impl IObjectWithPropertyKey_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetPropertyKey(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPropertyKey(&self, pkey: *mut windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
}

impl IPersistSerializedPropStorage_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SetFlags(&self, flags: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPropertyStorage(&self, psps: PCUSERIALIZEDPROPSTORAGE, cb: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPropertyStorage(&self, ppsps: *mut *mut SERIALIZEDPROPSTORAGE, pcb: *mut u32) -> windows_core::Result<()>;);
}

impl IPersistSerializedPropStorage2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetPropertyStorageSize(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetPropertyStorageBuffer(&self, psps: *mut SERIALIZEDPROPSTORAGE, cb: u32, pcbwritten: *mut u32) -> windows_core::Result<()>;);
}

impl IPropertyChange_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn ApplyToPropVariant(&self, propvarin: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
}

impl IPropertyChangeArray_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetAt(&self, iindex: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InsertAt(&self, iindex: u32, ppropchange: windows_core::Ref<'_, IPropertyChange>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Append(&self, ppropchange: windows_core::Ref<'_, IPropertyChange>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn AppendOrReplace(&self, ppropchange: windows_core::Ref<'_, IPropertyChange>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveAt(&self, iindex: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsKeyInArray(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
}

impl IPropertyDescription_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetPropertyKey(&self, pkey: *mut windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCanonicalName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetPropertyType(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn GetDisplayName(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetEditInvitation(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetTypeFlags(&self, mask: PROPDESC_TYPE_FLAGS) -> windows_core::Result<PROPDESC_TYPE_FLAGS>;);
    impl_com_contract_result_method!(fn GetViewFlags(&self) -> windows_core::Result<PROPDESC_VIEW_FLAGS>;);
    impl_com_contract_result_method!(fn GetDefaultColumnWidth(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetDisplayType(&self) -> windows_core::Result<PROPDESC_DISPLAYTYPE>;);
    impl_com_contract_result_method!(fn GetColumnState(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetGroupingRange(&self) -> windows_core::Result<PROPDESC_GROUPING_RANGE>;);
    impl_com_contract_result_method!(fn GetRelativeDescriptionType(&self) -> windows_core::Result<PROPDESC_RELATIVEDESCRIPTION_TYPE>;);
    impl_com_contract_result_method!(fn GetRelativeDescription(&self, propvar1: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, propvar2: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, ppszdesc1: *mut windows_core::PWSTR, ppszdesc2: *mut windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSortDescription(&self) -> windows_core::Result<PROPDESC_SORTDESCRIPTION>;);
    impl_com_contract_result_method!(fn GetSortDescriptionLabel(&self, fdescending: windows_core::BOOL) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetAggregationType(&self) -> windows_core::Result<PROPDESC_AGGREGATION_TYPE>;);
    impl_com_contract_result_method!(fn GetConditionType(&self, pcontype: *mut PROPDESC_CONDITION_TYPE, popdefault: *mut windows::Win32::System::Search::Common::CONDITION_OPERATION) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetEnumTypeList(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CoerceToCanonicalValue(&self, ppropvar: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FormatForDisplay(&self, propvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pdfflags: PROPDESC_FORMAT_FLAGS) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn IsValueCanonical(&self, propvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
}

impl IPropertyDescription2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetImageReferenceForValue(&self, propvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IPropertyDescriptionAliasInfo_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetSortByAlias(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAdditionalSortByAliases(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IPropertyDescriptionList_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetAt(&self, ielem: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IPropertyDescriptionRelatedPropertyInfo_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetRelatedProperty(&self, pszrelationshipname: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IPropertyDescriptionSearchInfo_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetSearchInfoFlags(&self) -> windows_core::Result<PROPDESC_SEARCHINFO_FLAGS>;);
    impl_com_contract_result_method!(fn GetColumnIndexType(&self) -> windows_core::Result<PROPDESC_COLUMNINDEX_TYPE>;);
    impl_com_contract_result_method!(fn GetProjectionString(&self) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn GetMaxSize(&self) -> windows_core::Result<u32>;);
}

impl IPropertyEnumType_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetEnumType(&self) -> windows_core::Result<PROPENUMTYPE>;);
    impl_com_contract_result_method!(fn GetValue(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
    impl_com_contract_result_method!(fn GetRangeMinValue(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
    impl_com_contract_result_method!(fn GetRangeSetValue(&self) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
    impl_com_contract_result_method!(fn GetDisplayText(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IPropertyEnumType2_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetImageReference(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IPropertyEnumTypeList_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetAt(&self, itype: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetConditionAt(&self, nindex: u32, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindMatchingIndex(&self, propvarcmp: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<u32>;);
}

impl IPropertyStore_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetAt(&self, iprop: u32, pkey: *mut windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT>;);
    impl_com_contract_result_method!(fn SetValue(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, propvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Commit(&self) -> windows_core::Result<()>;);
}

impl IPropertyStoreCache_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetState(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<PSC_STATE>;);
    impl_com_contract_result_method!(fn GetValueAndState(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, ppropvar: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pstate: *mut PSC_STATE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetState(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, state: PSC_STATE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetValueAndState(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, ppropvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, state: PSC_STATE) -> windows_core::Result<()>;);
}

impl IPropertyStoreCapabilities_Impl for UiMediaContractMock_Impl {
    impl_com_contract_default_method!(fn IsPropertyWritable(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::HRESULT;);
}

impl IPropertySystem_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn GetPropertyDescription(&self, propkey: *const windows::Win32::Foundation::PROPERTYKEY, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPropertyDescriptionByName(&self, pszcanonicalname: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPropertyDescriptionListFromString(&self, pszproplist: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnumeratePropertyDescriptions(&self, filteron: PROPDESC_ENUMFILTER, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FormatForDisplay(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, propvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pdff: PROPDESC_FORMAT_FLAGS, psztext: windows_core::PWSTR, cchtext: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FormatForDisplayAlloc(&self, key: *const windows::Win32::Foundation::PROPERTYKEY, propvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pdff: PROPDESC_FORMAT_FLAGS) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn RegisterPropertySchema(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterPropertySchema(&self, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RefreshPropertySchema(&self) -> windows_core::Result<()>;);
}

impl IPropertySystemChangeNotify_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn SchemaRefreshed(&self) -> windows_core::Result<()>;);
}

impl IPropertyUI_Impl for UiMediaContractMock_Impl {
    impl_com_contract_result_method!(fn ParsePropertyName(&self, pszname: &windows_core::PCWSTR, pfmtid: *mut windows_core::GUID, ppid: *mut u32, pcheaten: *mut u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCannonicalName(&self, fmtid: *const windows_core::GUID, pid: u32, pwsztext: windows_core::PWSTR, cchtext: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDisplayName(&self, fmtid: *const windows_core::GUID, pid: u32, flags: PROPERTYUI_NAME_FLAGS, pwsztext: windows_core::PWSTR, cchtext: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPropertyDescription(&self, fmtid: *const windows_core::GUID, pid: u32, pwsztext: windows_core::PWSTR, cchtext: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDefaultWidth(&self, fmtid: *const windows_core::GUID, pid: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetFlags(&self, fmtid: *const windows_core::GUID, pid: u32) -> windows_core::Result<PROPERTYUI_FLAGS>;);
    impl_com_contract_result_method!(fn FormatForDisplay(&self, fmtid: *const windows_core::GUID, pid: u32, ppropvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, puiff: PROPERTYUI_FORMAT_FLAGS, pwsztext: windows_core::PWSTR, cchtext: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetHelpInfo(&self, fmtid: *const windows_core::GUID, pid: u32, pwszhelpfile: windows_core::PWSTR, cch: u32, puhelpid: *mut u32) -> windows_core::Result<()>;);
}

#[test]
fn ui_media_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(UiMediaContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IActiveIME>();
            let _ = (interface.vtable().Inquire)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConversionList)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Configure)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Destroy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Escape)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetActiveContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessKey)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Notify)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Select)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCompositionString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ToAsciiEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterWord)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterWord)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRegisterWordStyle)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumRegisterWord)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCodePageA)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLangId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveIME2>();
            let _ = (interface.vtable().Sleep)(interface.as_raw());
            let _ = (interface.vtable().Unsleep)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveIMMApp>();
            let _ = (interface.vtable().AssociateContext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConfigureIMEA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConfigureIMEW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestroyContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumRegisterWordA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumRegisterWordW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EscapeA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EscapeW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCandidateListA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCandidateListW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCandidateListCountA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCandidateListCountW)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCandidateWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCompositionFontA)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCompositionFontW)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCompositionStringA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCompositionStringW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCompositionWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConversionListA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConversionListW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConversionStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultIMEWnd)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDescriptionA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDescriptionW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGuideLineA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGuideLineW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIMEFileNameA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIMEFileNameW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOpenStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRegisterWordStyleA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRegisterWordStyleW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatusWindowPos)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVirtualKey)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InstallIMEA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InstallIMEW)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsIME)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUIMessageA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsUIMessageW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyIME)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterWordA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterWordW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCandidateWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCompositionFontA)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCompositionFontW)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCompositionStringA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCompositionStringW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCompositionWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetConversionStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOpenStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStatusWindowPos)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SimulateHotKey)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterWordA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterWordW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Deactivate)(interface.as_raw());
            let _ = (interface.vtable().OnDefWindowProc)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FilterClientWindows)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCodePageA)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLangId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AssociateContextEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisableIME)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImeMenuItemsA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetImeMenuItemsW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumInputContext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveIMMIME>();
            let _ = (interface.vtable().AssociateContext)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConfigureIMEA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConfigureIMEW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DestroyContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumRegisterWordA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumRegisterWordW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EscapeA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EscapeW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCandidateListA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCandidateListW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCandidateListCountA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCandidateListCountW)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCandidateWindow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCompositionFontA)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCompositionFontW)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCompositionStringA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCompositionStringW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCompositionWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConversionListA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConversionListW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConversionStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultIMEWnd)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDescriptionA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDescriptionW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGuideLineA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGuideLineW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIMEFileNameA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIMEFileNameW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOpenStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRegisterWordStyleA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRegisterWordStyleW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatusWindowPos)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVirtualKey)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InstallIMEA)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InstallIMEW)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsIME)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsUIMessageA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsUIMessageW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NotifyIME)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterWordA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterWordW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCandidateWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCompositionFontA)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCompositionFontW)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCompositionStringA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCompositionStringW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCompositionWindow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetConversionStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOpenStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStatusWindowPos)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SimulateHotKey)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterWordA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterWordW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GenerateMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LockIMC)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockIMC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIMCLockCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateIMCC)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DestroyIMCC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LockIMCC)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockIMCC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReSizeIMCC)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIMCCSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIMCCLockCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHotKey)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHotKey)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSoftKeyboard)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DestroySoftKeyboard)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowSoftKeyboard)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCodePageA)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLangId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().KeybdEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LockModal)(interface.as_raw());
            let _ = (interface.vtable().UnlockModal)(interface.as_raw());
            let _ = (interface.vtable().AssociateContextEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisableIME)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImeMenuItemsA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetImeMenuItemsW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumInputContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestMessageA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestMessageW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SendIMCA)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SendIMCW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsSleeping)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IActiveIMMMessagePumpOwner>();
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().End)(interface.as_raw());
            let _ = (interface.vtable().OnTranslateMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resume)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveIMMRegistrar>();
            let _ = (interface.vtable().RegisterIME)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterIME)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumInputContext>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumRegisterWordA>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumRegisterWordW>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFECommon>();
            let _ = (interface.vtable().IsDefaultIME)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDefaultIME)(interface.as_raw());
            let _ = (interface.vtable().InvokeWordRegDialog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InvokeDictToolDialog)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFEDictionary>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().GetHeader)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DisplayProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPosTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWords)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NextWords)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHeader)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExistWord)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExistDependency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterWord)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterDependency)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDependencies)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NextDependencies)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertFromOldMSIME)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertFromUserToSys)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFELanguage>();
            let _ = (interface.vtable().Open)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().GetJMorphResult)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConversionModeCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPhonetic)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConversion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IImePad>();
            let _ = (interface.vtable().Request)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IImePadApplet>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminate)(interface.as_raw());
            let _ = (interface.vtable().GetAppletConfig)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateUI)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Notify)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IImePlugInDictDictionaryList>();
            let _ = (interface.vtable().GetDictionariesInUse)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteDictionary)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IImeSpecifyApplets>();
            let _ = (interface.vtable().GetAppletIIDList)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXmlReader>();
            let _ = (interface.vtable().SetInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Read)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNodeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveToFirstAttribute)(interface.as_raw());
            let _ = (interface.vtable().MoveToNextAttribute)(interface.as_raw());
            let _ = (interface.vtable().MoveToAttributeByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveToElement)(interface.as_raw());
            let _ = (interface.vtable().GetQualifiedName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNamespaceUri)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLocalName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPrefix)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReadValueChunk)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBaseUri)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsDefault)(interface.as_raw());
            let _ = (interface.vtable().IsEmptyElement)(interface.as_raw());
            let _ = (interface.vtable().GetLineNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLinePosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAttributeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEOF)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IXmlResolver>();
            let _ = (interface.vtable().ResolveUri)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXmlWriter>();
            let _ = (interface.vtable().SetOutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteAttributeString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteCData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteCharEntity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteChars)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteComment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteDocType)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteElementString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteEndDocument)(interface.as_raw());
            let _ = (interface.vtable().WriteEndElement)(interface.as_raw());
            let _ = (interface.vtable().WriteEntityRef)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteFullEndElement)(interface.as_raw());
            let _ = (interface.vtable().WriteName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteNmToken)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteNodeShallow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteProcessingInstruction)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteQualifiedName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteRaw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteRawChars)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteStartDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteStartElement)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteSurrogateCharEntity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteWhitespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flush)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IXmlWriterLite>();
            let _ = (interface.vtable().SetOutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteAttributeString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteCData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteCharEntity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteChars)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteComment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteDocType)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteElementString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteEndDocument)(interface.as_raw());
            let _ = (interface.vtable().WriteEndElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteEntityRef)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteFullEndElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteNmToken)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteNodeShallow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteProcessingInstruction)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteRaw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteRawChars)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteStartDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteStartElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteSurrogateCharEntity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteWhitespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flush)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInertiaProcessor>();
            let _ = (interface.vtable().InitialOriginX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialOriginX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitialOriginY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialOriginY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitialVelocityX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialVelocityX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitialVelocityY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialVelocityY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitialAngularVelocity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialAngularVelocity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitialExpansionVelocity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialExpansionVelocity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitialRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BoundaryLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBoundaryLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BoundaryTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBoundaryTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BoundaryRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBoundaryRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BoundaryBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBoundaryBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ElasticMarginLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetElasticMarginLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ElasticMarginTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetElasticMarginTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ElasticMarginRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetElasticMarginRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ElasticMarginBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetElasticMarginBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DesiredDisplacement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDesiredDisplacement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DesiredRotation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDesiredRotation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DesiredExpansion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDesiredExpansion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DesiredDeceleration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDesiredDeceleration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DesiredAngularDeceleration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDesiredAngularDeceleration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DesiredExpansionDeceleration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDesiredExpansionDeceleration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitialTimestamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialTimestamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Process)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProcessTime)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Complete)(interface.as_raw());
            let _ = (interface.vtable().CompleteTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IManipulationProcessor>();
            let _ = (interface.vtable().SupportedManipulations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSupportedManipulations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PivotPointX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPivotPointX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PivotPointY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPivotPointY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PivotRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPivotRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompleteManipulation)(interface.as_raw());
            let _ = (interface.vtable().ProcessDown)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessMove)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessUp)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessDownWithTime)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessMoveWithTime)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessUpWithTime)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVelocityX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVelocityY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExpansionVelocity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAngularVelocity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinimumScaleRotateRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinimumScaleRotateRadius)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<_IManipulationEvents>();
            let _ = (interface.vtable().ManipulationStarted)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ManipulationDelta)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ManipulationCompleted)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffect>();
            let _ = (interface.vtable().GetOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParentEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputSource)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectConnections>();
            let _ = (interface.vtable().GetInputConnector)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputConnector)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectConnectionsInfo>();
            let _ = (interface.vtable().GetNumberInputs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberOutputs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputConnectorInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputConnectorInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectConnector>();
            let _ = (interface.vtable().IsConnected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBitmapEffect)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectConnectorInfo>();
            let _ = (interface.vtable().GetIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOptimalFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberFormats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormat)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectEvents>();
            let _ = (interface.vtable().PropertyChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DirtyRegion)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectFactory>();
            let _ = (interface.vtable().CreateEffect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateEffectOuter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectGroup>();
            let _ = (interface.vtable().GetInteriorInputConnector)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInteriorOutputConnector)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectGroupImpl>();
            let _ = (interface.vtable().Preprocess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNumberChildren)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChildren)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectImpl>();
            let _ = (interface.vtable().IsInPlaceModificationAllowed)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParentEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputSource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputSourceBounds)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputBitmapSource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputBitmapSource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectInputConnector>();
            let _ = (interface.vtable().ConnectTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnection)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectInteriorInputConnector>();
            let _ = (interface.vtable().GetInputConnector)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectInteriorOutputConnector>();
            let _ = (interface.vtable().GetOutputConnector)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectOutputConnector>();
            let _ = (interface.vtable().GetNumberConnections)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConnection)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectOutputConnectorImpl>();
            let _ = (interface.vtable().AddBackLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveBackLink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectPrimitive>();
            let _ = (interface.vtable().GetOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TransformPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TransformRect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HasAffineTransform)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HasInverseTransform)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAffineMatrix)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectPrimitiveImpl>();
            let _ = (interface.vtable().IsDirty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsVolatile)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectRenderContext>();
            let _ = (interface.vtable().SetOutputPixelFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputPixelFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseSoftwareRenderer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFinalTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutputDPI)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputDPI)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRegionOfInterest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffectRenderContextImpl>();
            let _ = (interface.vtable().GetUseSoftwareRenderer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputBounds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateOutputBounds)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMILBitmapEffects>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGameExplorer>();
            let _ = (interface.vtable().AddGame)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveGame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateGame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VerifyAccess)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGameExplorer2>();
            let _ = (interface.vtable().InstallGame)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UninstallGame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CheckAccess)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGameStatistics>();
            let _ = (interface.vtable().GetMaxCategoryLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxNameLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxValueLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxCategories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxStatsPerCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCategoryTitle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCategoryTitle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatistic)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetStatistic)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLastPlayedCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastPlayedCategory)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGameStatisticsMgr>();
            let _ = (interface.vtable().GetGameStatistics)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveGameStatistics)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXblIdpAuthManager>();
            let _ = (interface.vtable().SetGamerAccount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGamerAccount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAppViewInitialized)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEnvironment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSandbox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTokenAndSignatureWithTokenResult)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXblIdpAuthManager2>();
            let _ = (interface.vtable().GetUserlessTokenAndSignatureWithTokenResult)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXblIdpAuthTokenResult>();
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetErrorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetToken)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSandbox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnvironment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMsaAccountId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetXuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGamertag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAgeGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrivileges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMsaTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMsaPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMsaAppId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRedirect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHelpId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnforcementBans)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRestrictions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTitleRestrictions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXblIdpAuthTokenResult2>();
            let _ = (interface.vtable().GetModernGamertag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetModernGamertagSuffix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUniqueModernGamertag)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IImageList>();
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReplaceIcon)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOverlayImage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Replace)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddMasked)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Draw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIcon)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetImageInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Copy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Merge)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetImageRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIconSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetIconSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetImageCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImageCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBkColor)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBkColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginDrag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndDrag)(interface.as_raw());
            let _ = (interface.vtable().DragEnter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DragLeave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DragMove)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDragCursorImage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DragShowNolock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDragImage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemFlags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOverlayImage)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IImageList2>();
            let _ = (interface.vtable().Resize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOriginalSize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOriginalSize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCallback)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ForceImagePresent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DiscardImages)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PreloadImages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatistics)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Replace2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReplaceFromImageList)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISideShowBulkCapabilities>();
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISideShowCapabilities>();
            let _ = (interface.vtable().GetCapability)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISideShowCapabilitiesCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISideShowContent>();
            let _ = (interface.vtable().GetContent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ContentId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DifferentiateContent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISideShowContentManager>();
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAll)(interface.as_raw());
            let _ = (interface.vtable().SetEventSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceCapabilities)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISideShowEvents>();
            let _ = (interface.vtable().ContentMissing)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ApplicationEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeviceAdded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceRemoved)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISideShowKeyCollection>();
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISideShowNotification>();
            let _ = (interface.vtable().NotificationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotificationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Message)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Image)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExpirationTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExpirationTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISideShowNotificationManager>();
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Revoke)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RevokeAll)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISideShowPropVariantCollection>();
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISideShowSession>();
            let _ = (interface.vtable().RegisterContent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterNotifications)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioEndpointFormatControl>();
            let _ = (interface.vtable().ResetToDefault)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioEndpointLastBufferControl>();
            let _ = (interface.vtable().IsLastBufferControlSupported)(interface.as_raw());
            let _ = (interface.vtable().ReleaseOutputDataPointerForLastBuffer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioEndpointOffloadStreamMeter>();
            let _ = (interface.vtable().GetMeterChannelCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMeteringData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioEndpointOffloadStreamMute>();
            let _ = (interface.vtable().SetMute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMute)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioEndpointOffloadStreamVolume>();
            let _ = (interface.vtable().GetVolumeChannelCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChannelVolumes)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChannelVolumes)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioEndpointVolume>();
            let _ = (interface.vtable().RegisterControlChangeNotify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterControlChangeNotify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChannelCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMasterVolumeLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMasterVolumeLevelScalar)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMasterVolumeLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMasterVolumeLevelScalar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChannelVolumeLevel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetChannelVolumeLevelScalar)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChannelVolumeLevel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChannelVolumeLevelScalar)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVolumeStepInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().VolumeStepUp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VolumeStepDown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryHardwareSupport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVolumeRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioEndpointVolumeCallback>();
            let _ = (interface.vtable().OnNotify)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioEndpointVolumeEx>();
            let _ = (interface.vtable().GetVolumeRangeChannel)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioLfxControl>();
            let _ = (interface.vtable().SetLocalEffectsState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocalEffectsState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioMeterInformation>();
            let _ = (interface.vtable().GetPeakValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMeteringChannelCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChannelsPeakValues)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryHardwareSupport)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHardwareAudioEngineBase>();
            let _ = (interface.vtable().GetAvailableOffloadConnectorCount)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEngineFormat)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEngineDeviceFormat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGfxState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGfxState)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDMOQualityControl>();
            let _ = (interface.vtable().SetNow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDMOVideoOutputOptimizations>();
            let _ = (interface.vtable().QueryOperationModePreferences)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOperationMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentOperationMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentSampleRequirements)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumDMO>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaBuffer>();
            let _ = (interface.vtable().SetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBufferAndLength)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaObject>();
            let _ = (interface.vtable().GetStreamCount)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputStreamInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputStreamInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetInputType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOutputType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputCurrentType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputCurrentType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputSizeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOutputSizeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputMaxLatency)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetInputMaxLatency)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Flush)(interface.as_raw());
            let _ = (interface.vtable().Discontinuity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllocateStreamingResources)(interface.as_raw());
            let _ = (interface.vtable().FreeStreamingResources)(interface.as_raw());
            let _ = (interface.vtable().GetInputStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessInput)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProcessOutput)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Lock)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaObjectInPlace>();
            let _ = (interface.vtable().Process)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLatency)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IApoAuxiliaryInputConfiguration>();
            let _ = (interface.vtable().AddAuxiliaryInput)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAuxiliaryInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsInputFormatSupported)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IApoAuxiliaryInputRT>();
            let _ = (interface.vtable().AcceptInput)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioDeviceModulesClient>();
            let _ = (interface.vtable().SetAudioDeviceModulesManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioMediaType>();
            let _ = (interface.vtable().IsCompressedFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEqual)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAudioFormat)(interface.as_raw());
            let _ = (interface.vtable().GetUncompressedAudioFormat)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioProcessingObject>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetLatency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRegistrationProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsInputFormatSupported)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsOutputFormatSupported)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInputChannelCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioProcessingObjectConfiguration>();
            let _ = (interface.vtable().LockForProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnlockForProcess)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IAudioProcessingObjectLoggingService>();
            let _ = (interface.vtable().ApoLog)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioProcessingObjectNotifications>();
            let _ = (interface.vtable().GetApoNotificationRegistrationInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HandleNotification)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioProcessingObjectNotifications2>();
            let _ = (interface.vtable().GetApoNotificationRegistrationInfo2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioProcessingObjectRT>();
            let _ = (interface.vtable().APOProcess)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CalcInputFrames)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CalcOutputFrames)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioProcessingObjectRTQueueService>();
            let _ = (interface.vtable().GetRealTimeWorkQueue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioProcessingObjectVBR>();
            let _ = (interface.vtable().CalcMaxInputFrames)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CalcMaxOutputFrames)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSystemEffects2>();
            let _ = (interface.vtable().GetEffectsList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSystemEffects>();
        }
        {
            let interface = object.as_interface::<IAudioSystemEffects3>();
            let _ = (interface.vtable().GetControllableSystemEffectsList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAudioSystemEffectState)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSystemEffectsCustomFormats>();
            let _ = (interface.vtable().GetFormatCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormat)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFormatRepresentation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIApplication>();
            let _ = (interface.vtable().OnViewChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnCreateUICommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDestroyUICommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUICollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Insert)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Replace)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUICollectionChangedEvent>();
            let _ = (interface.vtable().OnChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUICommandHandler>();
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIContextualUI>();
            let _ = (interface.vtable().ShowAtLocation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIEventLogger>();
            let _ = (interface.vtable().OnUIEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIEventingManager>();
            let _ = (interface.vtable().SetEventLogger)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIFramework>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Destroy)(interface.as_raw());
            let _ = (interface.vtable().LoadUI)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetView)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetUICommandProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetUICommandProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InvalidateUICommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FlushPendingInvalidations)(interface.as_raw());
            let _ = (interface.vtable().SetModes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIImage>();
            let _ = (interface.vtable().GetBitmap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIImageFromBitmap>();
            let _ = (interface.vtable().CreateImage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIRibbon>();
            let _ = (interface.vtable().GetHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadSettingsFromStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveSettingsToStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUISimplePropertySet>();
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsMediaLibrarySharingDevice>();
            let _ = (interface.vtable().DeviceID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Authorization)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthorization)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsMediaLibrarySharingDeviceProperties>();
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsMediaLibrarySharingDeviceProperty>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsMediaLibrarySharingDevices>();
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDevice)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWindowsMediaLibrarySharingServices>();
            let _ = (interface.vtable().showShareMediaCPL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().userHomeMediaSharingState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetuserHomeMediaSharingState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().userHomeMediaSharingLibraryName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetuserHomeMediaSharingLibraryName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().computerHomeMediaSharingAllowedState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcomputerHomeMediaSharingAllowedState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().userInternetMediaSharingState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetuserInternetMediaSharingState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().computerInternetMediaSharingAllowedState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcomputerInternetMediaSharingAllowedState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().internetMediaSharingSecurityGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetinternetMediaSharingSecurityGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().allowSharingToAllDevices)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetallowSharingToAllDevices)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setDefaultAuthorization)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().setAuthorizationState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getAllDevices)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().customSettingsApplied)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADesktopP2>();
            let _ = (interface.vtable().ReReadWallpaper)(interface.as_raw());
            let _ = (interface.vtable().GetADObjectFlags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateAllDesktopSubscriptions)(interface.as_raw());
            let _ = (interface.vtable().MakeDynamicChanges)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveDesktopP>();
            let _ = (interface.vtable().SetSafeMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnsureUpdateHTML)(interface.as_raw());
            let _ = (interface.vtable().SetScheme)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScheme)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBriefcaseInitiator>();
            let _ = (interface.vtable().IsMonikerInBriefcase)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEmptyVolumeCache>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpaceUsed)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Purge)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Deactivate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEmptyVolumeCache2>();
            let _ = (interface.vtable().InitializeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEmptyVolumeCacheCallBack>();
            let _ = (interface.vtable().ScanProgress)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PurgeProgress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IReconcilableObject>();
            let _ = (interface.vtable().Reconcile)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetProgressFeedbackMaxEstimate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IReconcileInitiator>();
            let _ = (interface.vtable().SetAbortCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProgressFeedback)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkCommitRequestHandler>();
            let _ = (interface.vtable().OnCommitRequested)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInkD2DRenderer>();
            let _ = (interface.vtable().Draw)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkD2DRenderer2>();
            let _ = (interface.vtable().Draw)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkDesktopHost>();
            let _ = (interface.vtable().QueueWorkItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateInkPresenter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateAndInitializeInkPresenter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkHostWorkItem>();
            let _ = (interface.vtable().Invoke)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInkPresenterDesktop>();
            let _ = (interface.vtable().SetRootVisual)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCommitRequestHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnHighContrastChanged)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDeviceModelPlugIn>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNumChannels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceToColorimetricColors)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ColorimetricToDeviceColors)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ColorimetricToDeviceColorsWithBlack)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTransformDeviceModelInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPrimarySamples)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGamutBoundaryMeshSize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGamutBoundaryMesh)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNeutralAxisSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNeutralAxis)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGamutMapModelPlugIn>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SourceToDestinationAppearanceColors)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccessibleWinSAT>();
            let _ = (interface.vtable().SetAccessiblityData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccessible>();
            let _ = (interface.vtable().accParent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().accChildCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_accChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accRole)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accHelp)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accHelpTopic)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accKeyboardShortcut)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().accFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().accSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_accDefaultAction)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().accSelect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().accLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().accNavigate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().accHitTest)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().accDoDefaultAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().put_accName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_accValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInitiateWinSATAssessment>();
            let _ = (interface.vtable().InitiateAssessment)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InitiateFormalAssessment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelAssessment)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IProvideWinSATAssessmentInfo>();
            let _ = (interface.vtable().Score)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProvideWinSATResultsInfo>();
            let _ = (interface.vtable().GetAssessmentInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AssessmentState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AssessmentDateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SystemRating)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RatingStateDesc)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProvideWinSATVisuals>();
            let _ = (interface.vtable().get_Bitmap)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IQueryAllWinSATAssessments>();
            let _ = (interface.vtable().get_AllXML)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IQueryOEMWinSATCustomization>();
            let _ = (interface.vtable().GetOEMPrePopulationInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IQueryRecentWinSATAssessment>();
            let _ = (interface.vtable().get_XML)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Info)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWinSATInitiateEvents>();
            let _ = (interface.vtable().WinSATComplete)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WinSATUpdate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICreateObject>();
            let _ = (interface.vtable().CreateObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDelayedPropertyStoreFactory>();
            let _ = (interface.vtable().GetDelayedPropertyStore)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyStoreFactory>();
            let _ = (interface.vtable().GetPropertyStore)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyStoreForKeys)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInitializeWithFile>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInitializeWithStream>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INamedPropertyStore>();
            let _ = (interface.vtable().GetNamedValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetNamedValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNameCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNameAt)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectWithPropertyKey>();
            let _ = (interface.vtable().SetPropertyKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyKey)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistSerializedPropStorage>();
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPropertyStorage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyStorage)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistSerializedPropStorage2>();
            let _ = (interface.vtable().GetPropertyStorageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyStorageBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyChange>();
            let _ = (interface.vtable().ApplyToPropVariant)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyChangeArray>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppendOrReplace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsKeyInArray)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyDescription>();
            let _ = (interface.vtable().GetPropertyKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCanonicalName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEditInvitation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeFlags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetViewFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultColumnWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColumnState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGroupingRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRelativeDescriptionType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRelativeDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSortDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSortDescriptionLabel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAggregationType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConditionType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEnumTypeList)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CoerceToCanonicalValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FormatForDisplay)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsValueCanonical)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyDescription2>();
            let _ = (interface.vtable().GetImageReferenceForValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyDescriptionAliasInfo>();
            let _ = (interface.vtable().GetSortByAlias)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAdditionalSortByAliases)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyDescriptionList>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyDescriptionRelatedPropertyInfo>();
            let _ = (interface.vtable().GetRelatedProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyDescriptionSearchInfo>();
            let _ = (interface.vtable().GetSearchInfoFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColumnIndexType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProjectionString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyEnumType>();
            let _ = (interface.vtable().GetEnumType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRangeMinValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRangeSetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyEnumType2>();
            let _ = (interface.vtable().GetImageReference)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyEnumTypeList>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConditionAt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindMatchingIndex)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyStore>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPropertyStoreCache>();
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValueAndState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetValueAndState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyStoreCapabilities>();
            let _ = (interface.vtable().IsPropertyWritable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertySystem>();
            let _ = (interface.vtable().GetPropertyDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyDescriptionByName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyDescriptionListFromString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumeratePropertyDescriptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FormatForDisplay)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FormatForDisplayAlloc)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterPropertySchema)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterPropertySchema)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RefreshPropertySchema)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPropertySystemChangeNotify>();
            let _ = (interface.vtable().SchemaRefreshed)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPropertyUI>();
            let _ = (interface.vtable().ParsePropertyName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCannonicalName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDisplayName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultWidth)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FormatForDisplay)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHelpInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        942,
        "every cataloged Windows.Win32.UI.Input.Ime,Windows.Win32.Data.Xml.XmlLite,Windows.Win32.UI.Input.Touch,Windows.Win32.UI.Wpf,Windows.Win32.Gaming,Windows.Win32.UI.Controls,Windows.Win32.System.SideShow,Windows.Win32.Media.Audio.Endpoints,Windows.Win32.Media.DxMediaObjects,Windows.Win32.Media.Audio.Apo,Windows.Win32.UI.Ribbon,Windows.Win32.Media.LibrarySharingServices,Windows.Win32.UI.LegacyWindowsEnvironmentFeatures,Windows.Win32.UI.Input.Ink,Windows.Win32.UI.ColorSystem,Windows.Win32.System.AssessmentTool,Windows.Win32.UI.Shell.PropertiesSystem COM method and required base vtable slot was dispatched"
    );
}
